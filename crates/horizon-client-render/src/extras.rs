//! Volt's optional extras (waypoints, minimap, Volt Boost,
//! lighting, inventory tools): their settings, kept in `horizon-extras.txt`
//! next to `options.txt` so that file stays exactly vanilla's, and the logic
//! behind them. Every gameplay extra is off by default.
use crate::volt_features::{
    AudioVoiceCap, AutoDrsMode, BlockEntityCap, ChunkUploadCap, DynamicIdleFps, EntityCap,
    FastShadowMode, FrameDistance, GlintTrimMode, ItemRenderCap, MenuBgMode, MinimapEntities,
    MinimapFrame, MinimapTerrainMode, ParticleBudget, PerfHudMode, TickRange, VoltBoostPreset,
    WaypointColor,
};
use std::{collections::VecDeque, fs, path::Path};

pub const FILE: &str = "horizon-extras.txt";
/// The names the options screen uses while an extra keybind waits for a key.
pub const SORT_KEY: &str = "horizon.sort";
pub const WAYPOINT_KEY: &str = "volt.waypoint_add";
pub const MINIMAP_ZOOM_KEY: &str = "volt.minimap_zoom";

/// The minimap's sizes in GUI pixels, and its zooms in blocks per pixel.
pub const MINIMAP_SIZES: [(u8, &str); 4] =
    [(64, "Small"), (96, "Medium"), (128, "Large"), (160, "XL")];
pub const MINIMAP_ZOOMS: [f32; 4] = [0.5, 1.0, 2.0, 4.0];
pub const MINIMAP_OPACITIES: [u8; 4] = [50, 75, 90, 100];
pub const WAYPOINT_SCALES: [u8; 3] = [75, 100, 125];
pub const WAYPOINT_DISTANCES: [u16; 5] = [0, 256, 512, 1024, 2048];

/// A screen corner for an overlay.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Corner {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}
impl Corner {
    pub const ALL: [Corner; 4] = [
        Corner::TopLeft,
        Corner::TopRight,
        Corner::BottomLeft,
        Corner::BottomRight,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Corner::TopLeft => "top_left",
            Corner::TopRight => "top_right",
            Corner::BottomLeft => "bottom_left",
            Corner::BottomRight => "bottom_right",
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Corner::TopLeft => "Top left",
            Corner::TopRight => "Top right",
            Corner::BottomLeft => "Bottom left",
            Corner::BottomRight => "Bottom right",
        }
    }
    fn parse(s: &str, default: Corner) -> Corner {
        Self::ALL
            .into_iter()
            .find(|c| c.name() == s)
            .unwrap_or(default)
    }
    pub fn cycle(self, back: bool) -> Corner {
        let i = Self::ALL.iter().position(|&c| c == self).unwrap_or(0);
        Self::ALL[if back {
            (i + Self::ALL.len() - 1) % Self::ALL.len()
        } else {
            (i + 1) % Self::ALL.len()
        }]
    }
    pub fn top(self) -> bool {
        matches!(self, Corner::TopLeft | Corner::TopRight)
    }
    pub fn left(self) -> bool {
        matches!(self, Corner::TopLeft | Corner::BottomLeft)
    }
}

pub const VOICE_MENU_KEY: &str = "horizon.voice.menu";
pub const VOICE_MUTE_KEY: &str = "horizon.voice.mute";
pub const VOICE_PTT_KEY: &str = "horizon.voice.ptt";

#[derive(Clone, Debug, PartialEq)]
pub struct VoiceConfig {
    pub enabled: bool,
    pub menu_key: String,
    pub mute_key: String,
    pub ptt_key: String,
    pub mic: bool,
    pub sound: bool,
    pub push_to_talk: bool,
    pub mic_volume: u16,
    pub speaker_volume: u16,
    /// The small microphone badge on the game screen (red when muted).
    pub hud_icon: bool,
    /// With the badge on: show it only while the player is talking.
    pub hud_talking_only: bool,
    pub hud_corner: Corner,
}

impl Default for VoiceConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            menu_key: "key.keyboard.unknown".into(),
            mute_key: "key.keyboard.unknown".into(),
            ptt_key: "key.keyboard.unknown".into(),
            mic: true,
            sound: true,
            push_to_talk: true,
            mic_volume: 100,
            speaker_volume: 100,
            hud_icon: true,
            hud_talking_only: false,
            hud_corner: Corner::TopLeft,
        }
    }
}

impl VoiceConfig {
    /// "Always", "Only when talking" or "Hidden": the on-screen badge.
    pub fn hud_icon_label(&self) -> &'static str {
        match (self.hud_icon, self.hud_talking_only) {
            (false, _) => "Hidden",
            (true, true) => "When talking",
            (true, false) => "Always",
        }
    }
    /// Always, then when talking, then hidden, then always again.
    pub fn cycle_hud_icon(&mut self) {
        match (self.hud_icon, self.hud_talking_only) {
            (true, false) => self.hud_talking_only = true,
            (true, true) => self.hud_icon = false,
            (false, _) => {
                self.hud_icon = true;
                self.hud_talking_only = false;
            }
        }
    }
    pub fn key(&self, name: &str) -> &str {
        match name {
            VOICE_MENU_KEY => &self.menu_key,
            VOICE_MUTE_KEY => &self.mute_key,
            _ => &self.ptt_key,
        }
    }
    /// 0, 25, ... 200 percent, then round again.
    pub fn next_volume(v: u16) -> u16 {
        if v >= 200 { 0 } else { (v / 25 + 1) * 25 }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Extras {
    pub fullbright: bool,
    /// Held, dropped and burning light sources light their surroundings (`dynamic_light`).
    pub dynamic_lights: bool,
    pub zoom: bool,
    /// A vanilla key name (`key.keyboard.z`).
    pub zoom_key: String,
    /// The zoom the key starts at.
    pub zoom_level: u8,
    /// Ease through vanilla's FOV easing (as the spyglass does).
    pub zoom_smooth: bool,
    /// Divide mouse turning by the zoom.
    pub zoom_sensitivity: bool,
    /// Legacy FPS counter / keystrokes extras (`moved_extras`).
    pub fps: bool,
    pub fps_corner: Corner,
    pub fps_lows: bool,
    pub keystrokes: bool,
    pub keystrokes_corner: Corner,
    pub keystrokes_cps: bool,
    pub moved: Vec<String>,
    // --- Volt Minimap (off by default) ---
    pub minimap: bool,
    pub minimap_corner: Corner,
    /// Side in GUI pixels (`MINIMAP_SIZES`).
    pub minimap_size: u8,
    pub minimap_round: bool,
    /// Blocks per pixel (`MINIMAP_ZOOMS`).
    pub minimap_zoom: f32,
    /// Turn with the player (forward up) instead of north up.
    pub minimap_rotate: bool,
    pub minimap_frame: MinimapFrame,
    pub minimap_opacity: u8,
    pub minimap_terrain_mode: MinimapTerrainMode,
    pub minimap_chunk_grid: bool,
    pub minimap_entities: MinimapEntities,
    pub minimap_coords: bool,
    pub minimap_biome: bool,
    pub minimap_time: bool,
    pub minimap_zoom_key: String,
    // --- Volt Waypoints (off by default) ---
    pub waypoints: bool,
    pub waypoint_beams: bool,
    pub waypoint_labels: bool,
    pub waypoint_distance: bool,
    pub waypoint_coords: bool,
    pub waypoint_scale: u8,
    pub waypoint_max_distance: u16,
    pub waypoint_edge_arrows: bool,
    pub waypoint_auto_death: bool,
    pub waypoint_dimension_sync: bool,
    pub waypoint_on_minimap: bool,
    pub waypoint_hud_button: bool,
    pub waypoint_new_color: WaypointColor,
    pub waypoint_key: String,
    // --- Other client extras ---
    pub auto_reconnect: bool,
    pub own_name_tag: bool,
    pub mouse_tweaks: bool,
    pub mouse_tweaks_wheel: bool,
    pub sort: bool,
    pub sort_key: String,
    pub no_ai: bool,
    pub agent_control: bool,
    pub discord_presence: bool,
    // --- Volt Boost (Tiers 1, 2 & 3 — all OFF / Vanilla by default) ---
    pub volt_preset: VoltBoostPreset,
    pub perf_hud: PerfHudMode,
    pub perf_hud_corner: Corner,
    pub cull_leaves: bool,
    pub frustum_priority_mesh: bool,
    pub cave_sky_cull: bool,
    pub chunk_upload_cap: ChunkUploadCap,
    pub fast_weather: bool,
    pub distant_lod_boost: bool,
    pub entity_cap: EntityCap,
    pub item_render_cap: ItemRenderCap,
    pub block_entity_cap: BlockEntityCap,
    /// "Frame items": per-category draw toggles and distances (Volt
    /// Settings > Frame items). Everything on + Unlimited = exactly vanilla.
    pub frame_mobs: bool,
    pub frame_mobs_distance: FrameDistance,
    pub frame_players: bool,
    pub frame_players_distance: FrameDistance,
    pub frame_dropped: bool,
    pub frame_dropped_distance: FrameDistance,
    /// Merge nearby identical dropped stacks into one entity (64 items each),
    /// so a full floor of drops is 32 entities rather than hundreds. Only safe
    /// where this client owns the world: singleplayer and LAN.
    pub merge_dropped: bool,
    pub frame_block_entities: bool,
    pub frame_block_entities_distance: FrameDistance,
    pub frame_particles: bool,
    pub frame_particles_distance: FrameDistance,
    pub cull_sign_text: bool,
    pub fast_shadows: FastShadowMode,
    pub distant_mob_throttle: bool,
    /// How far from the player random block ticks (crop growth, fire,
    /// leaf decay...) keep running; vanilla ticks every simulated chunk.
    pub block_tick_range: TickRange,
    /// How far from the player mobs and dropped items keep ticking.
    pub entity_tick_range: TickRange,
    pub hub_lag_shield: bool,
    /// Rests cosmetic-only mods (particles, 3D skin layers, eating and item
    /// animations…) so performance presets also stop mod CPU work, not just
    /// graphics work. Their settings and saved state stay untouched.
    pub mod_lag_shield: bool,
    pub particle_budget: ParticleBudget,
    pub chaos_particle_shield: bool,
    pub anim_throttle: bool,
    pub glint_mode: GlintTrimMode,
    pub auto_drs: AutoDrsMode,
    pub dynamic_fps: DynamicIdleFps,
    pub menu_bg_mode: MenuBgMode,
    pub thermal_guard: bool,
    pub volt_reflex: bool,
    pub thread_boost: bool,
    pub prewarm_pipelines: bool,
    pub audio_voice_cap: AudioVoiceCap,
    pub memory_saver: bool,
    pub keep_screen_awake: bool,
    pub active_anim_cull: bool,
    pub lookahead_stream: bool,
    pub fast_translucency: bool,
    pub particle_frustum_cull: bool,
    /// Transient one-shot flag triggered when the user taps "Purge Unused RAM Now".
    pub purge_ram_requested: bool,
    /// Built-in native WGSL Volt Shaders configuration (`enabled: false` by default).
    pub volt_shaders: horizon_shader_api::volt_shaders::VoltShadersConfig,
    /// Built-in Volt QoL suite (`#2, #3, #8, #9, #15, #17, #18, #25`).
    pub volt_qol: crate::volt_qol::VoltQolConfig,
    /// Voice Chat menu (client side only: no audio is captured or sent yet).
    pub voice: VoiceConfig,
    /// Built-in Volt Chat enhancements (`#21`).
    pub volt_chat: crate::volt_qol::VoltChatConfig,
    /// Built-in Volt Visuals (`#19` Connected Textures, Better Grass & 3D Items).
    pub volt_visuals: crate::volt_qol::VoltVisualsConfig,
    /// Built-in Volt Boost+ Vulkan passes (`#6` Greedy Quad Merge, Cave Culling, Mesh Pool).
    pub volt_boost_plus: crate::volt_qol::VoltBoostPlusConfig,
    /// Built-in 24 pure-Rust native Volt Mods (all OFF by default).
    pub volt_mods: crate::volt_qol::VoltModsConfig,
    /// Built-in 50 pure-Rust native Volt 1.0.0 Mod Catalog state (synced between Launcher & Mod Menu).
    pub mod_catalog: crate::volt_mods::VoltModCatalogState,
    // --- The floating in-game Volt (V) badge ---
    /// Side of the badge in GUI pixels (long-press it to change).
    pub volt_badge_size: u8,
    /// Badge opacity as a percentage (long-press it to change).
    pub volt_badge_opacity: u8,
    /// Turned off from the badge's own long-press menu.
    pub volt_badge_hidden: bool,
    // --- Volt Feel mods: their own knobs ---
    /// Motion Blur strength, 1..=10 (3 is the old fixed value).
    pub motion_blur_strength: u8,
    /// Motion Blur algorithm: index into `motion_blur::Algorithm::ALL`
    /// (Natural Motion Blur's own `blurAlgorithm`).
    pub motion_blur_algorithm: u8,
    /// Motion Blur profile: 0 uniform taps, 1 Blackman-sinc weighted.
    pub motion_blur_profile: u8,
    /// Motion Blur's `refreshRateScaling`: a slow frame smears further.
    pub motion_blur_refresh_scale: bool,
    /// HitReg prints the measured milliseconds next to the marker.
    pub hitreg_readout: bool,
}

/// The badge sizes the long-press menu steps through, in GUI pixels.
pub const VOLT_BADGE_SIZES: [u8; 5] = [18, 26, 34, 42, 52];
/// The badge opacities the long-press menu steps through, in percent.
pub const VOLT_BADGE_OPACITIES: [u8; 5] = [30, 50, 70, 85, 100];

impl Default for Extras {
    fn default() -> Self {
        Self {
            fullbright: false,
            dynamic_lights: false,
            zoom: false,
            zoom_key: "key.keyboard.z".into(),
            zoom_level: 4,
            zoom_smooth: true,
            zoom_sensitivity: true,
            fps: false,
            fps_corner: Corner::TopLeft,
            fps_lows: false,
            keystrokes: false,
            keystrokes_corner: Corner::TopLeft,
            keystrokes_cps: true,
            moved: Vec::new(),
            // Master toggles MUST be off by default:
            minimap: false,
            minimap_corner: Corner::TopRight,
            minimap_size: 96,
            minimap_round: false,
            minimap_zoom: 1.0,
            minimap_rotate: false,
            minimap_frame: MinimapFrame::VoltCrimson,
            minimap_opacity: 100,
            minimap_terrain_mode: MinimapTerrainMode::Auto,
            minimap_chunk_grid: false,
            minimap_entities: MinimapEntities::All,
            minimap_coords: true,
            minimap_biome: true,
            minimap_time: false,
            minimap_zoom_key: "key.keyboard.unknown".into(),
            waypoints: false,
            waypoint_beams: true,
            waypoint_labels: true,
            waypoint_distance: true,
            waypoint_coords: false,
            waypoint_scale: 100,
            waypoint_max_distance: 0,
            waypoint_edge_arrows: true,
            waypoint_auto_death: true,
            waypoint_dimension_sync: true,
            waypoint_on_minimap: true,
            waypoint_hud_button: false,
            waypoint_new_color: WaypointColor::Crimson,
            waypoint_key: "key.keyboard.b".into(),
            auto_reconnect: false,
            own_name_tag: false,
            mouse_tweaks: false,
            mouse_tweaks_wheel: true,
            sort: false,
            sort_key: "key.keyboard.unknown".into(),
            no_ai: false,
            agent_control: false,
            discord_presence: true,
            volt_preset: VoltBoostPreset::Off,
            perf_hud: PerfHudMode::Off,
            perf_hud_corner: Corner::TopLeft,
            cull_leaves: false,
            frustum_priority_mesh: false,
            cave_sky_cull: false,
            chunk_upload_cap: ChunkUploadCap::Auto,
            fast_weather: false,
            distant_lod_boost: false,
            entity_cap: EntityCap::Unlimited,
            item_render_cap: ItemRenderCap::Unlimited,
            block_entity_cap: BlockEntityCap::Unlimited,
            frame_mobs: true,
            frame_mobs_distance: FrameDistance::Unlimited,
            frame_players: true,
            frame_players_distance: FrameDistance::Unlimited,
            frame_dropped: true,
            frame_dropped_distance: FrameDistance::Unlimited,
            merge_dropped: false,
            frame_block_entities: true,
            frame_block_entities_distance: FrameDistance::Unlimited,
            frame_particles: true,
            frame_particles_distance: FrameDistance::Unlimited,
            cull_sign_text: false,
            fast_shadows: FastShadowMode::Vanilla,
            distant_mob_throttle: false,
            block_tick_range: TickRange::Vanilla,
            entity_tick_range: TickRange::Vanilla,
            hub_lag_shield: false,
            mod_lag_shield: false,
            particle_budget: ParticleBudget::Vanilla16k,
            chaos_particle_shield: false,
            anim_throttle: false,
            glint_mode: GlintTrimMode::Full,
            auto_drs: AutoDrsMode::Off,
            dynamic_fps: DynamicIdleFps::Off,
            menu_bg_mode: MenuBgMode::PanoramaBlur,
            thermal_guard: false,
            volt_reflex: false,
            thread_boost: false,
            prewarm_pipelines: false,
            audio_voice_cap: AudioVoiceCap::Vanilla,
            memory_saver: false,
            keep_screen_awake: false,
            active_anim_cull: false,
            lookahead_stream: false,
            fast_translucency: false,
            particle_frustum_cull: false,
            purge_ram_requested: false,
            volt_shaders: horizon_shader_api::volt_shaders::VoltShadersConfig::default(),
            volt_qol: crate::volt_qol::VoltQolConfig::default(),
            voice: VoiceConfig::default(),
            volt_chat: crate::volt_qol::VoltChatConfig::default(),
            volt_visuals: crate::volt_qol::VoltVisualsConfig::default(),
            volt_boost_plus: crate::volt_qol::VoltBoostPlusConfig::default(),
            volt_mods: crate::volt_qol::VoltModsConfig::default(),
            mod_catalog: crate::volt_mods::VoltModCatalogState::default(),
            volt_badge_size: 26,
            volt_badge_opacity: 100,
            volt_badge_hidden: false,
            motion_blur_strength: 3,
            motion_blur_algorithm: 0,
            motion_blur_profile: 0,
            motion_blur_refresh_scale: true,
            hitreg_readout: true,
        }
    }
}

fn bool_text(v: bool) -> &'static str {
    if v { "true" } else { "false" }
}

