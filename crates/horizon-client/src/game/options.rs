//! The options screens bound to the game: drawing, input, applying settings
//! (video, sound, chat, font, language) and the F11 fullscreen toggle.
use super::{Game, Screen};
use horizon_client::{
    Result,
    hud::HudBatch,
    lang,
    options_ui::{Event, Page},
    window::{FrameContext, InactivityFpsLimit, framerate_limit},
};
use serde_json::{Value, json};
use winit::{event::MouseButton, keyboard::KeyCode, window::Fullscreen};

pub(super) const CONTROL_HELP: &[&str] = &[
    "options-get [KEY...]           options.txt values by key, with their type, range or choices",
    "options-set KEY VALUE          set an option (enums by name, keys as key.keyboard.w, lists as JSON), apply and save it",
];

impl Game<'_> {
    pub(super) fn save_title_options(&mut self) {
        if let Some(title) = &self.title
            && (title.last_server != self.settings.file.string("lastServer")
                || title.skip_multiplayer_warning
                    != self.settings.file.bool("skipMultiplayerWarning"))
        {
            self.settings.file.set(
                "lastServer",
                horizon_client::options_file::V::Str(title.last_server.clone()),
            );
            self.settings.file.set(
                "skipMultiplayerWarning",
                horizon_client::options_file::V::Bool(title.skip_multiplayer_warning),
            );
            self.settings.save(&Self::options_path());
        }
    }
    /// `options-get` and `options-set`; None for other commands.
    pub(super) fn options_control(&mut self, words: &[&str], line: &str) -> Result<Option<Value>> {
        match words[0] {
            "options-get" => {
                let file = self.settings.to_file();
                let wanted: Vec<&str> = if words.len() > 1 {
                    words[1..].to_vec()
                } else {
                    horizon_client::options_file::keys()
                };
                let mut options = serde_json::Map::new();
                for key in wanted {
                    let described = file.describe(key).ok_or_else(|| {
                        format!("unknown option {key}; options-get lists them all")
                    })?;
                    options.insert(key.to_owned(), described);
                }
                Ok(Some(json!({ "options": options })))
            }
            "options-set" => {
                let key = words.get(1).ok_or("options-set KEY VALUE")?;
                // The value runs to the end of the line (lists, server names).
                let value = line
                    .trim_start()
                    .strip_prefix("options-set")
                    .and_then(|rest| rest.trim_start().strip_prefix(key))
                    .map(str::trim)
                    .filter(|v| !v.is_empty())
                    .ok_or("options-set KEY VALUE: missing the value")?;
                self.settings = self.settings.with_option(key, value)?;
                // As the options screen applies a change.
                self.handle_option_events(vec![Event::Changed])?;
                match *key {
                    "lang" => self.load_language(&self.settings.language.clone()),
                    "resourcePacks" | "incompatibleResourcePacks" => self.reload_packs(),
                    _ => {}
                }
                // Labels change (a language, a value): `ui` reads the redrawn screen.
                self.ui_wait.clicked();
                let now = self.settings.to_file().describe(key);
                Ok(Some(json!({ "ok": true, "key": key, "option": now })))
            }
            _ => Ok(None),
        }
    }
    pub(super) fn options_path() -> std::path::PathBuf {
        std::env::current_dir()
            .unwrap_or_default()
            .join("options.txt")
    }
    /// `shaderpacks/` beside `options.txt`.
    pub(super) fn shader_packs_dir() -> std::path::PathBuf {
        Self::options_path().with_file_name(horizon_client::shader_pack_list::DIR)
    }
    /// This instance's saved replays, newest first, for the Volt Replay
    /// page's in-game watch list (the recorder writes next to the
    /// options file too: the working directory is the game home).
    pub(super) fn scan_replay_list() -> Vec<horizon_client::settings::ReplayListEntry> {
        horizon_client::replay::list(&Self::options_path().with_file_name("replays"))
            .into_iter()
            .map(|m| horizon_client::settings::ReplayListEntry {
                title: if m.server.is_empty() {
                    m.file_name.clone()
                } else {
                    m.server.clone()
                },
                line: if m.name.is_empty() {
                    horizon_client::replay::format_time(m.duration_ms)
                } else {
                    format!(
                        "{} - {}",
                        horizon_client::replay::format_time(m.duration_ms),
                        m.name
                    )
                },
                path: m.path,
            })
            .collect()
    }
    pub(super) fn gui_size(&self) -> (f32, f32) {
        let size = self
            .renderer
            .as_ref()
            .map_or([1280, 720], |r| [r.config.width, r.config.height]);
        let b = HudBatch::new(size);
        (b.width, b.height)
    }
    /// Open the options screens (OptionsScreen) from the title or pause menu.
    pub(super) fn open_options(&mut self, from_title: bool) {
        self.open_options_at(from_title, Page::Main);
    }
    pub(super) fn open_options_at(&mut self, from_title: bool, page: Page) {
        // Gameplay keys must not stay held behind the options screen, where
        // bindings can also change before the physical key is released.
        self.keys.clear();
        self.screen = Screen::Options;
        self.options_from_title = from_title;
        self.options_to_game = false;
        let ui = &mut self.ui.options;
        ui.open_at(!from_title && self.title.is_none(), page);
        let root = self.options.resources.clone();
        ui.languages = lang::available(&[&root]);
        self.sync_waypoint_ui_context();
        self.refresh_pack_lists();
    }
    /// While the resource pack screen is open, `resourcepacks/` is looked at once a second
    /// and the list found again when its packs changed (`PackSelectionScreen.tick`'s
    /// watcher).
    fn watch_pack_folder(&mut self) {
        if !self.ui.options.resource_packs_open() {
            self.pack_folder = None;
            return;
        }
        let now = std::time::Instant::now();
        if self
            .pack_folder
            .as_ref()
            .is_some_and(|(at, _)| now.saturating_duration_since(*at).as_secs_f32() < 1.0)
        {
            return;
        }
        let signature: Vec<(String, u64, Option<std::time::SystemTime>)> =
            std::fs::read_dir(super::packs::packs_dir())
                .into_iter()
                .flatten()
                .flatten()
                .map(|e| {
                    let meta = e.metadata().ok();
                    (
                        e.file_name().to_string_lossy().into_owned(),
                        meta.as_ref().map_or(0, |m| m.len()),
                        meta.and_then(|m| m.modified().ok()),
                    )
                })
                .collect();
        let changed = self
            .pack_folder
            .as_ref()
            .is_some_and(|(_, seen)| *seen != signature);
        self.pack_folder = Some((now, signature));
        if changed {
            let infos = super::packs::pack_infos(&self.vanilla_root());
            self.ui.options.update_pack_infos(infos);
        }
    }
    pub(super) fn draw_options(&mut self, batch: &mut HudBatch) {
        self.watch_pack_folder();
        self.sync_waypoint_ui_context();
        // `apply_engine_from_catalog` runs once at load and `apply_mod_to_engine`
        // keeps both sides in step from then on. Re-deriving the catalog from
        // the engine flags every frame used to undo a mod the launcher switched
        // off: the catalog it wrote in options.txt was overwritten on the next
        // redraw, so the mod kept running.
        let mut ui = std::mem::take(&mut self.ui.options);
        ui.draw(&self.settings, batch, &self.gui.atlas, self.cursor);
        self.ui.options = ui;
    }
    pub(super) fn options_mouse(&mut self, pressed: bool, right: bool) -> Result<()> {
        if !pressed {
            if right {
                return Ok(());
            }
            let events = self.ui.options.release();
            self.dragging = false;
            return self.handle_option_events(events);
        }
        if !right {
            self.dragging = true;
        }
        let size = self.gui_size();
        let framebuffer = self.renderer.as_ref().map_or([1280, 720], |r| {
            [r.config.width as i32, r.config.height as i32]
        });
        let was_typing = self.ui.options.typing();
        let mut ui = std::mem::take(&mut self.ui.options);
        let events = ui.click(
            &mut self.settings,
            &self.gui.atlas,
            self.cursor.0,
            self.cursor.1,
            size,
            framebuffer,
            false,
            right,
        );
        let now_typing = ui.typing();
        self.ui.options = ui;
        self.options_show_keyboard_on_focus(was_typing, now_typing);
        self.options_close_keyboard_for_binding();
        self.handle_option_events(events)
    }
    /// Pops the soft keyboard when an options search box gains focus.
    /// Kept out of [`Self::options_mouse`] so native-mod mixins can weave
    /// that target without statement-level `cfg` attributes in its body.
    fn options_show_keyboard_on_focus(&mut self, was_typing: bool, now_typing: bool) {
        #[cfg(target_os = "android")]
        if !was_typing && now_typing {
            self.android_show_keyboard();
        }
        let _ = (was_typing, now_typing);
    }
    /// Hides the native IME as soon as a keybinding starts capture: Winit
    /// defers ordinary Android hardware keys to the IME while it is active.
    ///
    /// Not while the on-screen key list is open: that list needs no IME, and
    /// dismissing the keyboard made the platform put its own "show keyboard"
    /// chip over the grid, which read as a window with nothing in it.
    fn options_close_keyboard_for_binding(&mut self) {
        #[cfg(target_os = "android")]
        if self.ui.options.selected_key.is_some() && self.ui.options.key_picker.is_none() {
            crate::platform::hide();
        }
    }
    pub(super) fn options_drag(&mut self) -> Result<()> {
        let size = self.gui_size();
        let framebuffer = self.renderer.as_ref().map_or([1280, 720], |r| {
            [r.config.width as i32, r.config.height as i32]
        });
        let mut ui = std::mem::take(&mut self.ui.options);
        let events = ui.click(
            &mut self.settings,
            &self.gui.atlas,
            self.cursor.0,
            self.cursor.1,
            size,
            framebuffer,
            true,
            false,
        );
        self.ui.options = ui;
        self.handle_option_events(events)
    }
    pub(super) fn options_key(&mut self, key: KeyCode, text: Option<&str>) -> Result<()> {
        let mut ui = std::mem::take(&mut self.ui.options);
        let events = ui.key(&mut self.settings, &self.gui.atlas, key, text);
        self.ui.options = ui;
        self.options_close_keyboard_for_binding();
        self.handle_option_events(events)
    }
    /// Ctrl+A/C/V/X in the options' search boxes; false when none has focus.
    pub(super) fn options_shortcut(
        &mut self,
        shortcut: horizon_client::clipboard::EditShortcut,
    ) -> bool {
        self.ui
            .options
            .shortcut(&self.gui.atlas, shortcut, &mut self.clipboard)
    }
    pub(super) fn options_scroll(&mut self, amount: f32) -> Result<()> {
        let framebuffer = self.renderer.as_ref().map_or([1280, 720], |r| {
            [r.config.width as i32, r.config.height as i32]
        });
        if self.ui.options.page() == Page::Video && self.has_control_down() {
            // VideoSettingsScreen.mouseScrolled: Ctrl with the wheel steps the GUI scale.
            let mut ui = std::mem::take(&mut self.ui.options);
            let events = ui.video_wheel_gui_scale(&mut self.settings, framebuffer, amount);
            self.ui.options = ui;
            return self.handle_option_events(events);
        }
        let size = self.gui_size();
        let events =
            self.ui
                .options
                .wheel(&mut self.settings, size, self.cursor, framebuffer, amount);
        self.handle_option_events(events)
    }
    /// Mouse buttons pressed while a key is being bound.
    pub(super) fn options_waiting_for_key(&self) -> bool {
        self.ui.options.selected_key.is_some()
    }
    /// Whether a press should bind the mouse button it was made with.
    ///
    /// Not while the on-screen key list is open: it sets `selected_key` too,
    /// so the old gate sent every tap on the grid to `options_bind_mouse`,
    /// which bound Left (or Pick's Middle) to the row being edited. That is
    /// why tapping a key looked inert *and* why rows ended up on mouse
    /// buttons. The list stores the chosen key itself instead.
    pub(super) fn options_binds_mouse_button(&self) -> bool {
        self.options_waiting_for_key() && self.ui.options.key_picker.is_none()
    }
    pub(super) fn options_bind_mouse(&mut self, button: MouseButton) -> Result<()> {
        let events = self.ui.options.bind_mouse(&mut self.settings, button);
        self.handle_option_events(events)
    }
    pub(super) fn handle_option_events(&mut self, events: Vec<Event>) -> Result<()> {
        for e in events {
            match e {
                #[cfg(target_os = "android")]
                Event::TouchControls => {
                    self.android_release_touch_keys(true);
                    self.pad.touch.open_editor();
                    self.dragging = false;
                }
                Event::ButtonClick => self.audio.play_button_click(),
                Event::Changed => {
                    #[cfg(target_os = "android")]
                    crate::save_input_mode();
                    self.settings.save(&Self::options_path());
                    self.apply_settings();
                    self.sync_mods();
                    self.sync_agent_control();
                    self.ui.options.agent_status = self.agent_status_lines();
                }
                Event::SliderDrag => {
                    self.apply_settings();
                }
                // Options.createSoundSliderOptionInstance: the preview plays
                // only without a level (on the title screen's options).
                Event::Volume(source, volume) if self.title.is_some() => {
                    self.audio.preview(source, volume);
                }
                Event::Volume(..) => {}
                Event::CopyAgentDetails => {
                    use horizon_client::clipboard::Clipboard;
                    let text = self.agent_details();
                    self.clipboard.set(&text);
                }
                Event::WaypointAction(idx) => {
                    self.execute_waypoint_action(idx);
                }
                Event::ListReplays => {
                    self.settings.replays = Self::scan_replay_list();
                }
                Event::WatchReplay(i) => {
                    if let Some(entry) = self.settings.replays.get(i) {
                        let path = entry.path.clone();
                        // Leave whatever is open first; the pending entry
                        // starts playback once the session has closed (a
                        // local world's save finishes before `pending_entry`
                        // is looked at again).
                        if self.remote.is_some() {
                            self.leave_server(None)?;
                        } else if self.title.is_none() {
                            self.close_world()?;
                        }
                        self.pending_entry = Some(super::PendingWorldEntry::Replay { path });
                        // Close the options like `Event::Close`, back to
                        // the title screen under the loading overlay.
                        self.settings.save(&Self::options_path());
                        self.options_to_game = false;
                        self.options_to_world_options = false;
                        self.screen = Screen::Playing;
                        self.dragging = false;
                    }
                }
                Event::Voice(cmd) => self.voice.command(&cmd),
                Event::RequestMicrophone => {
                    #[cfg(target_os = "android")]
                    crate::platform::request_microphone();
                }
                Event::Close if self.ui.options.resource_error.is_some() => {}
                Event::Close => {
                    self.settings.save(&Self::options_path());
                    let to_game = std::mem::take(&mut self.options_to_game);
                    self.screen = if std::mem::take(&mut self.options_to_world_options) {
                        Screen::WorldOptions
                    } else if self.options_from_title || to_game {
                        Screen::Playing
                    } else {
                        Screen::Paused
                    };
                    if to_game {
                        self.capture(true);
                    }
                    self.dragging = false;
                }
                Event::Language(code) => {
                    self.load_language(&code);
                }
                Event::Packs(_) => {
                    self.settings.save(&Self::options_path());
                    self.reload_packs();
                }
                Event::OpenPackFolder => {
                    let dir = super::packs::packs_dir();
                    let _ = std::fs::create_dir_all(&dir);
                    super::packs::open_folder(&dir);
                }
                Event::DataPacks(ids) => {
                    if let Some(title) = &mut self.title {
                        title.set_data_packs(ids);
                    }
                }
                Event::OpenDataPackFolder(dir) => {
                    let _ = std::fs::create_dir_all(&dir);
                    super::packs::open_folder(&dir);
                }
                Event::OpenModFolder => {
                    let dir = Self::options_path().with_file_name(horizon_client::mod_list::DIR);
                    let _ = std::fs::create_dir_all(&dir);
                    super::packs::open_folder(&dir);
                }
                Event::ListShaderPacks => {
                    self.settings.shader_packs =
                        horizon_client::shader_pack_list::scan(&Self::shader_packs_dir());
                }
                // Saved; the next frame's `shader_pack_inputs` loads the pick.
                Event::ShaderPack => self.settings.save(&Self::options_path()),
                Event::OpenShaderOptions => self.open_shader_options(),
                Event::ShaderOptions => self.save_shader_options(),
                Event::NativePackOptions(i) => {
                    if let Some(pack) = self.settings.shader_packs.get(i) {
                        pack.save_values(&Self::shader_packs_dir());
                    }
                }
                Event::OpenShaderPackFolder => {
                    let dir = Self::shader_packs_dir();
                    let _ = std::fs::create_dir_all(&dir);
                    super::packs::open_folder(&dir);
                }
                Event::ModSettings(i) => self.open_mod_screen(i, true),
                Event::NativeSettings(i) => self.native_settings_refresh(i),
                Event::NativeButton(i, b) => self.native_settings_event(i, b),
                Event::Credits => self.open_win_screen(false, super::win::Finish::Options),
            }
        }
        Ok(())
    }
    /// LanguageManager.setSelected + reload: translations, then re-wrap chat.
    pub(super) fn load_language(&mut self, code: &str) {
        let root = self.options.resources.clone();
        lang::set(lang::Language::load(&[&root], code));
        self.refresh_remote_language();
        self.ui.chat.rescale(&self.gui.atlas);
        self.creative_screen.forget_items();
    }
    /// Window.updateFullscreenIfChanged: only a changed option asks the
    /// window to change, so applying settings never undoes a fullscreen
    /// the compositor set up.
    fn apply_fullscreen(&mut self) {
        if let Some(w) = self.window.clone() {
            let modes = w
                .current_monitor()
                .or_else(|| w.primary_monitor())
                .map(|m| horizon_client::window::monitor_video_modes(&m))
                .unwrap_or_default();
            let in_video_screen = self.screen == Screen::Options
                && self.ui.options.page() == horizon_client::options_ui::Page::Video;
            let wanted = self.settings.fullscreen;
            let exclusive = self.settings.file.bool("exclusiveFullscreen");
            let preferred = self
                .settings
                .file
                .fullscreen_resolution
                .as_deref()
                .and_then(horizon_client::window::VideoMode::read);
            self.fullscreen
                .apply(&w, wanted, exclusive, preferred, in_video_screen);
            self.settings.video_modes = modes;
        }
    }
    /// Settings that Horizon applies beyond render distance, volume and GUI scale.
    pub(super) fn apply_ui_settings(&mut self) {
        self.apply_fullscreen();
        if self.settings.extras.auto_drs == horizon_client::volt_features::AutoDrsMode::Off
            && !self.settings.extras.thermal_guard
        {
            self.extras.drs_scale = 1.0;
        }
        let effective_drs = self.extras.effective_drs_scale();
        let s = &self.settings;
        if let Some(r) = self.renderer.as_mut() {
            r.gamma = s.gamma;
            r.fullbright = s.extras.fullbright;
            r.improved_transparency = s.improved_transparency;
            r.set_present_mode(s.vsync, s.horizon.present_mode);
            r.animated_textures = s.horizon.animated_textures;
            r.animation_step_ticks = if s.extras.anim_throttle { 2 } else { 1 };
            r.active_anim_cull = s.extras.active_anim_cull;
            r.fast_translucency = s.extras.fast_translucency;
            r.set_mipmap_levels(s.mipmap_levels.max(0) as u32);
            r.set_texture_filtering(
                s.file.int("textureFiltering"),
                s.file.int("maxAnisotropyBit"),
            );
            r.set_world_post(
                (s.horizon.resolution_scale as f32 / 100.0 * effective_drs).clamp(0.25, 2.0),
                s.horizon.fxaa,
                s.horizon.taa,
                s.horizon.upscaling.ratio(),
            );
            r.set_hdr(
                s.horizon.hdr,
                s.horizon.paper_white_nits() as f32,
                s.horizon.peak_nits() as f32,
                s.horizon.hdr_black_level as f32 / 100.0,
                s.horizon.hdr_ui_brightness as f32 / 100.0,
                &Self::options_path().with_file_name(horizon_client::graphics::HDR_MARKER),
            );
        }
        self.particles.max_particles = s.extras.particle_budget.max_particles();
        // Volt "Frame items": the particle distance combines with the Volt
        // Boost particle budget (the tighter limit wins); the toggle hides
        // every particle.
        self.particles.max_render_distance_sq = if !s.extras.frame_particles {
            Some(0.0)
        } else {
            match (
                s.extras.particle_budget.max_distance_sq(),
                s.extras.frame_particles_distance.dist_sq(),
            ) {
                (Some(a), Some(b)) => Some(a.min(b)),
                (a, b) => a.or(b),
            }
        };
        self.particles.burst_shield = s.extras.chaos_particle_shield;
        self.particles.frustum_cull = s.extras.particle_frustum_cull;
        horizon_threads::set_thread_boost(s.extras.thread_boost);
        #[cfg(target_os = "android")]
        crate::native_ime::set_keep_screen_awake(s.extras.keep_screen_awake);
        let mut volumes = s.volumes;
        volumes[0] = 1.0;
        horizon_client::settings::set_source_volumes(volumes);
        let chat = s.chat_options();
        let rescale = {
            let o = &self.ui.chat.options;
            o.width != chat.width || o.scale != chat.scale || o.line_spacing != chat.line_spacing
        };
        self.ui.chat.options = chat;
        if rescale {
            self.ui.chat.rescale(&self.gui.atlas);
        }
        let font = &mut self.gui.atlas.font;
        if font.uniform != s.force_unicode || font.japanese != s.japanese_glyphs {
            font.uniform = s.force_unicode;
            font.japanese = s.japanese_glyphs;
            font.reset_cache();
            self.ui.chat.rescale(&self.gui.atlas);
        }
    }
    /// `Window.updateFullscreenState`: a fullscreen change made by the window
    /// system is adopted by the option (`Minecraft.fullscreenStateChanged`).
    pub(super) fn observe_fullscreen(&mut self) {
        let Some(w) = &self.window else { return };
        if let Some(now) = self.fullscreen.observe(w.fullscreen().is_some())
            && self.settings.fullscreen != now
        {
            self.settings.fullscreen = now;
            self.settings.save(&Self::options_path());
        }
    }
    /// F11 (key.fullscreen): Window.toggleFullScreen, remembered in options.txt.
    pub(super) fn toggle_fullscreen(&mut self) {
        self.settings.fullscreen = !self.settings.fullscreen;
        self.settings.save(&Self::options_path());
        self.apply_ui_settings();
    }
    /// `FramerateLimitTracker.getFramerateLimit`: the Max Framerate option,
    /// throttled when minimised, idle, or in a menu without a world.
    pub(super) fn framerate_limit(&self) -> i32 {
        self.framerate_limit_reasoned().0
    }
    /// The frame cap and the stage that set it ("-" when only the player's
    /// Max Framerate stands), so the Perf HUD makes a low cap diagnosable
    /// on the device itself.
    pub(super) fn framerate_limit_reasoned(&self) -> (i32, &'static str) {
        use horizon_client::window::{ThrottleReason, throttle_reason};
        let context = FrameContext {
            inactivity: if self.settings.inactivity_fps_limit == "minimized" {
                InactivityFpsLimit::Minimized
            } else {
                InactivityFpsLimit::Afk
            },
            iconified: self
                .window
                .as_ref()
                .is_some_and(|w| w.is_minimized().unwrap_or(false)),
            focused: self.focused,
            // Window.isExclusiveFullscreen.
            exclusive_fullscreen: self
                .window
                .as_ref()
                .is_some_and(|w| matches!(w.fullscreen(), Some(Fullscreen::Exclusive(_)))),
            now_ms: self.started.elapsed().as_millis() as i64,
            latest_input_ms: self
                .last_input
                .saturating_duration_since(self.started)
                .as_millis() as i64,
            has_level: self.title.is_none(),
            has_screen: self.title.is_some() || self.screen != super::Screen::Playing,
            has_overlay: false,
        };
        let option = self.settings.max_fps as i32;
        let limit = framerate_limit(option, context);
        let mut reason = if limit < option {
            match throttle_reason(context) {
                ThrottleReason::WindowIconified => "MINIMIZED",
                ThrottleReason::LongAfk => "AFK>10M",
                ThrottleReason::ShortAfk => "AFK>1M",
                ThrottleReason::OutOfLevelMenu => "MENU",
                ThrottleReason::None => "-",
            }
        } else {
            "-"
        };
        let battery =
            self.settings
                .horizon
                .battery_limit(limit, self.title.is_none(), self.focused);
        if battery < limit {
            reason = "BATTERY";
        }
        let mut limit = battery;
        if let Some(idle_cap) = self.settings.extras.dynamic_fps.cap_fps() {
            let cap = idle_cap as i32;
            let now_ms = self.started.elapsed().as_millis() as i64;
            let latest_input_ms = self
                .last_input
                .saturating_duration_since(self.started)
                .as_millis() as i64;
            let idle_ms = now_ms.saturating_sub(latest_input_ms);
            if !self.focused {
                if cap.min(15) < limit {
                    reason = "UNFOCUSED";
                }
                limit = limit.min(cap.min(15));
            } else if self.title.is_some() || self.screen != super::Screen::Playing {
                // Menus stay smooth while they are being used; the idle cap
                // only applies after ten seconds without any input. Hiding the
                // HUD (the touch GUI button) is not a menu, so it never drops
                // to the idle cap: the world is still being drawn.
                if !self.ui.hide_gui && idle_ms > 10_000 {
                    if cap < limit {
                        reason = "IDLE-MENU";
                    }
                    limit = limit.min(cap);
                }
            } else if idle_ms > 45_000 && self.replay_control().is_none() {
                // AFK drop, except while a replay plays: watching is
                // hands-off by nature.
                if cap < limit {
                    reason = "IDLE-AFK";
                }
                limit = limit.min(cap);
            }
        }
        if self
            .settings
            .extras
            .mod_catalog
            .is_on(horizon_client::volt_mods::VoltModId::DynamicFps)
        {
            let cap = i32::from(
                self.settings
                    .extras
                    .mod_catalog
                    .dynamic_fps_idle_cap
                    .clamp(5, 60),
            );
            let now_ms = self.started.elapsed().as_millis() as i64;
            let latest_input_ms = self
                .last_input
                .saturating_duration_since(self.started)
                .as_millis() as i64;
            if !self.focused {
                if cap < limit {
                    reason = "UNFOCUSED";
                }
                limit = limit.min(cap);
            } else if now_ms.saturating_sub(latest_input_ms) > 35_000
                && self.replay_control().is_none()
            {
                if cap.max(15) < limit {
                    reason = "DYNFPS-MOD";
                }
                limit = limit.min(cap.max(15));
            }
        }
        (limit, reason)
    }
    /// `Minecraft.runTick`'s frame limiter: `FramerateLimiter.limitDisplayFPS`
    /// below 260 frames per second, sleeping then spin-waiting until the
    /// frame's slot ends (not in scripted frame-count runs).
    pub(super) fn limit_frame(&mut self) {
        if self.options.frames.is_some() {
            return;
        }
        if self.settings.extras.volt_reflex
            && self.title.is_none()
            && let Some(r) = self.renderer.as_ref()
        {
            r.poll_gpu();
        }
        let limit = self.framerate_limit();
        let pacing = if cfg!(target_os = "android") && self.title.is_some() {
            horizon_client::graphics::Pacing::Efficient
        } else if self.settings.extras.volt_reflex {
            horizon_client::graphics::Pacing::Precise
        } else {
            self.settings.horizon.pacing
        };
        match pacing {
            horizon_client::graphics::Pacing::Precise => {
                horizon_client::window::end_frame(&mut self.limiter, limit, &mut self.frame_clock)
            }
            horizon_client::graphics::Pacing::Efficient => {
                let mut clock = horizon_client::window::SleepingClock(self.frame_clock);
                horizon_client::window::end_frame(&mut self.limiter, limit, &mut clock);
            }
        }
    }
}