impl Extras {
    pub fn load(dir: &Path) -> Self {
        fs::read_to_string(dir.join(FILE))
            .map(|t| Self::parse(&t))
            .unwrap_or_default()
    }
    pub fn parse(text: &str) -> Self {
        let mut e = Self::default();
        for line in text.lines() {
            let Some((key, value)) = line.split_once(':') else {
                continue;
            };
            let value = value.trim();
            let flag = |d: bool| match value {
                "true" => true,
                "false" => false,
                _ => d,
            };
            match key.trim() {
                "fullbright" => e.fullbright = flag(e.fullbright),
                "dynamicLights" => e.dynamic_lights = flag(e.dynamic_lights),
                "zoom" => e.zoom = flag(e.zoom),
                "zoomKey" if value.starts_with("key.") => e.zoom_key = value.to_owned(),
                "zoomLevel" => {
                    if let Ok(v) = value.parse::<u8>() {
                        e.zoom_level = v.clamp(2, 10);
                    }
                }
                "zoomSmooth" => e.zoom_smooth = flag(e.zoom_smooth),
                "zoomSensitivity" => e.zoom_sensitivity = flag(e.zoom_sensitivity),
                "fps" => e.fps = flag(e.fps),
                "fpsCorner" => e.fps_corner = Corner::parse(value, e.fps_corner),
                "fpsLows" => e.fps_lows = flag(e.fps_lows),
                "keystrokes" => e.keystrokes = flag(e.keystrokes),
                "keystrokesCorner" => {
                    e.keystrokes_corner = Corner::parse(value, e.keystrokes_corner)
                }
                "keystrokesCps" => e.keystrokes_cps = flag(e.keystrokes_cps),
                "movedToMods" => {
                    e.moved = value
                        .split(',')
                        .map(str::trim)
                        .filter(|id| !id.is_empty())
                        .map(str::to_owned)
                        .collect()
                }
                // Minimap:
                "minimap" => e.minimap = flag(e.minimap),
                "minimapCorner" => e.minimap_corner = Corner::parse(value, e.minimap_corner),
                "minimapSize" => {
                    if let Some(&(v, _)) = MINIMAP_SIZES.iter().find(|s| s.0.to_string() == value) {
                        e.minimap_size = v;
                    }
                }
                "minimapShape" => e.minimap_round = value == "round",
                "minimapZoom" => {
                    if let Some(&z) = MINIMAP_ZOOMS.iter().find(|z| z.to_string() == value) {
                        e.minimap_zoom = z;
                    }
                }
                "minimapRotate" => e.minimap_rotate = flag(e.minimap_rotate),
                "minimapFrame" => e.minimap_frame = MinimapFrame::parse(value),
                "minimapOpacity" => {
                    if let Some(&op) = MINIMAP_OPACITIES.iter().find(|o| o.to_string() == value) {
                        e.minimap_opacity = op;
                    }
                }
                "minimapTerrain" => e.minimap_terrain_mode = MinimapTerrainMode::parse(value),
                "minimapChunkGrid" => e.minimap_chunk_grid = flag(e.minimap_chunk_grid),
                "minimapEntities" => e.minimap_entities = MinimapEntities::parse(value),
                "minimapCoords" => e.minimap_coords = flag(e.minimap_coords),
                "minimapBiome" => e.minimap_biome = flag(e.minimap_biome),
                "minimapTime" => e.minimap_time = flag(e.minimap_time),
                "minimapZoomKey" if value.starts_with("key.") => {
                    e.minimap_zoom_key = value.to_owned()
                }
                // Waypoints:
                "waypoints" => e.waypoints = flag(e.waypoints),
                "waypointBeams" => e.waypoint_beams = flag(e.waypoint_beams),
                "waypointLabels" => e.waypoint_labels = flag(e.waypoint_labels),
                "waypointDistance" => e.waypoint_distance = flag(e.waypoint_distance),
                "waypointCoords" => e.waypoint_coords = flag(e.waypoint_coords),
                "waypointScale" => {
                    if let Some(&sc) = WAYPOINT_SCALES.iter().find(|s| s.to_string() == value) {
                        e.waypoint_scale = sc;
                    }
                }
                "waypointMaxDistance" => {
                    if let Some(&d) = WAYPOINT_DISTANCES.iter().find(|d| d.to_string() == value) {
                        e.waypoint_max_distance = d;
                    }
                }
                "waypointEdgeArrows" => e.waypoint_edge_arrows = flag(e.waypoint_edge_arrows),
                "waypointAutoDeath" => e.waypoint_auto_death = flag(e.waypoint_auto_death),
                "waypointDimensionSync" => {
                    e.waypoint_dimension_sync = flag(e.waypoint_dimension_sync)
                }
                "waypointOnMinimap" => e.waypoint_on_minimap = flag(e.waypoint_on_minimap),
                "waypointHudButton" => e.waypoint_hud_button = flag(e.waypoint_hud_button),
                "waypointNewColor" => {
                    if let Some(&c) = WaypointColor::ALL
                        .iter()
                        .find(|c| c.label().eq_ignore_ascii_case(value))
                    {
                        e.waypoint_new_color = c;
                    }
                }
                "waypointKey" if value.starts_with("key.") => e.waypoint_key = value.to_owned(),
                // General:
                "autoReconnect" => e.auto_reconnect = flag(e.auto_reconnect),
                "ownNameTag" => e.own_name_tag = flag(e.own_name_tag),
                "mouseTweaks" => e.mouse_tweaks = flag(e.mouse_tweaks),
                "mouseTweaksWheel" => e.mouse_tweaks_wheel = flag(e.mouse_tweaks_wheel),
                "sort" => e.sort = flag(e.sort),
                "sortKey" if value.starts_with("key.") => e.sort_key = value.to_owned(),
                horizon_core::no_ai::KEY => e.no_ai = flag(e.no_ai),
                "agentControl" => e.agent_control = flag(e.agent_control),
                "discordPresence" => e.discord_presence = flag(e.discord_presence),
                // Volt Boost:
                "voltPreset" => {
                    if let Some(v) = VoltBoostPreset::parse(value) {
                        e.volt_preset = v;
                    }
                }
                "voltPerfHud" => {
                    if let Some(v) = PerfHudMode::parse(value) {
                        e.perf_hud = v;
                    }
                }
                "voltPerfHudCorner" => e.perf_hud_corner = Corner::parse(value, e.perf_hud_corner),
                "voltCullLeaves" => e.cull_leaves = flag(e.cull_leaves),
                "voltFrustumMesh" => e.frustum_priority_mesh = flag(e.frustum_priority_mesh),
                "voltCaveSkyCull" => e.cave_sky_cull = flag(e.cave_sky_cull),
                "voltChunkUploadCap" => {
                    if let Some(v) = ChunkUploadCap::parse(value) {
                        e.chunk_upload_cap = v;
                    }
                }
                "voltFastWeather" => e.fast_weather = flag(e.fast_weather),
                "voltDistantLodManual" => e.distant_lod_boost = flag(e.distant_lod_boost),
                "voltEntityCap" => {
                    if let Some(v) = EntityCap::parse(value) {
                        e.entity_cap = v;
                    }
                }
                "voltItemCap" => {
                    if let Some(v) = ItemRenderCap::parse(value) {
                        e.item_render_cap = v;
                    }
                }
                "voltFrameMobs" => e.frame_mobs = flag(e.frame_mobs),
                "voltFrameMobsDist" => {
                    if let Some(v) = FrameDistance::parse(value) {
                        e.frame_mobs_distance = v;
                    }
                }
                "voltFramePlayers" => e.frame_players = flag(e.frame_players),
                "voltFramePlayersDist" => {
                    if let Some(v) = FrameDistance::parse(value) {
                        e.frame_players_distance = v;
                    }
                }
                "voltFrameDropped" => e.frame_dropped = flag(e.frame_dropped),
                "voltMergeDropped" => e.merge_dropped = flag(e.merge_dropped),
                "voltFrameDroppedDist" => {
                    if let Some(v) = FrameDistance::parse(value) {
                        e.frame_dropped_distance = v;
                    }
                }
                "voltFrameBlockEntities" => e.frame_block_entities = flag(e.frame_block_entities),
                "voltFrameBlockEntitiesDist" => {
                    if let Some(v) = FrameDistance::parse(value) {
                        e.frame_block_entities_distance = v;
                    }
                }
                "voltFrameParticles" => e.frame_particles = flag(e.frame_particles),
                "voltFrameParticlesDist" => {
                    if let Some(v) = FrameDistance::parse(value) {
                        e.frame_particles_distance = v;
                    }
                }
                "voltBlockEntityCap" => {
                    if let Some(v) = BlockEntityCap::parse(value) {
                        e.block_entity_cap = v;
                    }
                }
                "voltCullSignText" => e.cull_sign_text = flag(e.cull_sign_text),
                "voltFastShadows" => {
                    if let Some(v) = FastShadowMode::parse(value) {
                        e.fast_shadows = v;
                    }
                }
                "voltDistantMobThrottle" => e.distant_mob_throttle = flag(e.distant_mob_throttle),
                "voltBlockTickRange" => {
                    if let Some(v) = TickRange::parse(value) {
                        e.block_tick_range = v;
                    }
                }
                "voltEntityTickRange" => {
                    if let Some(v) = TickRange::parse(value) {
                        e.entity_tick_range = v;
                    }
                }
                "voltHubLagShield" => e.hub_lag_shield = flag(e.hub_lag_shield),
                "voltModLagShield" => e.mod_lag_shield = flag(e.mod_lag_shield),
                "voltParticleBudget" => {
                    if let Some(v) = ParticleBudget::parse(value) {
                        e.particle_budget = v;
                    }
                }
                "voltChaosShield" => e.chaos_particle_shield = flag(e.chaos_particle_shield),
                "voltAnimThrottle" => e.anim_throttle = flag(e.anim_throttle),
                "voltGlintMode" => {
                    if let Some(v) = GlintTrimMode::parse(value) {
                        e.glint_mode = v;
                    }
                }
                "voltAutoDrs" => {
                    if let Some(v) = AutoDrsMode::parse(value) {
                        e.auto_drs = v;
                    }
                }
                "voltDynamicFps" => {
                    if let Some(v) = DynamicIdleFps::parse(value) {
                        e.dynamic_fps = v;
                    }
                }
                "voltMenuBg" => {
                    if let Some(v) = MenuBgMode::parse(value) {
                        e.menu_bg_mode = v;
                    }
                }
                "voltThermalGuard" => e.thermal_guard = flag(e.thermal_guard),
                "voltReflex" => e.volt_reflex = flag(e.volt_reflex),
                "voltThreadBoost" => e.thread_boost = flag(e.thread_boost),
                "voltPrewarm" => e.prewarm_pipelines = flag(e.prewarm_pipelines),
                "voltAudioCap" => {
                    if let Some(v) = AudioVoiceCap::parse(value) {
                        e.audio_voice_cap = v;
                    }
                }
                "voltMemorySaver" => e.memory_saver = flag(e.memory_saver),
                "voltKeepAwake" => e.keep_screen_awake = flag(e.keep_screen_awake),
                "voltActiveAnimCull" => e.active_anim_cull = flag(e.active_anim_cull),
                "voltLookaheadStream" => e.lookahead_stream = flag(e.lookahead_stream),
                "voltFastTranslucency" => e.fast_translucency = flag(e.fast_translucency),
                "voltParticleFrustum" => e.particle_frustum_cull = flag(e.particle_frustum_cull),
                // Volt Shaders:
                "voltShadersEnabled" => e.volt_shaders.enabled = flag(e.volt_shaders.enabled),
                "voltShadersProfile" => {
                    if let Some(p) =
                        horizon_shader_api::volt_shaders::VoltShaderProfile::parse(value)
                    {
                        e.volt_shaders.profile = p;
                    }
                }
                "voltShaderWavePlants" => {
                    e.volt_shaders.waving_plants = flag(e.volt_shaders.waving_plants)
                }
                "voltShaderWaveLeaves" => {
                    e.volt_shaders.waving_leaves = flag(e.volt_shaders.waving_leaves)
                }
                "voltShaderWaveWater" => {
                    e.volt_shaders.waving_water = flag(e.volt_shaders.waving_water)
                }
                "voltShaderWindSpeed" => {
                    if let Ok(v) = value.parse::<u16>() {
                        e.volt_shaders.wind_speed = v.clamp(25, 200);
                    }
                }
                "voltShaderWindStrength" => {
                    if let Ok(v) = value.parse::<u16>() {
                        e.volt_shaders.wind_strength = v.clamp(25, 200);
                    }
                }
                "voltShaderStormWind" => {
                    e.volt_shaders.storm_wind = flag(e.volt_shaders.storm_wind)
                }
                "voltShaderSunShading" => {
                    e.volt_shaders.sun_shading = flag(e.volt_shaders.sun_shading)
                }
                "voltShaderShadowRichness" => {
                    if let Ok(v) = value.parse::<u16>() {
                        e.volt_shaders.shadow_richness = v.clamp(0, 100);
                    }
                }
                "voltShaderFoliageGlow" => {
                    e.volt_shaders.foliage_subsurface = flag(e.volt_shaders.foliage_subsurface)
                }
                "voltShaderTorchStyle" => {
                    if let Some(v) = horizon_shader_api::volt_shaders::TorchLightStyle::parse(value)
                    {
                        e.volt_shaders.torch_style = v;
                    }
                }
                "voltShaderTorchIntensity" => {
                    if let Ok(v) = value.parse::<u16>() {
                        e.volt_shaders.torch_intensity = v.clamp(50, 200);
                    }
                }
                "voltShaderEmissiveGlow" => {
                    if let Ok(v) = value.parse::<u16>() {
                        e.volt_shaders.emissive_glow = v.clamp(0, 200);
                    }
                }
                "voltShaderRainWetness" => {
                    e.volt_shaders.rain_wetness = flag(e.volt_shaders.rain_wetness)
                }
                "voltShaderWaterRipples" => {
                    e.volt_shaders.water_ripples = flag(e.volt_shaders.water_ripples)
                }
                "voltShaderWaterReflection" => {
                    if let Ok(v) = value.parse::<u16>() {
                        e.volt_shaders.water_reflection = v.clamp(0, 150);
                    }
                }
                "voltShaderWaterGlint" => {
                    e.volt_shaders.water_glint = flag(e.volt_shaders.water_glint)
                }
                "voltShaderClearWater" => {
                    e.volt_shaders.clear_water = flag(e.volt_shaders.clear_water)
                }
                "voltShaderUnderwaterRefract" => {
                    e.volt_shaders.underwater_refraction =
                        flag(e.volt_shaders.underwater_refraction)
                }
                "voltShaderCustomSky" => {
                    e.volt_shaders.custom_sky = flag(e.volt_shaders.custom_sky)
                }
                "voltShaderSunsetGlow" => {
                    if let Ok(v) = value.parse::<u16>() {
                        e.volt_shaders.sunset_glow = v.clamp(0, 200);
                    }
                }
                "voltShaderSunHalo" => e.volt_shaders.sun_halo = flag(e.volt_shaders.sun_halo),
                "voltShaderAurora" => {
                    if let Some(v) = horizon_shader_api::volt_shaders::AuroraMode::parse(value) {
                        e.volt_shaders.aurora = v;
                    }
                }
                "voltShaderDepthHaze" => {
                    if let Some(v) = horizon_shader_api::volt_shaders::DepthHazeMode::parse(value) {
                        e.volt_shaders.depth_haze = v;
                    }
                }
                "voltShaderTonemap" => {
                    if let Some(v) = horizon_shader_api::volt_shaders::TonemapMode::parse(value) {
                        e.volt_shaders.tonemap = v;
                    }
                }
                "voltShaderBloom" => {
                    if let Some(v) = horizon_shader_api::volt_shaders::BloomMode::parse(value) {
                        e.volt_shaders.bloom = v;
                    }
                }
                "voltShaderSunRays" => e.volt_shaders.sun_rays = flag(e.volt_shaders.sun_rays),
                "voltShaderVibrance" => {
                    if let Ok(v) = value.parse::<u16>() {
                        e.volt_shaders.vibrance = v.clamp(50, 180);
                    }
                }
                "voltShaderSaturation" => {
                    if let Ok(v) = value.parse::<u16>() {
                        e.volt_shaders.saturation = v.clamp(50, 180);
                    }
                }
                "voltShaderContrast" => {
                    if let Ok(v) = value.parse::<u16>() {
                        e.volt_shaders.contrast = v.clamp(70, 150);
                    }
                }
                "voltShaderExposure" => {
                    if let Ok(v) = value.parse::<u16>() {
                        e.volt_shaders.exposure = v.clamp(70, 150);
                    }
                }
                "voltShaderWarmth" => {
                    if let Ok(v) = value.parse::<i16>() {
                        e.volt_shaders.warmth = v.clamp(-50, 50);
                    }
                }
                "voltShaderVignette" => {
                    if let Some(v) = horizon_shader_api::volt_shaders::VignetteMode::parse(value) {
                        e.volt_shaders.vignette = v;
                    }
                }
                "voltShaderStyle" => {
                    if let Some(v) =
                        horizon_shader_api::volt_shaders::ShaderVisualStyle::parse(value)
                    {
                        e.volt_shaders.style = v;
                    }
                }
                "voltShaderCloudShadows" => {
                    e.volt_shaders.cloud_shadows = flag(e.volt_shaders.cloud_shadows)
                }
                "voltShaderGlowingOres" => {
                    e.volt_shaders.glowing_ores = flag(e.volt_shaders.glowing_ores)
                }
                "voltShaderOreGlow" => {
                    if let Ok(v) = value.parse::<u16>() {
                        e.volt_shaders.ore_glow = v.clamp(25, 200);
                    }
                }
                "voltShaderAutoPbr" => e.volt_shaders.auto_pbr = flag(e.volt_shaders.auto_pbr),
                "voltShaderWaterFoam" => {
                    e.volt_shaders.water_foam = flag(e.volt_shaders.water_foam)
                }
                "voltShaderCloudsMode" => {
                    if let Some(v) = horizon_shader_api::volt_shaders::CloudMode::parse(value) {
                        e.volt_shaders.clouds_mode = v;
                    }
                }
                "voltShaderCloudCoverage" => {
                    if let Ok(v) = value.parse::<u16>() {
                        e.volt_shaders.cloud_coverage = v.clamp(30, 160);
                    }
                }
                "voltShaderNightSkyPlus" => {
                    e.volt_shaders.night_sky_plus = flag(e.volt_shaders.night_sky_plus)
                }
                "voltShaderRainbow" => {
                    e.volt_shaders.post_rain_rainbow = flag(e.volt_shaders.post_rain_rainbow)
                }
                "voltShaderEyeComfort" => {
                    e.volt_shaders.eye_comfort = flag(e.volt_shaders.eye_comfort)
                }
                // --- Volt Visuals (#19) & Volt Boost+ (#6) ---
                "voltCtmGlass" => {
                    e.volt_visuals.connected_glass = flag(e.volt_visuals.connected_glass)
                }
                "voltBetterGrass" => {
                    e.volt_visuals.better_grass_sides = flag(e.volt_visuals.better_grass_sides)
                }
                "voltDroppedItems3d" => {
                    e.volt_visuals.dropped_items_3d = flag(e.volt_visuals.dropped_items_3d)
                }
                "voltGreedyQuadMerge" => {
                    e.volt_boost_plus.greedy_quad_merge = flag(e.volt_boost_plus.greedy_quad_merge)
                }
                "voltCaveOcclusion" => {
                    e.volt_boost_plus.cave_chunk_occlusion =
                        flag(e.volt_boost_plus.cave_chunk_occlusion)
                }
                "voltZeroStutterPool" => {
                    e.volt_boost_plus.zero_stutter_mesh_pool =
                        flag(e.volt_boost_plus.zero_stutter_mesh_pool)
                }
                "voltOffscreenEntitySkip" => {
                    e.volt_boost_plus.offscreen_entity_skip =
                        flag(e.volt_boost_plus.offscreen_entity_skip)
                }
                "voltSmartFramePacer" => {
                    e.volt_boost_plus.smart_frame_pacer = flag(e.volt_boost_plus.smart_frame_pacer)
                }
                "voltFrameItemsLoader" => {
                    e.volt_boost_plus.frame_items_loader =
                        flag(e.volt_boost_plus.frame_items_loader)
                }
                // --- Volt QoL (#2, #3, #8, #9, #15, #17, #18, #25) ---
                "voltQolZoom" => e.volt_qol.zoom_enabled = flag(e.volt_qol.zoom_enabled),
                "voltQolZoomFov" => {
                    if let Ok(v) = value.parse::<u16>() {
                        e.volt_qol.zoom_fov_pct = v.clamp(10, 60);
                    }
                }
                "voltQolZoomSmooth" => e.volt_qol.zoom_smooth = flag(e.volt_qol.zoom_smooth),
                "voltQolFreelook" => {
                    e.volt_qol.freelook_enabled = flag(e.volt_qol.freelook_enabled)
                }
                "voltQolInspector" => e.volt_qol.world_inspector = flag(e.volt_qol.world_inspector),
                "voltQolBlueprint" => {
                    e.volt_qol.blueprint_enabled = flag(e.volt_qol.blueprint_enabled)
                }
                "voltQolBlueprintPreset" => {
                    if let Some(p) = crate::volt_qol::BlueprintPreset::parse(value) {
                        e.volt_qol.blueprint_preset = p;
                    }
                }
                "voltQolBlueprintLayer" => {
                    if let Ok(v) = value.parse::<i16>() {
                        e.volt_qol.blueprint_layer = v.clamp(-1, 15);
                    }
                }
                "voltQolBlueprintChecklist" => {
                    e.volt_qol.blueprint_checklist = flag(e.volt_qol.blueprint_checklist)
                }
                "voltQolPhotoOverlays" => {
                    e.volt_qol.photo_mode_overlays = flag(e.volt_qol.photo_mode_overlays)
                }
                "voltQolCamRoll" => {
                    if let Ok(v) = value.parse::<i16>() {
                        e.volt_qol.cam_roll_deg = v.clamp(-45, 45);
                    }
                }
                "voltQolLetterbox" => e.volt_qol.cam_letterbox = flag(e.volt_qol.cam_letterbox),
                "voltQolReplay" => e.volt_qol.replay_buffer = flag(e.volt_qol.replay_buffer),
                "voiceEnabled" => e.voice.enabled = flag(e.voice.enabled),
                "voiceMenuKey" if value.starts_with("key.") => e.voice.menu_key = value.to_owned(),
                "voiceMuteKey" if value.starts_with("key.") => e.voice.mute_key = value.to_owned(),
                "voicePttKey" if value.starts_with("key.") => e.voice.ptt_key = value.to_owned(),
                "voiceMic" => e.voice.mic = flag(e.voice.mic),
                "voiceSound" => e.voice.sound = flag(e.voice.sound),
                "voicePushToTalk" => e.voice.push_to_talk = flag(e.voice.push_to_talk),
                "voiceMicVolume" => {
                    if let Ok(v) = value.parse::<u16>() {
                        e.voice.mic_volume = v.min(200);
                    }
                }
                "voiceHudIcon" => e.voice.hud_icon = flag(e.voice.hud_icon),
                "voiceHudTalkingOnly" => e.voice.hud_talking_only = flag(e.voice.hud_talking_only),
                "voiceHudCorner" => e.voice.hud_corner = Corner::parse(value, e.voice.hud_corner),
                "voiceSpeakerVolume" => {
                    if let Ok(v) = value.parse::<u16>() {
                        e.voice.speaker_volume = v.min(200);
                    }
                }
                "voltQolReplayButton" => e.volt_qol.replay_button = flag(e.volt_qol.replay_button),
                "voltQolReplayBtnX" => {
                    if let Ok(v) = value.parse::<u16>() {
                        e.volt_qol.replay_btn_x_pct = v.clamp(0, 100);
                    }
                }
                "voltQolReplayBtnY" => {
                    if let Ok(v) = value.parse::<u16>() {
                        e.volt_qol.replay_btn_y_pct = v.clamp(0, 100);
                    }
                }
                "voltQolReplayBtnSize" => {
                    if let Ok(v) = value.parse::<u16>() {
                        e.volt_qol.replay_btn_size = v.clamp(22, 72);
                    }
                }
                "voltQolReplayBtnOpacity" => {
                    if let Ok(v) = value.parse::<u16>() {
                        e.volt_qol.replay_btn_opacity_pct = v.clamp(25, 100);
                    }
                }
                "voltQolCaveReverb" => {
                    e.volt_qol.sound_cave_reverb = flag(e.volt_qol.sound_cave_reverb)
                }
                "voltQolUnderwaterLpf" => {
                    e.volt_qol.sound_underwater_lpf = flag(e.volt_qol.sound_underwater_lpf)
                }
                "voltQolWallOcclusion" => {
                    e.volt_qol.sound_wall_occlusion = flag(e.volt_qol.sound_wall_occlusion)
                }
                "voltQolMufflePortal" => {
                    if let Ok(v) = value.parse::<u16>() {
                        e.volt_qol.muffle_portal_pct = v.clamp(0, 100);
                    }
                }
                "voltQolMufflePiston" => {
                    if let Ok(v) = value.parse::<u16>() {
                        e.volt_qol.muffle_piston_pct = v.clamp(0, 100);
                    }
                }
                "voltQolMuffleMinecart" => {
                    if let Ok(v) = value.parse::<u16>() {
                        e.volt_qol.muffle_minecart_pct = v.clamp(0, 100);
                    }
                }
                "voltQolMuffleExplosion" => {
                    if let Ok(v) = value.parse::<u16>() {
                        e.volt_qol.muffle_explosion_pct = v.clamp(0, 100);
                    }
                }
                "voltQolMuffleRain" => {
                    if let Ok(v) = value.parse::<u16>() {
                        e.volt_qol.muffle_rain_pct = v.clamp(0, 100);
                    }
                }
                "voltQolAtlas" => e.volt_qol.atlas_enabled = flag(e.volt_qol.atlas_enabled),
                "voltQolAtlasMode" => {
                    if let Some(m) = crate::volt_qol::AtlasViewMode::parse(value) {
                        e.volt_qol.atlas_mode = m;
                    }
                }
                "voltQolAtlasGrid" => e.volt_qol.atlas_grid = flag(e.volt_qol.atlas_grid),
                "voltQolVmCustom" => {
                    e.volt_qol.viewmodel_custom = flag(e.volt_qol.viewmodel_custom)
                }
                "voltQolVmX" => {
                    if let Ok(v) = value.parse::<i16>() {
                        e.volt_qol.vm_offset_x = v.clamp(-100, 100);
                    }
                }
                "voltQolVmY" => {
                    if let Ok(v) = value.parse::<i16>() {
                        e.volt_qol.vm_offset_y = v.clamp(-100, 100);
                    }
                }
                "voltQolVmZ" => {
                    if let Ok(v) = value.parse::<i16>() {
                        e.volt_qol.vm_offset_z = v.clamp(-100, 100);
                    }
                }
                "voltQolVmScale" => {
                    if let Ok(v) = value.parse::<u16>() {
                        e.volt_qol.vm_scale_pct = v.clamp(40, 180);
                    }
                }
                "voltQolVmRoll" => {
                    if let Ok(v) = value.parse::<i16>() {
                        e.volt_qol.vm_roll_deg = v.clamp(-45, 45);
                    }
                }
                "voltQolVmSwing" => {
                    if let Ok(v) = value.parse::<u16>() {
                        e.volt_qol.vm_swing_speed_pct = v.clamp(40, 200);
                    }
                }
                "voltQolVmClassic" => {
                    e.volt_qol.vm_classic_animations = flag(e.volt_qol.vm_classic_animations)
                }
                "voltQolVmTotem" => {
                    if let Ok(v) = value.parse::<u16>() {
                        e.volt_qol.vm_totem_scale_pct = v.clamp(25, 120);
                    }
                }
                // --- Volt Chat (#21) ---
                "voltChatTimestamps" => {
                    e.volt_chat.chat_timestamps = flag(e.volt_chat.chat_timestamps)
                }
                "voltChatCompact" => {
                    e.volt_chat.chat_compact_spam = flag(e.volt_chat.chat_compact_spam)
                }
                "voltChatMention" => {
                    e.volt_chat.chat_mention_ping = flag(e.volt_chat.chat_mention_ping)
                }
                "voltChatQuickBar" => e.volt_chat.chat_quick_bar = flag(e.volt_chat.chat_quick_bar),
                // --- Volt Mods (24 Built-in Mods) ---
                "voltModArmorHud" => e.volt_mods.armor_hud = flag(e.volt_mods.armor_hud),
                "voltModPotionHud" => e.volt_mods.potion_hud = flag(e.volt_mods.potion_hud),
                "voltModCpsHud" => e.volt_mods.cps_hud = flag(e.volt_mods.cps_hud),
                "voltModReachHud" => e.volt_mods.reach_hud = flag(e.volt_mods.reach_hud),
                "voltModFpsPill" => e.volt_mods.fps_ping_pill = flag(e.volt_mods.fps_ping_pill),
                "voltModKeystrokes" => {
                    e.volt_mods.keystrokes_hud = flag(e.volt_mods.keystrokes_hud)
                }
                "voltModCrosshair" => {
                    if let Some(c) = crate::volt_qol::CrosshairStyle::parse(value) {
                        e.volt_mods.custom_crosshair = c;
                    }
                }
                "voltModLowShieldFire" => {
                    e.volt_mods.low_shield_fire = flag(e.volt_mods.low_shield_fire)
                }
                "voltModNoHurtcam" => e.volt_mods.no_hurtcam = flag(e.volt_mods.no_hurtcam),
                "voltModToggleSprint" => {
                    e.volt_mods.toggle_sprint = flag(e.volt_mods.toggle_sprint)
                }
                "voltModAppleSkin" => e.volt_mods.appleskin_hud = flag(e.volt_mods.appleskin_hud),
                "voltModShulkerPreview" => {
                    e.volt_mods.shulker_preview = flag(e.volt_mods.shulker_preview)
                }
                "voltModToolShield" => {
                    e.volt_mods.tool_break_shield = flag(e.volt_mods.tool_break_shield)
                }
                "voltModAutoTool" => e.volt_mods.auto_tool_hint = flag(e.volt_mods.auto_tool_hint),
                "voltModTrajectory" => {
                    e.volt_mods.trajectory_arc = flag(e.volt_mods.trajectory_arc)
                }
                "voltModDamagePopups" => {
                    e.volt_mods.damage_popups = flag(e.volt_mods.damage_popups)
                }
                "voltModHitboxPlus" => e.volt_mods.hitbox_plus = flag(e.volt_mods.hitbox_plus),
                "voltModDamageDir" => {
                    e.volt_mods.damage_direction_hud = flag(e.volt_mods.damage_direction_hud)
                }
                "voltModChatCalc" => {
                    e.volt_mods.chat_calculator = flag(e.volt_mods.chat_calculator)
                }
                "voltModEnchantGuide" => {
                    e.volt_mods.enchant_guide = flag(e.volt_mods.enchant_guide)
                }
                "voltModSlimeTech" => e.volt_mods.slime_tech_hud = flag(e.volt_mods.slime_tech_hud),
                "voltModDeathTracker" => {
                    e.volt_mods.death_tracker = flag(e.volt_mods.death_tracker)
                }
                "voltModTimeWeather" => {
                    if let Some(tw) = crate::volt_qol::ClientTimeWeather::parse(value) {
                        e.volt_mods.time_weather = tw;
                    }
                }
                "voltModOledAfk" => e.volt_mods.oled_afk_saver = flag(e.volt_mods.oled_afk_saver),
                // The floating in-game V badge.
                "voltBadgeSize" => {
                    if let Ok(v) = value.parse::<u8>() {
                        e.volt_badge_size = v.clamp(16, 64);
                    }
                }
                "voltBadgeOpacity" => {
                    if let Ok(v) = value.parse::<u8>() {
                        e.volt_badge_opacity = v.clamp(10, 100);
                    }
                }
                "voltBadgeHidden" => e.volt_badge_hidden = flag(e.volt_badge_hidden),
                "motionBlurStrength" => {
                    if let Ok(v) = value.parse::<u8>() {
                        e.motion_blur_strength = v.clamp(1, 10);
                    }
                }
                "motionBlurAlgorithm" => {
                    if let Ok(v) = value.parse::<u8>() {
                        e.motion_blur_algorithm = v.min(4);
                    } else if let Some(algorithm) = crate::motion_blur::Algorithm::parse(value) {
                        e.motion_blur_algorithm = algorithm.index();
                    }
                }
                "motionBlurProfile" => {
                    if let Ok(v) = value.parse::<u8>() {
                        e.motion_blur_profile = v.min(1);
                    } else if let Some(profile) = crate::motion_blur::Profile::parse(value) {
                        e.motion_blur_profile = profile.index();
                    }
                }
                "motionBlurRefreshScale" => {
                    e.motion_blur_refresh_scale = flag(e.motion_blur_refresh_scale)
                }
                "hitregReadout" => e.hitreg_readout = flag(e.hitreg_readout),
                _ => {
                    let _ = e.mod_catalog.parse_entry(key, value);
                }
            }
        }
        // Dynamic resolution scaling is gone: it halved the render
        // resolution whenever the frame rate dipped, which looked like every
        // model (players included) turning to mush. Nothing may turn it back
        // on, so a value left in options.txt is dropped here.
        e.auto_drs = AutoDrsMode::Off;
        // Snap a hand-edited size back onto a menu step so the badge stays
        // visible and the long-press steps keep working from either end.
        if !VOLT_BADGE_SIZES.contains(&e.volt_badge_size) {
            e.volt_badge_size = VOLT_BADGE_SIZES
                .iter()
                .copied()
                .min_by_key(|c| c.abs_diff(e.volt_badge_size))
                .unwrap_or(26);
        }
        e
    }
    pub fn serialize(&self) -> String {
        let mut s = String::with_capacity(2048);
        let mut push = |k: &str, v: &str| {
            s.push_str(k);
            s.push(':');
            s.push_str(v);
            s.push('\n');
        };
        push("fullbright", bool_text(self.fullbright));
        push("dynamicLights", bool_text(self.dynamic_lights));
        push("zoom", bool_text(self.zoom));
        push("zoomKey", &self.zoom_key);
        push("zoomLevel", &self.zoom_level.to_string());
        push("zoomSmooth", bool_text(self.zoom_smooth));
        push("zoomSensitivity", bool_text(self.zoom_sensitivity));
        push("fps", bool_text(self.fps));
        push("fpsCorner", self.fps_corner.name());
        push("fpsLows", bool_text(self.fps_lows));
        push("keystrokes", bool_text(self.keystrokes));
        push("keystrokesCorner", self.keystrokes_corner.name());
        push("keystrokesCps", bool_text(self.keystrokes_cps));
        push("movedToMods", &self.moved.join(","));
        push("minimap", bool_text(self.minimap));
        push("minimapCorner", self.minimap_corner.name());
        push("minimapSize", &self.minimap_size.to_string());
        push(
            "minimapShape",
            if self.minimap_round {
                "round"
            } else {
                "square"
            },
        );
        push("minimapZoom", &self.minimap_zoom.to_string());
        push("minimapRotate", bool_text(self.minimap_rotate));
        push("minimapFrame", self.minimap_frame.name());
        push("minimapOpacity", &self.minimap_opacity.to_string());
        push("minimapTerrain", self.minimap_terrain_mode.name());
        push("minimapChunkGrid", bool_text(self.minimap_chunk_grid));
        push("minimapEntities", self.minimap_entities.name());
        push("minimapCoords", bool_text(self.minimap_coords));
        push("minimapBiome", bool_text(self.minimap_biome));
        push("minimapTime", bool_text(self.minimap_time));
        push("minimapZoomKey", &self.minimap_zoom_key);
        push("waypoints", bool_text(self.waypoints));
        push("waypointBeams", bool_text(self.waypoint_beams));
        push("waypointLabels", bool_text(self.waypoint_labels));
        push("waypointDistance", bool_text(self.waypoint_distance));
        push("waypointCoords", bool_text(self.waypoint_coords));
        push("waypointScale", &self.waypoint_scale.to_string());
        push(
            "waypointMaxDistance",
            &self.waypoint_max_distance.to_string(),
        );
        push("waypointEdgeArrows", bool_text(self.waypoint_edge_arrows));
        push("waypointAutoDeath", bool_text(self.waypoint_auto_death));
        push(
            "waypointDimensionSync",
            bool_text(self.waypoint_dimension_sync),
        );
        push("waypointOnMinimap", bool_text(self.waypoint_on_minimap));
        push("waypointHudButton", bool_text(self.waypoint_hud_button));
        push("waypointNewColor", self.waypoint_new_color.label());
        push("waypointKey", &self.waypoint_key);
        push("autoReconnect", bool_text(self.auto_reconnect));
        push("ownNameTag", bool_text(self.own_name_tag));
        push("mouseTweaks", bool_text(self.mouse_tweaks));
        push("mouseTweaksWheel", bool_text(self.mouse_tweaks_wheel));
        push("sort", bool_text(self.sort));
        push("sortKey", &self.sort_key);
        push(horizon_core::no_ai::KEY, bool_text(self.no_ai));
        push("agentControl", bool_text(self.agent_control));
        push("discordPresence", bool_text(self.discord_presence));
        push("voltPreset", self.volt_preset.as_str());
        push("voltPerfHud", self.perf_hud.as_str());
        push("voltPerfHudCorner", self.perf_hud_corner.name());
        push("voltCullLeaves", bool_text(self.cull_leaves));
        push("voltFrustumMesh", bool_text(self.frustum_priority_mesh));
        push("voltCaveSkyCull", bool_text(self.cave_sky_cull));
        push("voltChunkUploadCap", self.chunk_upload_cap.as_str());
        push("voltFastWeather", bool_text(self.fast_weather));
        push("voltDistantLodManual", bool_text(self.distant_lod_boost));
        push("voltEntityCap", self.entity_cap.as_str());
        push("voltItemCap", self.item_render_cap.as_str());
        push("voltBlockEntityCap", self.block_entity_cap.as_str());
        push("voltFrameMobs", bool_text(self.frame_mobs));
        push("voltFrameMobsDist", self.frame_mobs_distance.as_str());
        push("voltFramePlayers", bool_text(self.frame_players));
        push("voltFramePlayersDist", self.frame_players_distance.as_str());
        push("voltMergeDropped", bool_text(self.merge_dropped));
        push("voltFrameDropped", bool_text(self.frame_dropped));
        push("voltFrameDroppedDist", self.frame_dropped_distance.as_str());
        push(
            "voltFrameBlockEntities",
            bool_text(self.frame_block_entities),
        );
        push(
            "voltFrameBlockEntitiesDist",
            self.frame_block_entities_distance.as_str(),
        );
        push("voltFrameParticles", bool_text(self.frame_particles));
        push(
            "voltFrameParticlesDist",
            self.frame_particles_distance.as_str(),
        );
        push("voltCullSignText", bool_text(self.cull_sign_text));
        push("voltFastShadows", self.fast_shadows.as_str());
        push(
            "voltDistantMobThrottle",
            bool_text(self.distant_mob_throttle),
        );
        push("voltBlockTickRange", self.block_tick_range.as_str());
        push("voltEntityTickRange", self.entity_tick_range.as_str());
        push("voltHubLagShield", bool_text(self.hub_lag_shield));
        push("voltModLagShield", bool_text(self.mod_lag_shield));
        push("voltParticleBudget", self.particle_budget.as_str());
        push("voltChaosShield", bool_text(self.chaos_particle_shield));
        push("voltAnimThrottle", bool_text(self.anim_throttle));
        push("voltGlintMode", self.glint_mode.as_str());
        push("voltAutoDrs", self.auto_drs.as_str());
        push("voltDynamicFps", self.dynamic_fps.as_str());
        push("voltMenuBg", self.menu_bg_mode.as_str());
        push("voltThermalGuard", bool_text(self.thermal_guard));
        push("voltReflex", bool_text(self.volt_reflex));
        push("voltThreadBoost", bool_text(self.thread_boost));
        push("voltPrewarm", bool_text(self.prewarm_pipelines));
        push("voltAudioCap", self.audio_voice_cap.as_str());
        push("voltMemorySaver", bool_text(self.memory_saver));
        push("voltKeepAwake", bool_text(self.keep_screen_awake));
        push("voltActiveAnimCull", bool_text(self.active_anim_cull));
        push("voltLookaheadStream", bool_text(self.lookahead_stream));
        push("voltFastTranslucency", bool_text(self.fast_translucency));
        push("voltParticleFrustum", bool_text(self.particle_frustum_cull));
        push("voltShadersEnabled", bool_text(self.volt_shaders.enabled));
        push("voltShadersProfile", self.volt_shaders.profile.as_str());
        push(
            "voltShaderWavePlants",
            bool_text(self.volt_shaders.waving_plants),
        );
        push(
            "voltShaderWaveLeaves",
            bool_text(self.volt_shaders.waving_leaves),
        );
        push(
            "voltShaderWaveWater",
            bool_text(self.volt_shaders.waving_water),
        );
        push(
            "voltShaderWindSpeed",
            &self.volt_shaders.wind_speed.to_string(),
        );
        push(
            "voltShaderWindStrength",
            &self.volt_shaders.wind_strength.to_string(),
        );
        push(
            "voltShaderStormWind",
            bool_text(self.volt_shaders.storm_wind),
        );
        push(
            "voltShaderSunShading",
            bool_text(self.volt_shaders.sun_shading),
        );
        push(
            "voltShaderShadowRichness",
            &self.volt_shaders.shadow_richness.to_string(),
        );
        push(
            "voltShaderFoliageGlow",
            bool_text(self.volt_shaders.foliage_subsurface),
        );
        push(
            "voltShaderTorchStyle",
            self.volt_shaders.torch_style.as_str(),
        );
        push(
            "voltShaderTorchIntensity",
            &self.volt_shaders.torch_intensity.to_string(),
        );
        push(
            "voltShaderEmissiveGlow",
            &self.volt_shaders.emissive_glow.to_string(),
        );
        push(
            "voltShaderRainWetness",
            bool_text(self.volt_shaders.rain_wetness),
        );
        push(
            "voltShaderWaterRipples",
            bool_text(self.volt_shaders.water_ripples),
        );
        push(
            "voltShaderWaterReflection",
            &self.volt_shaders.water_reflection.to_string(),
        );
        push(
            "voltShaderWaterGlint",
            bool_text(self.volt_shaders.water_glint),
        );
        push(
            "voltShaderClearWater",
            bool_text(self.volt_shaders.clear_water),
        );
        push(
            "voltShaderUnderwaterRefract",
            bool_text(self.volt_shaders.underwater_refraction),
        );
        push(
            "voltShaderCustomSky",
            bool_text(self.volt_shaders.custom_sky),
        );
        push(
            "voltShaderSunsetGlow",
            &self.volt_shaders.sunset_glow.to_string(),
        );
        push("voltShaderSunHalo", bool_text(self.volt_shaders.sun_halo));
        push("voltShaderAurora", self.volt_shaders.aurora.as_str());
        push("voltShaderDepthHaze", self.volt_shaders.depth_haze.as_str());
        push("voltShaderTonemap", self.volt_shaders.tonemap.as_str());
        push("voltShaderBloom", self.volt_shaders.bloom.as_str());
        push("voltShaderSunRays", bool_text(self.volt_shaders.sun_rays));
        push(
            "voltShaderVibrance",
            &self.volt_shaders.vibrance.to_string(),
        );
        push(
            "voltShaderSaturation",
            &self.volt_shaders.saturation.to_string(),
        );
        push(
            "voltShaderContrast",
            &self.volt_shaders.contrast.to_string(),
        );
        push(
            "voltShaderExposure",
            &self.volt_shaders.exposure.to_string(),
        );
        push("voltShaderWarmth", &self.volt_shaders.warmth.to_string());
        push("voltShaderVignette", self.volt_shaders.vignette.as_str());
        push("voltShaderStyle", self.volt_shaders.style.as_str());
        push(
            "voltShaderCloudShadows",
            bool_text(self.volt_shaders.cloud_shadows),
        );
        push(
            "voltShaderGlowingOres",
            bool_text(self.volt_shaders.glowing_ores),
        );
        push("voltShaderOreGlow", &self.volt_shaders.ore_glow.to_string());
        push("voltShaderAutoPbr", bool_text(self.volt_shaders.auto_pbr));
        push(
            "voltShaderWaterFoam",
            bool_text(self.volt_shaders.water_foam),
        );
        push(
            "voltShaderCloudsMode",
            self.volt_shaders.clouds_mode.as_str(),
        );
        push(
            "voltShaderCloudCoverage",
            &self.volt_shaders.cloud_coverage.to_string(),
        );
        push(
            "voltShaderNightSkyPlus",
            bool_text(self.volt_shaders.night_sky_plus),
        );
        push(
            "voltShaderRainbow",
            bool_text(self.volt_shaders.post_rain_rainbow),
        );
        push(
            "voltShaderEyeComfort",
            bool_text(self.volt_shaders.eye_comfort),
        );
        // Volt Visuals & Volt Boost+
        push("voltCtmGlass", bool_text(self.volt_visuals.connected_glass));
        push(
            "voltBetterGrass",
            bool_text(self.volt_visuals.better_grass_sides),
        );
        push(
            "voltDroppedItems3d",
            bool_text(self.volt_visuals.dropped_items_3d),
        );
        push(
            "voltGreedyQuadMerge",
            bool_text(self.volt_boost_plus.greedy_quad_merge),
        );
        push(
            "voltCaveOcclusion",
            bool_text(self.volt_boost_plus.cave_chunk_occlusion),
        );
        push(
            "voltZeroStutterPool",
            bool_text(self.volt_boost_plus.zero_stutter_mesh_pool),
        );
        push(
            "voltOffscreenEntitySkip",
            bool_text(self.volt_boost_plus.offscreen_entity_skip),
        );
        push(
            "voltSmartFramePacer",
            bool_text(self.volt_boost_plus.smart_frame_pacer),
        );
        push(
            "voltFrameItemsLoader",
            bool_text(self.volt_boost_plus.frame_items_loader),
        );
        // Volt QoL
        push("voltQolZoom", bool_text(self.volt_qol.zoom_enabled));
        push("voltQolZoomFov", &self.volt_qol.zoom_fov_pct.to_string());
        push("voltQolZoomSmooth", bool_text(self.volt_qol.zoom_smooth));
        push("voltQolFreelook", bool_text(self.volt_qol.freelook_enabled));
        push("voltQolInspector", bool_text(self.volt_qol.world_inspector));
        push(
            "voltQolBlueprint",
            bool_text(self.volt_qol.blueprint_enabled),
        );
        push(
            "voltQolBlueprintPreset",
            self.volt_qol.blueprint_preset.as_str(),
        );
        push(
            "voltQolBlueprintLayer",
            &self.volt_qol.blueprint_layer.to_string(),
        );
        push(
            "voltQolBlueprintChecklist",
            bool_text(self.volt_qol.blueprint_checklist),
        );
        push(
            "voltQolPhotoOverlays",
            bool_text(self.volt_qol.photo_mode_overlays),
        );
        push("voltQolCamRoll", &self.volt_qol.cam_roll_deg.to_string());
        push("voltQolLetterbox", bool_text(self.volt_qol.cam_letterbox));
        push("voltQolReplay", bool_text(self.volt_qol.replay_buffer));
        push("voiceEnabled", bool_text(self.voice.enabled));
        push("voiceMenuKey", &self.voice.menu_key);
        push("voiceMuteKey", &self.voice.mute_key);
        push("voicePttKey", &self.voice.ptt_key);
        push("voiceMic", bool_text(self.voice.mic));
        push("voiceSound", bool_text(self.voice.sound));
        push("voicePushToTalk", bool_text(self.voice.push_to_talk));
        push("voiceMicVolume", &self.voice.mic_volume.to_string());
        push("voiceSpeakerVolume", &self.voice.speaker_volume.to_string());
        push("voiceHudIcon", bool_text(self.voice.hud_icon));
        push("voiceHudCorner", self.voice.hud_corner.name());
        push(
            "voiceHudTalkingOnly",
            bool_text(self.voice.hud_talking_only),
        );
        push(
            "voltQolReplayButton",
            bool_text(self.volt_qol.replay_button),
        );
        push(
            "voltQolReplayBtnX",
            &self.volt_qol.replay_btn_x_pct.to_string(),
        );
        push(
            "voltQolReplayBtnY",
            &self.volt_qol.replay_btn_y_pct.to_string(),
        );
        push(
            "voltQolReplayBtnSize",
            &self.volt_qol.replay_btn_size.to_string(),
        );
        push(
            "voltQolReplayBtnOpacity",
            &self.volt_qol.replay_btn_opacity_pct.to_string(),
        );
        push(
            "voltQolCaveReverb",
            bool_text(self.volt_qol.sound_cave_reverb),
        );
        push(
            "voltQolUnderwaterLpf",
            bool_text(self.volt_qol.sound_underwater_lpf),
        );
        push(
            "voltQolWallOcclusion",
            bool_text(self.volt_qol.sound_wall_occlusion),
        );
        push(
            "voltQolMufflePortal",
            &self.volt_qol.muffle_portal_pct.to_string(),
        );
        push(
            "voltQolMufflePiston",
            &self.volt_qol.muffle_piston_pct.to_string(),
        );
        push(
            "voltQolMuffleMinecart",
            &self.volt_qol.muffle_minecart_pct.to_string(),
        );
        push(
            "voltQolMuffleExplosion",
            &self.volt_qol.muffle_explosion_pct.to_string(),
        );
        push(
            "voltQolMuffleRain",
            &self.volt_qol.muffle_rain_pct.to_string(),
        );
        push("voltQolAtlas", bool_text(self.volt_qol.atlas_enabled));
        push("voltQolAtlasMode", self.volt_qol.atlas_mode.as_str());
        push("voltQolAtlasGrid", bool_text(self.volt_qol.atlas_grid));
        push("voltQolVmCustom", bool_text(self.volt_qol.viewmodel_custom));
        push("voltQolVmX", &self.volt_qol.vm_offset_x.to_string());
        push("voltQolVmY", &self.volt_qol.vm_offset_y.to_string());
        push("voltQolVmZ", &self.volt_qol.vm_offset_z.to_string());
        push("voltQolVmScale", &self.volt_qol.vm_scale_pct.to_string());
        push("voltQolVmRoll", &self.volt_qol.vm_roll_deg.to_string());
        push(
            "voltQolVmSwing",
            &self.volt_qol.vm_swing_speed_pct.to_string(),
        );
        push(
            "voltQolVmClassic",
            bool_text(self.volt_qol.vm_classic_animations),
        );
        push(
            "voltQolVmTotem",
            &self.volt_qol.vm_totem_scale_pct.to_string(),
        );
        // Volt Chat
        push(
            "voltChatTimestamps",
            bool_text(self.volt_chat.chat_timestamps),
        );
        push(
            "voltChatCompact",
            bool_text(self.volt_chat.chat_compact_spam),
        );
        push(
            "voltChatMention",
            bool_text(self.volt_chat.chat_mention_ping),
        );
        push("voltChatQuickBar", bool_text(self.volt_chat.chat_quick_bar));
        // Volt Mods
        push("voltModArmorHud", bool_text(self.volt_mods.armor_hud));
        push("voltModPotionHud", bool_text(self.volt_mods.potion_hud));
        push("voltModCpsHud", bool_text(self.volt_mods.cps_hud));
        push("voltModReachHud", bool_text(self.volt_mods.reach_hud));
        push("voltModFpsPill", bool_text(self.volt_mods.fps_ping_pill));
        push(
            "voltModKeystrokes",
            bool_text(self.volt_mods.keystrokes_hud),
        );
        push("voltModCrosshair", self.volt_mods.custom_crosshair.as_str());
        push(
            "voltModLowShieldFire",
            bool_text(self.volt_mods.low_shield_fire),
        );
        push("voltModNoHurtcam", bool_text(self.volt_mods.no_hurtcam));
        push(
            "voltModToggleSprint",
            bool_text(self.volt_mods.toggle_sprint),
        );
        push("voltModAppleSkin", bool_text(self.volt_mods.appleskin_hud));
        push(
            "voltModShulkerPreview",
            bool_text(self.volt_mods.shulker_preview),
        );
        push(
            "voltModToolShield",
            bool_text(self.volt_mods.tool_break_shield),
        );
        push("voltModAutoTool", bool_text(self.volt_mods.auto_tool_hint));
        push(
            "voltModTrajectory",
            bool_text(self.volt_mods.trajectory_arc),
        );
        push(
            "voltModDamagePopups",
            bool_text(self.volt_mods.damage_popups),
        );
        push("voltModHitboxPlus", bool_text(self.volt_mods.hitbox_plus));
        push(
            "voltModDamageDir",
            bool_text(self.volt_mods.damage_direction_hud),
        );
        push("voltModChatCalc", bool_text(self.volt_mods.chat_calculator));
        push(
            "voltModEnchantGuide",
            bool_text(self.volt_mods.enchant_guide),
        );
        push("voltModSlimeTech", bool_text(self.volt_mods.slime_tech_hud));
        push(
            "voltModDeathTracker",
            bool_text(self.volt_mods.death_tracker),
        );
        push("voltModTimeWeather", self.volt_mods.time_weather.as_str());
        push("voltModOledAfk", bool_text(self.volt_mods.oled_afk_saver));
        push("voltBadgeSize", &self.volt_badge_size.to_string());
        push("voltBadgeOpacity", &self.volt_badge_opacity.to_string());
        push("voltBadgeHidden", bool_text(self.volt_badge_hidden));
        push("motionBlurStrength", &self.motion_blur_strength.to_string());
        push(
            "motionBlurAlgorithm",
            crate::motion_blur::Algorithm::from_index(self.motion_blur_algorithm).slug(),
        );
        push(
            "motionBlurProfile",
            crate::motion_blur::Profile::from_index(self.motion_blur_profile).label(),
        );
        push(
            "motionBlurRefreshScale",
            bool_text(self.motion_blur_refresh_scale),
        );
        push("hitregReadout", bool_text(self.hitreg_readout));
        self.mod_catalog.serialize_into(&mut push);
        s
    }

    /// Count of active Volt Boost optimizations currently enabled.
    pub fn active_volt_optimizations(&self) -> usize {
        let mut n = 0usize;
        for b in [
            self.cull_leaves,
            self.frustum_priority_mesh,
            self.cave_sky_cull,
            self.chunk_upload_cap != ChunkUploadCap::Auto,
            self.fast_weather,
            self.distant_lod_boost,
            self.entity_cap != EntityCap::Unlimited,
            self.item_render_cap != ItemRenderCap::Unlimited,
            self.block_entity_cap != BlockEntityCap::Unlimited,
            self.cull_sign_text,
            self.fast_shadows != FastShadowMode::Vanilla,
            self.distant_mob_throttle,
            self.block_tick_range != TickRange::Vanilla,
            self.entity_tick_range != TickRange::Vanilla,
            self.hub_lag_shield,
            self.mod_lag_shield,
            self.particle_budget != ParticleBudget::Vanilla16k,
            self.chaos_particle_shield,
            self.anim_throttle,
            self.glint_mode != GlintTrimMode::Full,
            self.auto_drs != AutoDrsMode::Off,
            self.dynamic_fps != DynamicIdleFps::Off,
            self.menu_bg_mode != MenuBgMode::PanoramaBlur,
            self.thermal_guard,
            self.volt_reflex,
            self.thread_boost,
            self.prewarm_pipelines,
            self.audio_voice_cap != AudioVoiceCap::Vanilla,
            self.memory_saver,
            self.active_anim_cull,
            self.lookahead_stream,
            self.fast_translucency,
            self.particle_frustum_cull,
            self.volt_boost_plus.greedy_quad_merge,
            self.volt_boost_plus.cave_chunk_occlusion,
            self.volt_boost_plus.zero_stutter_mesh_pool,
            self.volt_boost_plus.offscreen_entity_skip,
            self.volt_boost_plus.smart_frame_pacer,
        ] {
            if b {
                n += 1;
            }
        }
        n
    }

    /// Applies a full **Volt Boost** profile across Tier 1, Tier 2, Tier 3, and Vulkan Engine+ settings.
    /// Note: LOD (`distant_lod_boost`) is kept OFF in every Volt Boost profile.
    pub fn apply_volt_preset(&mut self, preset: VoltBoostPreset) {
        self.volt_preset = preset;
        let enable_plus = preset != VoltBoostPreset::Off;
        self.volt_boost_plus.greedy_quad_merge = enable_plus;
        self.volt_boost_plus.cave_chunk_occlusion = enable_plus;
        self.volt_boost_plus.zero_stutter_mesh_pool = enable_plus;
        self.volt_boost_plus.offscreen_entity_skip = enable_plus;
        self.volt_boost_plus.smart_frame_pacer = enable_plus;
        // The Frame Items Loader is a look, not a speed preset: it draws more
        // than vanilla, so it must never be switched on (or off) by a Boost
        // profile. The player sets it themselves.
        match preset {
            VoltBoostPreset::Off => {
                self.cull_leaves = false;
                self.frustum_priority_mesh = false;
                self.cave_sky_cull = false;
                self.chunk_upload_cap = ChunkUploadCap::Auto;
                self.fast_weather = false;
                self.distant_lod_boost = false;
                self.entity_cap = EntityCap::Unlimited;
                self.item_render_cap = ItemRenderCap::Unlimited;
                self.block_entity_cap = BlockEntityCap::Unlimited;
                self.cull_sign_text = false;
                self.fast_shadows = FastShadowMode::Vanilla;
                self.distant_mob_throttle = false;
                self.block_tick_range = TickRange::Vanilla;
                self.entity_tick_range = TickRange::Vanilla;
                self.hub_lag_shield = false;
                self.mod_lag_shield = false;
                self.particle_budget = ParticleBudget::Vanilla16k;
                self.chaos_particle_shield = false;
                self.anim_throttle = false;
                self.glint_mode = GlintTrimMode::Full;
                self.auto_drs = AutoDrsMode::Off;
                self.dynamic_fps = DynamicIdleFps::Off;
                self.menu_bg_mode = MenuBgMode::PanoramaBlur;
                self.thermal_guard = false;
                self.volt_reflex = false;
                self.thread_boost = false;
                self.prewarm_pipelines = false;
                self.audio_voice_cap = AudioVoiceCap::Vanilla;
                self.memory_saver = false;
                self.active_anim_cull = false;
                self.lookahead_stream = false;
                self.fast_translucency = false;
                self.particle_frustum_cull = false;
            }
            VoltBoostPreset::Balanced => {
                self.cull_leaves = true;
                self.frustum_priority_mesh = true;
                self.cave_sky_cull = true;
                self.chunk_upload_cap = ChunkUploadCap::Balanced16;
                self.fast_weather = false;
                self.distant_lod_boost = false;
                self.entity_cap = EntityCap::Cap128;
                self.item_render_cap = ItemRenderCap::Cap128;
                self.block_entity_cap = BlockEntityCap::Cap64;
                self.cull_sign_text = true;
                self.fast_shadows = FastShadowMode::Nearby16;
                self.distant_mob_throttle = true;
                self.block_tick_range = TickRange::Vanilla;
                self.entity_tick_range = TickRange::Vanilla;
                self.hub_lag_shield = false;
                self.mod_lag_shield = false;
                self.particle_budget = ParticleBudget::Cap4096;
                self.chaos_particle_shield = true;
                self.anim_throttle = false;
                self.glint_mode = GlintTrimMode::Full;
                self.auto_drs = AutoDrsMode::Off;
                self.dynamic_fps = DynamicIdleFps::Fps30;
                self.menu_bg_mode = MenuBgMode::FastDark;
                self.thermal_guard = true;
                self.volt_reflex = true;
                self.thread_boost = true;
                self.prewarm_pipelines = true;
                self.audio_voice_cap = AudioVoiceCap::Cap32;
                self.memory_saver = false;
                self.active_anim_cull = true;
                self.lookahead_stream = true;
                self.fast_translucency = true;
                self.particle_frustum_cull = true;
            }
            VoltBoostPreset::Competitive => {
                self.cull_leaves = true;
                self.frustum_priority_mesh = true;
                self.cave_sky_cull = true;
                self.chunk_upload_cap = ChunkUploadCap::Balanced16;
                self.fast_weather = true;
                self.distant_lod_boost = false;
                self.entity_cap = EntityCap::Cap96;
                self.item_render_cap = ItemRenderCap::Cap64;
                self.block_entity_cap = BlockEntityCap::Cap32;
                self.cull_sign_text = true;
                self.fast_shadows = FastShadowMode::Nearby16;
                self.distant_mob_throttle = true;
                self.block_tick_range = TickRange::Chunks8;
                self.entity_tick_range = TickRange::Chunks8;
                self.hub_lag_shield = true;
                self.mod_lag_shield = true;
                self.particle_budget = ParticleBudget::Cap2048;
                self.chaos_particle_shield = true;
                self.anim_throttle = false;
                self.glint_mode = GlintTrimMode::NearbyOnly;
                self.auto_drs = AutoDrsMode::Off;
                self.dynamic_fps = DynamicIdleFps::Fps30;
                self.menu_bg_mode = MenuBgMode::FastDark;
                self.thermal_guard = true;
                self.volt_reflex = true;
                self.thread_boost = true;
                self.prewarm_pipelines = true;
                self.audio_voice_cap = AudioVoiceCap::Cap32;
                self.memory_saver = false;
                self.active_anim_cull = true;
                self.lookahead_stream = true;
                self.fast_translucency = true;
                self.particle_frustum_cull = true;
            }
            VoltBoostPreset::UltraFps => {
                self.cull_leaves = true;
                self.frustum_priority_mesh = true;
                self.cave_sky_cull = true;
                self.chunk_upload_cap = ChunkUploadCap::Smooth8;
                self.fast_weather = true;
                self.distant_lod_boost = false;
                self.entity_cap = EntityCap::Cap64;
                self.item_render_cap = ItemRenderCap::Cap32;
                self.block_entity_cap = BlockEntityCap::Cap16;
                self.cull_sign_text = true;
                self.fast_shadows = FastShadowMode::Off;
                self.distant_mob_throttle = true;
                self.block_tick_range = TickRange::Chunks4;
                self.entity_tick_range = TickRange::Chunks4;
                self.hub_lag_shield = true;
                self.mod_lag_shield = true;
                self.particle_budget = ParticleBudget::Cap512;
                self.chaos_particle_shield = true;
                self.anim_throttle = true;
                self.glint_mode = GlintTrimMode::Off;
                self.auto_drs = AutoDrsMode::Off;
                self.dynamic_fps = DynamicIdleFps::Fps15;
                self.menu_bg_mode = MenuBgMode::FastDark;
                self.thermal_guard = true;
                self.volt_reflex = true;
                self.thread_boost = true;
                self.prewarm_pipelines = true;
                self.audio_voice_cap = AudioVoiceCap::Cap16;
                self.memory_saver = true;
                self.active_anim_cull = true;
                self.lookahead_stream = true;
                self.fast_translucency = true;
                self.particle_frustum_cull = true;
            }
            VoltBoostPreset::BatterySaver => {
                self.cull_leaves = true;
                self.frustum_priority_mesh = true;
                self.cave_sky_cull = true;
                self.chunk_upload_cap = ChunkUploadCap::Smooth8;
                self.fast_weather = true;
                self.distant_lod_boost = false;
                self.entity_cap = EntityCap::Cap96;
                self.item_render_cap = ItemRenderCap::Cap64;
                self.block_entity_cap = BlockEntityCap::Cap32;
                self.cull_sign_text = true;
                self.fast_shadows = FastShadowMode::Off;
                self.distant_mob_throttle = true;
                self.block_tick_range = TickRange::Chunks4;
                self.entity_tick_range = TickRange::Chunks4;
                self.hub_lag_shield = true;
                self.mod_lag_shield = true;
                self.particle_budget = ParticleBudget::Cap2048;
                self.chaos_particle_shield = true;
                self.anim_throttle = true;
                self.glint_mode = GlintTrimMode::NearbyOnly;
                self.auto_drs = AutoDrsMode::Off;
                self.dynamic_fps = DynamicIdleFps::Fps15;
                self.menu_bg_mode = MenuBgMode::FastDark;
                self.thermal_guard = true;
                self.volt_reflex = false;
                self.thread_boost = false;
                self.prewarm_pipelines = true;
                self.audio_voice_cap = AudioVoiceCap::Cap16;
                self.memory_saver = true;
                self.active_anim_cull = true;
                self.lookahead_stream = true;
                self.fast_translucency = true;
                self.particle_frustum_cull = true;
            }
            VoltBoostPreset::LowRam => {
                self.cull_leaves = true;
                self.frustum_priority_mesh = true;
                self.cave_sky_cull = true;
                self.chunk_upload_cap = ChunkUploadCap::Smooth4;
                self.fast_weather = true;
                self.distant_lod_boost = false;
                self.entity_cap = EntityCap::Cap64;
                self.item_render_cap = ItemRenderCap::Cap32;
                self.block_entity_cap = BlockEntityCap::Cap16;
                self.cull_sign_text = true;
                self.fast_shadows = FastShadowMode::Off;
                self.distant_mob_throttle = true;
                self.block_tick_range = TickRange::Chunks6;
                self.entity_tick_range = TickRange::Chunks6;
                self.hub_lag_shield = true;
                self.mod_lag_shield = true;
                self.particle_budget = ParticleBudget::Cap512;
                self.chaos_particle_shield = true;
                self.anim_throttle = true;
                self.glint_mode = GlintTrimMode::Off;
                self.auto_drs = AutoDrsMode::Off;
                self.dynamic_fps = DynamicIdleFps::Fps15;
                self.menu_bg_mode = MenuBgMode::FastDark;
                self.thermal_guard = true;
                self.volt_reflex = true;
                self.thread_boost = true;
                self.prewarm_pipelines = false;
                self.audio_voice_cap = AudioVoiceCap::Cap16;
                self.memory_saver = true;
                self.active_anim_cull = true;
                self.lookahead_stream = false;
                self.fast_translucency = true;
                self.particle_frustum_cull = true;
            }
        }
    }

    /// Inspects hardware cores, pointer width, and `/proc/meminfo` total RAM to apply the best
    /// automatic Volt Boost profile for this device.
    pub fn auto_optimize_device(&mut self) -> VoltBoostPreset {
        let total_ram_mib = detect_total_ram_mib();
        let cores = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(4);
        let chosen =
            if cfg!(target_pointer_width = "32") || total_ram_mib.is_some_and(|m| m <= 4200) {
                VoltBoostPreset::LowRam
            } else if total_ram_mib.is_some_and(|m| m <= 6400) || cores <= 6 {
                VoltBoostPreset::UltraFps
            } else {
                VoltBoostPreset::Balanced
            };
        self.apply_volt_preset(chosen);
        if self.perf_hud == PerfHudMode::Off {
            self.perf_hud = PerfHudMode::Compact;
        }
        chosen
    }
    /// Binds an extra key (`SORT_KEY`, `WAYPOINT_KEY`, `MINIMAP_ZOOM_KEY`); false for vanilla keys.
    pub fn set_key(&mut self, name: &str, value: String) -> bool {
        match name {
            SORT_KEY => self.sort_key = value,
            WAYPOINT_KEY => self.waypoint_key = value,
            MINIMAP_ZOOM_KEY => self.minimap_zoom_key = value,
            VOICE_MENU_KEY => self.voice.menu_key = value,
            VOICE_MUTE_KEY => self.voice.mute_key = value,
            VOICE_PTT_KEY => self.voice.ptt_key = value,
            _ => return false,
        }
        true
    }
    /// Written only once something differs from the defaults, so a vanilla
    /// setup gains no file.
    pub fn save(&self, dir: &Path) {
        let path = dir.join(FILE);
        if *self == Self::default() && !path.exists() {
            return;
        }
        let _ = fs::write(path, self.serialize());
    }
}

pub fn detect_total_ram_mib() -> Option<u64> {
    let text = fs::read_to_string("/proc/meminfo").ok()?;
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("MemTotal:") {
            let kib: u64 = rest.split_whitespace().next()?.parse().ok()?;
            return Some(kib / 1024);
        }
    }
    None
}

/// The field-of-view modifier target `Camera.tickFov` eases toward: vanilla's
/// (`getFieldOfViewModifier`) divided by a mod's zoom (`render.set-zoom`). A
/// zoom of 1 leaves it as is.
pub fn fov_target(vanilla: f32, zoom: f32) -> f32 {
    if zoom == 1.0 { vanilla } else { vanilla / zoom }
}
/// Frame times over the last few seconds: frames per second, the minimum
/// and the 1% low, recomputed twice a second.
pub struct FpsCounter {
    /// (end time in seconds, frame milliseconds), oldest first.
    frames: VecDeque<(f64, f32)>,
    shown: FpsReading,
    computed_at: f64,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FpsReading {
    pub fps: u32,
    pub min: u32,
    pub low: u32,
}
/// Seconds the minimum and 1% low look back.
const LOW_WINDOW: f64 = 5.0;
impl Default for FpsCounter {
    fn default() -> Self {
        Self {
            frames: VecDeque::new(),
            shown: FpsReading::default(),
            computed_at: f64::NEG_INFINITY,
        }
    }
}
impl FpsCounter {
    /// A frame that ended at `now` (seconds) and took `ms`.
    pub fn record(&mut self, now: f64, ms: f32) {
        self.frames.push_back((now, ms));
        while self
            .frames
            .front()
            .is_some_and(|&(t, _)| now - t > LOW_WINDOW)
        {
            self.frames.pop_front();
        }
        if now - self.computed_at >= 0.5 {
            self.computed_at = now;
            self.shown = self.compute(now);
        }
    }
    fn compute(&self, now: f64) -> FpsReading {
        let fps = self.frames.iter().filter(|&&(t, _)| now - t < 1.0).count() as u32;
        let mut times: Vec<f32> = self.frames.iter().map(|f| f.1).collect();
        if times.is_empty() {
            return FpsReading::default();
        }
        times.sort_by(|a, b| b.total_cmp(a));
        let to_fps = |ms: f32| (1000.0 / ms.max(0.001)).round() as u32;
        // The 1% low: the frame rate of the 99th percentile frame time.
        let low = times[(times.len() - 1) / 100];
        FpsReading {
            fps,
            min: to_fps(times[0]),
            low: to_fps(low),
        }
    }
    pub fn reading(&self) -> FpsReading {
        self.shown
    }
    pub fn clear(&mut self) {
        *self = Self::default();
    }
}

/// Clicks of one button in the last second.
#[derive(Default)]
pub struct Cps {
    clicks: VecDeque<f64>,
}
impl Cps {
    pub fn click(&mut self, now: f64) {
        self.clicks.push_back(now);
        self.forget(now);
    }
    fn forget(&mut self, now: f64) {
        while self.clicks.front().is_some_and(|&t| now - t >= 1.0) {
            self.clicks.pop_front();
        }
    }
    pub fn per_second(&mut self, now: f64) -> usize {
        self.forget(now);
        self.clicks.len()
    }
}

/// Every configurable Volt Settings / Extras option item.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Item {
    Fullbright,
    DynamicLights,
    OwnNameTag,
    AutoReconnect,
    MouseTweaks,
    MouseTweaksWheel,
    Sort,
    SortKey,
    /// Volt Settings switches:
    NoAi,
    AgentControl,
    DiscordPresence,
    /// Volt Settings > Frame items (per-category loading toggle + distance):
    FrameMobs,
    FrameMobsDistance,
    FramePlayers,
    FramePlayersDistance,
    FrameDropped,
    FrameDroppedDistance,
    /// Volt Boost > Entities: merge identical drops across a wider search.
    MergeDropped,
    FrameBlockEntities,
    FrameBlockEntitiesDistance,
    FrameParticles,
    FrameParticlesDistance,
    /// Volt Waypoints page:
    Waypoints,
    WaypointKey,
    WaypointAutoDeath,
    WaypointDimensionSync,
    WaypointBeams,
    WaypointLabels,
    WaypointDistance,
    WaypointCoords,
    WaypointEdgeArrows,
    WaypointOnMinimap,
    WaypointScale,
    WaypointMaxDistance,
    WaypointHudButton,
    WaypointNewColor,
    /// Volt Minimap page:
    Minimap,
    MinimapCorner,
    MinimapSize,
    MinimapShape,
    MinimapZoom,
    MinimapRotate,
    MinimapFrameStyle,
    MinimapOpacity,
    MinimapTerrain,
    MinimapChunkGrid,
    MinimapEntityRadar,
    MinimapCoords,
    MinimapBiome,
    MinimapTime,
    MinimapZoomKey,
    /// Volt Feel mods and the in-game V badge:
    MotionBlurStrength,
    MotionBlurAlgorithm,
    MotionBlurProfile,
    MotionBlurRefreshScale,
    HitRegReadout,
    VoltBadgeShow,
    VoltBadgeSize,
    VoltBadgeOpacity,
    /// Volt Boost page (Tiers 1, 2 & 3):
    VoltPreset,
    VoltAutoOptimize,
    VoltPurgeRam,
    VoltPerfHud,
    VoltPerfHudCorner,
    VoltCullLeaves,
    VoltFrustumMesh,
    VoltCaveSkyCull,
    VoltChunkUploadCap,
    VoltFastWeather,
    VoltDistantLod,
    VoltEntityCap,
    VoltItemCap,
    VoltBlockEntityCap,
    VoltCullSignText,
    VoltFastShadows,
    VoltDistantMobThrottle,
    VoltBlockTickRange,
    VoltEntityTickRange,
    VoltHubLagShield,
    VoltModLagShield,
    VoltParticleBudget,
    VoltChaosShield,
    VoltAnimThrottle,
    VoltGlintMode,
    VoltAutoDrs,
    VoltDynamicFps,
    VoltMenuBg,
    VoltThermalGuard,
    VoltReflex,
    VoltThreadBoost,
    VoltPrewarm,
    VoltAudioCap,
    VoltMemorySaver,
    VoltKeepAwake,
    VoltActiveAnimCull,
    VoltLookaheadStream,
    VoltFastTranslucency,
    VoltParticleFrustum,
    /// Volt Shaders page (`Options -> Volt Shaders`):
    VoltShaderEnable,
    VoltShaderProfile,
    VoltShaderReset,
    VoltShaderWavePlants,
    VoltShaderWaveLeaves,
    VoltShaderWaveWater,
    VoltShaderStormWind,
    VoltShaderSunShading,
    VoltShaderFoliageGlow,
    VoltShaderTorchStyle,
    VoltShaderRainWetness,
    VoltShaderWaterRipples,
    VoltShaderWaterGlint,
    VoltShaderClearWater,
    VoltShaderUnderwaterRefract,
    VoltShaderCustomSky,
    VoltShaderSunHalo,
    VoltShaderAurora,
    VoltShaderDepthHaze,
    VoltShaderTonemap,
    VoltShaderBloom,
    VoltShaderSunRays,
    VoltShaderVignette,
}

/// Every Volt Shaders toggle/choice item (used by tests and search).
pub const VOLT_SHADER_ITEMS: &[Item] = &[
    Item::VoltShaderEnable,
    Item::VoltShaderProfile,
    Item::VoltShaderReset,
    Item::VoltShaderWavePlants,
    Item::VoltShaderWaveLeaves,
    Item::VoltShaderWaveWater,
    Item::VoltShaderStormWind,
    Item::VoltShaderSunShading,
    Item::VoltShaderFoliageGlow,
    Item::VoltShaderTorchStyle,
    Item::VoltShaderRainWetness,
    Item::VoltShaderWaterRipples,
    Item::VoltShaderWaterGlint,
    Item::VoltShaderClearWater,
    Item::VoltShaderUnderwaterRefract,
    Item::VoltShaderCustomSky,
    Item::VoltShaderSunHalo,
    Item::VoltShaderAurora,
    Item::VoltShaderDepthHaze,
    Item::VoltShaderTonemap,
    Item::VoltShaderBloom,
    Item::VoltShaderSunRays,
    Item::VoltShaderVignette,
];

/// The Volt Extras page: headers and items.
pub fn rows() -> Vec<Result<Item, &'static str>> {
    use Item::*;
    vec![
        Err("Lighting"),
        Ok(Fullbright),
        Ok(DynamicLights),
        Err("Third person"),
        Ok(OwnNameTag),
        Err("Inventory"),
        Ok(MouseTweaks),
        Ok(MouseTweaksWheel),
        Ok(Sort),
        Ok(SortKey),
        Err("Multiplayer"),
        Ok(AutoReconnect),
    ]
}

/// The Volt Waypoints settings rows (followed in the UI by the Waypoint Manager).
pub fn waypoint_rows() -> Vec<Result<Item, &'static str>> {
    use Item::*;
    vec![
        Err("Waypoints"),
        Ok(Waypoints),
        Ok(WaypointKey),
        Ok(WaypointAutoDeath),
        Ok(WaypointDimensionSync),
        Ok(WaypointHudButton),
        Ok(WaypointOnMinimap),
        Err("In-World Markers & Beams"),
        Ok(WaypointBeams),
        Ok(WaypointLabels),
        Ok(WaypointDistance),
        Ok(WaypointCoords),
        Ok(WaypointEdgeArrows),
        Ok(WaypointScale),
        Ok(WaypointMaxDistance),
    ]
}

/// The Volt Minimap ("Minimal with many features") settings rows.
pub fn minimap_rows() -> Vec<Result<Item, &'static str>> {
    use Item::*;
    vec![
        Err("Minimal Minimap"),
        Ok(Minimap),
        Ok(MinimapCorner),
        Ok(MinimapSize),
        Ok(MinimapShape),
        Ok(MinimapZoom),
        Ok(MinimapRotate),
        Ok(MinimapFrameStyle),
        Ok(MinimapOpacity),
        Ok(MinimapZoomKey),
        Ok(MinimapChunkGrid),
        Err("Terrain, Radar & Readouts"),
        Ok(MinimapTerrain),
        Ok(MinimapEntityRadar),
        Ok(WaypointOnMinimap),
        Ok(MinimapCoords),
        Ok(MinimapBiome),
        Ok(MinimapTime),
    ]
}

/// The Volt Boost performance & optimization suite rows (Tiers 1, 2 & 3).
pub fn volt_boost_rows() -> Vec<Result<Item, &'static str>> {
    use Item::*;
    vec![
        Err("Volt Boost Profiles & Live Telemetry"),
        Ok(VoltPreset),
        Ok(VoltAutoOptimize),
        Ok(VoltPerfHud),
        Ok(VoltPerfHudCorner),
        Ok(VoltPurgeRam),
        Err("Tier 1 - Terrain, Chunks & World Culling"),
        Ok(VoltCullLeaves),
        Ok(VoltFrustumMesh),
        Ok(VoltLookaheadStream),
        Ok(VoltFastTranslucency),
        Ok(VoltCaveSkyCull),
        Ok(VoltChunkUploadCap),
        Ok(VoltFastWeather),
        Ok(VoltDistantLod),
        Err("Tier 1 & 3 - Entities, Block Entities & Hub Shield"),
        Ok(VoltEntityCap),
        Ok(VoltItemCap),
        Ok(MergeDropped),
        Ok(VoltBlockEntityCap),
        Ok(VoltCullSignText),
        Ok(VoltFastShadows),
        Ok(VoltDistantMobThrottle),
        Ok(VoltBlockTickRange),
        Ok(VoltEntityTickRange),
        Ok(VoltHubLagShield),
        Ok(VoltModLagShield),
        Err("Tier 1 & 2 - Particles, Animations & Shaders"),
        Ok(VoltParticleBudget),
        Ok(VoltParticleFrustum),
        Ok(VoltChaosShield),
        Ok(VoltAnimThrottle),
        Ok(VoltActiveAnimCull),
        Ok(VoltGlintMode),
        Err("Tier 2 & 3 - Scaling, Pacing, Thermal, CPU & RAM"),
        Ok(VoltDynamicFps),
        Ok(VoltMenuBg),
        Ok(VoltThermalGuard),
        Ok(VoltReflex),
        Ok(VoltThreadBoost),
        Ok(VoltPrewarm),
        Ok(VoltAudioCap),
        Ok(VoltMemorySaver),
        Ok(VoltKeepAwake),
        Err("Frame Items - Per-Category Draw Toggles & Distances"),
        Ok(FrameMobs),
        Ok(FrameMobsDistance),
        Ok(FramePlayers),
        Ok(FramePlayersDistance),
        Ok(FrameDropped),
        Ok(FrameDroppedDistance),
        Ok(FrameBlockEntities),
        Ok(FrameBlockEntitiesDistance),
        Ok(FrameParticles),
        Ok(FrameParticlesDistance),
    ]
}

impl Item {
    pub fn caption(self) -> &'static str {
        match self {
            Item::Fullbright => "Fullbright",
            Item::DynamicLights => "Dynamic lights",
            Item::OwnNameTag => "Own name tag",
            Item::AutoReconnect => "Auto-reconnect",
            Item::MouseTweaks => "Mouse Tweaks controls",
            Item::MouseTweaksWheel => "Scroll wheel moves items",
            Item::Sort => "Sort buttons",
            Item::SortKey => "Sort key",
            Item::MotionBlurStrength => "Motion Blur strength",
            Item::MotionBlurAlgorithm => "Motion Blur algorithm",
            Item::MotionBlurProfile => "Motion Blur profile",
            Item::MotionBlurRefreshScale => "Motion Blur refresh scaling",
            Item::HitRegReadout => "HitReg shows the ms",
            Item::VoltBadgeShow => "In-game V badge",
            Item::VoltBadgeSize => "V badge size",
            Item::VoltBadgeOpacity => "V badge opacity",
            Item::NoAi => "No AI",
            Item::AgentControl => "Agent Control",
            Item::DiscordPresence => "Discord Rich Presence",
            // Waypoints:
            Item::Waypoints => "Waypoints",
            Item::WaypointKey => "Quick-Add Key",
            Item::WaypointAutoDeath => "Death Waypoints",
            Item::WaypointDimensionSync => "Nether 8x Sync",
            Item::WaypointBeams => "Beacon Beams",
            Item::WaypointLabels => "Floating Labels",
            Item::WaypointDistance => "Show Distance",
            Item::WaypointCoords => "Show XYZ",
            Item::WaypointEdgeArrows => "Edge Arrows",
            Item::WaypointOnMinimap => "Minimap Pins",
            Item::WaypointScale => "Marker Scale",
            Item::WaypointMaxDistance => "Max Render Dist",
            Item::WaypointHudButton => "HUD [+WP] Button",
            Item::WaypointNewColor => "New Pin Color",
            // Minimap:
            Item::Minimap => "Minimap",
            Item::MinimapCorner => "Corner",
            Item::MinimapSize => "Map Size",
            Item::MinimapShape => "Map Shape",
            Item::MinimapZoom => "Zoom Scale",
            Item::MinimapRotate => "Orientation",
            Item::MinimapFrameStyle => "Frame Style",
            Item::MinimapOpacity => "Map Opacity",
            Item::MinimapTerrain => "Terrain Layer",
            Item::MinimapChunkGrid => "Chunk Grid",
            Item::MinimapEntityRadar => "Entity Radar",
            Item::MinimapCoords => "XYZ Readout",
            Item::MinimapBiome => "Heading & Biome",
            Item::MinimapTime => "World Clock",
            Item::MinimapZoomKey => "Zoom Key",
            // Volt Boost:
            Item::VoltPreset => "Boost Profile",
            Item::VoltAutoOptimize => "Auto-Tune Device",
            Item::VoltPurgeRam => "Purge Unused RAM",
            Item::VoltPerfHud => "Live Perf HUD",
            Item::VoltPerfHudCorner => "Perf HUD Corner",
            Item::VoltCullLeaves => "Smart Leaf Cull",
            Item::VoltFrustumMesh => "Frustum-First Mesh",
            Item::VoltCaveSkyCull => "Cave Sky Cull",
            Item::VoltChunkUploadCap => "Chunk Upload Cap",
            Item::VoltFastWeather => "Fast Weather",
            Item::VoltDistantLod => "Distant LOD Boost",
            Item::VoltEntityCap => "Max Entities",
            Item::VoltItemCap => "Dropped Item Cap",
            Item::VoltBlockEntityCap => "Block-Entity Cap",
            Item::FrameMobs => "Mobs",
            Item::FrameMobsDistance => "Mob distance",
            Item::FramePlayers => "Other players",
            Item::FramePlayersDistance => "Player distance",
            Item::FrameDropped => "Dropped items",
            Item::FrameDroppedDistance => "Dropped item distance",
            Item::MergeDropped => "Merge drop stacks",
            Item::FrameBlockEntities => "Block entities",
            Item::FrameBlockEntitiesDistance => "Block-entity distance",
            Item::FrameParticles => "Particles",
            Item::FrameParticlesDistance => "Particle distance",
            Item::VoltCullSignText => "Sign Text Cull",
            Item::VoltFastShadows => "Entity Shadows",
            Item::VoltDistantMobThrottle => "Mob Pose Throttle",
            Item::VoltBlockTickRange => "Block Tick Range",
            Item::VoltEntityTickRange => "Entity Tick Range",
            Item::VoltHubLagShield => "Hub Lag Shield",
            Item::VoltModLagShield => "Mod Lag Shield",
            Item::VoltParticleBudget => "Particle Budget",
            Item::VoltChaosShield => "Burst Lag Shield",
            Item::VoltAnimThrottle => "Smart 10Hz Atlas",
            Item::VoltGlintMode => "Glint & Trim Mode",
            Item::VoltAutoDrs => "Auto-DRS Scale",
            Item::VoltDynamicFps => "Dynamic Menu FPS",
            Item::VoltMenuBg => "Menu Backdrop",
            Item::VoltThermalGuard => "Thermal Guard",
            Item::VoltReflex => "Volt Reflex",
            Item::VoltThreadBoost => "big.LITTLE Boost",
            Item::VoltPrewarm => "Shader Pre-Warm",
            Item::VoltAudioCap => "Audio Voice Cap",
            Item::VoltMemorySaver => "RAM Compactor",
            Item::VoltKeepAwake => "Keep Screen Awake",
            Item::VoltActiveAnimCull => "Active-Only Sprite Anim",
            Item::VoltLookaheadStream => "Velocity Lookahead Stream",
            Item::VoltFastTranslucency => "Adaptive Water Sort",
            Item::VoltParticleFrustum => "Frustum Particle Cull",
            // Volt Shaders:
            Item::VoltShaderEnable => "Enable Shaders",
            Item::VoltShaderProfile => "Shader Profile",
            Item::VoltShaderReset => "Reset Profile",
            Item::VoltShaderWavePlants => "Waving Grass & Plants",
            Item::VoltShaderWaveLeaves => "Waving Leaves & Vines",
            Item::VoltShaderWaveWater => "Waving Water",
            Item::VoltShaderStormWind => "Storm Wind Boost",
            Item::VoltShaderSunShading => "Sun Angle Shading",
            Item::VoltShaderFoliageGlow => "Foliage Subsurface",
            Item::VoltShaderTorchStyle => "Torchlight Color",
            Item::VoltShaderRainWetness => "Rain Wet Sheen",
            Item::VoltShaderWaterRipples => "Water Ripples",
            Item::VoltShaderWaterGlint => "Water Sun Glint",
            Item::VoltShaderClearWater => "Clear Water",
            Item::VoltShaderUnderwaterRefract => "Underwater Wave",
            Item::VoltShaderCustomSky => "Atmospheric Sky",
            Item::VoltShaderSunHalo => "Sun & Moon Halo",
            Item::VoltShaderAurora => "Night Aurora",
            Item::VoltShaderDepthHaze => "Distance Haze",
            Item::VoltShaderTonemap => "Tonemapper",
            Item::VoltShaderBloom => "Bloom",
            Item::VoltShaderSunRays => "Sun Rays",
            Item::VoltShaderVignette => "Vignette",
        }
    }
    /// The switch this setting belongs to: it does nothing while that is off.
    pub fn parent(self) -> Option<Item> {
        use Item::*;
        Some(match self {
            MouseTweaksWheel => MouseTweaks,
            SortKey => Sort,
            FrameMobsDistance => FrameMobs,
            FramePlayersDistance => FramePlayers,
            FrameDroppedDistance => FrameDropped,
            FrameBlockEntitiesDistance => FrameBlockEntities,
            FrameParticlesDistance => FrameParticles,
            WaypointKey
            | WaypointAutoDeath
            | WaypointDimensionSync
            | WaypointBeams
            | WaypointLabels
            | WaypointDistance
            | WaypointCoords
            | WaypointEdgeArrows
            | WaypointScale
            | WaypointMaxDistance
            | WaypointHudButton => Waypoints,
            MinimapCorner
            | MinimapSize
            | MinimapShape
            | MinimapZoom
            | MinimapRotate
            | MinimapFrameStyle
            | MinimapOpacity
            | MinimapTerrain
            | MinimapChunkGrid
            | MinimapEntityRadar
            | MinimapCoords
            | MinimapBiome
            | MinimapTime
            | MinimapZoomKey => Minimap,
            Fullbright
            | DynamicLights
            | OwnNameTag
            | MouseTweaks
            | Sort
            | AutoReconnect
            | NoAi
            | AgentControl
            | DiscordPresence
            | FrameMobs
            | FramePlayers
            | FrameDropped
            | FrameBlockEntities
            | FrameParticles
            | Waypoints
            | WaypointOnMinimap
            | WaypointNewColor
            | Minimap
            | VoltPreset
            | VoltAutoOptimize
            | VoltPurgeRam
            | VoltPerfHud
            | VoltPerfHudCorner
            | VoltCullLeaves
            | VoltFrustumMesh
            | VoltCaveSkyCull
            | VoltChunkUploadCap
            | VoltFastWeather
            | VoltDistantLod
            | VoltEntityCap
            | VoltItemCap
            | VoltBlockEntityCap
            | VoltCullSignText
            | VoltFastShadows
            | VoltDistantMobThrottle
            | VoltBlockTickRange
            | VoltEntityTickRange
            | VoltHubLagShield
            | VoltModLagShield
            | VoltParticleBudget
            | VoltChaosShield
            | VoltAnimThrottle
            | VoltGlintMode
            | VoltAutoDrs
            | VoltDynamicFps
            | VoltMenuBg
            | VoltThermalGuard
            | VoltReflex
            | VoltThreadBoost
            | VoltPrewarm
            | VoltAudioCap
            | VoltMemorySaver
            | VoltKeepAwake
            | VoltActiveAnimCull
            | VoltLookaheadStream
            | VoltFastTranslucency
            | VoltParticleFrustum
            | VoltShaderEnable
            | VoltShaderProfile
            | VoltShaderReset
            | VoltShaderWavePlants
            | VoltShaderWaveLeaves
            | VoltShaderWaveWater
            | VoltShaderStormWind
            | VoltShaderSunShading
            | VoltShaderFoliageGlow
            | VoltShaderTorchStyle
            | VoltShaderRainWetness
            | VoltShaderWaterRipples
            | VoltShaderWaterGlint
            | VoltShaderClearWater
            | VoltShaderUnderwaterRefract
            | VoltShaderCustomSky
            | VoltShaderSunHalo
            | VoltShaderAurora
            | VoltShaderDepthHaze
            | VoltShaderTonemap
            | VoltShaderBloom
            | VoltShaderSunRays
            | VoltShaderVignette
            | MergeDropped
            // Volt Feel knobs and the V badge have no master switch of their
            // own: they act on whatever they control, on or off.
            | MotionBlurStrength
            | MotionBlurAlgorithm
            | MotionBlurProfile
            | MotionBlurRefreshScale
            | HitRegReadout
            | VoltBadgeShow
            | VoltBadgeSize
            | VoltBadgeOpacity => {
                return None;
            }
        })
    }
    /// What the row says in its hover tooltip.
    pub fn description(self) -> &'static str {
        match self {
            Item::Fullbright => "Show blocks and entities at full light, even in dark areas.",
            Item::DynamicLights => {
                "Torches and other light sources held, dropped or on fire light the blocks around them."
            }
            Item::OwnNameTag => {
                "Shows your name above your head in third person, as other players see it. Hidden when the server hides your team's names or you're invisible."
            }
            Item::AutoReconnect => {
                "Rejoins a server after a lost connection or a restart, never after a kick or ban."
            }
            Item::MouseTweaks => {
                "Right-drag places one per slot, left-drag gathers the held item, Shift + left-drag moves every slot."
            }
            Item::MouseTweaksWheel => {
                "Down sends one item of the slot to the other side, up brings one back."
            }
            Item::Sort => {
                "Sorts the inventory, chests, barrels, ender chests and shulker boxes in creative tab order, merging stacks."
            }
            Item::SortKey => {
                "Sorts the part under the cursor. Click, then press a key; Escape unbinds it."
            }
            Item::NoAi => {
                "Hides and turns off every AI feature in Volt: agent control, CLI automation and MCP servers."
            }
            Item::DiscordPresence => {
                "Shows Playing Volt on your Discord profile while Discord runs: menus, single player or multiplayer, the dimension and the time played. Never a world's name or a server's address."
            }
            Item::AgentControl => {
                "Your own AI agent can play Volt on this device only when enabled."
            }
            // Waypoints:
            Item::Waypoints => {
                "Master switch for Volt Waypoints (off by default). Renders 3D world markers, beacon beams, death pins and per-world/server saved locations."
            }
            Item::WaypointKey => {
                "Press in-game to drop a new waypoint at your current coordinates immediately. Escape unbinds."
            }
            Item::WaypointAutoDeath => {
                "Automatically drops a Crimson 'Last Death' waypoint whenever you die in singleplayer or multiplayer (keeps up to 3 recent deaths)."
            }
            Item::WaypointDimensionSync => {
                "Projects Overworld waypoints into the Nether at 1/8 X/Z scale (and Nether waypoints into the Overworld at 8x scale)."
            }
            Item::WaypointBeams => {
                "Draws vertical translucent beacon light columns at nearby active waypoints."
            }
            Item::WaypointLabels => "Shows floating diamond icons and nameplates in 3D space.",
            Item::WaypointDistance => {
                "Displays live distance in metres next to each waypoint label."
            }
            Item::WaypointCoords => {
                "Always shows [X, Y, Z] coordinates on waypoint badges (even when off, aiming directly at a marker reveals its coordinates)."
            }
            Item::WaypointEdgeArrows => {
                "Shows sleek coloured directional chevrons along the screen rim pointing toward off-screen waypoints."
            }
            Item::WaypointOnMinimap => {
                "Pins active waypoints onto the Volt Minimap and clamps distant markers onto the map border."
            }
            Item::WaypointScale => "Adjusts HUD marker and nameplate size (75%, 100% or 125%).",
            Item::WaypointMaxDistance => {
                "Hides in-world waypoint markers beyond the chosen distance (Unlimited, 256m, 512m, 1024m or 2048m)."
            }
            Item::WaypointHudButton => {
                "Adds a compact [+WP] quick-pin button on the touch/in-game HUD for one-tap waypoint creation on mobile."
            }
            Item::WaypointNewColor => {
                "Selects the colour preset assigned to newly created waypoints."
            }
            // Minimap:
            Item::Minimap => {
                "Master switch for Volt's minimal, feature-rich live world minimap (off by default)."
            }
            Item::MinimapCorner => {
                "Screen corner where the minimap and its info pills dock, automatically avoiding status effects."
            }
            Item::MinimapSize => {
                "Minimap side length in GUI pixels (Small 64, Medium 96, Large 128, XL 160)."
            }
            Item::MinimapShape => {
                "Switches between a crisp square minimap and a circular compass minimap."
            }
            Item::MinimapZoom => {
                "Map scale in blocks per pixel (0.5x zoomed-in detail up to 4x wide-area overview)."
            }
            Item::MinimapRotate => {
                "North Up keeps north at the top; Rotate turns the map and N/E/S/W compass ring with your look direction."
            }
            Item::MinimapFrameStyle => {
                "Chooses between Volt Crimson, Classic Dark and ultra-clean Minimal border bezels."
            }
            Item::MinimapOpacity => {
                "Controls minimap terrain translucency (50%, 75%, 90% or 100%)."
            }
            Item::MinimapTerrain => {
                "Auto switches to a cave slice when underground; Surface always shows top sky-lit blocks; Cave always slices near head height."
            }
            Item::MinimapChunkGrid => {
                "Overlays subtle 16x16 chunk boundary lines across the minimap."
            }
            Item::MinimapEntityRadar => {
                "Plots live dots for nearby Players (cyan), Hostile mobs (red), Passive mobs (green) and Dropped items (gold)."
            }
            Item::MinimapCoords => {
                "Shows a compact X, Y, Z coordinate readout pill beneath the minimap."
            }
            Item::MinimapBiome => {
                "Shows your cardinal heading and current biome beneath the minimap."
            }
            Item::MinimapTime => {
                "Shows the current in-game Day number and 24-hour clock beneath the minimap."
            }
            Item::MinimapZoomKey => {
                "Press in-game to cycle minimap zoom levels on the fly. Escape unbinds."
            }
            // Volt Boost:
            Item::VoltPreset => {
                "Applies a curated one-tap Volt Boost profile (OFF, Balanced, Competitive PvP, Ultra FPS, Battery Saver or Low-RAM Rescue). Performance profiles also arm the Mod Lag Shield, pausing cosmetic mods' per-frame work."
            }
            Item::VoltAutoOptimize => {
                "Inspects your device's CPU core count, 32/64-bit ABI and system RAM to automatically configure the optimal Volt Boost profile."
            }
            Item::VoltPurgeRam => {
                "Immediately compacts transient caches, particle buffers and unused OS heap pages to reclaim resident RAM."
            }
            Item::VoltPerfHud => {
                "Shows a sleek crimson telemetry overlay with live FPS, 1% lows, frame pacing, active entities, chunks and resident RAM."
            }
            Item::VoltPerfHudCorner => {
                "Screen corner where the live Volt Boost performance HUD docks."
            }
            Item::VoltCullLeaves => {
                "Skips hidden interior leaf-to-leaf faces inside dense jungles and forests while keeping outer tree canopies crisp."
            }
            Item::VoltFrustumMesh => {
                "Prioritizes chunk GPU uploads and meshing inside your camera view cone first so turning never reveals blank terrain."
            }
            Item::VoltCaveSkyCull => {
                "Skips sky dome, celestial bodies and cloud rendering passes when enclosed deep underground with zero sky light."
            }
            Item::VoltChunkUploadCap => {
                "Caps chunk mesh GPU uploads per frame (Auto, 4, 8, 16 or 32) to eliminate camera-turn frame spikes on mobile GPUs."
            }
            Item::VoltFastWeather => {
                "Reduces rain and snow column overdraw radius so heavy storms stay smooth on tile-based mobile GPUs."
            }
            Item::VoltDistantLod => {
                "Shifts outer render-distance rings into Volt's low-cost distant LOD band so wide horizons use a fraction of RAM and triangles."
            }
            Item::VoltEntityCap => {
                "Renders nearest entities first and caps distant crowd rendering so mob farms and busy hubs never tank FPS."
            }
            Item::VoltItemCap => {
                "Caps rendered ground item stacks and trims distant item drops after big explosions or farm harvests."
            }
            Item::VoltBlockEntityCap => {
                "Occludes chests, signs, skulls, banners and shulkers behind solid walls and caps simultaneous block-entity draws."
            }
            Item::FrameMobs => {
                "Renders mobs and other creatures. Off hides every mob; they still exist and can still hurt you."
            }
            Item::FrameMobsDistance => {
                "Farthest distance a mob still draws at. Unlimited keeps vanilla range."
            }
            Item::FramePlayers => {
                "Renders other players. Off hides them visually only - they are still there."
            }
            Item::FramePlayersDistance => {
                "Farthest distance another player still draws at. Unlimited keeps vanilla range."
            }
            Item::FrameDropped => {
                "Renders dropped item stacks on the ground. Off hides them; you can still pick them up."
            }
            Item::FrameDroppedDistance => {
                "Farthest distance a dropped item still draws at. Unlimited keeps vanilla range."
            }
            Item::MergeDropped => {
                "Pulls identical drops three blocks together instead of vanilla's half block, so a floor of separate drops becomes a few full stacks of 64. Same rules as vanilla: same item, same contents, same owner."
            }
            Item::FrameBlockEntities => {
                "Renders chests, signs, banners, skulls, beds and other block entities. Off hides their models."
            }
            Item::FrameBlockEntitiesDistance => {
                "Farthest distance a block entity still draws at. Unlimited keeps vanilla range."
            }
            Item::FrameParticles => {
                "Renders particles (smoke, crits, potion swirls). Off hides all of them."
            }
            Item::FrameParticlesDistance => {
                "Farthest distance a particle still draws at. Combines with the Volt Boost particle budget; the tighter limit wins."
            }
            Item::VoltCullSignText => {
                "Skips expensive glyph layout on signs and floating holograms beyond 16 blocks while keeping the sign model visible."
            }
            Item::VoltFastShadows => {
                "Limits entity contact shadows to nearby 16m targets or turns them off completely."
            }
            Item::VoltDistantMobThrottle => {
                "Simplifies distant entity feature overlays and pose work beyond 24 blocks."
            }
            Item::VoltBlockTickRange => {
                "Limits random block ticks (crop growth, fire spread, leaf decay) to chunks near you, so 10,000 far-away crops stop costing CPU. Vanilla keeps full-range ticking."
            }
            Item::VoltEntityTickRange => {
                "Limits mob and dropped-item ticking to chunks near you; far farms and crowds pause until you come back. Vanilla keeps full-range ticking."
            }
            Item::VoltHubLagShield => {
                "Automatically trims distant crowd armor stands, pets and players beyond 16m whenever more than 24 entities pack into one area."
            }
            Item::VoltModLagShield => {
                "Rests cosmetic-only mods (ambient particles, 3D skin layers, eating/item animations, chat heads) so their CPU work stops; their settings stay saved. On in every performance preset."
            }
            Item::VoltParticleBudget => {
                "Caps active particles (16K Vanilla, 4,096, 2,048, 512 or OFF) and culls tiny distant particles."
            }
            Item::VoltChaosShield => {
                "Clamps TNT/crystal explosion debris, rapid Efficiency V block-break spray and crowded firework bursts."
            }
            Item::VoltAnimThrottle => {
                "Steps animated lava, water, fire and portal atlas uploads at 10 Hz instead of 20 Hz to halve GPU texture-copy bandwidth."
            }
            Item::VoltGlintMode => {
                "Simplifies enchantment glint shaders to held/nearby items only or disables glint overdraw completely."
            }
            Item::VoltAutoDrs => {
                "Dynamically adjusts 3D render scale to hold 60 or 120 FPS during heavy scenes while keeping UI and crosshair 100% native sharp."
            }
            Item::VoltDynamicFps => {
                "Automatically drops frame rate to 30 or 15 FPS while paused, in menus or AFK to save battery and cool down the SoC."
            }
            Item::VoltMenuBg => {
                "Replaces multi-pass menu Kawase blur with an instant zero-GPU crimson-dark backdrop."
            }
            Item::VoltThermalGuard => {
                "Detects sustained mobile thermal frame-time spikes and smoothly steps down render scale and particle load before stutter hits."
            }
            Item::VoltReflex => {
                "Minimizes render-ahead queue latency and paces touch camera sampling right before frame submission."
            }
            Item::VoltThreadBoost => {
                "Boosts render/audio threads onto prime big.LITTLE cores with 50us timer slack and coalesces background chunk workers."
            }
            Item::VoltPrewarm => {
                "Pre-warms gameplay caches and graphics pipelines during startup so entering a world has zero first-frame shader hitches."
            }
            Item::VoltAudioCap => {
                "Caps simultaneous sound mixer bursts per tick so mob farms, redstone machines and TNT chains never crackle or stall."
            }
            Item::VoltMemorySaver => {
                "Aggressively shrinks transient buffers, recycles unloaded chunk capacity and returns freed pages to Android immediately."
            }
            Item::VoltKeepAwake => {
                "Keeps the mobile display awake during asset downloads, world generation and active sessions."
            }
            Item::VoltActiveAnimCull => {
                "Skips GPU compute and mip-blending for animated block sprites that are not present in any resident chunk."
            }
            Item::VoltLookaheadStream => {
                "Prioritizes chunk generation, lighting and meshing ahead of your movement and camera direction."
            }
            Item::VoltFastTranslucency => {
                "Uses distance-adaptive hysteresis when re-sorting distant translucent water and glass sections."
            }
            Item::VoltParticleFrustum => {
                "Rejects off-screen and behind-camera particles before sprite lookup, lighting and billboard generation."
            }
            // Volt Shaders:
            Item::VoltShaderEnable => {
                "Master switch for built-in native WGSL Volt Shaders (off by default). When OFF, zero shader passes run and all customization controls stay hidden."
            }
            Item::VoltShaderProfile => {
                "Switches between Potato, Low, Medium, High, Ultra and Custom native WGSL shader profiles tuned for mobile TBDR GPUs."
            }
            Item::VoltShaderReset => {
                "Restores every Volt Shaders setting back to the active profile's defaults."
            }
            Item::VoltShaderWavePlants => {
                "Animates short grass, tall grass, ferns, flowers, crops and saplings with root-anchored vertex wind."
            }
            Item::VoltShaderWaveLeaves => {
                "Animates tree leaves, vines, hanging moss and kelp with seamless phase-coherent canopy sway."
            }
            Item::VoltShaderWaveWater => {
                "Adds gentle vertex surface motion to still water within 56 blocks at near-zero vertex ALU cost."
            }
            Item::VoltShaderStormWind => {
                "Intensifies vegetation wind speed and sway amplitude dynamically during rain and thunderstorms."
            }
            Item::VoltShaderSunShading => {
                "Applies directional sunlight and sky bounce shading across terrain faces without shadow-map overhead."
            }
            Item::VoltShaderFoliageGlow => {
                "Adds warm sunlit subsurface translucency when looking through leaves, grass and crops toward the sun."
            }
            Item::VoltShaderTorchStyle => {
                "Selects block-light colour temperature for torches, lanterns and campfires (Vanilla, Warm Amber, Cozy Gold or Soul Cool)."
            }
            Item::VoltShaderRainWetness => {
                "Adds sky-exposed wet surface sheen and specular sky reflection on terrain blocks while raining."
            }
            Item::VoltShaderWaterRipples => {
                "Computes dual-wave procedural surface ripples on water with zero extra texture fetches."
            }
            Item::VoltShaderWaterGlint => {
                "Renders crisp sun and moon specular highlights dancing across rippled water surfaces."
            }
            Item::VoltShaderClearWater => {
                "Clarifies shallow water alpha and deepens turquoise-to-abyss absorption."
            }
            Item::VoltShaderUnderwaterRefract => {
                "Applies subtle screen-space underwater wave refraction when the camera is submerged."
            }
            Item::VoltShaderCustomSky => {
                "Replaces the sky dome with a smooth zenith-to-horizon Rayleigh and Mie atmospheric gradient."
            }
            Item::VoltShaderSunHalo => {
                "Adds soft golden sun and cool silver moon atmospheric corona glow."
            }
            Item::VoltShaderAurora => {
                "Renders procedural northern lights ribbons across clear night skies (OFF, Subtle, Medium or Vibrant)."
            }
            Item::VoltShaderDepthHaze => {
                "Blends distant terrain into sun-tinted atmospheric perspective haze (OFF, Subtle or Lush)."
            }
            Item::VoltShaderTonemap => {
                "Selects the HDR-to-SDR tonemapping curve (OFF, Filmic ACES, Crisp Neutral or Lush Cinema)."
            }
            Item::VoltShaderBloom => {
                "Adds soft single-pass emissive and sky bloom with zero intermediate render targets (OFF, Low 4-tap or High 8-tap)."
            }
            Item::VoltShaderSunRays => {
                "Casts lightweight depth-occluded crepuscular sun shafts when looking near the sun."
            }
            Item::VoltShaderVignette => {
                "Applies a gentle cinematic edge darkening around the frame (OFF, Subtle or Strong)."
            }
            Item::MotionBlurStrength => {
                "How far the world smears while you turn. 1 is a whisper, 10 is a hard whip; nothing blurs while you stand still."
            }
            Item::MotionBlurAlgorithm => {
                "Which Natural Motion Blur algorithm runs: velocity taps, frame blending, both, or one of the two accumulation blends."
            }
            Item::MotionBlurProfile => {
                "Uniform counts every tap the same; weighted uses the Blackman-sinc window, which trails the smear more softly."
            }
            Item::MotionBlurRefreshScale => {
                "Scales the smear by how long the frame took, so a slow phone smears like a fast one."
            }
            Item::HitRegReadout => {
                "Prints how many milliseconds passed between your click and the hit landing, under the marker."
            }
            Item::VoltBadgeShow => {
                "The floating Volt logo over the game. Hold it for its size, opacity and off switch."
            }
            Item::VoltBadgeSize => {
                "Side of the floating V badge. Holding the badge changes the same value."
            }
            Item::VoltBadgeOpacity => {
                "How solid the floating V badge looks. Holding the badge changes the same value."
            }
        }
    }
    /// The frame-time cost the main switch of an extra shows.
    pub fn cost(self) -> Option<crate::graphics_style::Cost> {
        use crate::graphics_style::Cost;
        match self {
            Item::Fullbright => Some(Cost::None),
            Item::DynamicLights => Some(Cost::Low),
            Item::OwnNameTag
            | Item::AutoReconnect
            | Item::MouseTweaks
            | Item::Sort
            | Item::Waypoints => Some(Cost::None),
            Item::Minimap => Some(Cost::Low),
            _ => None,
        }
    }
    /// On/off items and their value.
    pub fn switch(self, e: &Extras) -> Option<bool> {
        Some(match self {
            Item::Fullbright => e.fullbright,
            Item::DynamicLights => e.dynamic_lights,
            Item::OwnNameTag => e.own_name_tag,
            Item::AutoReconnect => e.auto_reconnect,
            Item::MouseTweaks => e.mouse_tweaks,
            Item::MouseTweaksWheel => e.mouse_tweaks_wheel,
            Item::Sort => e.sort,
            Item::NoAi => e.no_ai,
            Item::AgentControl => e.agent_control,
            Item::DiscordPresence => e.discord_presence,
            // Waypoints:
            Item::Waypoints => e.waypoints,
            Item::WaypointAutoDeath => e.waypoint_auto_death,
            Item::WaypointDimensionSync => e.waypoint_dimension_sync,
            Item::WaypointBeams => e.waypoint_beams,
            Item::WaypointLabels => e.waypoint_labels,
            Item::WaypointDistance => e.waypoint_distance,
            Item::WaypointCoords => e.waypoint_coords,
            Item::WaypointEdgeArrows => e.waypoint_edge_arrows,
            Item::WaypointOnMinimap => e.waypoint_on_minimap,
            Item::WaypointHudButton => e.waypoint_hud_button,
            // Minimap:
            Item::Minimap => e.minimap,
            Item::MinimapChunkGrid => e.minimap_chunk_grid,
            Item::MinimapCoords => e.minimap_coords,
            Item::MinimapBiome => e.minimap_biome,
            Item::MinimapTime => e.minimap_time,
            // Volt Boost switches:
            Item::FrameMobs => e.frame_mobs,
            Item::FramePlayers => e.frame_players,
            Item::FrameDropped => e.frame_dropped,
            Item::MergeDropped => e.merge_dropped,
            Item::FrameBlockEntities => e.frame_block_entities,
            Item::FrameParticles => e.frame_particles,
            Item::VoltCullLeaves => e.cull_leaves,
            Item::VoltFrustumMesh => e.frustum_priority_mesh,
            Item::VoltCaveSkyCull => e.cave_sky_cull,
            Item::VoltFastWeather => e.fast_weather,
            Item::VoltDistantLod => e.distant_lod_boost,
            Item::VoltCullSignText => e.cull_sign_text,
            Item::VoltDistantMobThrottle => e.distant_mob_throttle,
            Item::VoltHubLagShield => e.hub_lag_shield,
            Item::VoltModLagShield => e.mod_lag_shield,
            Item::VoltChaosShield => e.chaos_particle_shield,
            Item::VoltAnimThrottle => e.anim_throttle,
            Item::VoltThermalGuard => e.thermal_guard,
            Item::VoltReflex => e.volt_reflex,
            Item::VoltThreadBoost => e.thread_boost,
            Item::VoltPrewarm => e.prewarm_pipelines,
            Item::VoltMemorySaver => e.memory_saver,
            Item::VoltKeepAwake => e.keep_screen_awake,
            Item::VoltActiveAnimCull => e.active_anim_cull,
            Item::VoltLookaheadStream => e.lookahead_stream,
            Item::VoltFastTranslucency => e.fast_translucency,
            Item::VoltParticleFrustum => e.particle_frustum_cull,
            // Volt Shaders switches:
            Item::VoltShaderEnable => e.volt_shaders.enabled,
            Item::VoltShaderWavePlants => e.volt_shaders.waving_plants,
            Item::VoltShaderWaveLeaves => e.volt_shaders.waving_leaves,
            Item::VoltShaderWaveWater => e.volt_shaders.waving_water,
            Item::VoltShaderStormWind => e.volt_shaders.storm_wind,
            Item::VoltShaderSunShading => e.volt_shaders.sun_shading,
            Item::VoltShaderFoliageGlow => e.volt_shaders.foliage_subsurface,
            Item::VoltShaderRainWetness => e.volt_shaders.rain_wetness,
            Item::VoltShaderWaterRipples => e.volt_shaders.water_ripples,
            Item::VoltShaderWaterGlint => e.volt_shaders.water_glint,
            Item::VoltShaderClearWater => e.volt_shaders.clear_water,
            Item::VoltShaderUnderwaterRefract => e.volt_shaders.underwater_refraction,
            Item::VoltShaderCustomSky => e.volt_shaders.custom_sky,
            Item::VoltShaderSunHalo => e.volt_shaders.sun_halo,
            Item::VoltShaderSunRays => e.volt_shaders.sun_rays,
            Item::HitRegReadout => e.hitreg_readout,
            Item::VoltBadgeShow => !e.volt_badge_hidden,
            _ => return None,
        })
    }
    /// Formatted value shown on the option button.
    pub fn value(self, e: &Extras) -> String {
        match self {
            Item::MotionBlurStrength => format!("{}/10", e.motion_blur_strength.clamp(1, 10)),
            Item::MotionBlurAlgorithm => {
                crate::motion_blur::Algorithm::from_index(e.motion_blur_algorithm)
                    .label()
                    .into()
            }
            Item::MotionBlurProfile => {
                crate::motion_blur::Profile::from_index(e.motion_blur_profile)
                    .label()
                    .into()
            }
            Item::VoltBadgeSize => format!("{} px", e.volt_badge_size),
            Item::VoltBadgeOpacity => format!("{}%", e.volt_badge_opacity),
            Item::SortKey => crate::keybinds::display_name(&e.sort_key).plain(),
            Item::WaypointKey => crate::keybinds::display_name(&e.waypoint_key).plain(),
            Item::MinimapZoomKey => crate::keybinds::display_name(&e.minimap_zoom_key).plain(),
            Item::WaypointScale => format!("{}%", e.waypoint_scale),
            Item::WaypointMaxDistance => {
                if e.waypoint_max_distance == 0 {
                    "Unlimited".into()
                } else {
                    format!("{}m", e.waypoint_max_distance)
                }
            }
            Item::WaypointNewColor => e.waypoint_new_color.label().into(),
            Item::MinimapCorner => e.minimap_corner.label().into(),
            Item::MinimapSize => MINIMAP_SIZES
                .iter()
                .find(|s| s.0 == e.minimap_size)
                .map_or("Medium", |s| s.1)
                .into(),
            Item::MinimapShape => if e.minimap_round { "Round" } else { "Square" }.into(),
            Item::MinimapZoom => format!("{}x", e.minimap_zoom),
            Item::MinimapRotate => if e.minimap_rotate {
                "Rotate"
            } else {
                "North Up"
            }
            .into(),
            Item::MinimapFrameStyle => e.minimap_frame.label().into(),
            Item::MinimapOpacity => format!("{}%", e.minimap_opacity),
            Item::MinimapTerrain => e.minimap_terrain_mode.label().into(),
            Item::MinimapEntityRadar => e.minimap_entities.label().into(),
            // Volt Boost values:
            Item::VoltPreset => e.volt_preset.label().into(),
            Item::VoltAutoOptimize => {
                let n = e.active_volt_optimizations();
                if n == 0 {
                    "Tap to Tune".into()
                } else {
                    format!("{n} Active")
                }
            }
            Item::VoltPurgeRam => {
                if let Some(mib) = horizon_threads::resident_ram_mib() {
                    format!("{mib} MiB -> Purge")
                } else {
                    "Purge Now".into()
                }
            }
            Item::VoltPerfHud => match e.perf_hud {
                PerfHudMode::Off => "Off".into(),
                PerfHudMode::Compact => "Compact".into(),
                PerfHudMode::Full => "Full Graph".into(),
            },
            Item::VoltPerfHudCorner => e.perf_hud_corner.label().into(),
            Item::VoltChunkUploadCap => e.chunk_upload_cap.label().into(),
            Item::VoltBlockTickRange => e.block_tick_range.label().into(),
            Item::VoltEntityTickRange => e.entity_tick_range.label().into(),
            Item::VoltEntityCap => e.entity_cap.label().into(),
            Item::VoltItemCap => e.item_render_cap.label().into(),
            Item::VoltBlockEntityCap => e.block_entity_cap.label().into(),
            Item::FrameMobsDistance => e.frame_mobs_distance.label().into(),
            Item::FramePlayersDistance => e.frame_players_distance.label().into(),
            Item::FrameDroppedDistance => e.frame_dropped_distance.label().into(),
            Item::FrameBlockEntitiesDistance => e.frame_block_entities_distance.label().into(),
            Item::FrameParticlesDistance => e.frame_particles_distance.label().into(),
            Item::VoltFastShadows => match e.fast_shadows {
                FastShadowMode::Vanilla => "Vanilla".into(),
                FastShadowMode::Nearby16 => "Nearby 16m".into(),
                FastShadowMode::Off => "Off".into(),
            },
            Item::VoltParticleBudget => e.particle_budget.label().into(),
            Item::VoltGlintMode => match e.glint_mode {
                GlintTrimMode::Full => "Full".into(),
                GlintTrimMode::NearbyOnly => "Nearby Only".into(),
                GlintTrimMode::Off => "Off".into(),
            },
            Item::VoltAutoDrs => e.auto_drs.label().into(),
            Item::VoltDynamicFps => e.dynamic_fps.label().into(),
            Item::VoltMenuBg => match e.menu_bg_mode {
                MenuBgMode::PanoramaBlur => "Blur".into(),
                MenuBgMode::FastDark => "Fast Dark".into(),
            },
            Item::VoltAudioCap => e.audio_voice_cap.label().into(),
            // Volt Shaders values:
            Item::VoltShaderEnable => if e.volt_shaders.enabled { "ON" } else { "OFF" }.into(),
            Item::VoltShaderProfile => e.volt_shaders.profile.label().into(),
            Item::VoltShaderReset => "Restore".into(),
            Item::VoltShaderTorchStyle => e.volt_shaders.torch_style.label().into(),
            Item::VoltShaderAurora => e.volt_shaders.aurora.label().into(),
            Item::VoltShaderDepthHaze => e.volt_shaders.depth_haze.label().into(),
            Item::VoltShaderTonemap => e.volt_shaders.tonemap.label().into(),
            Item::VoltShaderBloom => e.volt_shaders.bloom.label().into(),
            Item::VoltShaderVignette => e.volt_shaders.vignette.label().into(),
            other => match other.switch(e) {
                Some(true) => "On".into(),
                _ => "Off".into(),
            },
        }
    }
    /// Advances or reverses (`back`) this item's setting.
    pub fn cycle(self, e: &mut Extras, back: bool) {
        fn step<T: Copy + PartialEq>(slice: &[T], cur: T, back: bool) -> T {
            let idx = slice.iter().position(|&v| v == cur).unwrap_or(0);
            slice[if back {
                (idx + slice.len() - 1) % slice.len()
            } else {
                (idx + 1) % slice.len()
            }]
        }
        match self {
            Item::Fullbright => e.fullbright = !e.fullbright,
            Item::DynamicLights => e.dynamic_lights = !e.dynamic_lights,
            Item::OwnNameTag => e.own_name_tag = !e.own_name_tag,
            Item::AutoReconnect => e.auto_reconnect = !e.auto_reconnect,
            Item::MouseTweaks => e.mouse_tweaks = !e.mouse_tweaks,
            Item::MouseTweaksWheel => e.mouse_tweaks_wheel = !e.mouse_tweaks_wheel,
            Item::MotionBlurStrength => {
                let i = e.motion_blur_strength.clamp(1, 10);
                e.motion_blur_strength = if back {
                    if i <= 1 { 10 } else { i - 1 }
                } else {
                    if i >= 10 { 1 } else { i + 1 }
                };
            }
            Item::MotionBlurAlgorithm => {
                let current = crate::motion_blur::Algorithm::from_index(e.motion_blur_algorithm);
                let next = step(&crate::motion_blur::Algorithm::ALL, current, back);
                e.motion_blur_algorithm = next.index();
            }
            Item::MotionBlurProfile => {
                let current = crate::motion_blur::Profile::from_index(e.motion_blur_profile);
                let next = step(&crate::motion_blur::Profile::ALL, current, back);
                e.motion_blur_profile = next.index();
            }
            Item::MotionBlurRefreshScale => {
                e.motion_blur_refresh_scale = !e.motion_blur_refresh_scale
            }
            Item::HitRegReadout => e.hitreg_readout = !e.hitreg_readout,
            Item::VoltBadgeShow => e.volt_badge_hidden = !e.volt_badge_hidden,
            Item::VoltBadgeSize => {
                let list = VOLT_BADGE_SIZES;
                let idx = list
                    .iter()
                    .position(|&v| v == e.volt_badge_size)
                    .unwrap_or(1);
                let next = if back {
                    (idx + list.len() - 1) % list.len()
                } else {
                    (idx + 1) % list.len()
                };
                e.volt_badge_size = list[next];
            }
            Item::VoltBadgeOpacity => {
                let list = VOLT_BADGE_OPACITIES;
                let idx = list
                    .iter()
                    .position(|&v| v == e.volt_badge_opacity)
                    .unwrap_or(list.len() - 1);
                let next = if back {
                    (idx + list.len() - 1) % list.len()
                } else {
                    (idx + 1) % list.len()
                };
                e.volt_badge_opacity = list[next];
            }
            Item::Sort => e.sort = !e.sort,
            Item::NoAi => e.no_ai = !e.no_ai,
            Item::AgentControl => e.agent_control = !e.agent_control,
            Item::DiscordPresence => e.discord_presence = !e.discord_presence,
            // Waypoints:
            Item::Waypoints => e.waypoints = !e.waypoints,
            Item::WaypointAutoDeath => e.waypoint_auto_death = !e.waypoint_auto_death,
            Item::WaypointDimensionSync => e.waypoint_dimension_sync = !e.waypoint_dimension_sync,
            Item::WaypointBeams => e.waypoint_beams = !e.waypoint_beams,
            Item::WaypointLabels => e.waypoint_labels = !e.waypoint_labels,
            Item::WaypointDistance => e.waypoint_distance = !e.waypoint_distance,
            Item::WaypointCoords => e.waypoint_coords = !e.waypoint_coords,
            Item::WaypointEdgeArrows => e.waypoint_edge_arrows = !e.waypoint_edge_arrows,
            Item::WaypointOnMinimap => e.waypoint_on_minimap = !e.waypoint_on_minimap,
            Item::WaypointHudButton => e.waypoint_hud_button = !e.waypoint_hud_button,
            Item::WaypointScale => {
                e.waypoint_scale = step(&WAYPOINT_SCALES, e.waypoint_scale, back)
            }
            Item::WaypointMaxDistance => {
                e.waypoint_max_distance = step(&WAYPOINT_DISTANCES, e.waypoint_max_distance, back)
            }
            Item::WaypointNewColor => e.waypoint_new_color = e.waypoint_new_color.cycle(back),
            // Minimap:
            Item::Minimap => e.minimap = !e.minimap,
            Item::MinimapCorner => e.minimap_corner = e.minimap_corner.cycle(back),
            Item::MinimapSize => {
                let sizes: [u8; 4] = MINIMAP_SIZES.map(|s| s.0);
                e.minimap_size = step(&sizes, e.minimap_size, back);
            }
            Item::MinimapShape => e.minimap_round = !e.minimap_round,
            Item::MinimapZoom => e.minimap_zoom = step(&MINIMAP_ZOOMS, e.minimap_zoom, back),
            Item::MinimapRotate => e.minimap_rotate = !e.minimap_rotate,
            Item::MinimapFrameStyle => e.minimap_frame = e.minimap_frame.cycle(back),
            Item::MinimapOpacity => {
                e.minimap_opacity = step(&MINIMAP_OPACITIES, e.minimap_opacity, back)
            }
            Item::MinimapTerrain => e.minimap_terrain_mode = e.minimap_terrain_mode.cycle(back),
            Item::MinimapChunkGrid => e.minimap_chunk_grid = !e.minimap_chunk_grid,
            Item::MinimapEntityRadar => e.minimap_entities = e.minimap_entities.cycle(back),
            Item::MinimapCoords => e.minimap_coords = !e.minimap_coords,
            Item::MinimapBiome => e.minimap_biome = !e.minimap_biome,
            Item::MinimapTime => e.minimap_time = !e.minimap_time,
            // Volt Boost cycles:
            Item::VoltPreset => {
                let next = step(&VoltBoostPreset::ALL, e.volt_preset, back);
                e.apply_volt_preset(next);
            }
            Item::VoltAutoOptimize => {
                e.auto_optimize_device();
            }
            Item::VoltPurgeRam => {
                e.purge_ram_requested = true;
                horizon_threads::release_free_memory();
            }
            Item::VoltPerfHud => e.perf_hud = step(&PerfHudMode::ALL, e.perf_hud, back),
            Item::VoltPerfHudCorner => e.perf_hud_corner = e.perf_hud_corner.cycle(back),
            Item::VoltCullLeaves => e.cull_leaves = !e.cull_leaves,
            Item::VoltFrustumMesh => e.frustum_priority_mesh = !e.frustum_priority_mesh,
            Item::VoltCaveSkyCull => e.cave_sky_cull = !e.cave_sky_cull,
            Item::VoltChunkUploadCap => {
                e.chunk_upload_cap = step(&ChunkUploadCap::ALL, e.chunk_upload_cap, back)
            }
            Item::VoltFastWeather => e.fast_weather = !e.fast_weather,
            Item::VoltDistantLod => e.distant_lod_boost = !e.distant_lod_boost,
            Item::VoltEntityCap => e.entity_cap = step(&EntityCap::ALL, e.entity_cap, back),
            Item::VoltItemCap => {
                e.item_render_cap = step(&ItemRenderCap::ALL, e.item_render_cap, back)
            }
            Item::VoltBlockEntityCap => {
                e.block_entity_cap = step(&BlockEntityCap::ALL, e.block_entity_cap, back)
            }
            Item::FrameMobs => e.frame_mobs = !e.frame_mobs,
            Item::FrameMobsDistance => {
                e.frame_mobs_distance = step(&FrameDistance::ALL, e.frame_mobs_distance, back)
            }
            Item::FramePlayers => e.frame_players = !e.frame_players,
            Item::FramePlayersDistance => {
                e.frame_players_distance = step(&FrameDistance::ALL, e.frame_players_distance, back)
            }
            Item::MergeDropped => e.merge_dropped = !e.merge_dropped,
            Item::FrameDropped => e.frame_dropped = !e.frame_dropped,
            Item::FrameDroppedDistance => {
                e.frame_dropped_distance = step(&FrameDistance::ALL, e.frame_dropped_distance, back)
            }
            Item::FrameBlockEntities => e.frame_block_entities = !e.frame_block_entities,
            Item::FrameBlockEntitiesDistance => {
                e.frame_block_entities_distance =
                    step(&FrameDistance::ALL, e.frame_block_entities_distance, back)
            }
            Item::FrameParticles => e.frame_particles = !e.frame_particles,
            Item::FrameParticlesDistance => {
                e.frame_particles_distance =
                    step(&FrameDistance::ALL, e.frame_particles_distance, back)
            }
            Item::VoltCullSignText => e.cull_sign_text = !e.cull_sign_text,
            Item::VoltFastShadows => {
                e.fast_shadows = step(&FastShadowMode::ALL, e.fast_shadows, back)
            }
            Item::VoltDistantMobThrottle => e.distant_mob_throttle = !e.distant_mob_throttle,
            Item::VoltBlockTickRange => {
                e.block_tick_range = step(&TickRange::ALL, e.block_tick_range, back)
            }
            Item::VoltEntityTickRange => {
                e.entity_tick_range = step(&TickRange::ALL, e.entity_tick_range, back)
            }
            Item::VoltHubLagShield => e.hub_lag_shield = !e.hub_lag_shield,
            Item::VoltModLagShield => e.mod_lag_shield = !e.mod_lag_shield,
            Item::VoltParticleBudget => {
                e.particle_budget = step(&ParticleBudget::ALL, e.particle_budget, back)
            }
            Item::VoltChaosShield => e.chaos_particle_shield = !e.chaos_particle_shield,
            Item::VoltAnimThrottle => e.anim_throttle = !e.anim_throttle,
            Item::VoltGlintMode => e.glint_mode = step(&GlintTrimMode::ALL, e.glint_mode, back),
            Item::VoltAutoDrs => e.auto_drs = step(&AutoDrsMode::ALL, e.auto_drs, back),
            Item::VoltDynamicFps => e.dynamic_fps = step(&DynamicIdleFps::ALL, e.dynamic_fps, back),
            Item::VoltMenuBg => e.menu_bg_mode = step(&MenuBgMode::ALL, e.menu_bg_mode, back),
            Item::VoltThermalGuard => e.thermal_guard = !e.thermal_guard,
            Item::VoltReflex => e.volt_reflex = !e.volt_reflex,
            Item::VoltThreadBoost => {
                e.thread_boost = !e.thread_boost;
                horizon_threads::set_thread_boost(e.thread_boost);
            }
            Item::VoltPrewarm => e.prewarm_pipelines = !e.prewarm_pipelines,
            Item::VoltAudioCap => {
                e.audio_voice_cap = step(&AudioVoiceCap::ALL, e.audio_voice_cap, back)
            }
            Item::VoltMemorySaver => e.memory_saver = !e.memory_saver,
            Item::VoltKeepAwake => e.keep_screen_awake = !e.keep_screen_awake,
            Item::VoltActiveAnimCull => e.active_anim_cull = !e.active_anim_cull,
            Item::VoltLookaheadStream => e.lookahead_stream = !e.lookahead_stream,
            Item::VoltFastTranslucency => e.fast_translucency = !e.fast_translucency,
            Item::VoltParticleFrustum => e.particle_frustum_cull = !e.particle_frustum_cull,
            // Volt Shaders cycles:
            Item::VoltShaderEnable => e.volt_shaders.enabled = !e.volt_shaders.enabled,
            Item::VoltShaderProfile => {
                use horizon_shader_api::volt_shaders::VoltShaderProfile;
                let presets = [
                    VoltShaderProfile::Potato,
                    VoltShaderProfile::Low,
                    VoltShaderProfile::Medium,
                    VoltShaderProfile::High,
                    VoltShaderProfile::Ultra,
                ];
                let next = match e.volt_shaders.profile {
                    VoltShaderProfile::Custom => {
                        if back {
                            VoltShaderProfile::Ultra
                        } else {
                            VoltShaderProfile::Potato
                        }
                    }
                    cur => step(&presets, cur, back),
                };
                e.volt_shaders.apply_profile(next);
            }
            Item::VoltShaderReset => {
                e.volt_shaders.reset_current_profile();
            }
            Item::VoltShaderWavePlants => {
                e.volt_shaders.waving_plants = !e.volt_shaders.waving_plants;
                e.volt_shaders.mark_custom();
            }
            Item::VoltShaderWaveLeaves => {
                e.volt_shaders.waving_leaves = !e.volt_shaders.waving_leaves;
                e.volt_shaders.mark_custom();
            }
            Item::VoltShaderWaveWater => {
                e.volt_shaders.waving_water = !e.volt_shaders.waving_water;
                e.volt_shaders.mark_custom();
            }
            Item::VoltShaderStormWind => {
                e.volt_shaders.storm_wind = !e.volt_shaders.storm_wind;
                e.volt_shaders.mark_custom();
            }
            Item::VoltShaderSunShading => {
                e.volt_shaders.sun_shading = !e.volt_shaders.sun_shading;
                e.volt_shaders.mark_custom();
            }
            Item::VoltShaderFoliageGlow => {
                e.volt_shaders.foliage_subsurface = !e.volt_shaders.foliage_subsurface;
                e.volt_shaders.mark_custom();
            }
            Item::VoltShaderTorchStyle => {
                e.volt_shaders.torch_style = step(
                    &horizon_shader_api::volt_shaders::TorchLightStyle::ALL,
                    e.volt_shaders.torch_style,
                    back,
                );
                e.volt_shaders.mark_custom();
            }
            Item::VoltShaderRainWetness => {
                e.volt_shaders.rain_wetness = !e.volt_shaders.rain_wetness;
                e.volt_shaders.mark_custom();
            }
            Item::VoltShaderWaterRipples => {
                e.volt_shaders.water_ripples = !e.volt_shaders.water_ripples;
                e.volt_shaders.mark_custom();
            }
            Item::VoltShaderWaterGlint => {
                e.volt_shaders.water_glint = !e.volt_shaders.water_glint;
                e.volt_shaders.mark_custom();
            }
            Item::VoltShaderClearWater => {
                e.volt_shaders.clear_water = !e.volt_shaders.clear_water;
                e.volt_shaders.mark_custom();
            }
            Item::VoltShaderUnderwaterRefract => {
                e.volt_shaders.underwater_refraction = !e.volt_shaders.underwater_refraction;
                e.volt_shaders.mark_custom();
            }
            Item::VoltShaderCustomSky => {
                e.volt_shaders.custom_sky = !e.volt_shaders.custom_sky;
                e.volt_shaders.mark_custom();
            }
            Item::VoltShaderSunHalo => {
                e.volt_shaders.sun_halo = !e.volt_shaders.sun_halo;
                e.volt_shaders.mark_custom();
            }
            Item::VoltShaderAurora => {
                e.volt_shaders.aurora = step(
                    &horizon_shader_api::volt_shaders::AuroraMode::ALL,
                    e.volt_shaders.aurora,
                    back,
                );
                e.volt_shaders.mark_custom();
            }
            Item::VoltShaderDepthHaze => {
                e.volt_shaders.depth_haze = step(
                    &horizon_shader_api::volt_shaders::DepthHazeMode::ALL,
                    e.volt_shaders.depth_haze,
                    back,
                );
                e.volt_shaders.mark_custom();
            }
            Item::VoltShaderTonemap => {
                e.volt_shaders.tonemap = step(
                    &horizon_shader_api::volt_shaders::TonemapMode::ALL,
                    e.volt_shaders.tonemap,
                    back,
                );
                e.volt_shaders.mark_custom();
            }
            Item::VoltShaderBloom => {
                e.volt_shaders.bloom = step(
                    &horizon_shader_api::volt_shaders::BloomMode::ALL,
                    e.volt_shaders.bloom,
                    back,
                );
                e.volt_shaders.mark_custom();
            }
            Item::VoltShaderSunRays => {
                e.volt_shaders.sun_rays = !e.volt_shaders.sun_rays;
                e.volt_shaders.mark_custom();
            }
            Item::VoltShaderVignette => {
                e.volt_shaders.vignette = step(
                    &horizon_shader_api::volt_shaders::VignetteMode::ALL,
                    e.volt_shaders.vignette,
                    back,
                );
                e.volt_shaders.mark_custom();
            }
            Item::SortKey | Item::WaypointKey | Item::MinimapZoomKey => {}
        }
    }
    /// The key name the options screen waits on for a key item.
    pub fn key_name(self) -> Option<&'static str> {
        match self {
            Item::SortKey => Some(SORT_KEY),
            Item::WaypointKey => Some(WAYPOINT_KEY),
            Item::MinimapZoomKey => Some(MINIMAP_ZOOM_KEY),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn voice_settings_default_unbound_and_round_trip() {
        let mut e = Extras::default();
        assert!(!e.voice.enabled);
        assert_eq!(e.voice.menu_key, "key.keyboard.unknown");
        e.voice.enabled = true;
        assert!(e.voice.hud_icon);
        e.voice.hud_corner = Corner::BottomRight;
        e.voice.hud_icon = false;
        assert!(e.set_key(VOICE_MENU_KEY, "key.keyboard.v".into()));
        e.voice.mic_volume = VoiceConfig::next_volume(e.voice.mic_volume);
        let back = Extras::parse(&e.serialize());
        assert_eq!(back.voice, e.voice);
    }

    #[test]
    fn everything_is_off_by_default_and_round_trips() {
        let d = Extras::default();
        assert!(!d.fullbright && !d.dynamic_lights);
        assert!(!d.zoom && !d.fps && !d.keystrokes && !d.minimap && !d.auto_reconnect);
        assert!(!d.waypoints);
        assert!(!d.mouse_tweaks && !d.sort && !d.own_name_tag);
        assert!(d.discord_presence);
        assert_eq!(Extras::parse(""), d);
        assert_eq!(Extras::parse(&d.serialize()), d);
        let mut e = d.clone();
        Item::Fullbright.cycle(&mut e, false);
        assert_eq!(Item::Fullbright.switch(&e), Some(true));
        Item::DynamicLights.cycle(&mut e, false);
        assert_eq!(Item::DynamicLights.switch(&e), Some(true));
        Item::Waypoints.cycle(&mut e, false);
        Item::Minimap.cycle(&mut e, false);
        Item::MinimapSize.cycle(&mut e, false);
        Item::MinimapFrameStyle.cycle(&mut e, false);
        Item::MinimapTerrain.cycle(&mut e, false);
        Item::MinimapEntityRadar.cycle(&mut e, false);
        Item::WaypointScale.cycle(&mut e, false);
        Item::WaypointMaxDistance.cycle(&mut e, false);
        assert!(e.set_key(WAYPOINT_KEY, "key.keyboard.n".into()));
        assert!(e.set_key(MINIMAP_ZOOM_KEY, "key.keyboard.m".into()));
        // Frame items: everything renders at vanilla range by default.
        assert!(d.frame_mobs && d.frame_players && d.frame_dropped);
        assert!(d.frame_block_entities && d.frame_particles);
        assert_eq!(d.frame_mobs_distance, FrameDistance::Unlimited);
        Item::FrameMobs.cycle(&mut e, false);
        assert_eq!(Item::FrameMobs.switch(&e), Some(false));
        Item::FrameMobsDistance.cycle(&mut e, false);
        Item::FramePlayersDistance.cycle(&mut e, false);
        Item::FrameDropped.cycle(&mut e, false);
        Item::FrameDroppedDistance.cycle(&mut e, false);
        Item::FrameBlockEntitiesDistance.cycle(&mut e, false);
        Item::FrameParticles.cycle(&mut e, false);
        Item::FrameParticlesDistance.cycle(&mut e, false);
        assert_eq!(e.frame_mobs_distance, FrameDistance::D128);
        assert_eq!(Extras::parse(&e.serialize()), e);
    }

    #[test]
    fn bad_lines_keep_defaults() {
        let e = Extras::parse("zoom:maybe\nzoomLevel:99\nfpsCorner:middle\nzoomKey:z\nnoise");
        assert!(!e.zoom);
        assert_eq!(e.zoom_level, 10);
        assert_eq!(e.fps_corner, Corner::TopLeft);
        assert_eq!(e.zoom_key, "key.keyboard.z");
    }

    #[test]
    fn a_mods_zoom_eases_like_the_spyglass() {
        let mut camera = crate::camera::Camera::default();
        camera.tick(None, 1.0);
        for _ in 0..30 {
            camera.tick(None, 1.0);
        }
        let target = fov_target(1.0, 4.0);
        camera.tick(None, target);
        let first = camera.calculate_fov(1.0, 70, 1.0, None, Default::default(), false);
        assert!((first - 70.0 * 0.625).abs() < 1e-3, "{first}");
        for _ in 0..30 {
            camera.tick(None, target);
        }
        let settled = camera.calculate_fov(1.0, 70, 1.0, None, Default::default(), false);
        assert!((settled - 70.0 / 4.0).abs() < 1e-3, "{settled}");
        for _ in 0..30 {
            camera.tick(None, fov_target(1.0, 20.0));
        }
        let floor = camera.calculate_fov(1.0, 70, 1.0, None, Default::default(), false);
        assert!((floor - 7.0).abs() < 1e-3, "{floor}");
    }

    #[test]
    fn fps_counter_reports_rate_minimum_and_low() {
        let mut c = FpsCounter::default();
        let mut t = 0.0;
        for i in 0..200 {
            let ms = if i == 150 { 50.0 } else { 10.0 };
            t += f64::from(ms) / 1000.0;
            c.record(t, ms);
        }
        c.computed_at = f64::NEG_INFINITY;
        c.record(t + 0.01, 10.0);
        let r = c.reading();
        assert!((95..=101).contains(&r.fps), "{r:?}");
        assert_eq!(r.min, 20);
        assert_eq!(r.low, 100, "one frame in 200 is under the 1% mark");
        let mut c = FpsCounter::default();
        let mut t = 0.0;
        for i in 0..100 {
            let ms = if i % 25 == 0 { 40.0 } else { 10.0 };
            t += f64::from(ms) / 1000.0;
            c.record(t, ms);
        }
        c.computed_at = f64::NEG_INFINITY;
        c.record(t, 10.0);
        assert_eq!(c.reading().low, 25);
    }

    #[test]
    fn old_frames_leave_the_window() {
        let mut c = FpsCounter::default();
        c.record(0.0, 100.0);
        for i in 1..=700 {
            c.record(f64::from(i) / 100.0, 10.0);
        }
        assert_eq!(c.reading().min, 100, "the 100 ms frame is 7 s old");
    }

    #[test]
    fn cps_counts_the_last_second() {
        let mut cps = Cps::default();
        for i in 0..10 {
            cps.click(f64::from(i) * 0.1);
        }
        assert_eq!(cps.per_second(0.95), 10);
        assert_eq!(cps.per_second(1.25), 7);
        assert_eq!(cps.per_second(3.0), 0);
    }

    #[test]
    fn items_cycle_through_their_values() {
        let mut e = Extras::default();
        Item::Sort.cycle(&mut e, true);
        assert_eq!(Item::Sort.value(&e), "On");
        assert_eq!(
            Extras::parse("minimapSize:7\nminimapZoom:3").minimap_zoom,
            1.0
        );
        for rows_fn in [rows, waypoint_rows, minimap_rows, volt_boost_rows] {
            for item in rows_fn().into_iter().flatten() {
                assert!(!item.caption().is_empty() && !item.description().is_empty());
            }
        }
        for &item in VOLT_SHADER_ITEMS {
            assert!(!item.caption().is_empty() && !item.description().is_empty());
        }
        let mut vs = Extras::default();
        assert!(!vs.volt_shaders.enabled);
        assert_eq!(Item::VoltShaderEnable.value(&vs), "OFF");
        Item::VoltShaderEnable.cycle(&mut vs, false);
        assert!(vs.volt_shaders.enabled);
        assert_eq!(Item::VoltShaderEnable.value(&vs), "ON");
        Item::VoltShaderProfile.cycle(&mut vs, false);
        assert_eq!(
            vs.volt_shaders.profile,
            horizon_shader_api::volt_shaders::VoltShaderProfile::High
        );
        Item::VoltShaderWavePlants.cycle(&mut vs, false);
        assert_eq!(
            vs.volt_shaders.profile,
            horizon_shader_api::volt_shaders::VoltShaderProfile::Custom
        );
        assert_eq!(Extras::parse(&vs.serialize()), vs);
        let mut vb = Extras::default();
        assert_eq!(vb.active_volt_optimizations(), 0);
        for preset in VoltBoostPreset::ALL {
            vb.apply_volt_preset(preset);
            assert!(
                !vb.distant_lod_boost,
                "LOD must be off in preset {preset:?}"
            );
        }
        vb.auto_optimize_device();
        assert!(!vb.distant_lod_boost, "LOD must be off in auto-optimize");
        vb.perf_hud = PerfHudMode::Off;
        vb.apply_volt_preset(VoltBoostPreset::UltraFps);
        assert!(!vb.distant_lod_boost);
        assert!(vb.active_volt_optimizations() >= 15);
        assert_eq!(Extras::parse(&vb.serialize()), vb);
        vb.apply_volt_preset(VoltBoostPreset::Off);
        assert_eq!(vb, Extras::default());
    }
}
