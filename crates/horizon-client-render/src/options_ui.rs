//! The options screens: OptionsScreen, Video Settings, Music & Sounds,
//! Controls, Key Binds, Mouse Settings, Chat Settings, Accessibility,
//! Language and Resource Packs, laid out like vanilla's HeaderAndFooter /
//! OptionsList screens and drawn with the shared widgets.
use std::time::Instant;

pub use crate::settings::Opt;

use crate::{
    gamepad::{self, GlyphStyle},
    hud::{HudAtlas, HudBatch, rgba},
    keybinds::{self, CATEGORIES, KeyBinds, MAPPINGS},
    lang::{self, LanguageInfo},
    settings::{SOUND_SOURCES, Settings},
    text::{self, Style, Text},
    ui,
};

fn tr(key: &str) -> Text {
    Text::translate(key, &[])
}
fn generic(caption: &str, value: Text) -> Text {
    Text::translate("options.generic_value", &[tr(caption), value])
}
fn percent(caption: &str, value: f32) -> Text {
    Text::translate(
        "options.percent_value",
        &[
            tr(caption),
            Text::literal(((f64::from(value) * 100.0) as i32).to_string()),
        ],
    )
}
fn on_off(v: bool) -> Text {
    tr(if v { "options.on" } else { "options.off" })
}
fn chat_px(caption: &str, px: f32) -> Text {
    Text::translate(
        "options.pixel_value",
        &[tr(caption), Text::literal((px as i32).to_string())],
    )
}
pub(crate) enum Kind {
    /// Slider position 0..1.
    Slider(f32),
    Cycle,
}
/// `PlayerModelPart` keys, in vanilla's bit order (`modelPart_*` in options.txt).
const MODEL_PART_KEYS: [&str; 7] = [
    "modelPart_cape",
    "modelPart_jacket",
    "modelPart_left_sleeve",
    "modelPart_right_sleeve",
    "modelPart_left_pants_leg",
    "modelPart_right_pants_leg",
    "modelPart_hat",
];
/// The Accessibility Settings page:
/// `AccessibilityOptionsScreen.options`, with the Controls link inserted separately.
pub(crate) const ACCESSIBILITY_OPTIONS: &[Opt] = &[
    Opt::Narrator,
    #[cfg(target_os = "android")]
    Opt::TouchHorizontalMargin,
    #[cfg(target_os = "android")]
    Opt::TouchVerticalMargin,
    Opt::HighContrast,
    Opt::MenuBlur,
    Opt::TextBackgroundOpacity,
    Opt::TextBackground,
    Opt::ChatOpacity,
    Opt::ChatLineSpacing,
    Opt::ChatDelay,
    Opt::NotificationDisplayTime,
    Opt::ViewBobbing,
    Opt::DistortionEffects,
    Opt::FovEffects,
    Opt::DarknessPulsing,
    Opt::DamageTilt,
    Opt::GlintSpeed,
    Opt::GlintStrength,
    Opt::HideLightningFlashes,
    Opt::MonochromeLogo,
    Opt::PanoramaSpeed,
    Opt::HideSplashTexts,
    Opt::NarratorHotkey,
    Opt::RotateWithMinecarts,
    Opt::HighContrastBlockOutlines,
];

/// `ControlsScreen.options`: the controls added by Java Edition 26.3, in
/// their vanilla order. The macOS-only Control-click switch is omitted on
/// other platforms just as `InputQuirks.EMULATE_RIGHT_CLICK_WITH_CTRL_KEY`
/// does in Java.
pub(crate) fn vanilla_control_options() -> Vec<Opt> {
    if cfg!(target_os = "android") {
        return vec![Opt::ToggleCrouch, Opt::ToggleSprint, Opt::AutoJump];
    }
    let mut options = vec![
        Opt::ToggleCrouch,
        Opt::ToggleSprint,
        Opt::ToggleAttack,
        Opt::ToggleUse,
        Opt::AutoJump,
        Opt::SprintWindow,
        Opt::QuitShortcuts,
    ];
    if cfg!(target_os = "macos") {
        options.push(Opt::CtrlClickEmulatesRightClick);
    }
    options.push(Opt::OperatorItemsTab);
    options
}

/// `MouseSettingsScreen.options` in Java Edition 26.3, in vanilla order.
pub(crate) const MOUSE_OPTIONS: &[Opt] = &[
    Opt::Sensitivity,
    Opt::WheelSensitivity,
    Opt::DiscreteScroll,
    Opt::InvertX,
    Opt::InvertY,
    Opt::AllowCursorChanges,
];

/// The Mouse Settings page: everything about the on-screen mouse, in one
/// place. The speed sides are the virtual-mouse stick; size and opacity are the
/// ring drawn under the pointer.
#[cfg(target_os = "android")]
pub(crate) const MOUSE_SETTINGS_OPTIONS: &[Opt] = &[
    Opt::TouchMouseSensitivity,
    Opt::TouchSensitivityHorizontal,
    Opt::TouchSensitivityVertical,
    Opt::TouchPointerScale,
    Opt::TouchPointerOpacity,
    Opt::TouchPointerAccuracy,
    Opt::TouchPointerStyle,
    Opt::TouchButtonScale,
    Opt::TouchCrosshairGestures,
    Opt::TouchInteract,
];
#[cfg(not(target_os = "android"))]
pub(crate) const MOUSE_SETTINGS_OPTIONS: &[Opt] = &[Opt::Sensitivity, Opt::WheelSensitivity];

impl Opt {
    /// Keep controls visible while their underlying systems are still missing.
    pub(crate) fn available(self) -> bool {
        !matches!(
            self,
            Opt::Narrator
                | Opt::NarratorHotkey
                | Opt::ChatDelay
                // Stored, but there are no blocked players, signed chat or
                // chat drafts yet.
                | Opt::HideMatchedNames
                | Opt::OnlySecureChat
                | Opt::SaveChatDrafts
                | Opt::RotateWithMinecarts
                // Saved, but no Horizon system reads them yet: no Realms, no
                // friends list, no directional audio, no now-playing toast.
                | Opt::RealmsNotifications
                | Opt::InGameNotification
                | Opt::SharePresence
                | Opt::DirectionalAudio
                | Opt::MusicToast
                // Saved, but nothing in rendering reads them yet.
                | Opt::ChunkFade
                | Opt::ImprovedTransparency
                | Opt::ChunkBuilder
                // Saved, but the mouse doesn't read it yet.
                | Opt::CtrlClickEmulatesRightClick
        )
    }
    fn file_key(self) -> Option<&'static str> {
        Some(match self {
            Opt::Narrator => "narrator",
            Opt::TextBackground => "backgroundForChatOnly",
            Opt::ChatDelay => "chatDelay",
            Opt::HideMatchedNames => "hideMatchedNames",
            Opt::OnlySecureChat => "onlyShowSecureChat",
            Opt::SaveChatDrafts => "saveChatDrafts",
            Opt::DistortionEffects => "screenEffectScale",
            Opt::FovEffects => "fovEffectScale",
            Opt::DarknessPulsing => "darknessEffectScale",
            Opt::DamageTilt => "damageTiltStrength",
            Opt::GlintSpeed => "glintSpeed",
            Opt::GlintStrength => "glintStrength",
            Opt::HideLightningFlashes => "hideLightningFlashes",
            Opt::MonochromeLogo => "darkMojangStudiosBackground",
            Opt::PanoramaSpeed => "panoramaScrollSpeed",
            Opt::HideSplashTexts => "hideSplashTexts",
            Opt::NarratorHotkey => "narratorHotkey",
            Opt::RotateWithMinecarts => "rotateWithMinecart",
            Opt::HighContrastBlockOutlines => "highContrastBlockOutline",
            Opt::MusicFrequency => "musicFrequency",
            Opt::SoundDevice => "soundDevice",
            Opt::OperatorItemsTab => "operatorItemsTab",
            Opt::QuitShortcuts => "quitShortcuts",
            Opt::CtrlClickEmulatesRightClick => "ctrlClickEmulatesRightClick",
            Opt::ModelPart(i) => MODEL_PART_KEYS[i],
            Opt::AllowServerListing => "allowServerListing",
            Opt::RealmsNotifications => "realmsNotifications",
            Opt::InGameNotification => "inGameNotification",
            Opt::SharePresence => "sharePresence",
            Opt::DirectionalAudio => "directionalAudio",
            Opt::MusicToast => "musicToast",
            _ => return None,
        })
    }

    pub(crate) fn caption(self) -> &'static str {
        match self {
            Opt::TouchMode => "Control scheme",
            Opt::TouchCrosshairGestures => "Touch gestures",
            Opt::TouchMouseSensitivity => "Virtual mouse sensitivity",
            Opt::TouchPointerScale => "Cursor size",
            Opt::TouchPointerOpacity => "Cursor opacity",
            Opt::TouchPointerAccuracy => "Cursor accuracy",
            Opt::TouchPointerStyle => "Cursor style",
            Opt::TouchAnalog => "360-degree movement",
            Opt::TouchCircleSize => "Touch circle size",
            Opt::TouchAttackSide => "Attack indicator side",
            Opt::TouchHorizontalMargin => "HUD margins: left / right",
            Opt::TouchVerticalMargin => "HUD margins: top / bottom",
            Opt::TouchSensitivity => "Touch sensitivity",
            Opt::TouchSensitivityHorizontal => "Horizontal sensitivity",
            Opt::TouchSensitivityVertical => "Vertical sensitivity",
            Opt::TouchOffhand => "Swap hands button",
            Opt::TouchShield => "Raise shield with",
            Opt::TouchButtonScale => "Control button size",
            Opt::TouchInteract => "Interact button",
            Opt::TouchLeftHand => "Left handed",
            Opt::TouchSprintButton => "Sprint button",
            Opt::TouchSprintToggle => "Toggle sprint button",
            Opt::TouchInventoryControls => "Controls in inventory",
            Opt::AndroidGyroscope => "Gyroscope aiming",
            Opt::AndroidGyroSensitivity => "Gyroscope sensitivity",
            Opt::AndroidInputMode => "Input device",
            Opt::TouchSwapJumpSneak => "Swap jump / sneak",
            Opt::TouchAutoSprint => "Auto Sprint",
            Opt::TouchJoystick => "Movement joystick",
            Opt::Fov => "options.fov",
            Opt::RenderDistance => "options.renderDistance",
            Opt::SimulationDistance => "options.simulationDistance",
            Opt::Sensitivity => "options.sensitivity",
            Opt::WheelSensitivity => "options.mouseWheelSensitivity",
            Opt::InvertX => "options.invertMouseX",
            Opt::InvertY => "options.invertMouseY",
            Opt::DiscreteScroll => "options.discrete_mouse_scroll",
            Opt::AllowCursorChanges => "options.allowCursorChanges",
            Opt::Volume(_) => "soundCategory.master",
            Opt::SoundDevice => "options.audioDevice",
            Opt::GuiScale => "options.guiScale",
            Opt::DebugGuiScale => "F3 text scale",
            Opt::ViewBobbing => "options.viewBobbing",
            Opt::Gamma => "options.gamma",
            Opt::MaxFps => "options.framerateLimit",
            Opt::Vsync => "options.vsync",
            Opt::Fullscreen => "options.fullscreen",
            Opt::ExclusiveFullscreen => "options.exclusiveFullscreen",
            Opt::ExclusiveMode => "options.fullscreen.exclusive.mode",
            Opt::GraphicsBackend => "options.graphicsApi",
            Opt::TextureFiltering => "options.textureFiltering",
            Opt::MaxAnisotropy => "options.maxAnisotropy",
            Opt::SmoothLighting => "options.ao",
            Opt::Clouds => "options.renderClouds",
            Opt::CloudRange => "options.renderCloudsDistance",
            Opt::Particles => "options.particles",
            Opt::EntityDistance => "options.entityDistanceScaling",
            Opt::EntityShadows => "options.entityShadows",
            Opt::BiomeBlend => "options.biomeBlendRadius",
            Opt::Preset => "options.graphics.preset",
            Opt::Mipmaps => "options.mipmapLevels",
            Opt::WeatherRadius => "options.weatherRadius",
            Opt::ChunkFade => "options.chunkFade",
            Opt::Vignette => "options.vignette",
            Opt::Autosave => "options.autosaveIndicator",
            Opt::CutoutLeaves => "options.cutoutLeaves",
            Opt::ImprovedTransparency => "options.improvedTransparency",
            Opt::AttackIndicator => "options.attackIndicator",
            Opt::InactivityFps => "options.inactivityFpsLimit",
            Opt::ChunkBuilder => "options.prioritizeChunkUpdates",
            Opt::MenuBlur => "options.accessibility.menu_background_blurriness",
            Opt::ToggleCrouch => "key.sneak",
            Opt::ToggleSprint => "key.sprint",
            Opt::ToggleAttack => "key.attack",
            Opt::ToggleUse => "key.use",
            Opt::AutoJump => "options.autoJump",
            Opt::SprintWindow => "options.sprintWindow",
            Opt::QuitShortcuts => "options.quitShortcuts",
            Opt::CtrlClickEmulatesRightClick => "options.ctrlClickEmulatesRightClick",
            Opt::OperatorItemsTab => "options.operatorItemsTab",
            Opt::ChatVisibility => "options.chat.visibility",
            Opt::ChatColors => "options.chat.color",
            Opt::ChatLinks => "options.chat.links",
            Opt::ChatLinksPrompt => "options.chat.links.prompt",
            Opt::ChatOpacity => "options.chat.opacity",
            Opt::TextBackgroundOpacity => "options.accessibility.text_background_opacity",
            Opt::ChatScale => "options.chat.scale",
            Opt::ChatWidth => "options.chat.width",
            Opt::ChatHeightFocused => "options.chat.height.focused",
            Opt::ChatHeightUnfocused => "options.chat.height.unfocused",
            Opt::ChatLineSpacing => "options.chat.line_spacing",
            Opt::AutoSuggestions => "options.autoSuggestCommands",
            Opt::HideMatchedNames => "options.hideMatchedNames",
            Opt::OnlySecureChat => "options.onlyShowSecureChat",
            Opt::SaveChatDrafts => "options.chat.drafts",
            Opt::ReducedDebugInfo => "options.reducedDebugInfo",
            Opt::HighContrast => "options.accessibility.high_contrast",
            Opt::ShowSubtitles => "options.showSubtitles",
            Opt::MusicFrequency => "options.music_frequency",
            Opt::NotificationDisplayTime => "options.notifications.display_time",
            Opt::Narrator => "options.narrator",
            Opt::TextBackground => "options.accessibility.text_background",
            Opt::ChatDelay => "horizon.options.chat_delay",
            Opt::DistortionEffects => "options.screenEffectScale",
            Opt::FovEffects => "options.fovEffectScale",
            Opt::DarknessPulsing => "options.darknessEffectScale",
            Opt::DamageTilt => "options.damageTiltStrength",
            Opt::GlintSpeed => "options.glintSpeed",
            Opt::GlintStrength => "options.glintStrength",
            Opt::HideLightningFlashes => "options.hideLightningFlashes",
            Opt::MonochromeLogo => "options.darkMojangStudiosBackgroundColor",
            Opt::PanoramaSpeed => "options.accessibility.panorama_speed",
            Opt::HideSplashTexts => "options.hideSplashTexts",
            Opt::NarratorHotkey => "options.accessibility.narrator_hotkey",
            Opt::RotateWithMinecarts => "options.rotateWithMinecart",
            Opt::HighContrastBlockOutlines => "options.accessibility.high_contrast_block_outline",
            Opt::ForceUnicode => "options.forceUnicodeFont",
            Opt::JapaneseGlyphs => "options.japaneseGlyphVariants",
            // Horizon's own options: vanilla has no keys for them, so they read
            // the namespace the client bundles (assets/horizon/lang).
            Opt::PadEnabled => "horizon.options.controller",
            Opt::PadVibration => "horizon.options.vibration",
            Opt::PadAdaptiveTriggers => "horizon.options.adaptive_triggers",
            Opt::PadLightbar => "horizon.options.lightbar",
            Opt::PadLookSensitivity => "horizon.options.look_sensitivity",
            Opt::PadInvertX => "horizon.options.invert_x",
            Opt::PadInvertY => "horizon.options.invert_y",
            Opt::PadToggleSneak => "horizon.options.sneak_button",
            Opt::PadMoveDeadzone => "horizon.options.move_deadzone",
            Opt::PadLookDeadzone => "horizon.options.look_deadzone",
            Opt::PadGlyphs => "horizon.options.button_glyphs",
            Opt::PadMenuNav => "horizon.options.menu_navigation",
            Opt::PadKeyboard => "horizon.options.on_screen_keyboard",
            Opt::ModelPart(i) => [
                "options.modelPart.cape",
                "options.modelPart.jacket",
                "options.modelPart.left_sleeve",
                "options.modelPart.right_sleeve",
                "options.modelPart.left_pants_leg",
                "options.modelPart.right_pants_leg",
                "options.modelPart.hat",
            ][i],
            Opt::MainHand => "options.mainHand",
            Opt::AllowServerListing => "options.allowServerListing",
            Opt::RealmsNotifications => "options.realmsNotifications.button",
            Opt::InGameNotification => "options.inGameNotification",
            Opt::SharePresence => "options.sharePresence",
            Opt::DirectionalAudio => "options.directionalAudio",
            Opt::MusicToast => "options.musicToast",
            Opt::VoltResolutionScale => "volt.options.resolution_scale",
            Opt::TouchPreset => "volt.options.touch_preset",
            Opt::VoltShaderWindSpeed => "volt.shaders.opt.wind_speed",
            Opt::VoltShaderWindStrength => "volt.shaders.opt.wind_strength",
            Opt::VoltShaderShadowRichness => "volt.shaders.opt.shadow_richness",
            Opt::VoltShaderTorchIntensity => "volt.shaders.opt.torch_intensity",
            Opt::VoltShaderEmissiveGlow => "volt.shaders.opt.emissive_glow",
            Opt::VoltShaderWaterReflection => "volt.shaders.opt.water_reflection",
            Opt::VoltShaderSunsetGlow => "volt.shaders.opt.sunset_glow",
            Opt::VoltShaderVibrance => "volt.shaders.opt.vibrance",
            Opt::VoltShaderSaturation => "volt.shaders.opt.saturation",
            Opt::VoltShaderContrast => "volt.shaders.opt.contrast",
            Opt::VoltShaderExposure => "volt.shaders.opt.exposure",
            Opt::VoltShaderWarmth => "volt.shaders.opt.warmth",
        }
    }
    pub(crate) fn kind(self, s: &Settings) -> Kind {
        let unit = |v: f32, lo: f32, hi: f32| Kind::Slider(((v - lo) / (hi - lo)).clamp(0.0, 1.0));
        match self {
            Opt::FovEffects | Opt::DarknessPulsing => {
                Kind::Slider(s.file.double(self.file_key().unwrap()).sqrt() as f32)
            }
            Opt::DistortionEffects
            | Opt::DamageTilt
            | Opt::GlintSpeed
            | Opt::GlintStrength
            | Opt::PanoramaSpeed => Kind::Slider(s.file.double(self.file_key().unwrap()) as f32),
            Opt::TouchCircleSize => unit(s.touch.circle_size, 16.0, 64.0),
            Opt::TouchHorizontalMargin => unit(s.touch.horizontal_margin, 0.0, 0.12),
            Opt::TouchVerticalMargin => unit(s.touch.vertical_margin, 0.0, 0.12),
            Opt::DebugGuiScale => unit(s.file.int("debugGuiScale").max(0) as f32, 0.0, 6.0),
            Opt::AndroidGyroSensitivity => unit(s.touch.gyro_sensitivity, 0.1, 3.0),
            Opt::TouchSensitivity => unit(s.touch.sensitivity, 0.1, 3.0),
            Opt::TouchSensitivityHorizontal => unit(s.touch.sensitivity_horizontal, 0.1, 3.0),
            Opt::TouchSensitivityVertical => unit(s.touch.sensitivity_vertical, 0.1, 3.0),
            Opt::TouchMouseSensitivity => unit(s.touch.virtual_mouse_sensitivity, 0.25, 3.0),
            Opt::TouchPointerScale => unit(s.touch.pointer_scale, 0.5, 2.5),
            Opt::TouchPointerOpacity => unit(s.touch.pointer_opacity, 0.15, 1.0),
            Opt::TouchPointerAccuracy => unit(s.touch.pointer_accuracy, 0.2, 1.0),
            Opt::TouchPointerStyle => Kind::Slider(f32::from(s.touch.pointer_style.min(3)) / 3.0),
            Opt::TouchButtonScale => unit(s.touch.button_scale, 0.5, 2.0),
            Opt::Fov => unit(s.fov, 30.0, 110.0),
            Opt::RenderDistance => unit(
                s.render_distance as f32,
                2.0,
                crate::options_file::MAX_RENDER_DISTANCE as f32,
            ),
            Opt::SimulationDistance => unit(s.simulation_distance as f32, 5.0, 32.0),
            Opt::Sensitivity => Kind::Slider(s.sensitivity),
            Opt::WheelSensitivity => unit(s.mouse_wheel_sensitivity, 0.01, 10.0),
            Opt::Volume(i) => Kind::Slider(if i == 0 {
                s.master_volume
            } else {
                s.volumes[i]
            }),
            Opt::Gamma => Kind::Slider(s.gamma),
            Opt::MaxFps => unit(s.max_fps as f32, 10.0, 260.0),
            Opt::CloudRange => unit(s.cloud_range as f32, 2.0, 128.0),
            Opt::EntityDistance => unit(s.entity_distance, 0.5, 5.0),
            Opt::BiomeBlend => unit(s.biome_blend as f32, 0.0, 7.0),
            Opt::Preset => unit(preset_index(&s.graphics_preset) as f32, 0.0, 3.0),
            Opt::Mipmaps => unit(s.mipmap_levels as f32, 0.0, 4.0),
            Opt::MaxAnisotropy => unit(s.file.int("maxAnisotropyBit") as f32, 1.0, 3.0),
            Opt::ExclusiveMode => {
                let last = s.video_modes.len() as f32 - 1.0;
                if last < 0.0 {
                    Kind::Slider(0.0)
                } else {
                    unit(s.video_mode_index() as f32, -1.0, last)
                }
            }
            Opt::WeatherRadius => unit(s.weather_radius as f32, 3.0, 10.0),
            Opt::ChunkFade => unit(s.chunk_fade, 0.0, 2.0),
            Opt::MenuBlur => unit(s.menu_blur as f32, 0.0, 10.0),
            Opt::NotificationDisplayTime => unit(s.notification_display_time, 0.5, 10.0),
            Opt::ChatOpacity => Kind::Slider(s.chat_opacity),
            Opt::TextBackgroundOpacity => Kind::Slider(s.text_background_opacity),
            Opt::ChatScale => Kind::Slider(s.chat_scale),
            Opt::ChatWidth => Kind::Slider(s.chat_width),
            Opt::ChatHeightFocused => Kind::Slider(s.chat_height_focused),
            Opt::ChatHeightUnfocused => Kind::Slider(s.chat_height_unfocused),
            Opt::ChatLineSpacing => Kind::Slider(s.chat_line_spacing),
            Opt::PadLookSensitivity => Kind::Slider(s.controller.look_sensitivity),
            Opt::PadMoveDeadzone => unit(s.controller.move_deadzone, 0.0, 0.5),
            Opt::PadLookDeadzone => unit(s.controller.look_deadzone, 0.0, 0.5),
            Opt::SprintWindow => unit(s.sprint_window as f32, 0.0, 10.0),
            Opt::VoltResolutionScale => unit(
                s.horizon.resolution_scale.clamp(25, 200) as f32,
                25.0,
                200.0,
            ),
            Opt::VoltShaderWindSpeed => unit(
                s.extras.volt_shaders.wind_speed.clamp(25, 200) as f32,
                25.0,
                200.0,
            ),
            Opt::VoltShaderWindStrength => unit(
                s.extras.volt_shaders.wind_strength.clamp(25, 200) as f32,
                25.0,
                200.0,
            ),
            Opt::VoltShaderShadowRichness => unit(
                s.extras.volt_shaders.shadow_richness.clamp(0, 100) as f32,
                0.0,
                100.0,
            ),
            Opt::VoltShaderTorchIntensity => unit(
                s.extras.volt_shaders.torch_intensity.clamp(50, 200) as f32,
                50.0,
                200.0,
            ),
            Opt::VoltShaderEmissiveGlow => unit(
                s.extras.volt_shaders.emissive_glow.clamp(0, 200) as f32,
                0.0,
                200.0,
            ),
            Opt::VoltShaderWaterReflection => unit(
                s.extras.volt_shaders.water_reflection.clamp(0, 150) as f32,
                0.0,
                150.0,
            ),
            Opt::VoltShaderSunsetGlow => unit(
                s.extras.volt_shaders.sunset_glow.clamp(0, 200) as f32,
                0.0,
                200.0,
            ),
            Opt::VoltShaderVibrance => unit(
                s.extras.volt_shaders.vibrance.clamp(50, 180) as f32,
                50.0,
                180.0,
            ),
            Opt::VoltShaderSaturation => unit(
                s.extras.volt_shaders.saturation.clamp(50, 180) as f32,
                50.0,
                180.0,
            ),
            Opt::VoltShaderContrast => unit(
                s.extras.volt_shaders.contrast.clamp(70, 150) as f32,
                70.0,
                150.0,
            ),
            Opt::VoltShaderExposure => unit(
                s.extras.volt_shaders.exposure.clamp(70, 150) as f32,
                70.0,
                150.0,
            ),
            Opt::VoltShaderWarmth => unit(
                s.extras.volt_shaders.warmth.clamp(-50, 50) as f32,
                -50.0,
                50.0,
            ),
            _ => Kind::Cycle,
        }
    }
    /// OptionInstance's static or value-dependent tooltip translation.
    fn tooltip_key(self, s: &Settings) -> String {
        let key = match self {
            Opt::InactivityFps => {
                if s.inactivity_fps_limit == "minimized" {
                    "options.inactivityFpsLimit.minimized"
                } else {
                    "options.inactivityFpsLimit.afk"
                }
            }
            Opt::ChunkBuilder => [
                "options.prioritizeChunkUpdates.none",
                "options.prioritizeChunkUpdates.byPlayer",
                "options.prioritizeChunkUpdates.nearby",
            ][usize::from(s.prioritize_chunk_updates.min(2))],
            // Options.exclusiveFullscreen: a tooltip per value.
            Opt::ExclusiveFullscreen => {
                if s.file.bool("exclusiveFullscreen") {
                    "options.exclusiveFullscreen.on"
                } else {
                    "options.exclusiveFullscreen.off"
                }
            }
            Opt::TextureFiltering => [
                "options.textureFiltering.none",
                "options.textureFiltering.rgss",
                "options.textureFiltering.anisotropic",
            ][s.file.int("textureFiltering").clamp(0, 2) as usize],
            _ => self.caption(),
        };
        format!("{key}.tooltip")
    }
    /// A slider's position (0..1), or `None` for a cycle button.
    pub fn slider_position(self, s: &Settings) -> Option<f32> {
        match self.kind(s) {
            Kind::Slider(v) => Some(v),
            Kind::Cycle => None,
        }
    }
    /// The widget message (OptionInstance.toString / CycleButton full name).
    pub fn label(self, s: &Settings) -> Text {
        let c = self.caption();
        let touch_value = match self {
            Opt::TouchMode => Some(
                crate::touch::Mode::SCHEMES
                    .iter()
                    .find(|(mode, split, _)| {
                        *mode == s.touch.mode
                            && (!matches!(mode, crate::touch::Mode::Dpad | crate::touch::Mode::Tap)
                                || *split == s.touch.split_controls)
                    })
                    .map_or("Joystick & aim crosshair", |(_, _, label)| *label)
                    .to_owned(),
            ),
            Opt::TouchCircleSize => Some(format!("{} px", s.touch.circle_size.round())),
            Opt::TouchAttackSide => Some(
                if s.touch.attack_indicator_left {
                    "Left"
                } else {
                    "Right"
                }
                .into(),
            ),
            Opt::TouchHorizontalMargin => {
                Some(format!("{:.1}%", s.touch.horizontal_margin * 100.0))
            }
            Opt::TouchVerticalMargin => Some(format!("{:.1}%", s.touch.vertical_margin * 100.0)),
            Opt::DebugGuiScale => Some(match s.file.int("debugGuiScale") {
                n if n <= 0 => "Auto".into(),
                n => format!("{n}x"),
            }),
            Opt::AndroidGyroscope => Some(if s.touch.gyroscope { "ON" } else { "OFF" }.into()),
            Opt::AndroidGyroSensitivity => {
                Some(format!("{:.0}%", s.touch.gyro_sensitivity * 100.0))
            }
            Opt::TouchSensitivity => Some(format!("{:.0}%", s.touch.sensitivity * 100.0)),
            Opt::TouchSensitivityHorizontal => {
                Some(format!("{:.0}%", s.touch.sensitivity_horizontal * 100.0))
            }
            Opt::TouchSensitivityVertical => {
                Some(format!("{:.0}%", s.touch.sensitivity_vertical * 100.0))
            }
            Opt::TouchOffhand => Some(if s.touch.offhand_button { "On" } else { "Off" }.into()),
            Opt::TouchShield => Some(
                if s.touch.shield_button {
                    "Button"
                } else {
                    "Sneak"
                }
                .into(),
            ),
            Opt::TouchMouseSensitivity => {
                Some(format!("{:.0}%", s.touch.virtual_mouse_sensitivity * 100.0))
            }
            Opt::TouchPointerScale => Some(format!("{:.0}%", s.touch.pointer_scale * 100.0)),
            Opt::TouchPointerOpacity => Some(format!("{:.0}%", s.touch.pointer_opacity * 100.0)),
            Opt::TouchPointerAccuracy => Some(format!("{:.0}%", s.touch.pointer_accuracy * 100.0)),
            Opt::TouchPointerStyle => Some(
                match s.touch.pointer_style {
                    0 => "Ring",
                    1 => "Dot",
                    2 => "Cross",
                    _ => "None",
                }
                .to_owned(),
            ),
            Opt::TouchCrosshairGestures => Some(
                if s.touch.crosshair_gestures {
                    "ON"
                } else {
                    "OFF"
                }
                .into(),
            ),
            Opt::TouchButtonScale => Some(format!("{:.0}%", s.touch.button_scale * 100.0)),
            Opt::TouchAnalog => Some(if s.touch.analog_movement { "ON" } else { "OFF" }.into()),
            Opt::TouchInteract => Some(
                if s.touch.contextual_interact {
                    "ON"
                } else {
                    "OFF"
                }
                .into(),
            ),
            Opt::TouchLeftHand => Some(if s.touch.left_handed { "ON" } else { "OFF" }.into()),
            Opt::TouchSprintButton => Some(if s.touch.sprint_button { "ON" } else { "OFF" }.into()),
            Opt::TouchSprintToggle => Some(if s.touch.sprint_toggle { "ON" } else { "OFF" }.into()),
            Opt::TouchInventoryControls => Some(
                if s.touch.inventory_controls {
                    "ON"
                } else {
                    "OFF"
                }
                .into(),
            ),
            Opt::AndroidInputMode => Some(crate::android_runtime::input_mode().label().into()),
            Opt::TouchSwapJumpSneak => {
                Some(if s.touch.swap_jump_sneak { "ON" } else { "OFF" }.into())
            }
            Opt::TouchJoystick => Some(
                if s.touch.button_visibility[crate::touch::Control::Move as usize] == 2 {
                    "HIDDEN"
                } else {
                    "SHOWN"
                }
                .into(),
            ),
            Opt::TouchAutoSprint => Some(
                if s.touch.sprint_with_joystick {
                    "ON"
                } else {
                    "OFF"
                }
                .into(),
            ),
            _ => None,
        };
        if let Some(value) = touch_value {
            return Text::literal(format!("{c}: {value}"));
        }
        match self {
            Opt::ChatDelay => tr("options.chat.delay_none"),
            Opt::FovEffects
            | Opt::DarknessPulsing
            | Opt::DistortionEffects
            | Opt::DamageTilt
            | Opt::GlintSpeed
            | Opt::GlintStrength => {
                let value = s.file.double(self.file_key().unwrap()) as f32;
                if value == 0.0 {
                    generic(c, tr("options.off"))
                } else {
                    percent(c, value)
                }
            }
            Opt::PanoramaSpeed => percent(c, s.file.double("panoramaScrollSpeed") as f32),
            Opt::SprintWindow => {
                let value = if s.sprint_window == 0 {
                    tr("options.off")
                } else {
                    Text::tr("options.value", &[&s.sprint_window])
                };
                generic(c, value)
            }
            Opt::Fov => match s.fov as i32 {
                70 => generic(c, tr("options.fov.min")),
                110 => generic(c, tr("options.fov.max")),
                v => generic(c, Text::literal(v.to_string())),
            },
            Opt::RenderDistance => generic(c, Text::tr("options.chunks", &[&s.render_distance])),
            Opt::SimulationDistance => {
                generic(c, Text::tr("options.chunks", &[&s.simulation_distance]))
            }
            Opt::Sensitivity => {
                if s.sensitivity == 0.0 {
                    generic(c, tr("options.sensitivity.min"))
                } else if s.sensitivity == 1.0 {
                    generic(c, tr("options.sensitivity.max"))
                } else {
                    percent(c, 2.0 * s.sensitivity)
                }
            }
            Opt::WheelSensitivity => generic(
                c,
                Text::literal(format!("{:.2}", s.mouse_wheel_sensitivity)),
            ),
            Opt::Volume(i) => {
                let v = if i == 0 {
                    s.master_volume
                } else {
                    s.volumes[i]
                };
                let caption = format!("soundCategory.{}", SOUND_SOURCES[i]);
                if v == 0.0 {
                    generic(&caption, tr("options.off"))
                } else {
                    percent(&caption, v)
                }
            }
            Opt::GuiScale => {
                let value = if s.gui_scale == 0 {
                    tr("options.guiScale.auto")
                } else {
                    Text::literal(s.gui_scale.to_string())
                };
                generic(c, value)
            }
            Opt::Gamma => match (f64::from(s.gamma) * 100.0) as i32 {
                0 => generic(c, tr("options.gamma.min")),
                50 => generic(c, tr("options.gamma.default")),
                100 => generic(c, tr("options.gamma.max")),
                v => generic(c, Text::literal(v.to_string())),
            },
            Opt::MaxFps => {
                if s.max_fps >= 260 {
                    generic(c, tr("options.framerateLimit.max"))
                } else {
                    generic(c, Text::tr("options.framerate", &[&s.max_fps]))
                }
            }
            Opt::CloudRange => generic(c, Text::tr("options.chunks", &[&s.cloud_range])),
            Opt::EntityDistance => percent(c, s.entity_distance),
            Opt::BiomeBlend => generic(
                c,
                tr(&format!(
                    "options.biomeBlendRadius.{}",
                    s.biome_blend * 2 + 1
                )),
            ),
            Opt::Preset => generic(c, tr(&format!("options.graphics.{}", s.graphics_preset))),
            Opt::MaxAnisotropy => match s.file.int("maxAnisotropyBit") {
                0 => generic(c, tr("options.off")),
                bit => generic(c, Text::tr("options.multiplier", &[&(1 << bit)])),
            },
            Opt::ExclusiveMode => match s.video_modes.get(s.video_mode_index().max(0) as usize) {
                None if s.video_modes.is_empty() => tr("options.fullscreen.unavailable"),
                Some(mode) if s.video_mode_index() >= 0 => generic(
                    c,
                    Text::tr(
                        "options.fullscreen.entry",
                        &[
                            &mode.width,
                            &mode.height,
                            &mode.refresh_rate_label(),
                            &mode.bits(),
                        ],
                    ),
                ),
                _ => generic(c, tr("options.fullscreen.current")),
            },
            Opt::Mipmaps => {
                if s.mipmap_levels == 0 {
                    generic(c, tr("options.off"))
                } else {
                    generic(c, Text::literal(s.mipmap_levels.to_string()))
                }
            }
            Opt::WeatherRadius => generic(c, Text::tr("options.blocks", &[&s.weather_radius])),
            Opt::ChunkFade => {
                if s.chunk_fade <= 0.0 {
                    tr("options.chunkFade.none")
                } else {
                    Text::tr(
                        "options.chunkFade.seconds",
                        &[&format!("{:.2}", s.chunk_fade)],
                    )
                }
            }
            Opt::MenuBlur => {
                if s.menu_blur == 0 {
                    generic(c, tr("options.off"))
                } else {
                    generic(c, Text::literal(s.menu_blur.to_string()))
                }
            }
            Opt::ChatOpacity => percent(c, s.chat_opacity * 0.9 + 0.1),
            Opt::TextBackgroundOpacity => percent(c, s.text_background_opacity),
            Opt::ChatScale => {
                if s.chat_scale == 0.0 {
                    generic(c, tr("options.off"))
                } else {
                    percent(c, s.chat_scale)
                }
            }
            Opt::ChatWidth => chat_px(c, (s.chat_width * 280.0 + 40.0).floor()),
            Opt::ChatHeightFocused => chat_px(c, (s.chat_height_focused * 160.0 + 20.0).floor()),
            Opt::ChatHeightUnfocused => {
                chat_px(c, (s.chat_height_unfocused * 160.0 + 20.0).floor())
            }
            Opt::ChatLineSpacing => percent(c, s.chat_line_spacing),
            Opt::NotificationDisplayTime => generic(
                c,
                Text::tr(
                    "options.multiplier",
                    &[&format!("{:.1}", s.notification_display_time)],
                ),
            ),
            Opt::PadLookSensitivity => percent(c, 2.0 * s.controller.look_sensitivity),
            Opt::PadMoveDeadzone | Opt::PadLookDeadzone => {
                let v = if self == Opt::PadMoveDeadzone {
                    s.controller.move_deadzone
                } else {
                    s.controller.look_deadzone
                };
                Text::translate(
                    "options.percent_value",
                    &[
                        tr(c),
                        Text::literal(((v * 100.0).round() as i32).to_string()),
                    ],
                )
            }
            _ => generic(c, self.value_text(s)),
        }
    }
    fn value_text(self, s: &Settings) -> Text {
        match self {
            Opt::TextBackground => tr(if s.file.bool("backgroundForChatOnly") {
                "options.accessibility.text_background.chat"
            } else {
                "options.accessibility.text_background.everywhere"
            }),
            Opt::Narrator => tr("options.narrator.off"),
            Opt::ChatDelay => tr("options.chat.delay_none"),
            Opt::HideLightningFlashes => on_off(s.file.bool("hideLightningFlashes")),
            Opt::MonochromeLogo => on_off(s.file.bool("darkMojangStudiosBackground")),
            Opt::HideSplashTexts => on_off(s.file.bool("hideSplashTexts")),
            Opt::HideMatchedNames
            | Opt::OnlySecureChat
            | Opt::SaveChatDrafts
            | Opt::ModelPart(_)
            | Opt::AllowServerListing
            | Opt::RealmsNotifications
            | Opt::InGameNotification
            | Opt::DirectionalAudio => on_off(s.file.bool(self.file_key().unwrap())),
            Opt::MainHand => tr(if s.main_hand_left {
                "options.mainHand.left"
            } else {
                "options.mainHand.right"
            }),
            Opt::SharePresence => tr([
                "options.sharePresence.none",
                "options.sharePresence.limited",
                "options.sharePresence.all",
            ][s.file.int("sharePresence").clamp(0, 2) as usize]),
            Opt::MusicToast => tr([
                "options.musicToast.never",
                "options.musicToast.pauseMenu",
                "options.musicToast.pauseMenuAndToast",
            ][s.file.int("musicToast").clamp(0, 2) as usize]),
            Opt::NarratorHotkey => on_off(s.file.bool("narratorHotkey")),
            Opt::RotateWithMinecarts => on_off(s.file.bool("rotateWithMinecart")),
            Opt::HighContrastBlockOutlines => on_off(s.file.bool("highContrastBlockOutline")),
            Opt::InvertX => on_off(s.invert_x),
            Opt::InvertY => on_off(s.invert_y),
            Opt::DiscreteScroll => on_off(s.discrete_scroll),
            Opt::AllowCursorChanges => on_off(s.allow_cursor_changes),
            Opt::ViewBobbing => on_off(s.view_bobbing),
            Opt::Vsync => on_off(s.vsync),
            Opt::Fullscreen => on_off(s.fullscreen),
            Opt::ExclusiveFullscreen => on_off(s.file.bool("exclusiveFullscreen")),
            Opt::TextureFiltering => tr([
                "options.textureFiltering.none",
                "options.textureFiltering.rgss",
                "options.textureFiltering.anisotropic",
            ][s.file.int("textureFiltering").clamp(0, 2) as usize]),
            Opt::GraphicsBackend => match s.horizon.api {
                crate::graphics::GraphicsApi::OpenGl => tr("options.graphicsApi.opengl"),
                crate::graphics::GraphicsApi::Vulkan => tr("options.graphicsApi.vulkan"),
                crate::graphics::GraphicsApi::VulkanSupporter => {
                    Text::literal("Vulkan (Supporter)")
                }
                _ => tr("options.graphicsApi.default"),
            },
            Opt::SmoothLighting => on_off(s.smooth_lighting),
            Opt::Clouds => tr(match s.clouds.as_str() {
                "false" => "options.off",
                "fast" => "options.clouds.fast",
                _ => "options.clouds.fancy",
            }),
            Opt::Particles => tr([
                "options.particles.all",
                "options.particles.decreased",
                "options.particles.minimal",
            ][usize::from(s.particles.min(2))]),
            Opt::EntityShadows => on_off(s.entity_shadows),
            Opt::Vignette => on_off(s.vignette),
            Opt::Autosave => on_off(s.autosave_indicator),
            Opt::CutoutLeaves => on_off(s.cutout_leaves),
            Opt::ImprovedTransparency => on_off(s.improved_transparency),
            Opt::AttackIndicator => tr([
                "options.off",
                "options.attack.crosshair",
                "options.attack.hotbar",
            ][usize::from(s.attack_indicator.min(2))]),
            Opt::InactivityFps => tr(if s.inactivity_fps_limit == "minimized" {
                "options.inactivityFpsLimit.minimized"
            } else {
                "options.inactivityFpsLimit.afk"
            }),
            Opt::ChunkBuilder => tr([
                "options.prioritizeChunkUpdates.none",
                "options.prioritizeChunkUpdates.byPlayer",
                "options.prioritizeChunkUpdates.nearby",
            ][usize::from(s.prioritize_chunk_updates.min(2))]),
            Opt::ToggleCrouch => tr(if s.toggle_crouch {
                "options.key.toggle"
            } else {
                "options.key.hold"
            }),
            Opt::ToggleSprint => tr(if s.toggle_sprint {
                "options.key.toggle"
            } else {
                "options.key.hold"
            }),
            Opt::ToggleAttack => tr(if s.toggle_attack {
                "options.key.toggle"
            } else {
                "options.key.hold"
            }),
            Opt::ToggleUse => tr(if s.toggle_use {
                "options.key.toggle"
            } else {
                "options.key.hold"
            }),
            Opt::AutoJump => on_off(s.auto_jump),
            Opt::QuitShortcuts => on_off(s.quit_shortcuts),
            Opt::CtrlClickEmulatesRightClick => on_off(s.ctrl_click_emulates_right_click),
            Opt::OperatorItemsTab => on_off(s.operator_items_tab),
            Opt::ChatVisibility => tr([
                "options.chat.visibility.full",
                "options.chat.visibility.system",
                "options.chat.visibility.hidden",
            ][usize::from(s.chat_visibility.min(2))]),
            Opt::ChatColors => on_off(s.chat_colors),
            Opt::ChatLinks => on_off(s.chat_links),
            Opt::ChatLinksPrompt => on_off(s.chat_links_prompt),
            Opt::AutoSuggestions => on_off(s.auto_suggestions),
            Opt::ReducedDebugInfo => on_off(s.reduced_debug_info),
            Opt::HighContrast => on_off(s.high_contrast),
            Opt::ShowSubtitles => on_off(s.show_subtitles),
            Opt::SoundDevice => {
                if s.sound_device.is_empty() {
                    tr("options.audioDevice.default")
                } else {
                    Text::literal(&s.sound_device)
                }
            }
            Opt::MusicFrequency => tr([
                "options.music_frequency.default",
                "options.music_frequency.frequent",
                "options.music_frequency.constant",
            ][s.file.int("musicFrequency").clamp(0, 2) as usize]),
            Opt::ForceUnicode => on_off(s.force_unicode),
            Opt::JapaneseGlyphs => on_off(s.japanese_glyphs),
            Opt::PadEnabled => on_off(s.controller.enabled),
            Opt::PadVibration => on_off(s.controller.vibration),
            Opt::PadAdaptiveTriggers => on_off(s.controller.adaptive_triggers),
            Opt::PadInvertX => on_off(s.controller.invert_x),
            Opt::PadInvertY => on_off(s.controller.invert_y),
            Opt::PadToggleSneak => tr(if s.controller.toggle_sneak {
                "options.key.toggle"
            } else {
                "options.key.hold"
            }),
            Opt::PadLightbar => tr(match s.controller.lightbar {
                gamepad::Lightbar::Health => "horizon.options.lightbar.health",
                gamepad::Lightbar::Dimension => "horizon.options.lightbar.dimension",
                gamepad::Lightbar::Off => "options.off",
            }),
            Opt::PadGlyphs => tr(match s.controller.glyphs {
                GlyphStyle::Auto => "horizon.options.glyphs.auto",
                GlyphStyle::Xbox => "horizon.options.glyphs.xbox",
                GlyphStyle::PlayStation => "horizon.options.glyphs.playstation",
                GlyphStyle::Nintendo => "horizon.options.glyphs.nintendo",
            }),
            Opt::PadMenuNav => tr(match s.controller.menu_nav {
                gamepad::MenuNav::Focus => "horizon.options.menu_focus",
                gamepad::MenuNav::Pointer => "horizon.options.menu_pointer",
            }),
            Opt::PadKeyboard => tr(match s.controller.keyboard {
                gamepad::TextKeyboard::Auto => "horizon.options.keyboard.auto",
                gamepad::TextKeyboard::Horizon => "horizon.options.keyboard.horizon",
                gamepad::TextKeyboard::Steam => "horizon.options.keyboard.steam",
            }),
            Opt::VoltResolutionScale => {
                Text::literal(format!("{}%", s.horizon.resolution_scale.clamp(25, 200)))
            }
            Opt::TouchPreset => {
                let name = if let Some(p) = crate::touch::BuiltInPreset::detect(&s.touch) {
                    p.label().to_owned()
                } else if let Some(meta) = &s.touch.imported_from {
                    meta.name.clone()
                } else {
                    "Custom Layout".to_owned()
                };
                Text::literal(name)
            }
            Opt::VoltShaderWindSpeed => Text::literal(format!(
                "{}%",
                s.extras.volt_shaders.wind_speed.clamp(25, 200)
            )),
            Opt::VoltShaderWindStrength => Text::literal(format!(
                "{}%",
                s.extras.volt_shaders.wind_strength.clamp(25, 200)
            )),
            Opt::VoltShaderShadowRichness => Text::literal(format!(
                "{}%",
                s.extras.volt_shaders.shadow_richness.clamp(0, 100)
            )),
            Opt::VoltShaderTorchIntensity => Text::literal(format!(
                "{}%",
                s.extras.volt_shaders.torch_intensity.clamp(50, 200)
            )),
            Opt::VoltShaderEmissiveGlow => Text::literal(format!(
                "{}%",
                s.extras.volt_shaders.emissive_glow.clamp(0, 200)
            )),
            Opt::VoltShaderWaterReflection => Text::literal(format!(
                "{}%",
                s.extras.volt_shaders.water_reflection.clamp(0, 150)
            )),
            Opt::VoltShaderSunsetGlow => Text::literal(format!(
                "{}%",
                s.extras.volt_shaders.sunset_glow.clamp(0, 200)
            )),
            Opt::VoltShaderVibrance => Text::literal(format!(
                "{}%",
                s.extras.volt_shaders.vibrance.clamp(50, 180)
            )),
            Opt::VoltShaderSaturation => Text::literal(format!(
                "{}%",
                s.extras.volt_shaders.saturation.clamp(50, 180)
            )),
            Opt::VoltShaderContrast => Text::literal(format!(
                "{}%",
                s.extras.volt_shaders.contrast.clamp(70, 150)
            )),
            Opt::VoltShaderExposure => Text::literal(format!(
                "{}%",
                s.extras.volt_shaders.exposure.clamp(70, 150)
            )),
            Opt::VoltShaderWarmth => {
                let w = s.extras.volt_shaders.warmth.clamp(-50, 50);
                Text::literal(if w == 0 {
                    "Neutral".to_owned()
                } else if w > 0 {
                    format!("+{w} Warm")
                } else {
                    format!("{w} Cool")
                })
            }
            _ => Text::empty(),
        }
    }
    /// Set a slider from its 0..1 position (OptionInstance value sets).
    pub fn set_slider(self, s: &mut Settings, v: f32) {
        if !self.available() {
            return;
        }
        let v = v.clamp(0.0, 1.0);
        let step = |lo: f32, hi: f32| (lo + v * (hi - lo)).round();
        match self {
            Opt::TouchCircleSize => s.touch.circle_size = step(16.0, 64.0),
            Opt::TouchHorizontalMargin => s.touch.horizontal_margin = (v * 120.0).round() / 1000.0,
            Opt::TouchVerticalMargin => s.touch.vertical_margin = (v * 120.0).round() / 1000.0,
            Opt::DebugGuiScale => s.file.set(
                "debugGuiScale",
                crate::options_file::V::Int(step(0.0, 6.0) as i32),
            ),
            Opt::AndroidGyroSensitivity => s.touch.gyro_sensitivity = 0.1 + v * 2.9,
            Opt::TouchSensitivity => s.touch.sensitivity = 0.1 + v * 2.9,
            Opt::TouchSensitivityHorizontal => s.touch.sensitivity_horizontal = 0.1 + v * 2.9,
            Opt::TouchSensitivityVertical => s.touch.sensitivity_vertical = 0.1 + v * 2.9,
            Opt::TouchMouseSensitivity => s.touch.virtual_mouse_sensitivity = 0.25 + v * 2.75,
            Opt::TouchPointerScale => s.touch.pointer_scale = 0.5 + v * 2.0,
            Opt::TouchPointerOpacity => s.touch.pointer_opacity = 0.15 + v * 0.85,
            Opt::TouchPointerAccuracy => s.touch.pointer_accuracy = 0.2 + v * 0.8,
            Opt::TouchPointerStyle => s.touch.pointer_style = (v * 3.0).round() as u8,
            Opt::TouchButtonScale => s.touch.button_scale = 0.5 + v * 1.5,
            Opt::FovEffects | Opt::DarknessPulsing => s.file.set(
                self.file_key().unwrap(),
                crate::options_file::V::Double(f64::from(v).powi(2)),
            ),
            Opt::DistortionEffects
            | Opt::DamageTilt
            | Opt::PanoramaSpeed
            | Opt::GlintSpeed
            | Opt::GlintStrength => s.file.set(
                self.file_key().unwrap(),
                crate::options_file::V::Double(f64::from(v)),
            ),
            Opt::Fov => s.fov = step(30.0, 110.0),
            Opt::RenderDistance => {
                s.render_distance =
                    step(2.0, crate::options_file::MAX_RENDER_DISTANCE as f32) as i32
            }
            Opt::SimulationDistance => s.simulation_distance = step(5.0, 32.0) as i32,
            Opt::Sensitivity => s.sensitivity = v,
            Opt::WheelSensitivity => s.mouse_wheel_sensitivity = 0.01 + v * 9.99,
            Opt::Volume(0) => s.master_volume = v,
            Opt::Volume(i) => s.volumes[i] = v,
            Opt::Gamma => s.gamma = v,
            Opt::MaxFps => s.max_fps = (step(1.0, 26.0) as u32) * 10,
            Opt::CloudRange => s.cloud_range = step(2.0, 128.0) as i32,
            Opt::EntityDistance => s.entity_distance = step(2.0, 20.0) / 4.0,
            Opt::BiomeBlend => s.biome_blend = step(0.0, 7.0) as i32,
            Opt::Preset => s.graphics_preset = PRESETS[step(0.0, 3.0) as usize].into(),
            Opt::Mipmaps => s.mipmap_levels = step(0.0, 4.0) as i32,
            Opt::MaxAnisotropy => s.file.set(
                "maxAnisotropyBit",
                crate::options_file::V::Int(step(1.0, 3.0) as i32),
            ),
            Opt::ExclusiveMode => {
                // Window.setPreferredFullscreenVideoMode: -1 is the desktop's own mode.
                let Some(last) = s.video_modes.len().checked_sub(1) else {
                    return;
                };
                let index = step(-1.0, last as f32) as i32;
                s.file.fullscreen_resolution = usize::try_from(index)
                    .ok()
                    .map(|i| s.video_modes[i].write());
            }
            Opt::WeatherRadius => s.weather_radius = step(3.0, 10.0) as i32,
            Opt::ChunkFade => s.chunk_fade = step(0.0, 40.0) / 20.0,
            Opt::MenuBlur => s.menu_blur = step(0.0, 10.0) as i32,
            Opt::NotificationDisplayTime => s.notification_display_time = step(5.0, 100.0) / 10.0,
            Opt::ChatOpacity => s.chat_opacity = v,
            Opt::TextBackgroundOpacity => s.text_background_opacity = v,
            Opt::ChatScale => s.chat_scale = v,
            Opt::ChatWidth => s.chat_width = v,
            Opt::ChatHeightFocused => s.chat_height_focused = v,
            Opt::ChatHeightUnfocused => s.chat_height_unfocused = v,
            Opt::ChatLineSpacing => s.chat_line_spacing = v,
            Opt::PadLookSensitivity => s.controller.look_sensitivity = v,
            Opt::PadMoveDeadzone => s.controller.move_deadzone = step(0.0, 50.0) / 100.0,
            Opt::PadLookDeadzone => s.controller.look_deadzone = step(0.0, 50.0) / 100.0,
            Opt::SprintWindow => s.sprint_window = step(0.0, 10.0) as i32,
            Opt::VoltResolutionScale => {
                s.horizon.resolution_scale = (25.0 + step(0.0, 35.0) * 5.0) as u32;
            }
            Opt::VoltShaderWindSpeed => {
                s.extras.volt_shaders.wind_speed = (25.0 + step(0.0, 35.0) * 5.0) as u16;
                s.extras.volt_shaders.mark_custom();
            }
            Opt::VoltShaderWindStrength => {
                s.extras.volt_shaders.wind_strength = (25.0 + step(0.0, 35.0) * 5.0) as u16;
                s.extras.volt_shaders.mark_custom();
            }
            Opt::VoltShaderShadowRichness => {
                s.extras.volt_shaders.shadow_richness = (step(0.0, 20.0) * 5.0) as u16;
                s.extras.volt_shaders.mark_custom();
            }
            Opt::VoltShaderTorchIntensity => {
                s.extras.volt_shaders.torch_intensity = (50.0 + step(0.0, 30.0) * 5.0) as u16;
                s.extras.volt_shaders.mark_custom();
            }
            Opt::VoltShaderEmissiveGlow => {
                s.extras.volt_shaders.emissive_glow = (step(0.0, 40.0) * 5.0) as u16;
                s.extras.volt_shaders.mark_custom();
            }
            Opt::VoltShaderWaterReflection => {
                s.extras.volt_shaders.water_reflection = (step(0.0, 30.0) * 5.0) as u16;
                s.extras.volt_shaders.mark_custom();
            }
            Opt::VoltShaderSunsetGlow => {
                s.extras.volt_shaders.sunset_glow = (step(0.0, 40.0) * 5.0) as u16;
                s.extras.volt_shaders.mark_custom();
            }
            Opt::VoltShaderVibrance => {
                s.extras.volt_shaders.vibrance = (50.0 + step(0.0, 65.0) * 2.0) as u16;
                s.extras.volt_shaders.mark_custom();
            }
            Opt::VoltShaderSaturation => {
                s.extras.volt_shaders.saturation = (50.0 + step(0.0, 65.0) * 2.0) as u16;
                s.extras.volt_shaders.mark_custom();
            }
            Opt::VoltShaderContrast => {
                s.extras.volt_shaders.contrast = (70.0 + step(0.0, 40.0) * 2.0) as u16;
                s.extras.volt_shaders.mark_custom();
            }
            Opt::VoltShaderExposure => {
                s.extras.volt_shaders.exposure = (70.0 + step(0.0, 40.0) * 2.0) as u16;
                s.extras.volt_shaders.mark_custom();
            }
            Opt::VoltShaderWarmth => {
                s.extras.volt_shaders.warmth = (-50.0 + step(0.0, 50.0) * 2.0) as i16;
                s.extras.volt_shaders.mark_custom();
            }
            _ => {}
        }
        if self.affects_preset() {
            s.graphics_preset = "custom".into();
        }
    }
    fn affects_preset(self) -> bool {
        matches!(
            self,
            Opt::RenderDistance
                | Opt::SimulationDistance
                | Opt::SmoothLighting
                | Opt::Clouds
                | Opt::CloudRange
                | Opt::Particles
                | Opt::EntityDistance
                | Opt::EntityShadows
                | Opt::BiomeBlend
                | Opt::Mipmaps
                | Opt::WeatherRadius
                | Opt::CutoutLeaves
                | Opt::ImprovedTransparency
                | Opt::MenuBlur
                | Opt::ChunkBuilder
                | Opt::TextureFiltering
                | Opt::MaxAnisotropy
        )
    }
    /// Advance a cycle button (CycleButton.cycleValue).
    pub fn cycle(self, s: &mut Settings, back: bool, framebuffer: [i32; 2]) {
        if !self.available() {
            return;
        }
        let next = |n: u8, count: u8| {
            if back {
                (n + count - 1) % count
            } else {
                (n + 1) % count
            }
        };
        match self {
            Opt::TouchPreset => {
                let all = crate::touch::BuiltInPreset::ALL;
                let cur = crate::touch::BuiltInPreset::detect(&s.touch)
                    .and_then(|p| all.iter().position(|x| *x == p))
                    .unwrap_or(0);
                let chosen = all[usize::from(next(cur as u8, all.len() as u8))];
                let mut built = chosen.build();
                built.sensitivity = s.touch.sensitivity;
                built.sensitivity_horizontal = s.touch.sensitivity_horizontal;
                built.sensitivity_vertical = s.touch.sensitivity_vertical;
                built.virtual_mouse_sensitivity = s.touch.virtual_mouse_sensitivity;
                built.gyroscope = s.touch.gyroscope;
                built.gyro_sensitivity = s.touch.gyro_sensitivity;
                s.touch = built;
            }
            Opt::TouchMode => {
                let i = crate::touch::Mode::SCHEMES
                    .iter()
                    .position(|(mode, split, _)| {
                        *mode == s.touch.mode
                            && (!matches!(mode, crate::touch::Mode::Dpad | crate::touch::Mode::Tap)
                                || *split == s.touch.split_controls)
                    })
                    .unwrap_or(0);
                let (mode, split, _) = crate::touch::Mode::SCHEMES
                    [usize::from(next(i as u8, crate::touch::Mode::SCHEMES.len() as u8))];
                s.touch.mode = mode;
                s.touch.split_controls = split;
            }
            Opt::AndroidGyroscope => s.touch.gyroscope ^= true,
            Opt::TouchAnalog => s.touch.analog_movement ^= true,
            Opt::TouchInteract => s.touch.contextual_interact ^= true,
            Opt::TouchOffhand => s.touch.offhand_button ^= true,
            Opt::TouchShield => s.touch.shield_button ^= true,
            Opt::TouchLeftHand => s.touch.left_handed ^= true,
            Opt::TouchSprintButton => s.touch.sprint_button ^= true,
            Opt::TouchSprintToggle => s.touch.sprint_toggle ^= true,
            Opt::TouchInventoryControls => s.touch.inventory_controls ^= true,
            Opt::TouchCrosshairGestures => s.touch.crosshair_gestures ^= true,
            Opt::AndroidInputMode => {
                let all = crate::android_gamepad::InputMode::ALL;
                let i = all
                    .iter()
                    .position(|m| *m == crate::android_runtime::input_mode())
                    .unwrap_or(0);
                crate::android_runtime::configure_input(
                    all[usize::from(next(i as u8, all.len() as u8))],
                );
            }
            Opt::TouchAttackSide => s.touch.attack_indicator_left ^= true,
            Opt::TouchSwapJumpSneak => s.touch.swap_jump_sneak ^= true,
            Opt::TouchAutoSprint => s.touch.sprint_with_joystick ^= true,
            Opt::TouchJoystick => {
                let v = &mut s.touch.button_visibility[crate::touch::Control::Move as usize];
                *v = if *v == 2 { 1 } else { 2 };
            }
            Opt::GuiScale => {
                let max = crate::window::calculate_scale(framebuffer, 0, s.force_unicode) as u32;
                let value = s.gui_scale.min(max);
                s.gui_scale = if back {
                    if value == 0 { max } else { value - 1 }
                } else if value == max {
                    0
                } else {
                    value + 1
                };
            }
            Opt::TextBackground
            | Opt::HideLightningFlashes
            | Opt::HideSplashTexts
            | Opt::HighContrastBlockOutlines
            | Opt::MonochromeLogo
            | Opt::HideMatchedNames
            | Opt::OnlySecureChat
            | Opt::SaveChatDrafts
            | Opt::ModelPart(_)
            | Opt::AllowServerListing
            | Opt::RealmsNotifications
            | Opt::InGameNotification
            | Opt::DirectionalAudio => {
                let key = self.file_key().unwrap();
                s.file
                    .set(key, crate::options_file::V::Bool(!s.file.bool(key)));
            }
            Opt::InvertX => s.invert_x = !s.invert_x,
            Opt::InvertY => s.invert_y = !s.invert_y,
            Opt::DiscreteScroll => s.discrete_scroll = !s.discrete_scroll,
            Opt::AllowCursorChanges => s.allow_cursor_changes = !s.allow_cursor_changes,
            Opt::ViewBobbing => s.view_bobbing = !s.view_bobbing,
            Opt::Vsync => s.vsync = !s.vsync,
            Opt::Fullscreen => s.fullscreen = !s.fullscreen,
            Opt::ExclusiveFullscreen => {
                let on = s.file.bool("exclusiveFullscreen");
                s.file
                    .set("exclusiveFullscreen", crate::options_file::V::Bool(!on));
            }
            Opt::TextureFiltering => {
                let n = next(s.file.int("textureFiltering").clamp(0, 2) as u8, 3);
                s.file.set(
                    "textureFiltering",
                    crate::options_file::V::Int(i32::from(n)),
                );
            }
            Opt::GraphicsBackend => {
                // PreferredGraphicsApi: Default, OpenGL, Vulkan (+ Volt Supporter on Android).
                use crate::graphics::GraphicsApi::{Auto, OpenGl, Vulkan, VulkanSupporter};
                let offered: Vec<_> = [Auto, OpenGl, Vulkan, VulkanSupporter]
                    .into_iter()
                    .filter(|a| crate::graphics::GraphicsApi::choices().contains(a))
                    .collect();
                let at = offered
                    .iter()
                    .position(|a| *a == s.horizon.api)
                    .unwrap_or(0);
                let count = offered.len();
                let api = offered[if back {
                    (at + count - 1) % count
                } else {
                    (at + 1) % count
                }];
                s.horizon.api = api;
                s.file.set_name(
                    "preferredGraphicsBackend",
                    match api {
                        OpenGl => "opengl",
                        Vulkan => "vulkan",
                        _ => "default",
                    },
                );
            }
            Opt::SmoothLighting => s.smooth_lighting = !s.smooth_lighting,
            Opt::Clouds => {
                let order = ["false", "fast", "true"];
                let i = order.iter().position(|c| *c == s.clouds).unwrap_or(2) as u8;
                s.clouds = order[usize::from(next(i, 3))].into();
            }
            Opt::Particles => s.particles = next(s.particles, 3),
            Opt::EntityShadows => s.entity_shadows = !s.entity_shadows,
            Opt::Vignette => s.vignette = !s.vignette,
            Opt::Autosave => s.autosave_indicator = !s.autosave_indicator,
            Opt::CutoutLeaves => s.cutout_leaves = !s.cutout_leaves,
            Opt::ImprovedTransparency => s.improved_transparency = !s.improved_transparency,
            Opt::AttackIndicator => s.attack_indicator = next(s.attack_indicator, 3),
            Opt::InactivityFps => {
                s.inactivity_fps_limit = if s.inactivity_fps_limit == "afk" {
                    "minimized".into()
                } else {
                    "afk".into()
                }
            }
            Opt::ChunkBuilder => s.prioritize_chunk_updates = next(s.prioritize_chunk_updates, 3),
            Opt::ToggleCrouch => s.toggle_crouch = !s.toggle_crouch,
            Opt::ToggleSprint => s.toggle_sprint = !s.toggle_sprint,
            Opt::ToggleAttack => s.toggle_attack = !s.toggle_attack,
            Opt::ToggleUse => s.toggle_use = !s.toggle_use,
            Opt::AutoJump => s.auto_jump = !s.auto_jump,
            Opt::QuitShortcuts => s.quit_shortcuts = !s.quit_shortcuts,
            Opt::CtrlClickEmulatesRightClick => {
                s.ctrl_click_emulates_right_click = !s.ctrl_click_emulates_right_click
            }
            Opt::OperatorItemsTab => s.operator_items_tab = !s.operator_items_tab,
            Opt::ChatVisibility => s.chat_visibility = next(s.chat_visibility, 3),
            Opt::ChatColors => s.chat_colors = !s.chat_colors,
            Opt::ChatLinks => s.chat_links = !s.chat_links,
            Opt::ChatLinksPrompt => s.chat_links_prompt = !s.chat_links_prompt,
            Opt::AutoSuggestions => s.auto_suggestions = !s.auto_suggestions,
            Opt::ReducedDebugInfo => s.reduced_debug_info = !s.reduced_debug_info,
            Opt::HighContrast => s.high_contrast = !s.high_contrast,
            Opt::ShowSubtitles => s.show_subtitles = !s.show_subtitles,
            Opt::SoundDevice => {
                let devices = crate::audio::output_devices();
                let mut all = vec![String::new()];
                for d in devices {
                    if !all.contains(&d) {
                        all.push(d);
                    }
                }
                let current_idx = all.iter().position(|d| d == &s.sound_device).unwrap_or(0);
                let count = all.len();
                let next_idx = if back {
                    (current_idx + count - 1) % count
                } else {
                    (current_idx + 1) % count
                };
                s.sound_device = all[next_idx].clone();
            }
            Opt::MusicFrequency => {
                let n = next(s.file.int("musicFrequency").clamp(0, 2) as u8, 3);
                s.file
                    .set("musicFrequency", crate::options_file::V::Int(i32::from(n)));
            }
            Opt::MainHand => s.main_hand_left = !s.main_hand_left,
            Opt::SharePresence => {
                let n = next(s.file.int("sharePresence").clamp(0, 2) as u8, 3);
                s.file
                    .set("sharePresence", crate::options_file::V::Int(i32::from(n)));
            }
            Opt::MusicToast => {
                let n = next(s.file.int("musicToast").clamp(0, 2) as u8, 3);
                s.file
                    .set("musicToast", crate::options_file::V::Int(i32::from(n)));
            }
            Opt::ForceUnicode => s.force_unicode = !s.force_unicode,
            Opt::JapaneseGlyphs => s.japanese_glyphs = !s.japanese_glyphs,
            Opt::PadEnabled => s.controller.enabled = !s.controller.enabled,
            Opt::PadVibration => s.controller.vibration = !s.controller.vibration,
            Opt::PadAdaptiveTriggers => {
                s.controller.adaptive_triggers = !s.controller.adaptive_triggers
            }
            Opt::PadInvertX => s.controller.invert_x = !s.controller.invert_x,
            Opt::PadInvertY => s.controller.invert_y = !s.controller.invert_y,
            Opt::PadToggleSneak => s.controller.toggle_sneak = !s.controller.toggle_sneak,
            Opt::PadLightbar => {
                let all = gamepad::Lightbar::ALL;
                let i = all
                    .iter()
                    .position(|l| *l == s.controller.lightbar)
                    .unwrap_or(0) as u8;
                s.controller.lightbar = all[usize::from(next(i, 3))];
            }
            Opt::PadGlyphs => {
                let i = GlyphStyle::ALL
                    .iter()
                    .position(|g| *g == s.controller.glyphs)
                    .unwrap_or(0) as u8;
                s.controller.glyphs = GlyphStyle::ALL[usize::from(next(i, 4))];
            }
            Opt::PadMenuNav => {
                s.controller.menu_nav = match s.controller.menu_nav {
                    gamepad::MenuNav::Focus => gamepad::MenuNav::Pointer,
                    gamepad::MenuNav::Pointer => gamepad::MenuNav::Focus,
                }
            }
            Opt::PadKeyboard => {
                let all = gamepad::TextKeyboard::ALL;
                let i = all
                    .iter()
                    .position(|k| *k == s.controller.keyboard)
                    .unwrap_or(0) as u8;
                s.controller.keyboard = all[usize::from(next(i, 3))];
            }
            _ => {}
        }
        if self.affects_preset() {
            s.graphics_preset = "custom".into();
        }
    }
}
const PRESETS: [&str; 4] = ["fast", "fancy", "fabulous", "custom"];
fn preset_index(p: &str) -> usize {
    PRESETS.iter().position(|x| *x == p).unwrap_or(1)
}
/// A slider moved to `v` (OptionInstance.set): the graphics preset applies
/// its options when its value changes (`Options.applyGraphicsPreset`).
pub fn set_slider(opt: Opt, s: &mut Settings, v: f32) {
    let preset = preset_index(&s.graphics_preset);
    opt.set_slider(s, v);
    if opt == Opt::Preset && preset_index(&s.graphics_preset) != preset {
        apply_preset(s);
    }
}
/// A slider pressed or dragged to `v`: apply it live, and tell the game when
/// a category volume changed (`Options.createSoundSliderOptionInstance`'s
/// callback, which `OptionInstance.set` runs only for a new value).
fn drag_slider(opt: Opt, s: &mut Settings, v: f32, events: &mut Vec<Event>) {
    let volume = |s: &Settings| match opt {
        Opt::Volume(0) => Some(s.master_volume),
        Opt::Volume(i) => Some(s.volumes[i]),
        _ => None,
    };
    let before = volume(s);
    set_slider(opt, s, v);
    events.push(Event::SliderDrag);
    if let (Opt::Volume(source), Some(after)) = (opt, volume(s))
        && before != Some(after)
    {
        events.push(Event::Volume(source, after));
    }
}
/// GraphicsPreset.apply: the options Fast, Fancy and Fabulous set.
pub fn apply_preset(s: &mut Settings) {
    let fabulous = s.graphics_preset == "fabulous";
    match s.graphics_preset.as_str() {
        "fast" => {
            s.biome_blend = 1;
            s.render_distance = 8;
            s.prioritize_chunk_updates = 0;
            s.simulation_distance = 6;
            s.smooth_lighting = false;
            s.clouds = "fast".into();
            s.particles = 1;
            s.mipmap_levels = 2;
            s.entity_shadows = false;
            s.entity_distance = 0.75;
            s.menu_blur = 2;
            s.cloud_range = 32;
            s.cutout_leaves = false;
            s.improved_transparency = false;
            s.weather_radius = 5;
            set_filtering(s, 1, 0);
        }
        "fancy" | "fabulous" => {
            s.biome_blend = 2;
            s.render_distance = if fabulous { 32 } else { 16 };
            s.prioritize_chunk_updates = 1;
            s.simulation_distance = 12;
            s.smooth_lighting = true;
            s.clouds = "true".into();
            s.particles = 0;
            s.mipmap_levels = 4;
            s.entity_shadows = true;
            s.entity_distance = if fabulous { 1.25 } else { 1.0 };
            s.menu_blur = 5;
            s.cloud_range = if fabulous { 128 } else { 64 };
            s.cutout_leaves = true;
            s.improved_transparency = fabulous;
            s.weather_radius = 10;
            // Fabulous takes anisotropic filtering (RGSS on a device with known issues, which
            // wgpu does not report).
            set_filtering(
                s,
                if fabulous { 2 } else { 1 },
                if fabulous { 2 } else { 1 },
            );
        }
        _ => {}
    }
}
/// The preset's `maxAnisotropyBit` and `textureFiltering` (0 none, 1 RGSS, 2 anisotropic).
fn set_filtering(s: &mut Settings, anisotropy_bit: i32, filtering: i32) {
    use crate::options_file::V;
    s.file.set("maxAnisotropyBit", V::Int(anisotropy_bit));
    s.file.set("textureFiltering", V::Int(filtering));
}

/// `Options.preferredGraphicsBackend`'s tooltip: the restart note once the choice differs from
/// the startup one, the description, and Vulkan's warning.
fn graphics_api_tooltip(s: &Settings) -> Text {
    let line = |key: &str| lang::get_or(key, key);
    let mut lines = Vec::new();
    if s.horizon.api != s.startup_api {
        lines.push(line("options.needsRestart"));
        lines.push(String::new());
    }
    lines.push(line("options.graphicsApi.tooltip"));
    if s.horizon.api == crate::graphics::GraphicsApi::Vulkan {
        lines.push(String::new());
        lines.push(line("options.graphicsApi.tooltip.vulkan"));
    }
    Text::literal(lines.join("\n"))
}

/// `selected_key` while a native mod's key waits (`selected_native_key`).
const NATIVE_KEY: &str = "horizon.nativeModKey";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Main,
    Video,
    Sound,
    Controls,
    KeyBinds,
    Mouse,
    /// Everything about the on-screen mouse: speed, cursor size and opacity.
    MouseSettings,
    Chat,
    Accessibility,
    Language,
    Font,
    Packs,
    Mods,
    /// A native mod's settings page: its index in `mods.installed`.
    NativeMod(usize),
    /// Horizon's shader packs, either kind (`shader_pack_list`).
    ShaderPacks,
    /// The options of `s.shader_packs[.0]`, a Horizon pack: its `[[pages]]` entry `.1`, the
    /// first the one the button opens.
    NativePackOptions(usize, u8),
    /// The picked `shaders/` pack's options (`shader_options`), one of its screens at a time.
    ShaderOptions,
    /// Horizon's graphics settings (`graphics_ui`).
    Graphics,
    GraphicsAdvanced,
    GraphicsHdr,
    /// Horizon's controller settings and button binds.
    Controller,
    Touch,
    PadBinds,
    Extras,
    Waypoints,
    Minimap,
    VoltBoost,
    VoltShaders,
    VoltVisuals,
    VoltQol,
    /// Volt Replay only: the session recorder's own small page.
    VoltReplay,
    /// Voice Chat's Settings button: its key binds only.
    VoiceSettings,
    /// The Voice Chat menu the bound key opens in game.
    VoiceMenu,
    /// Voice Chat > Settings: volumes, mode, permission, HUD badge.
    VoiceOptions,
    /// Voice Chat > Group.
    VoiceGroup,
    VoltChat,
    VoltMods,
    /// Image 1 split-pane frosted-glass Volt Settings hub (`volt_settings_ui`).
    VoltGlass,
    /// Image 2 split-pane 50-mod pure-Rust Mod Menu (`volt_mods`).
    ModMenu,
    VoltAtlas,
    /// CreditsAndAttributionScreen.
    Credits,
    /// Volt Settings: every page Volt or Horizon adds, consolidated into one hub.
    Horizon,
    /// AI Agent: agent control on or off, whether an agent is connected, the connection details.
    Agent,
    /// SkinCustomizationScreen: the skin layers and Main Hand.
    Skin,
    /// OnlineOptionsScreen: server listing, Realms and friends notifications.
    Online,
}
#[derive(Clone, Debug, PartialEq)]
enum Act {
    None,
    Push(Page),
    Done,
    Cycle(Opt),
    Extra(crate::extras::Item),
    VoltCustom(crate::options_volt_pages::VoltAct),
    Key(&'static str),
    ResetKey(&'static str),
    ResetKeys,
    KeyboardProfile,
    /// Controller binds: wait for a button, reset one, reset all.
    PadKey(&'static str),
    ResetPadKey(&'static str),
    ResetPadKeys,
    ToggleMod(usize),
    ToggleVoice,
    MicPermission,
    VoiceMic,
    VoiceSound,
    VoiceMicVolume,
    VoiceSpeakerVolume,
    VoiceHudIcon,
    VoiceHudCorner,
    /// Group page: edit the name (false) or the password (true).
    VoiceField(bool),
    VoiceCreate,
    VoiceJoin,
    VoiceLeave,
    VoiceRefresh,
    /// Group page: copy the n-th listed group's name into the field.
    VoiceFill(usize),
    /// Turn one of the built-in Volt engine mods on or off
    /// (`settings.extras.mod_catalog`, the same state the in-game Mod Menu
    /// and the launcher's Mods tab switch).
    ToggleVoltMod(crate::volt_mods::VoltModId),
    /// Pick `s.shader_packs[i]`, or turn it off when it is the pick.
    PickShaderPack(usize),
    OpenShaderPackFolder,
    /// Open the picked pack's Shader Options page.
    ShaderOptions,
    /// Open the options page of the Horizon pack `s.shader_packs[.0]`.
    NativePackOptions(usize),
    /// Option `.1` of that pack: its next value.
    NativePackOption(usize, usize),
    /// Every option of that pack back to its default.
    NativePackReset(usize),
    /// Shader Options: the next value of an option, a screen of the pack, the next profile,
    /// every option back to its default.
    ShaderOption(String),
    ShaderScreen(String),
    ShaderProfile,
    ShaderReset,
    /// The installed mod's own settings page (capability `ui`), shown as a
    /// screen: `Event::ModSettings` has the game open it.
    ModSettings(usize),
    /// Play `s.replays[.0]` right here, without leaving the game.
    WatchReplay(usize),
    /// A native mod's key (mod, key) waits for a key; a button of its page.
    NativeKey(usize, usize),
    NativeButton(usize, usize),
    OpenModFolder,
    /// Credits & Attribution's Credits button (WinScreen without the poem).
    Credits,
    CopyAgentDetails,
    AddWaypoint,
    ClearDeathWaypoints,
    ToggleWaypoint(usize),
    CycleWaypointColor(usize),
    TeleportWaypoint(usize),
    DeleteWaypoint(usize),
    #[cfg(target_os = "android")]
    TouchControls,
}
enum WKind {
    Button {
        label: Text,
        active: bool,
        act: Act,
    },
    Slider {
        label: Text,
        value: f32,
        opt: Opt,
    },
    /// An option of a shader pack the pack shows as a slider: its value's place in its list.
    ShaderSlider {
        label: Text,
        value: f32,
        name: String,
    },
    Text {
        text: Text,
        color: u32,
        centered: bool,
    },
    LanguageRow {
        label: Text,
        selected: bool,
        code: String,
    },
}
struct Widget {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    kind: WKind,
    /// Scrolls with the list (clipped to the list area).
    list: bool,
}
/// What the game must do after an interaction.
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    /// An accepted button press or the release of a slider.
    ButtonClick,
    /// Close the options screens (back to the pause menu or title).
    Close,
    /// Settings changed: apply and save them.
    Changed,
    /// A slider is being dragged: apply settings live but defer saving.
    SliderDrag,
    /// A category volume slider (`SoundSource` index) moved to a new value,
    /// after its `SliderDrag` (the sound slider's `onValueUpdate`).
    Volume(usize, f32),
    /// The language changed (reload translations).
    Language(String),
    /// The pack selection changed (reload resources).
    Packs(Vec<String>),
    /// Create World's Data Packs screen closed with a new selection.
    DataPacks(Vec<String>),
    OpenPackFolder,
    /// Data Packs' Open Pack Folder: create the folder if needed and open it.
    OpenDataPackFolder(std::path::PathBuf),
    OpenModFolder,
    /// Voice Chat wants the system's microphone permission dialog.
    RequestMicrophone,
    /// A group command for the voice chat server.
    Voice(crate::voice::VoiceCmd),
    /// The Shader Packs page opened: list `shaderpacks/` into `shader_packs`.
    ListShaderPacks,
    /// A shader pack was picked or turned off: save and apply it.
    ShaderPack,
    OpenShaderPackFolder,
    /// The Shader Options page opened: read the picked pack's options into `shader_options`.
    OpenShaderOptions,
    /// The Shader Options page closed with changes: save them and load the pack again.
    ShaderOptions,
    /// The options of `shader_packs[.0]`, a Horizon pack, changed: save them (the pack reloads
    /// with them).
    NativePackOptions(usize),
    /// Open the mod's own settings page (capability `ui`): the installed
    /// mod's index in `mods.installed`.
    ModSettings(usize),
    /// Native mod `.0`'s page opened: the game asks the mod for its labels
    /// again (they were made with the list, maybe in another language).
    NativeSettings(usize),
    /// Button `.1` of native mod `.0`'s page was pressed: the game tells the
    /// mod and refreshes the page.
    NativeButton(usize, usize),
    /// Roll the credits (`CreditsAndAttributionScreen.openCreditsScreen`).
    Credits,
    /// Copy how an agent connects (the AI Agent page).
    CopyAgentDetails,
    /// Teleport to or copy coordinates of `s.volt_waypoints.entries[i]`.
    WaypointAction(usize),
    /// The Volt Replay page opened: list the instance's `replays/` folder
    /// into `s.replays` (the game reads the files; this crate cannot).
    ListReplays,
    /// Watch `s.replays[.0]` without leaving the game: the game closes the
    /// current session if needed and starts replay playback.
    WatchReplay(usize),
    #[cfg(target_os = "android")]
    TouchControls,
}
/// `SliderableValueSet.applyValueImmediately`: these apply 600 ms after
/// the last change (`OptionInstanceSliderButton.delayedApplyAt`).
fn delays_apply(opt: Opt) -> bool {
    matches!(
        opt,
        Opt::RenderDistance | Opt::SimulationDistance | Opt::BiomeBlend | Opt::WheelSensitivity
    )
}
/// Whether a slider still shows its own position: while held, or for a
/// delayed one until its value applies (both then `resetValue`).
fn slider_unsnapped(opt: Opt, held: bool, moved: Instant) -> bool {
    if delays_apply(opt) {
        moved.elapsed().as_millis() < 600
    } else {
        held
    }
}
/// The on-screen key list a touch tap opens on Key Binds. Rows are drawn from
/// `available_keys()`, so every bindable key can be reached without a
/// physical keyboard; `page` moves a screenful at a time.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct KeyPicker {
    pub page: usize,
}
/// Keys shown per page of the picker: four columns of eight.
pub const KEY_PICKER_PAGE: usize = 32;

pub struct OptionsUi {
    pub stack: Vec<Page>,
    scroll: f32,
    pub(crate) dragging: Option<Opt>,
    /// The shader pack option slider held, and where its handle sits.
    shader_dragging: Option<(String, f32)>,
    /// The pressed slider's own position (`AbstractSliderButton.value`) and
    /// when it last moved: the handle follows the pointer while the option
    /// keeps its stepped value, then snaps to it (`resetValue`).
    slider_value: Option<(Opt, f32, Instant)>,
    /// The pointer's last y while a scrollbar is held.
    pub(crate) scrollbar_drag_y: Option<f32>,
    /// Key Binds: the mapping waiting for a key ([`NATIVE_KEY`]: a native
    /// mod's, `selected_native_key`).
    pub selected_key: Option<&'static str>,
    /// The native mod's key waiting: (mod, key) in `mods.installed`.
    selected_native_key: Option<(usize, usize)>,
    /// Key Binds on a touch screen: the on-screen key list's page, and the
    /// key it is scrolled to. A phone's IME types text, never a keycode, so
    /// without this a tap on a binding could never store anything.
    pub key_picker: Option<KeyPicker>,
    /// Controller Binds: the action waiting for a pad button.
    pub selected_pad_action: Option<&'static str>,
    /// The glyphs the binds list shows (the setting, else the pad's family).
    pub pad_style: GlyphStyle,
    pub languages: Vec<LanguageInfo>,
    language_choice: Option<String>,
    language_search: ui::EditBox,
    pub(crate) settings_search: ui::EditBox,
    pub waypoint_name: ui::EditBox,
    /// What the Voice Chat group page shows; the game refreshes it.
    pub voice_view: crate::voice::VoiceView,
    voice_group_name: String,
    voice_group_pw: String,
    voice_editing_pw: bool,
    /// Active world context `(scope, dimension, [x, y, z])` for the Waypoints page.
    pub waypoint_context: Option<(String, String, [i32; 3])>,
    /// Packs: the packs found and the selection the screen opens with.
    pub pack_infos: Vec<crate::pack_screen::PackInfo>,
    pub pack_selection: Vec<String>,
    /// The open pack screen, made at its first frame.
    pub pack_screen: Option<crate::pack_screen::PackScreen>,
    /// The Packs page is Create World's Data Packs screen on this folder.
    data_pack_dir: Option<std::path::PathBuf>,
    /// The game's resources, for the built-in data pack's icon.
    data_pack_resources: std::path::PathBuf,
    /// The folder's entries when its packs were listed, and when they were
    /// last compared with it.
    data_pack_stamp: (Vec<(String, Option<std::time::SystemTime>)>, Instant),
    /// A reload failure, dismissed before returning to the current page.
    pub resource_error: Option<String>,
    /// When the pack screen's search box took the focus (its cursor blink).
    pack_focus: Instant,
    /// The selection carried over from a pack screen made again over a changed pack list
    /// (`update_pack_infos`) differs from the settings'.
    pack_reselected: bool,
    pub in_world: bool,
    /// Scroll the selected language into the middle on the next layout.
    center_language: bool,
    pub graphics: crate::graphics_ui::GraphicsUi,
    pub volt_glass: crate::volt_settings_ui::VoltSettingsUi,
    pub mod_menu: crate::volt_mods::ModMenuUi,
    /// `Controlling` mod filter on Key Binds (`0 = All`, `1 = Conflicts`, `2 = Unbound`).
    pub keybind_filter: u8,
    /// The AI Agent page's status lines (set by the game while it shows).
    pub agent_status: Vec<String>,
    /// `#17` Interactive Full-Screen World Atlas state.
    pub world_atlas: crate::volt_qol::WorldAtlasState,
    /// Whether the active local player skin uses slim (3px Alex) arms.
    pub skin_slim: bool,
    /// Active local player skin sprite key in `HudAtlas`, if loaded.
    pub skin_key: Option<String>,
}
impl Default for OptionsUi {
    fn default() -> Self {
        let mut search = ui::EditBox::new(0.0, 0.0, 200.0, 15.0);
        search.max_length = 32;
        let mut settings_search = ui::EditBox::new(0.0, 0.0, 200.0, 15.0);
        settings_search.focused = false;
        let mut waypoint_name = ui::EditBox::new(0.0, 0.0, 200.0, 15.0);
        waypoint_name.max_length = 28;
        waypoint_name.focused = false;
        Self {
            stack: vec![Page::Main],
            scroll: 0.0,
            dragging: None,
            shader_dragging: None,
            slider_value: None,
            scrollbar_drag_y: None,
            selected_key: None,
            selected_native_key: None,
            selected_pad_action: None,
            pad_style: GlyphStyle::Xbox,
            languages: Vec::new(),
            language_choice: None,
            language_search: search,
            settings_search,
            waypoint_name,
            voice_view: Default::default(),
            voice_group_name: String::new(),
            voice_group_pw: String::new(),
            voice_editing_pw: false,
            waypoint_context: None,
            pack_infos: Vec::new(),
            pack_selection: Vec::new(),
            pack_screen: None,
            data_pack_dir: None,
            data_pack_resources: Default::default(),
            data_pack_stamp: (Vec::new(), Instant::now()),
            resource_error: None,
            pack_focus: Instant::now(),
            pack_reselected: false,
            in_world: false,
            center_language: false,
            graphics: Default::default(),
            volt_glass: Default::default(),
            mod_menu: Default::default(),
            keybind_filter: 0,
            key_picker: None,
            agent_status: Vec::new(),
            world_atlas: Default::default(),
            skin_slim: false,
            skin_key: None,
        }
    }
}
fn button(x: f32, y: f32, w: f32, label: Text, act: Act) -> Widget {
    Widget {
        x,
        y,
        w,
        h: 20.0,
        kind: WKind::Button {
            label,
            active: true,
            act,
        },
        list: false,
    }
}
fn inactive(mut w: Widget) -> Widget {
    if let WKind::Button { active, .. } = &mut w.kind {
        *active = false;
    }
    w
}
fn option_widget(s: &Settings, opt: Opt, x: f32, y: f32, w: f32) -> Widget {
    let touch_available = match opt {
        Opt::TouchAnalog | Opt::TouchAutoSprint => s.touch.mode != crate::touch::Mode::Dpad,
        Opt::TouchSprintButton => {
            s.touch.mode != crate::touch::Mode::Dpad && !s.touch.sprint_with_joystick
        }
        Opt::TouchInteract => !s.touch.crosshair(),
        Opt::TouchCrosshairGestures => s.touch.crosshair(),
        Opt::TouchSwapJumpSneak => s.touch.mode == crate::touch::Mode::Dpad,
        _ => true,
    };
    if !opt.available() || !touch_available {
        return inactive(button(x, y, w, opt.label(s), Act::Cycle(opt)));
    }
    // VideoSettingsScreen.tick: Max Anisotropy only works with Anisotropic filtering.
    if opt == Opt::MaxAnisotropy && s.file.int("textureFiltering") != 2 {
        return inactive(button(x, y, w, opt.label(s), Act::Cycle(opt)));
    }
    match opt.kind(s) {
        Kind::Slider(v) => Widget {
            x,
            y,
            w,
            h: 20.0,
            kind: WKind::Slider {
                label: opt.label(s),
                value: v,
                opt,
            },
            list: false,
        },
        Kind::Cycle => button(x, y, w, opt.label(s), Act::Cycle(opt)),
    }
}
/// What a button opening one of Volt's pages says on hover.
fn horizon_page_tooltip(page: Page) -> Option<&'static str> {
    Some(match page {
        Page::Horizon | Page::VoltGlass => "horizon.pages.settings.tooltip",
        Page::ModMenu => "volt.mod_menu.tooltip",
        Page::VoltBoost => "volt.boost.tooltip",
        Page::VoltShaders => "volt.shaders.tooltip",
        Page::VoltVisuals => "volt.visuals.tooltip",
        Page::VoltQol => "volt.qol.tooltip",
        Page::VoltChat => "volt.chat.tooltip",
        Page::VoltMods => "volt.mods.tooltip",
        Page::VoltAtlas => "volt.atlas.tooltip",
        Page::Waypoints => "horizon.pages.waypoints.tooltip",
        Page::Minimap => "horizon.pages.minimap.tooltip",
        Page::Graphics => "horizon.pages.graphics.tooltip",
        Page::GraphicsAdvanced => "horizon.pages.graphics_advanced.tooltip",
        Page::Controller => "horizon.pages.controller.tooltip",
        Page::Extras => "horizon.pages.extras.tooltip",
        Page::Agent => "horizon.pages.agent.tooltip",
        Page::ShaderPacks => "horizon.pages.shader_packs.tooltip",
        Page::Mods => "horizon.pages.mods.tooltip",
        _ => return None,
    })
}
/// Rows of an OptionsList: (big?, options) or a header.
/// A list's slot with nothing in it: text takes no clicks.
fn blank_slot(w: f32) -> Widget {
    Widget {
        x: 0.0,
        y: 0.0,
        w,
        h: 20.0,
        kind: WKind::Text {
            text: Text::literal(""),
            color: 0,
            centered: false,
        },
        list: false,
    }
}
/// Page `at` of the options of the Horizon pack `s.shader_packs[i]`: the pack's own layout,
/// else every option two a row.
fn native_pack_option_rows(s: &Settings, i: usize, at: u8) -> Vec<Row> {
    use horizon_shader_api::PageItem;
    let Some(pack) = s.shader_packs.get(i) else {
        return Vec::new();
    };
    let count = pack.options.len().min(pack.values.len());
    let (columns, items) = match pack.pages.get(usize::from(at)) {
        Some(page) => (usize::from(page.columns), page.items.clone()),
        None => (2, (0..count).map(PageItem::Option).collect()),
    };
    let width = if columns == 1 { 310.0 } else { 150.0 };
    let widget = |item: &PageItem| match *item {
        PageItem::Option(o) if o < count => {
            let option = &pack.options[o];
            let value = crate::shader_pack_list::show_value(&option.kind, pack.values[o]);
            let label = Text::literal(format!("{}: {value}", option.name));
            button(0.0, 0.0, width, label, Act::NativePackOption(i, o))
        }
        PageItem::Page(p) if p < pack.pages.len() => {
            let label = Text::literal(format!("{}...", pack.pages[p].name));
            let page = Page::NativePackOptions(i, p as u8);
            button(0.0, 0.0, width, label, Act::Push(page))
        }
        _ => blank_slot(width),
    };
    let mut rows = Vec::new();
    if at == 0 {
        rows.push(Row::Note(pack.title.clone()));
    }
    rows.extend(
        items
            .chunks(columns)
            .map(|row| Row::Buttons(widget(&row[0]), row.get(1).map(widget))),
    );
    rows
}
/// The open screen of the picked pack: its title, then its items two to a row (one when the
/// pack asks for a single column).
fn shader_option_rows(s: &Settings) -> Vec<Row> {
    let Some(options) = &s.shader_options else {
        return vec![Row::Header("horizon.shader_options.loading")];
    };
    let columns = options
        .screens
        .screen(options.screen())
        .map_or(2, |(_, c)| c);
    let blank = || blank_slot(150.0);
    let width = if columns == 1 { 310.0 } else { 150.0 };
    let widget = |item: &horizon_shaders::ScreenItem| -> Option<Widget> {
        use horizon_shaders::ScreenItem;
        Some(match item {
            ScreenItem::Empty if columns > 2 => return None,
            ScreenItem::Empty => blank(),
            ScreenItem::Profile => {
                button(0.0, 0.0, width, options.profile_label(), Act::ShaderProfile)
            }
            ScreenItem::Screen(name) => button(
                0.0,
                0.0,
                width,
                options.screen_label(name),
                Act::ShaderScreen(name.clone()),
            ),
            ScreenItem::Option(name) => match options.slider_position(name) {
                Some(value) => Widget {
                    x: 0.0,
                    y: 0.0,
                    w: width,
                    h: 20.0,
                    kind: WKind::ShaderSlider {
                        label: options.option_label(name),
                        value,
                        name: name.clone(),
                    },
                    list: false,
                },
                None => button(
                    0.0,
                    0.0,
                    width,
                    options.option_label(name),
                    Act::ShaderOption(name.clone()),
                ),
            },
        })
    };
    let widgets: Vec<Widget> = options.items().iter().filter_map(widget).collect();
    let mut rows = vec![Row::Note(options.title().strip_legacy().plain())];
    if columns == 1 {
        rows.extend(widgets.into_iter().map(|w| Row::Buttons(w, None)));
        return rows;
    }
    let mut widgets = widgets.into_iter();
    while let Some(a) = widgets.next() {
        rows.push(Row::Buttons(a, widgets.next()));
    }
    rows
}
enum Row {
    Big(Opt),
    Pair(Opt, Option<Opt>),
    Header(&'static str),
    /// A line of grey text (a path or waypoint coordinates).
    Note(String),
    Buttons(Widget, Option<Widget>),
    Four(Widget, Widget, Widget, Widget),
}
fn pairs(opts: &[Opt]) -> Vec<Row> {
    opts.chunks(2)
        .map(|c| Row::Pair(c[0], c.get(1).copied()))
        .collect()
}
impl OptionsUi {
    /// A switch of `horizon-extras.txt` as the Extras page draws it: "Caption: On".
    fn extra_button(&self, s: &Settings, item: crate::extras::Item) -> Widget {
        let label = format!("{}: {}", item.caption(), item.value(&s.extras));
        button(0.0, 0.0, 150.0, Text::literal(label), Act::Extra(item))
    }
    fn volt_custom_button(&self, s: &Settings, act: crate::options_volt_pages::VoltAct) -> Widget {
        let label = format!("{}: {}", act.caption(), act.value(&s.extras));
        button(0.0, 0.0, 150.0, Text::literal(label), Act::VoltCustom(act))
    }
    fn volt_custom_sections(
        &self,
        s: &Settings,
        sections: &[(&'static str, &[crate::options_volt_pages::VoltAct])],
    ) -> Vec<Row> {
        let query = self.settings_search.value.trim().to_lowercase();
        let mut out = Vec::new();
        for &(header, items) in sections {
            let mut matched = Vec::new();
            for &act in items {
                if !query.is_empty()
                    && !act.caption().to_lowercase().contains(&query)
                    && !act.description().to_lowercase().contains(&query)
                    && !act.value(&s.extras).to_lowercase().contains(&query)
                {
                    continue;
                }
                matched.push(self.volt_custom_button(s, act));
            }
            if !matched.is_empty() {
                out.push(Row::Header(header));
                let mut iter = matched.into_iter();
                while let Some(left) = iter.next() {
                    out.push(Row::Buttons(left, iter.next()));
                }
            }
        }
        out
    }
    fn has_settings_search(&self, s: &Settings) -> bool {
        match self.page() {
            Page::Video
            | Page::Controls
            | Page::VoltBoost
            | Page::VoltQol
            | Page::VoltChat
            | Page::VoltVisuals
            | Page::VoltMods
            | Page::Mods => true,
            Page::KeyBinds => s
                .extras
                .mod_catalog
                .is_on(crate::volt_mods::VoltModId::Controlling),
            Page::VoltShaders => s.extras.volt_shaders.enabled,
            _ => false,
        }
    }
    fn settings_search_active(&self) -> bool {
        self.settings_search.focused
            && matches!(
                self.page(),
                Page::Video
                    | Page::Controls
                    | Page::KeyBinds
                    | Page::VoltBoost
                    | Page::VoltShaders
                    | Page::VoltQol
                    | Page::VoltChat
                    | Page::VoltVisuals
                    | Page::VoltMods
                    | Page::Mods
            )
    }
    fn waypoint_name_active(&self) -> bool {
        self.waypoint_name.focused && matches!(self.page(), Page::Waypoints | Page::VoiceGroup)
    }
    pub fn typing(&self) -> bool {
        if Self::graphics_level(self.page()).is_some() {
            return self.graphics.typing();
        }
        match self.page() {
            Page::VoltGlass => self.volt_glass.typing(),
            Page::ModMenu => self.mod_menu.typing(),
            Page::Language => self.language_search.focused,
            Page::Waypoints | Page::VoiceGroup => self.waypoint_name.focused,
            _ => self.settings_search_active(),
        }
    }
    fn extra_section_rows(
        &self,
        s: &Settings,
        defs: Vec<Result<crate::extras::Item, &'static str>>,
    ) -> Vec<Row> {
        let query = if self.page() == Page::VoltBoost {
            self.settings_search.value.trim().to_lowercase()
        } else {
            String::new()
        };
        let extra = |item: crate::extras::Item| {
            let value = format!("{}: {}", item.caption(), item.value(&s.extras));
            let label = if item.key_name().is_some() && self.selected_key == item.key_name() {
                Text::literal(format!("> {value} <")).with_color(text::YELLOW)
            } else {
                Text::literal(value)
            };
            let widget = button(0.0, 0.0, 150.0, label, Act::Extra(item));
            if item
                .parent()
                .is_some_and(|parent| parent.switch(&s.extras) == Some(false))
            {
                inactive(widget)
            } else {
                widget
            }
        };
        let mut rows = Vec::new();
        let mut section = Vec::new();
        let mut pending_header: Option<&'static str> = None;
        let flush = |rows: &mut Vec<Row>,
                     section: &mut Vec<crate::extras::Item>,
                     pending_header: &mut Option<&'static str>| {
            if !section.is_empty() {
                if let Some(h) = pending_header.take() {
                    rows.push(Row::Header(h));
                }
                rows.extend(
                    section
                        .chunks(2)
                        .map(|c| Row::Buttons(extra(c[0]), c.get(1).map(|&b| extra(b)))),
                );
                section.clear();
            }
        };
        for row in defs {
            match row {
                Err(header) => {
                    flush(&mut rows, &mut section, &mut pending_header);
                    if query.is_empty() {
                        rows.push(Row::Header(header));
                    } else {
                        pending_header = Some(header);
                    }
                }
                Ok(item) => {
                    if query.is_empty()
                        || item.caption().to_lowercase().contains(&query)
                        || item.description().to_lowercase().contains(&query)
                    {
                        section.push(item);
                    }
                }
            }
        }
        flush(&mut rows, &mut section, &mut pending_header);
        rows
    }
    #[cfg(target_os = "android")]
    pub fn android_edit_value(&mut self, atlas: &HudAtlas) -> String {
        if self.page() == Page::Packs
            && let Some(pack) = &mut self.pack_screen
        {
            return pack.android_edit_value(&crate::screen_draw::Measure(&atlas.font));
        }
        let edit = if Self::graphics_level(self.page()).is_some() {
            &mut self.graphics.search
        } else if self.page() == Page::VoltGlass {
            &mut self.volt_glass.search
        } else if self.page() == Page::ModMenu {
            &mut self.mod_menu.search
        } else if self.page() == Page::Language {
            &mut self.language_search
        } else if matches!(self.page(), Page::Waypoints | Page::VoiceGroup) {
            &mut self.waypoint_name
        } else {
            &mut self.settings_search
        };
        edit.move_cursor_to_end(false);
        edit.value.clone()
    }
    /// Whether the resource pack screen is open (not Create World's data packs on the same
    /// page).
    pub fn resource_packs_open(&self) -> bool {
        self.page() == Page::Packs && self.data_pack_dir.is_none()
    }
    /// The packs in `resourcepacks/` changed while the pack screen is open
    /// (`PackSelectionScreen`'s directory watcher): the screen is made again over
    /// `infos`, keeping the selection made on it so far.
    pub fn update_pack_infos(&mut self, infos: Vec<crate::pack_screen::PackInfo>) {
        if let Some(p) = self.pack_screen.take()
            && p.changed
        {
            self.pack_selection = p.commit();
            self.pack_reselected = true;
        }
        self.pack_infos = infos;
    }
    pub fn page(&self) -> Page {
        *self.stack.last().unwrap_or(&Page::Main)
    }
    /// Jump straight to a page (control socket / tests).
    pub fn show(&mut self, page: Page) {
        if page != Page::Main {
            self.push(page);
        }
    }
    pub fn open(&mut self, in_world: bool) {
        self.open_at(in_world, Page::Main);
    }
    /// Create World's Data Packs (`openDataPackSelectionScreen`): the Packs
    /// page on the new world's pack folder `dir`, `selected` chosen;
    /// `resources` holds the built-in pack's icon.
    pub fn open_data_packs(
        &mut self,
        dir: std::path::PathBuf,
        selected: Vec<String>,
        resources: std::path::PathBuf,
    ) {
        self.open_at(false, Page::Packs);
        self.pack_infos = crate::datapack::screen_packs(&dir, &resources);
        self.data_pack_resources = resources;
        self.pack_selection = selected;
        self.data_pack_stamp = (crate::datapack::folder_stamp(&dir), Instant::now());
        self.data_pack_dir = Some(dir);
    }
    /// `PackSelectionScreen.tick`'s watcher: once a second, the Data Packs
    /// folder's packs are listed again if it changed, the selection kept
    /// (the search text and scroll start over).
    fn watch_data_packs(&mut self, atlas: &HudAtlas, size: (f32, f32)) {
        let Some(dir) = &self.data_pack_dir else {
            return;
        };
        if self.data_pack_stamp.1.elapsed().as_secs() < 1 {
            return;
        }
        let stamp = crate::datapack::folder_stamp(dir);
        let changed = stamp != self.data_pack_stamp.0;
        self.data_pack_stamp = (stamp, Instant::now());
        if !changed {
            return;
        }
        self.pack_infos = crate::datapack::screen_packs(dir, &self.data_pack_resources);
        if let Some(p) = self.pack_screen.take() {
            self.pack_selection = p.commit();
            self.packs(atlas, size).changed = p.changed;
        }
    }
    /// Open a page whose Done/Escape returns directly to the calling screen.
    pub fn open_at(&mut self, in_world: bool, page: Page) {
        self.stack.clear();
        self.data_pack_dir = None;
        self.push(page);
        self.in_world = in_world;
        self.selected_key = None;
    }
    fn push(&mut self, page: Page) {
        self.stack.push(page);
        self.scroll = 0.0;
        self.scrollbar_drag_y = None;
        if matches!(
            page,
            Page::Video
                | Page::Controls
                | Page::KeyBinds
                | Page::VoltBoost
                | Page::VoltShaders
                | Page::VoltQol
                | Page::VoltChat
                | Page::VoltVisuals
                | Page::VoltMods
        ) {
            self.settings_search.set_value("");
            self.settings_search.focused = false;
        }
        if page == Page::KeyBinds {
            self.keybind_filter = 0;
        }
        if page == Page::VoltAtlas {
            self.world_atlas.center_on_player();
        }
        if page == Page::Waypoints {
            self.waypoint_name.focused = false;
        }
        if page == Page::VoiceGroup {
            self.waypoint_name.focused = false;
            self.voice_editing_pw = false;
            self.waypoint_name.max_length = 32;
            let name = self.voice_group_name.clone();
            self.waypoint_name.set_value(&name);
        }
        if page == Page::Language {
            self.language_choice = None;
            self.language_search.set_value("");
            self.center_language = true;
        }
        if page == Page::Packs {
            self.pack_screen = None;
        }
        if let Some(level) = Self::graphics_level(page) {
            self.graphics.open_level(level);
        }
        if page == Page::VoltGlass {
            self.volt_glass.reset();
        }
        if page == Page::ModMenu {
            self.mod_menu.search.set_value("");
            self.mod_menu.search_focused = false;
            self.mod_menu.scroll.amount = 0.0;
        }
    }
    /// The graphics screen level of `page`, if it is one.
    fn graphics_level(page: Page) -> Option<crate::graphics_ui::Level> {
        match page {
            Page::Graphics => Some(crate::graphics_ui::Level::Simple),
            Page::GraphicsAdvanced => Some(crate::graphics_ui::Level::Advanced),
            Page::GraphicsHdr => Some(crate::graphics_ui::Level::Hdr),
            _ => None,
        }
    }
    /// The name of a Horizon pack's options page past its first, as the page's title.
    fn pack_page_title(s: &Settings, page: Page) -> Option<Text> {
        let Page::NativePackOptions(pack, at @ 1..) = page else {
            return None;
        };
        let page = s.shader_packs.get(pack)?.pages.get(usize::from(at))?;
        Some(Text::literal(&page.name))
    }
    fn title(page: Page) -> &'static str {
        match page {
            Page::Main => "options.title",
            Page::Video => "options.videoTitle",
            Page::Sound => "options.sounds.title",
            Page::Skin => "options.skinCustomisation.title",
            Page::Online => "options.online.title",
            Page::Controls => "controls.title",
            Page::KeyBinds => "controls.keybinds.title",
            Page::Mouse => "options.mouse_settings.title",
            Page::MouseSettings => "volt.pages.mouse",
            Page::Chat => "options.chat.title",
            Page::Accessibility => "options.accessibility.title",
            Page::Language => "options.language.title",
            Page::Font => "options.font.title",
            Page::Packs => "resourcePack.title",
            Page::Mods => "horizon.pages.mods",
            Page::NativeMod(_) => "Mod Settings",
            Page::ShaderPacks => "horizon.pages.shader_packs",
            Page::ShaderOptions | Page::NativePackOptions(..) => "horizon.pages.shader_options",
            Page::Graphics | Page::GraphicsAdvanced | Page::GraphicsHdr => "options.videoTitle",
            Page::Controller => "horizon.pages.controller",
            Page::PadBinds => "horizon.pages.controller_binds",
            Page::Extras => "horizon.pages.extras",
            Page::Waypoints => "horizon.pages.waypoints",
            Page::Minimap => "horizon.pages.minimap",
            Page::VoltBoost => "volt.boost.title",
            Page::VoltShaders => "volt.shaders.title",
            Page::VoltVisuals => "volt.visuals.title",
            Page::VoltQol => "volt.qol.title",
            Page::VoltReplay => "Volt Replay",
            Page::VoiceSettings => "Voice Chat Key Binds",
            Page::VoiceMenu => "Voice Chat",
            Page::VoiceOptions => "Voice Chat Settings",
            Page::VoiceGroup => "Voice Chat Groups",
            Page::VoltChat => "volt.chat.title",
            Page::VoltMods => "volt.mods.title",
            Page::VoltGlass => "horizon.pages.settings",
            Page::ModMenu => "volt.mod_menu.title",
            Page::VoltAtlas => "volt.atlas.title",
            Page::Touch => "Touch Controls",
            Page::Credits => "credits_and_attribution.screen.title",
            Page::Horizon => "horizon.pages.settings",
            Page::Agent => "horizon.pages.agent",
        }
    }
    fn scrollbar_x(&self, width: f32) -> f32 {
        (width / 2.0).floor()
            + match self.page() {
                Page::KeyBinds | Page::PadBinds => 178.0,
                Page::Language => 118.0,
                _ => 163.0,
            }
    }
    fn filter_option_rows(&self, rows: Vec<Row>) -> Vec<Row> {
        let query = self.settings_search.value.to_lowercase();
        if query.is_empty() {
            return rows;
        }
        let mut filtered = Vec::new();
        let mut pending_header = None;
        for row in rows {
            let matches = |opt: Opt| lang::get(opt.caption()).to_lowercase().contains(&query);
            let visible = match row {
                Row::Header(key) => {
                    pending_header = Some(key);
                    continue;
                }
                Row::Big(opt) if matches(opt) => vec![Row::Big(opt)],
                Row::Pair(a, b) => pairs(
                    &[Some(a), b]
                        .into_iter()
                        .flatten()
                        .filter(|opt| matches(*opt))
                        .collect::<Vec<_>>(),
                ),
                // Keep navigation available regardless of the query.
                Row::Buttons(a, b) => {
                    filtered.push(Row::Buttons(a, b));
                    continue;
                }
                _ => Vec::new(),
            };
            if !visible.is_empty() {
                // Emit a section heading only when its first matching option is found.
                if let Some(key) = pending_header.take() {
                    filtered.push(Row::Header(key));
                }
                filtered.extend(visible);
            }
        }
        filtered
    }

    /// A native mod's page: its name, its keys as Key Binds rows (the
    /// player's choice, else the default), then its buttons.
    fn native_rows(&self, s: &Settings, i: usize) -> Vec<Row> {
        let Some(m) = s.mods.installed.get(i) else {
            return Vec::new();
        };
        let mut rows = vec![Row::Note(m.title.clone())];
        let Some(page) = &m.native else {
            return rows;
        };
        let chosen = s.mods.keys.get(&m.id);
        for (k, [name, label, default]) in page.keys.iter().enumerate() {
            let key = chosen.and_then(|c| c.get(name)).unwrap_or(default);
            let mut message = keybinds::display_name(key);
            if self.selected_native_key == Some((i, k)) {
                message = Text::literal("> ")
                    .append(message.with_color(text::WHITE))
                    .append(" <")
                    .with_color(text::YELLOW);
            }
            let caption = button(0.0, 0.0, 150.0, Text::literal(label.clone()), Act::None);
            let change = button(0.0, 0.0, 150.0, message, Act::NativeKey(i, k));
            rows.push(Row::Buttons(inactive(caption), Some(change)));
        }
        for (b, label) in page.buttons.iter().enumerate() {
            let widget = button(
                0.0,
                0.0,
                310.0,
                Text::literal(label.clone()),
                Act::NativeButton(i, b),
            );
            rows.push(Row::Buttons(widget, None));
        }
        rows
    }

    fn list_rows(&self, s: &Settings) -> Vec<Row> {
        match self.page() {
            Page::Extras => self.extra_section_rows(s, crate::extras::rows()),
            Page::Minimap => self.extra_section_rows(s, crate::extras::minimap_rows()),
            Page::VoltBoost => {
                let mut rows = vec![Row::Big(Opt::VoltResolutionScale)];
                rows.extend(self.volt_custom_sections(
                    s,
                    &[(
                        "Vulkan FPS Engine+ (#6)",
                        crate::options_volt_pages::BOOST_PLUS_ITEMS,
                    )],
                ));
                rows.extend(self.extra_section_rows(s, crate::extras::volt_boost_rows()));
                rows
            }
            Page::VoltShaders => self.volt_shader_rows(s),
            Page::VoltVisuals => {
                use crate::options_volt_pages::VoltAct;
                let open =
                    |key: &str, page: Page| button(0.0, 0.0, 150.0, tr(key), Act::Push(page));
                let mut rows = vec![
                    Row::Header("Shaders & Render Pipeline"),
                    Row::Buttons(
                        button(
                            0.0,
                            0.0,
                            310.0,
                            tr("volt.shaders.button"),
                            Act::Push(Page::VoltShaders),
                        ),
                        None,
                    ),
                    Row::Buttons(
                        open("horizon.pages.open.graphics", Page::Graphics),
                        Some(open(
                            "horizon.pages.open.graphics_advanced",
                            Page::GraphicsAdvanced,
                        )),
                    ),
                    Row::Buttons(
                        button(
                            0.0,
                            0.0,
                            310.0,
                            tr("horizon.pages.open.shader_packs"),
                            Act::Push(Page::ShaderPacks),
                        ),
                        None,
                    ),
                ];
                rows.extend(self.volt_custom_sections(
                    s,
                    &[(
                        "Connected Textures & 3D Items (#19)",
                        &[
                            VoltAct::VisualsCtmGlass,
                            VoltAct::VisualsBetterGrass,
                            VoltAct::VisualsDroppedItems3d,
                        ],
                    )],
                ));
                rows.push(Row::Header("World Lighting"));
                rows.push(Row::Buttons(
                    self.extra_button(s, crate::extras::Item::Fullbright),
                    Some(self.extra_button(s, crate::extras::Item::DynamicLights)),
                ));
                // The floating V badge. It can be switched off from its own
                // long-press menu, and this is where it comes back.
                rows.push(Row::Header("In-game V badge"));
                rows.push(Row::Buttons(
                    self.extra_button(s, crate::extras::Item::VoltBadgeShow),
                    Some(self.extra_button(s, crate::extras::Item::VoltBadgeSize)),
                ));
                rows.push(Row::Buttons(
                    self.extra_button(s, crate::extras::Item::VoltBadgeOpacity),
                    None,
                ));
                rows
            }
            Page::VoltQol => {
                let mut rows = vec![Row::Buttons(
                    button(
                        0.0,
                        0.0,
                        310.0,
                        tr("volt.atlas.open"),
                        Act::Push(Page::VoltAtlas),
                    ),
                    None,
                )];
                rows.extend(self.volt_custom_sections(s, crate::options_volt_pages::QOL_SECTIONS));
                rows
            }
            Page::VoiceSettings => {
                use crate::extras::{VOICE_MENU_KEY, VOICE_PTT_KEY};
                [
                    ("Main Menu", VOICE_MENU_KEY),
                    ("Mic Start Shortcut", VOICE_PTT_KEY),
                ]
                .into_iter()
                .map(|(caption, name)| {
                    let key = if self.selected_key == Some(name) {
                        "> ... <".to_owned()
                    } else {
                        let bound = s.extras.voice.key(name);
                        if bound == "key.keyboard.unknown" {
                            "Not bound".to_owned()
                        } else {
                            keybinds::display_name(bound).plain()
                        }
                    };
                    let label = Text::literal(format!("{caption}: {key}"));
                    Row::Buttons(button(0.0, 0.0, 310.0, label, Act::Key(name)), None)
                })
                .collect()
            }
            Page::VoiceMenu => {
                let v = &s.extras.voice;
                let tiny = |act: Act| button(0.0, 0.0, 24.0, Text::literal(""), act);
                vec![
                    Row::Note(if v.enabled {
                        format!("Voice chat: {}", self.voice_view.status)
                    } else {
                        "Voice chat is off (turn it on in Mods)".to_owned()
                    }),
                    Row::Buttons(
                        button(
                            0.0,
                            0.0,
                            150.0,
                            Text::literal("Settings"),
                            Act::Push(Page::VoiceOptions),
                        ),
                        Some(button(
                            0.0,
                            0.0,
                            150.0,
                            Text::literal("Group"),
                            Act::Push(Page::VoiceGroup),
                        )),
                    ),
                    Row::Four(
                        tiny(Act::VoiceMic),
                        tiny(Act::VoiceSound),
                        tiny(Act::VoiceHudIcon),
                        button(
                            0.0,
                            0.0,
                            110.0,
                            Text::literal(format!("Icon: {}", v.hud_corner.label())),
                            Act::VoiceHudCorner,
                        ),
                    ),
                ]
            }
            Page::VoiceGroup => {
                let view = &self.voice_view;
                let (name_now, pw_now) = if self.voice_editing_pw {
                    (
                        self.voice_group_name.clone(),
                        self.waypoint_name.value.clone(),
                    )
                } else {
                    (
                        self.waypoint_name.value.clone(),
                        self.voice_group_pw.clone(),
                    )
                };
                let shown = |s: &str, fallback: &str| {
                    if s.is_empty() {
                        fallback.to_owned()
                    } else {
                        s.to_owned()
                    }
                };
                let masked = "*".repeat(pw_now.chars().count());
                let mut rows = vec![
                    Row::Buttons(
                        button(
                            0.0,
                            0.0,
                            150.0,
                            Text::literal(format!("Name: {}", shown(&name_now, "(type above)"))),
                            Act::VoiceField(false),
                        ),
                        Some(button(
                            0.0,
                            0.0,
                            150.0,
                            Text::literal(format!("Password: {}", shown(&masked, "none"))),
                            Act::VoiceField(true),
                        )),
                    ),
                    Row::Buttons(
                        button(
                            0.0,
                            0.0,
                            150.0,
                            Text::literal("Create Group"),
                            Act::VoiceCreate,
                        ),
                        Some(button(
                            0.0,
                            0.0,
                            150.0,
                            Text::literal("Join Group"),
                            Act::VoiceJoin,
                        )),
                    ),
                ];
                if let Some(g) = &view.group {
                    rows.push(Row::Note(format!(
                        "In group: {} ({} players)",
                        g.name,
                        g.members.len()
                    )));
                    for (_, member) in g.members.iter().take(12) {
                        rows.push(Row::Note(member.clone()));
                    }
                    rows.push(Row::Buttons(
                        button(
                            0.0,
                            0.0,
                            150.0,
                            Text::literal("Leave Group"),
                            Act::VoiceLeave,
                        ),
                        Some(button(
                            0.0,
                            0.0,
                            150.0,
                            Text::literal("Refresh"),
                            Act::VoiceRefresh,
                        )),
                    ));
                } else {
                    rows.push(Row::Note("Groups on this server (tap to pick):".to_owned()));
                    for (i, g) in view.groups.iter().enumerate().take(8) {
                        let lock = if g.has_password { " [password]" } else { "" };
                        rows.push(Row::Buttons(
                            button(
                                0.0,
                                0.0,
                                310.0,
                                Text::literal(format!("{}{lock} ({})", g.name, g.members)),
                                Act::VoiceFill(i),
                            ),
                            None,
                        ));
                    }
                    rows.push(Row::Buttons(
                        button(0.0, 0.0, 150.0, Text::literal("Refresh"), Act::VoiceRefresh),
                        None,
                    ));
                }
                if !view.toast.is_empty() {
                    rows.push(Row::Note(view.toast.clone()));
                }
                rows.push(Row::Note(view.status.clone()));
                rows
            }
            Page::VoiceOptions => {
                let v = &s.extras.voice;
                let wide = |label: String, act: Act| {
                    Row::Buttons(button(0.0, 0.0, 150.0, Text::literal(label), act), None)
                };
                let pair = |a: String, x: Act, b: String, y: Act| {
                    Row::Buttons(
                        button(0.0, 0.0, 150.0, Text::literal(a), x),
                        Some(button(0.0, 0.0, 150.0, Text::literal(b), y)),
                    )
                };
                let on = |b: bool| if b { "ON" } else { "OFF" };
                vec![
                    pair(
                        format!("Microphone: {}", on(v.mic)),
                        Act::VoiceMic,
                        format!("Sound: {}", on(v.sound)),
                        Act::VoiceSound,
                    ),
                    pair(
                        format!("Mic Volume: {}%", v.mic_volume),
                        Act::VoiceMicVolume,
                        format!("Speaker: {}%", v.speaker_volume),
                        Act::VoiceSpeakerVolume,
                    ),
                    pair(
                        format!("Screen Icon: {}", v.hud_icon_label()),
                        Act::VoiceHudIcon,
                        format!("Corner: {}", v.hud_corner.label()),
                        Act::VoiceHudCorner,
                    ),
                    wide("Microphone Permission".to_owned(), Act::MicPermission),
                ]
            }
            Page::VoltReplay => {
                let mut rows = vec![
                    Row::Header("Volt Replay \u{2014} Session Recorder"),
                    Row::Buttons(
                        self.volt_custom_button(s, crate::options_volt_pages::VoltAct::QolReplay),
                        Some(self.volt_custom_button(
                            s,
                            crate::options_volt_pages::VoltAct::QolReplayButton,
                        )),
                    ),
                    Row::Header("While on, every server and world session is saved"),
                    Row::Header("to this instance's replays folder."),
                    Row::Header("The on-screen Replay Button floats over the HUD"),
                    Row::Header("with Start / Pause / End. Drag it anywhere. Hold"),
                    Row::Header("it a moment, then drag: up-down resizes it,"),
                    Row::Header("left-right changes its opacity."),
                    Row::Header("Watching opens Replay Studio: the game HUD gets"),
                    Row::Header("out of the way, a free spectator camera starts"),
                    Row::Header("behind your recorded self, and the editor dock"),
                    Row::Header("sits at the bottom. Camera keyframe paths hang"),
                    Row::Header("in the world as a red spline."),
                    Row::Header("The dock: MARK timeline markers, +KF camera"),
                    Row::Header("keyframes (frame shots calmly \u{2014} pause allowed;"),
                    Row::Header("each adds 5s of flight), PATH flies their spline"),
                    Row::Header("smoothly on its own clock, LAPSE x16-x64"),
                    Row::Header("timelapse (with PATH: a cinematic timelapse;"),
                    Row::Header("shaders stay on), MUSIC continuous soundtrack,"),
                    Row::Header("LOOP, and RENDER exports an MP4 to"),
                    Row::Header("replays/exports \u{2014} all on-device."),
                    Row::Header("Transport: speeds x0.1-x64, POV/FREE camera."),
                    Row::Header("Watch a replay \u{2014} it plays right here, in the game:"),
                ];
                if s.replays.is_empty() {
                    rows.push(Row::Note("No replays recorded yet.".to_string()));
                }
                for (i, r) in s.replays.iter().enumerate() {
                    rows.push(Row::Buttons(
                        button(
                            0.0,
                            0.0,
                            310.0,
                            Text::literal(format!("Watch: {}", r.title)),
                            Act::WatchReplay(i),
                        ),
                        None,
                    ));
                    rows.push(Row::Note(r.line.clone()));
                }
                rows
            }
            Page::VoltChat => {
                let mut rows = vec![Row::Buttons(
                    button(0.0, 0.0, 310.0, tr("options.chat"), Act::Push(Page::Chat)),
                    None,
                )];
                rows.extend(self.volt_custom_sections(s, crate::options_volt_pages::CHAT_SECTIONS));
                rows
            }
            Page::VoltMods => {
                let mut rows = vec![Row::Buttons(
                    button(
                        0.0,
                        0.0,
                        310.0,
                        tr("horizon.pages.open.mods"),
                        Act::Push(Page::Mods),
                    ),
                    None,
                )];
                rows.extend(self.volt_custom_sections(s, crate::options_volt_pages::MODS_SECTIONS));
                rows
            }
            Page::Waypoints => {
                let mut rows = self.extra_section_rows(s, crate::extras::waypoint_rows());
                rows.push(Row::Header("Saved Waypoints"));
                let add_btn = if let Some((_, _, [x, y, z])) = &self.waypoint_context {
                    button(
                        0.0,
                        0.0,
                        150.0,
                        Text::literal(format!("+ Add Here ({x}, {y}, {z})")),
                        Act::AddWaypoint,
                    )
                } else {
                    inactive(button(
                        0.0,
                        0.0,
                        150.0,
                        Text::literal("+ Add Here (In World)"),
                        Act::AddWaypoint,
                    ))
                };
                let color_btn = self.extra_button(s, crate::extras::Item::WaypointNewColor);
                rows.push(Row::Buttons(add_btn, Some(color_btn)));

                if let Some((scope, _, _)) = &self.waypoint_context {
                    let indices = s.volt_waypoints.scoped_indices(scope);
                    if indices
                        .iter()
                        .any(|&i| s.volt_waypoints.entries[i].is_death)
                    {
                        rows.push(Row::Buttons(
                            button(
                                0.0,
                                0.0,
                                310.0,
                                Text::literal("Clear Death Waypoints"),
                                Act::ClearDeathWaypoints,
                            ),
                            None,
                        ));
                    }
                    if indices.is_empty() {
                        rows.push(Row::Note(
                            "No waypoints saved in this world yet — enter a name above and tap + Add Here."
                                .into(),
                        ));
                    } else {
                        for idx in indices {
                            let wp = &s.volt_waypoints.entries[idx];
                            let dim = crate::volt_features::short_dimension_label(&wp.dimension);
                            rows.push(Row::Note(format!(
                                "{}  [{}, {}, {} · {dim}]",
                                wp.name, wp.x, wp.y, wp.z
                            )));
                            let [r, g, b] = wp.color.rgb();
                            let state_txt = if wp.enabled { "Shown" } else { "Hidden" };
                            let toggle = button(
                                0.0,
                                0.0,
                                145.0,
                                Text::literal(format!("{}: {state_txt}", wp.name)),
                                Act::ToggleWaypoint(idx),
                            );
                            let col = button(
                                0.0,
                                0.0,
                                55.0,
                                Text::literal(wp.color.label()).with_color(
                                    0xFF00_0000
                                        | (u32::from(r) << 16)
                                        | (u32::from(g) << 8)
                                        | u32::from(b),
                                ),
                                Act::CycleWaypointColor(idx),
                            );
                            let tp = button(
                                0.0,
                                0.0,
                                50.0,
                                Text::literal("TP/Copy"),
                                Act::TeleportWaypoint(idx),
                            );
                            let del = button(
                                0.0,
                                0.0,
                                45.0,
                                Text::literal("Del").with_color(rgba(248, 113, 113, 255)),
                                Act::DeleteWaypoint(idx),
                            );
                            rows.push(Row::Four(toggle, col, tp, del));
                        }
                    }
                } else {
                    rows.push(Row::Note(
                        "Join a world or server to manage its waypoints.".into(),
                    ));
                }
                rows
            }
            Page::Horizon => {
                let open =
                    |key: &str, page: Page| button(0.0, 0.0, 150.0, tr(key), Act::Push(page));
                let mut rows = vec![
                    Row::Header("Volt Core Suites"),
                    Row::Buttons(
                        open("volt.boost.button", Page::VoltBoost),
                        Some(open("volt.visuals.button", Page::VoltVisuals)),
                    ),
                    Row::Buttons(
                        open("volt.qol.button", Page::VoltQol),
                        Some(open("volt.chat.button", Page::VoltChat)),
                    ),
                    Row::Header("World Navigation & Maps"),
                    Row::Buttons(
                        open("horizon.pages.open.waypoints", Page::Waypoints),
                        Some(open("horizon.pages.open.minimap", Page::Minimap)),
                    ),
                    Row::Buttons(
                        button(
                            0.0,
                            0.0,
                            310.0,
                            tr("volt.atlas.open"),
                            Act::Push(Page::VoltAtlas),
                        ),
                        None,
                    ),
                    Row::Header("Graphics, Input & Horizon Engine"),
                    Row::Buttons(
                        open("horizon.pages.open.graphics", Page::Graphics),
                        Some(open(
                            "horizon.pages.open.graphics_advanced",
                            Page::GraphicsAdvanced,
                        )),
                    ),
                    Row::Buttons(
                        open("horizon.pages.open.shader_packs", Page::ShaderPacks),
                        Some(open("horizon.pages.open.controller", Page::Controller)),
                    ),
                    Row::Buttons(
                        open("horizon.pages.open.extras", Page::Extras),
                        Some(button(
                            0.0,
                            0.0,
                            150.0,
                            Text::literal("Touch Controls..."),
                            Act::Push(Page::Touch),
                        )),
                    ),
                    Row::Buttons(
                        open("horizon.pages.open.mods", Page::Mods),
                        Some(if s.extras.no_ai {
                            self.extra_button(s, crate::extras::Item::NoAi)
                        } else {
                            open("horizon.pages.open.agent", Page::Agent)
                        }),
                    ),
                    // Android ships without a Discord bridge, so no switch there.
                    // With AI off the NoAi switch is already in the row above.
                    Row::Buttons(
                        if cfg!(target_os = "android") {
                            self.extra_button(s, crate::extras::Item::NoAi)
                        } else {
                            self.extra_button(s, crate::extras::Item::DiscordPresence)
                        },
                        (!cfg!(target_os = "android") && !s.extras.no_ai)
                            .then(|| self.extra_button(s, crate::extras::Item::NoAi)),
                    ),
                ];
                if cfg!(target_os = "android") && s.extras.no_ai {
                    rows.pop();
                }
                rows
            }
            Page::Agent => {
                let mut rows = vec![Row::Buttons(
                    self.extra_button(s, crate::extras::Item::AgentControl),
                    Some(button(
                        0.0,
                        0.0,
                        150.0,
                        tr("horizon.agent.copy_details"),
                        Act::CopyAgentDetails,
                    )),
                )];
                rows.extend(self.agent_status.iter().cloned().map(Row::Note));
                rows
            }
            Page::Video => {
                let mut rows = vec![Row::Header("options.video.display.header")];
                rows.push(Row::Big(Opt::ExclusiveMode));
                rows.extend(pairs(&[
                    Opt::MaxFps,
                    Opt::Vsync,
                    Opt::InactivityFps,
                    Opt::GuiScale,
                    Opt::Fullscreen,
                    Opt::ExclusiveFullscreen,
                    Opt::Gamma,
                    Opt::GraphicsBackend,
                ]));
                rows.push(Row::Header("options.video.quality.header"));
                rows.push(Row::Big(Opt::Preset));
                rows.extend(pairs(&[
                    Opt::BiomeBlend,
                    Opt::RenderDistance,
                    Opt::ChunkBuilder,
                    Opt::SimulationDistance,
                    Opt::SmoothLighting,
                    Opt::Clouds,
                    Opt::Particles,
                    Opt::Mipmaps,
                    Opt::EntityShadows,
                    Opt::EntityDistance,
                    Opt::MenuBlur,
                    Opt::CloudRange,
                    Opt::CutoutLeaves,
                    Opt::ImprovedTransparency,
                    Opt::TextureFiltering,
                    Opt::MaxAnisotropy,
                    Opt::WeatherRadius,
                ]));
                rows.push(Row::Header("options.video.preferences.header"));
                rows.extend(pairs(&[
                    Opt::Autosave,
                    Opt::Vignette,
                    Opt::AttackIndicator,
                    Opt::ChunkFade,
                ]));
                self.filter_option_rows(rows)
            }
            Page::Sound => {
                // SoundOptionsScreen, without Audio Device: Horizon opens the
                // output device itself and cannot switch it.
                let mut rows = vec![Row::Big(Opt::Volume(0))];
                let others: Vec<Opt> = (1..SOUND_SOURCES.len()).map(Opt::Volume).collect();
                rows.extend(pairs(&others));
                // Sound captions ("Show Subtitles") are gone from Volt; the
                // option is no longer offered on any page.
                rows.extend(pairs(&[Opt::DirectionalAudio]));
                rows.extend(pairs(&[Opt::MusicFrequency, Opt::MusicToast]));
                rows.push(Row::Big(Opt::SoundDevice));
                rows
            }
            Page::Skin => {
                // SkinCustomizationScreen: the seven layers, then Main Hand.
                let mut opts: Vec<Opt> = (0..MODEL_PART_KEYS.len()).map(Opt::ModelPart).collect();
                opts.push(Opt::MainHand);
                pairs(&opts)
            }
            Page::Online => {
                // OnlineOptionsScreen without the Xbox and friends-list parts.
                let mut rows = vec![Row::Header("options.online.friends.header")];
                rows.extend(pairs(&[Opt::InGameNotification, Opt::SharePresence]));
                rows.push(Row::Header("options.online.servers.header"));
                rows.push(Row::Big(Opt::AllowServerListing));
                rows.push(Row::Header("options.online.realms.header"));
                rows.push(Row::Big(Opt::RealmsNotifications));
                rows
            }
            Page::Controls => {
                let mut rows = vec![Row::Buttons(
                    button(
                        0.0,
                        0.0,
                        150.0,
                        tr("options.mouse_settings"),
                        Act::Push(Page::Mouse),
                    ),
                    Some(button(
                        0.0,
                        0.0,
                        150.0,
                        tr("controls.keybinds"),
                        Act::Push(Page::KeyBinds),
                    )),
                )];
                // The touch mouse deserves a tab of its own, not a row buried
                // under Controls: size, opacity and speed are things players
                // change while playing, so they must be one tap from here.
                #[cfg(target_os = "android")]
                rows.push(Row::Buttons(
                    button(
                        0.0,
                        0.0,
                        150.0,
                        tr("volt.pages.mouse"),
                        Act::Push(Page::MouseSettings),
                    ),
                    Some(button(
                        0.0,
                        0.0,
                        150.0,
                        Text::literal("Customize layout..."),
                        Act::TouchControls,
                    )),
                ));
                #[cfg(target_os = "android")]
                rows.insert(0, Row::Big(Opt::AndroidInputMode));
                let controls = vanilla_control_options();
                #[cfg(target_os = "android")]
                let controls = {
                    let mut controls = controls;
                    controls.push(Opt::TouchAutoSprint);
                    controls
                };
                rows.extend(pairs(&controls));
                self.filter_option_rows(rows)
            }
            Page::Touch => {
                let mut rows = vec![Row::Big(Opt::TouchPreset), Row::Big(Opt::TouchMode)];
                rows.extend(pairs(&[
                    Opt::TouchCrosshairGestures,
                    Opt::TouchSensitivity,
                    Opt::TouchSensitivityHorizontal,
                    Opt::TouchSensitivityVertical,
                    Opt::TouchOffhand,
                    Opt::TouchShield,
                    Opt::TouchButtonScale,
                    Opt::TouchCircleSize,
                    Opt::TouchAttackSide,
                    Opt::DebugGuiScale,
                    Opt::TouchAnalog,
                    Opt::TouchJoystick,
                    Opt::TouchSprintButton,
                    Opt::TouchSprintToggle,
                    Opt::TouchInventoryControls,
                    Opt::TouchInteract,
                    Opt::TouchMouseSensitivity,
                    Opt::AndroidGyroscope,
                    Opt::AndroidGyroSensitivity,
                    Opt::TouchLeftHand,
                    Opt::TouchSwapJumpSneak,
                ]));
                #[cfg(target_os = "android")]
                rows.push(Row::Buttons(
                    button(
                        0.0,
                        0.0,
                        310.0,
                        Text::literal("Customize layout..."),
                        Act::TouchControls,
                    ),
                    None,
                ));
                self.filter_option_rows(rows)
            }
            Page::Controller => {
                let mut rows = vec![Row::Buttons(
                    button(
                        0.0,
                        0.0,
                        310.0,
                        tr("horizon.pages.open.controller_binds"),
                        Act::Push(Page::PadBinds),
                    ),
                    None,
                )];
                rows.extend(pairs(&[
                    Opt::PadEnabled,
                    Opt::PadVibration,
                    Opt::PadAdaptiveTriggers,
                    Opt::PadLightbar,
                    Opt::PadLookSensitivity,
                    Opt::PadToggleSneak,
                    Opt::PadInvertX,
                    Opt::PadInvertY,
                    Opt::PadMoveDeadzone,
                    Opt::PadLookDeadzone,
                    Opt::PadGlyphs,
                    Opt::PadMenuNav,
                    Opt::PadKeyboard,
                ]));
                rows
            }
            Page::Mouse => pairs(MOUSE_OPTIONS),
            Page::MouseSettings => pairs(MOUSE_SETTINGS_OPTIONS),
            Page::Chat => pairs(&[
                Opt::ChatVisibility,
                Opt::ChatColors,
                Opt::ChatLinks,
                Opt::ChatLinksPrompt,
                Opt::ChatOpacity,
                Opt::TextBackgroundOpacity,
                Opt::ChatScale,
                Opt::ChatLineSpacing,
                Opt::ChatWidth,
                Opt::ChatHeightFocused,
                Opt::ChatHeightUnfocused,
                Opt::AutoSuggestions,
                Opt::HideMatchedNames,
                Opt::ReducedDebugInfo,
                Opt::OnlySecureChat,
                Opt::SaveChatDrafts,
            ]),
            Page::Accessibility => {
                let mut rows = vec![Row::Buttons(
                    option_widget(s, Opt::Narrator, 0.0, 0.0, 150.0),
                    Some(button(
                        0.0,
                        0.0,
                        150.0,
                        tr("options.controls"),
                        Act::Push(Page::Controls),
                    )),
                )];
                rows.extend(pairs(&ACCESSIBILITY_OPTIONS[1..]));
                rows
            }
            Page::Font => pairs(&[Opt::ForceUnicode, Opt::JapaneseGlyphs]),
            Page::Mods => {
                // Volt Replay leads the list: Volt's built-in session
                // recorder, toggled like any other mod. Its Settings button
                // opens Volt QoL, where the toggle also lives.
                let replay_label = Text::literal("Volt Replay 1.0.0: ".to_owned())
                    .append(on_off(s.extras.volt_qol.replay_buffer));
                let replay = Row::Buttons(
                    button(
                        0.0,
                        0.0,
                        150.0,
                        replay_label,
                        Act::VoltCustom(crate::options_volt_pages::VoltAct::QolReplay),
                    ),
                    Some(button(
                        0.0,
                        0.0,
                        150.0,
                        tr("horizon.mods.settings"),
                        Act::Push(Page::VoltReplay),
                    )),
                );
                let voice_label = Text::literal("Voice Chat 0.1: ".to_owned())
                    .append(on_off(s.extras.voice.enabled));
                let voice = Row::Buttons(
                    button(0.0, 0.0, 150.0, voice_label, Act::ToggleVoice),
                    Some(button(
                        0.0,
                        0.0,
                        150.0,
                        tr("horizon.mods.settings"),
                        Act::Push(Page::VoiceSettings),
                    )),
                );
                // Every built-in Volt engine mod (the 51-mod catalog) is a
                // row here too: they are compiled into this game, so the
                // player switches them without installing anything. Ids the
                // native or bundled lists already added are skipped, since
                // those rows carry their own settings page.
                let volt_rows: Vec<Row> = {
                    let query = self.settings_search.value.trim().to_lowercase();
                    let have: Vec<&str> = s.mods.installed.iter().map(|m| m.id.as_str()).collect();
                    let mut rows = Vec::new();
                    for id in crate::volt_mods::VoltModId::ALL {
                        let meta = id.meta();
                        if have.contains(&meta.slug) {
                            continue;
                        }
                        if !query.is_empty()
                            && !meta.title.to_lowercase().contains(&query)
                            && !meta.summary.to_lowercase().contains(&query)
                            && !meta.category.label().to_lowercase().contains(&query)
                        {
                            continue;
                        }
                        let label = Text::literal(format!("{} {}: ", meta.title, meta.version))
                            .append(on_off(s.extras.mod_catalog.is_on(id)));
                        rows.push(Row::Buttons(
                            button(0.0, 0.0, 310.0, label, Act::ToggleVoltMod(id)),
                            None,
                        ));
                        // The mods that own a knob show it right under their
                        // switch, so "no configuration option" is answered
                        // where the mod is turned on. Filtered out by the
                        // caption when a search is running.
                        let knobs: &[crate::extras::Item] = match id {
                            crate::volt_mods::VoltModId::MotionBlur => &[
                                crate::extras::Item::MotionBlurStrength,
                                crate::extras::Item::MotionBlurAlgorithm,
                                crate::extras::Item::MotionBlurProfile,
                                crate::extras::Item::MotionBlurRefreshScale,
                            ],
                            crate::volt_mods::VoltModId::HitReg => {
                                &[crate::extras::Item::HitRegReadout]
                            }
                            _ => &[],
                        };
                        for knob in knobs {
                            let caption = knob.caption().to_lowercase();
                            if !query.is_empty()
                                && !caption.contains(&query)
                                && !meta.title.to_lowercase().contains(&query)
                            {
                                continue;
                            }
                            rows.push(Row::Buttons(self.extra_button(s, *knob), None));
                        }
                    }
                    rows
                };
                if s.mods.installed.is_empty() {
                    // Still say there are no installed mods; the built-in Volt
                    // rows follow the note.
                    return std::iter::once(voice)
                        .chain(std::iter::once(replay))
                        .chain(std::iter::once(Row::Header("horizon.mods.empty")))
                        .chain(volt_rows)
                        .collect();
                }
                std::iter::once(voice)
                    .chain(std::iter::once(replay))
                    .chain(s.mods.installed.iter().enumerate().map(|(i, installed)| {
                        let mut label = Text::literal(format!("{}: ", installed.title))
                            .append(on_off(s.mods.is_on(i)));
                        if installed.problem.as_deref() == Some(crate::mod_list::NOT_BUILT) {
                            label = label.append(tr("horizon.mods.not_built"));
                        } else if installed.problem.is_some() {
                            label = label.append(tr("horizon.mods.stopped"));
                        } else if installed.dev {
                            label = label.append(tr("horizon.mods.dev"));
                        }
                        let dead = installed.dev || installed.id.is_empty();
                        // A running mod with a settings page (capability
                        // `ui`) gets its own button beside the toggle.
                        if installed.has_settings || installed.native.is_some() {
                            let toggle = button(0.0, 0.0, 150.0, label, Act::ToggleMod(i));
                            let settings = button(
                                0.0,
                                0.0,
                                150.0,
                                tr("horizon.mods.settings"),
                                Act::ModSettings(i),
                            );
                            Row::Buttons(
                                if dead { inactive(toggle) } else { toggle },
                                Some(settings),
                            )
                        } else {
                            let widget = button(0.0, 0.0, 310.0, label, Act::ToggleMod(i));
                            Row::Buttons(if dead { inactive(widget) } else { widget }, None)
                        }
                    }))
                    .chain(volt_rows)
                    .collect()
            }
            Page::NativeMod(i) => self.native_rows(s, i),
            Page::ShaderPacks => {
                if s.shader_packs.is_empty() {
                    return vec![Row::Header("horizon.shader_packs.empty")];
                }
                let picked = s
                    .shader_packs
                    .iter()
                    .position(|p| p.file == s.horizon.shader_pack);
                let options = picked.and_then(|i| {
                    let pack = &s.shader_packs[i];
                    let act = match pack.kind {
                        crate::shader_pack_list::Kind::Classic => Act::ShaderOptions,
                        _ if pack.options.is_empty() => return None,
                        crate::shader_pack_list::Kind::Horizon => Act::NativePackOptions(i),
                    };
                    let label = tr("horizon.shader_options.open");
                    Some(Row::Buttons(button(0.0, 0.0, 310.0, label, act), None))
                });
                options
                    .into_iter()
                    .chain(s.shader_packs.iter().enumerate().map(|(i, pack)| {
                        let kind = match pack.kind {
                            crate::shader_pack_list::Kind::Horizon => {
                                lang::get("horizon.shader_packs.kind_horizon")
                            }
                            crate::shader_pack_list::Kind::Classic => String::new(),
                        };
                        let label = Text::literal(format!("{}{kind}: ", pack.title))
                            .append(on_off(s.horizon.shader_pack == pack.file));
                        Row::Buttons(button(0.0, 0.0, 310.0, label, Act::PickShaderPack(i)), None)
                    }))
                    .collect()
            }
            Page::ShaderOptions => shader_option_rows(s),
            Page::NativePackOptions(i, at) => native_pack_option_rows(s, i, at),
            _ => {
                let _ = s;
                Vec::new()
            }
        }
    }

    fn volt_shader_rows(&self, s: &Settings) -> Vec<Row> {
        use crate::extras::Item;
        use crate::options_volt_pages::VoltAct;
        #[derive(Clone, Copy)]
        enum Entry {
            Item(Item),
            Volt(VoltAct),
            Slider(Opt),
            BigSlider(Opt),
        }
        let master = Row::Buttons(
            button(
                0.0,
                0.0,
                310.0,
                Text::literal(format!(
                    "{}: {}",
                    Item::VoltShaderEnable.caption(),
                    Item::VoltShaderEnable.value(&s.extras)
                )),
                Act::Extra(Item::VoltShaderEnable),
            ),
            None,
        );
        if !s.extras.volt_shaders.enabled {
            return vec![master];
        }
        let mut rows = vec![master];
        let query = self.settings_search.value.trim().to_lowercase();
        let entry_matches = |entry: Entry| -> bool {
            if query.is_empty() {
                return true;
            }
            match entry {
                Entry::Item(item) => {
                    item.caption().to_lowercase().contains(&query)
                        || item.description().to_lowercase().contains(&query)
                        || item.value(&s.extras).to_lowercase().contains(&query)
                }
                Entry::Volt(act) => {
                    act.caption().to_lowercase().contains(&query)
                        || act.description().to_lowercase().contains(&query)
                        || act.value(&s.extras).to_lowercase().contains(&query)
                }
                Entry::Slider(opt) | Entry::BigSlider(opt) => {
                    lang::get(opt.caption()).to_lowercase().contains(&query)
                        || lang::get(&opt.tooltip_key(s))
                            .to_lowercase()
                            .contains(&query)
                }
            }
        };
        if query.is_empty()
            || entry_matches(Entry::Item(Item::VoltShaderProfile))
            || entry_matches(Entry::Item(Item::VoltShaderReset))
        {
            rows.push(Row::Buttons(
                self.extra_button(s, Item::VoltShaderProfile),
                Some(self.extra_button(s, Item::VoltShaderReset)),
            ));
        }
        let sections: &[(&str, &[Entry])] = &[
            (
                "BSL & Complementary Style & Comfort",
                &[
                    Entry::Volt(VoltAct::ShaderStyle),
                    Entry::Volt(VoltAct::ShaderEyeComfort),
                    Entry::Volt(VoltAct::ShaderAutoPbr),
                    Entry::Volt(VoltAct::ShaderGlowingOres),
                    Entry::Volt(VoltAct::ShaderOreGlow),
                    Entry::Volt(VoltAct::ShaderCloudShadows),
                ],
            ),
            (
                "3D Clouds, Milky Way & Atmosphere",
                &[
                    Entry::Volt(VoltAct::ShaderCloudsMode),
                    Entry::Volt(VoltAct::ShaderCloudCoverage),
                    Entry::Item(Item::VoltShaderCustomSky),
                    Entry::Item(Item::VoltShaderSunHalo),
                    Entry::Item(Item::VoltShaderAurora),
                    Entry::Volt(VoltAct::ShaderNightSkyPlus),
                    Entry::Volt(VoltAct::ShaderRainbow),
                    Entry::Item(Item::VoltShaderDepthHaze),
                    Entry::BigSlider(Opt::VoltShaderSunsetGlow),
                ],
            ),
            (
                "Moving Vegetation & Wind",
                &[
                    Entry::Item(Item::VoltShaderWavePlants),
                    Entry::Item(Item::VoltShaderWaveLeaves),
                    Entry::Item(Item::VoltShaderWaveWater),
                    Entry::Item(Item::VoltShaderStormWind),
                    Entry::Slider(Opt::VoltShaderWindSpeed),
                    Entry::Slider(Opt::VoltShaderWindStrength),
                ],
            ),
            (
                "Lighting & Shadows",
                &[
                    Entry::Item(Item::VoltShaderSunShading),
                    Entry::Item(Item::VoltShaderFoliageGlow),
                    Entry::Slider(Opt::VoltShaderShadowRichness),
                    Entry::Item(Item::VoltShaderRainWetness),
                    Entry::Item(Item::VoltShaderTorchStyle),
                    Entry::Slider(Opt::VoltShaderTorchIntensity),
                    Entry::BigSlider(Opt::VoltShaderEmissiveGlow),
                ],
            ),
            (
                "Water, Foam & Reflections",
                &[
                    Entry::Item(Item::VoltShaderWaterRipples),
                    Entry::Volt(VoltAct::ShaderWaterFoam),
                    Entry::Item(Item::VoltShaderWaterGlint),
                    Entry::Item(Item::VoltShaderClearWater),
                    Entry::Item(Item::VoltShaderUnderwaterRefract),
                    Entry::BigSlider(Opt::VoltShaderWaterReflection),
                ],
            ),
            (
                "Post-Processing & Color Grading",
                &[
                    Entry::Item(Item::VoltShaderTonemap),
                    Entry::Item(Item::VoltShaderBloom),
                    Entry::Item(Item::VoltShaderSunRays),
                    Entry::Item(Item::VoltShaderVignette),
                    Entry::Slider(Opt::VoltShaderVibrance),
                    Entry::Slider(Opt::VoltShaderSaturation),
                    Entry::Slider(Opt::VoltShaderContrast),
                    Entry::Slider(Opt::VoltShaderExposure),
                    Entry::BigSlider(Opt::VoltShaderWarmth),
                ],
            ),
        ];
        let to_half_widget = |entry: Entry| -> Widget {
            match entry {
                Entry::Item(item) => self.extra_button(s, item),
                Entry::Volt(act) => self.volt_custom_button(s, act),
                Entry::Slider(opt) | Entry::BigSlider(opt) => {
                    option_widget(s, opt, 0.0, 0.0, 150.0)
                }
            }
        };
        for &(header, entries) in sections {
            let mut section_rows = Vec::new();
            let mut left: Option<Widget> = None;
            for &entry in entries {
                if !entry_matches(entry) {
                    continue;
                }
                match entry {
                    Entry::BigSlider(opt) => {
                        if let Some(prev) = left.take() {
                            section_rows.push(Row::Buttons(prev, None));
                        }
                        section_rows.push(Row::Big(opt));
                    }
                    half => {
                        let w = to_half_widget(half);
                        if let Some(prev) = left.take() {
                            section_rows.push(Row::Buttons(prev, Some(w)));
                        } else {
                            left = Some(w);
                        }
                    }
                }
            }
            if let Some(prev) = left.take() {
                section_rows.push(Row::Buttons(prev, None));
            }
            if !section_rows.is_empty() {
                rows.push(Row::Header(header));
                rows.extend(section_rows);
            }
        }
        rows
    }
    /// Build every widget of the current page.
    fn layout(&mut self, s: &Settings, w: f32, h: f32) -> (Vec<Widget>, f32, f32, f32) {
        let mut out = Vec::new();
        let page = self.page();
        let cx = (w / 2.0).floor();
        if self.has_settings_search(s) {
            self.settings_search.x = cx - 100.0;
            self.settings_search.y = 17.0;
        }
        if matches!(page, Page::Waypoints | Page::VoiceGroup) {
            self.waypoint_name.x = cx - 100.0;
            self.waypoint_name.y = 17.0;
        }
        let done = |y: f32| button(cx - 100.0, y, 200.0, tr("gui.done"), Act::Done);
        // (list top, list bottom, content height)
        let (mut top, mut bottom, mut content) = (33.0, h - 33.0, 0.0);
        match page {
            Page::Main => {
                out.push(Widget {
                    x: 0.0,
                    y: 12.0,
                    w,
                    h: 9.0,
                    kind: WKind::Text {
                        text: tr("options.title"),
                        color: u32::MAX,
                        centered: true,
                    },
                    list: false,
                });
                out.push(option_widget(s, Opt::Fov, cx - 154.0, 29.0, 150.0));
                out.push(button(
                    cx + 4.0,
                    29.0,
                    150.0,
                    tr("options.online"),
                    Act::Push(Page::Online),
                ));
                let entries = [
                    ("options.skinCustomisation", Some(Page::Skin)),
                    ("options.sounds", Some(Page::Sound)),
                    ("options.video", Some(Page::Graphics)),
                    ("options.controls", Some(Page::Controls)),
                    ("options.language", Some(Page::Language)),
                    ("options.chat", Some(Page::Chat)),
                    ("options.resourcepack", Some(Page::Packs)),
                    ("options.accessibility", Some(Page::Accessibility)),
                    ("horizon.pages.mods", Some(Page::Mods)),
                    ("horizon.pages.open.horizon_settings", Some(Page::VoltGlass)),
                    ("options.credits_and_attribution", Some(Page::Credits)),
                ];
                let rows = entries.len().div_ceil(2) as f32;
                let gy = (61.0 + 30.0f32).min(h - 33.0 - rows * 24.0);
                for (i, (key, page)) in entries.iter().enumerate() {
                    let x = cx - 158.0 + 4.0 + (i % 2) as f32 * 158.0;
                    let y = gy + (i / 2) as f32 * 24.0;
                    let b = button(x, y, 150.0, tr(key), page.map_or(Act::None, Act::Push));
                    out.push(if page.is_some() { b } else { inactive(b) });
                }
                out.push(done(h - 27.0));
                top = 0.0;
                bottom = 0.0;
            }
            Page::Credits => {
                // CreditsAndAttributionScreen: the title header, three 210-wide
                // buttons 8 apart (HeaderAndFooterLayout: 30 below the header
                // unless the footer is closer), Done.
                out.push(Widget {
                    x: 0.0,
                    y: 12.0,
                    w,
                    h: 9.0,
                    kind: WKind::Text {
                        text: tr(Self::title(page)),
                        color: u32::MAX,
                        centered: true,
                    },
                    list: false,
                });
                let y = (33.0 + 30.0f32).min(h - 33.0 - 76.0);
                let x = cx - 105.0;
                out.push(button(
                    x,
                    y,
                    210.0,
                    tr("credits_and_attribution.button.credits"),
                    Act::Credits,
                ));
                // ConfirmLinkScreen to minecraft.net: Horizon opens no links.
                for (i, key) in [
                    "credits_and_attribution.button.attribution",
                    "credits_and_attribution.button.licenses",
                ]
                .into_iter()
                .enumerate()
                {
                    let y = y + 28.0 * (i + 1) as f32;
                    out.push(inactive(button(x, y, 210.0, tr(key), Act::None)));
                }
                out.push(done(h - 27.0));
                top = 0.0;
                bottom = 0.0;
            }
            Page::KeyBinds => {
                top = 38.0;
                out.push(Widget {
                    x: 0.0,
                    y: 4.0,
                    w,
                    h: 9.0,
                    kind: WKind::Text {
                        text: tr(Self::title(page)),
                        color: u32::MAX,
                        centered: true,
                    },
                    list: false,
                });
                let keypad = s.keypad.enabled;
                if keypad {
                    // Only while the on-screen keypad is the active profile:
                    // the bar sat on top of the binding list otherwise, and
                    // the keypad is switched on from Controls, not from here.
                    top = 64.0;
                    out.push(button(
                        cx - 150.0,
                        39.0,
                        300.0,
                        Text::literal("Input profile: D-pad / keypad"),
                        Act::KeyboardProfile,
                    ));
                }
                let label = |name: &str| {
                    crate::keypad::ACTIONS
                        .iter()
                        .find(|a| a.0 == name)
                        .map_or_else(|| lang::get(name), |a| a.1.to_owned())
                };
                let mut mappings: Vec<(&str, &str)> = if keypad {
                    crate::keypad::ACTIONS
                        .iter()
                        .map(|a| (a.0, "movement"))
                        .collect()
                } else {
                    MAPPINGS.iter().map(|(n, _, c)| (*n, *c)).collect()
                };
                let query = self.settings_search.value.trim().to_lowercase();
                let controlling_on = s
                    .extras
                    .mod_catalog
                    .is_on(crate::volt_mods::VoltModId::Controlling);
                let kb_filter = if controlling_on {
                    self.keybind_filter
                } else {
                    0
                };
                mappings.retain(|(name, _)| {
                    let bound = if keypad {
                        s.keypad
                            .keys(name)
                            .first()
                            .cloned()
                            .unwrap_or_else(|| "key.keyboard.unknown".into())
                    } else {
                        s.keys.get(name).to_owned()
                    };
                    if kb_filter == 1 {
                        let has_conflict = if keypad {
                            crate::keypad::ACTIONS.iter().any(|a| {
                                a.0 != *name
                                    && s.keypad.keys(a.0).contains(&bound)
                                    && bound != "key.keyboard.unknown"
                            })
                        } else {
                            !s.keys.conflicts(name).is_empty()
                        };
                        if !has_conflict {
                            return false;
                        }
                    } else if kb_filter == 2 && bound != "key.keyboard.unknown" {
                        return false;
                    }
                    if query.is_empty() {
                        return true;
                    }
                    if let Some(kq) = query.strip_prefix("key:") {
                        let kq = kq.trim();
                        return keybinds::display_name(&bound)
                            .plain()
                            .to_lowercase()
                            .contains(kq);
                    }
                    label(name).to_lowercase().contains(&query)
                        || (controlling_on
                            && keybinds::display_name(&bound)
                                .plain()
                                .to_lowercase()
                                .contains(&query))
                });
                mappings.sort_by(|a, b| {
                    let ca = CATEGORIES.iter().position(|c| *c == a.1).unwrap_or(99);
                    let cb = CATEGORIES.iter().position(|c| *c == b.1).unwrap_or(99);
                    ca.cmp(&cb).then_with(|| label(a.0).cmp(&label(b.0)))
                });
                let row_left = cx - 170.0;
                let scrollbar_x = row_left + 340.0 + 6.0 + 2.0;
                // VideoSettingsScreen.addTitle: a changed graphics API needs a restart.
                if page == Page::Video && s.horizon.api != s.startup_api {
                    out.push(Widget {
                        x: 0.0,
                        y: 15.0,
                        w,
                        h: 9.0,
                        kind: WKind::Text {
                            text: tr("options.restartRequired"),
                            color: rgba(223, 80, 80, 255),
                            centered: true,
                        },
                        list: false,
                    });
                }
                let list_start = out.len();
                let mut y = top + 2.0 - self.scroll;
                let mut last_category = "";
                for (name, category) in mappings {
                    if category != last_category {
                        last_category = category;
                        let label =
                            Text::translate(&format!("key.category.minecraft.{category}"), &[])
                                .with_style(&Style {
                                    bold: Some(true),
                                    underlined: Some(true),
                                    ..Style::default()
                                });
                        out.push(Widget {
                            x: 0.0,
                            y: y + 7.0,
                            w,
                            h: 9.0,
                            kind: WKind::Text {
                                text: label,
                                color: u32::MAX,
                                centered: true,
                            },
                            list: false,
                        });
                        y += 20.0;
                    }
                    out.push(Widget {
                        x: row_left + 2.0,
                        y: y + 6.0,
                        w: 200.0,
                        h: 9.0,
                        kind: WKind::Text {
                            text: if keypad {
                                Text::literal(label(name))
                            } else {
                                tr(name)
                            },
                            color: u32::MAX,
                            centered: false,
                        },
                        list: false,
                    });
                    let key = if keypad {
                        s.keypad
                            .keys(name)
                            .first()
                            .cloned()
                            .unwrap_or_else(|| "key.keyboard.unknown".into())
                    } else {
                        s.keys.get(name).to_owned()
                    };
                    let mut message = keybinds::display_name(&key);
                    let conflicts: Vec<_> = if keypad {
                        crate::keypad::ACTIONS
                            .iter()
                            .filter(|a| {
                                a.0 != name
                                    && s.keypad.keys(a.0).contains(&key)
                                    && key != "key.keyboard.unknown"
                            })
                            .map(|a| a.0)
                            .collect()
                    } else {
                        s.keys.conflicts(name)
                    };
                    if !conflicts.is_empty() {
                        message = Text::literal("[ ")
                            .append(message.with_color(text::WHITE))
                            .append(" ]")
                            .with_color(text::YELLOW);
                    }
                    if self.selected_key == Some(name) {
                        message = Text::literal("> ")
                            .append(message.with_style(&Style {
                                color: Some(text::WHITE),
                                underlined: Some(true),
                                ..Style::default()
                            }))
                            .append(" <")
                            .with_color(text::YELLOW);
                    }
                    let reset_x = scrollbar_x - 50.0 - 10.0;
                    let change_x = reset_x - 5.0 - 75.0;
                    let name_static = if keypad {
                        crate::keypad::ACTIONS
                            .iter()
                            .find(|a| a.0 == name)
                            .map_or("", |a| a.0)
                    } else {
                        MAPPINGS.iter().find(|m| m.0 == name).map_or("", |m| m.0)
                    };
                    out.push(button(change_x, y, 75.0, message, Act::Key(name_static)));
                    if !conflicts.is_empty() {
                        out.push(Widget {
                            x: change_x - 6.0,
                            y: y + 1.0,
                            w: 3.0,
                            h: 18.0,
                            kind: WKind::Text {
                                text: Text::empty(),
                                color: rgba(255, 255, 0, 255),
                                centered: false,
                            },
                            list: false,
                        });
                    }
                    let reset = button(
                        reset_x,
                        y,
                        50.0,
                        tr("controls.reset"),
                        Act::ResetKey(name_static),
                    );
                    out.push(
                        if (keypad && !s.keypad.bindings.contains_key(name))
                            || (!keypad && s.keys.is_default(name))
                        {
                            inactive(reset)
                        } else {
                            reset
                        },
                    );
                    y += 20.0;
                }
                content = y + self.scroll - top + 2.0;
                out[list_start..].iter_mut().for_each(|w| w.list = true);
                out.push(button(
                    cx - 154.0,
                    h - 27.0,
                    150.0,
                    tr("controls.resetAll"),
                    Act::ResetKeys,
                ));
                out.push(button(cx + 4.0, h - 27.0, 150.0, tr("gui.done"), Act::Done));
            }
            Page::PadBinds => {
                out.push(Widget {
                    x: 0.0,
                    y: 12.0,
                    w,
                    h: 9.0,
                    kind: WKind::Text {
                        text: tr(Self::title(page)),
                        color: u32::MAX,
                        centered: true,
                    },
                    list: false,
                });
                let row_left = cx - 170.0;
                let scrollbar_x = row_left + 340.0 + 6.0 + 2.0;
                let list_start = out.len();
                let mut y = top + 2.0 - self.scroll;
                let pad = &s.controller;
                for (action, _) in gamepad::ACTIONS {
                    out.push(Widget {
                        x: row_left + 2.0,
                        y: y + 6.0,
                        w: 200.0,
                        h: 9.0,
                        kind: WKind::Text {
                            text: tr(gamepad::action_caption(action)),
                            color: u32::MAX,
                            centered: false,
                        },
                        list: false,
                    });
                    let mut message = match pad.binding(action) {
                        Some(b) => {
                            let [r, g, bl] = b.color(self.pad_style);
                            Text::literal(b.label(self.pad_style))
                                .with_color(u32::from(r) << 16 | u32::from(g) << 8 | u32::from(bl))
                        }
                        None => tr("key.keyboard.unknown"),
                    };
                    if pad.conflicts(action) {
                        message = Text::literal("[ ")
                            .append(message)
                            .append(" ]")
                            .with_color(text::YELLOW);
                    }
                    if self.selected_pad_action == Some(*action) {
                        message = Text::literal("> ")
                            .append(message.with_style(&Style {
                                underlined: Some(true),
                                ..Style::default()
                            }))
                            .append(" <")
                            .with_color(text::YELLOW);
                    }
                    let reset_x = scrollbar_x - 50.0 - 10.0;
                    let change_x = reset_x - 5.0 - 75.0;
                    out.push(button(change_x, y, 75.0, message, Act::PadKey(action)));
                    let reset = button(
                        reset_x,
                        y,
                        50.0,
                        tr("controls.reset"),
                        Act::ResetPadKey(action),
                    );
                    out.push(if pad.is_default(action) {
                        inactive(reset)
                    } else {
                        reset
                    });
                    y += 20.0;
                }
                content = y + self.scroll - top + 2.0;
                out[list_start..].iter_mut().for_each(|w| w.list = true);
                out.push(button(
                    cx - 154.0,
                    h - 27.0,
                    150.0,
                    tr("controls.resetAll"),
                    Act::ResetPadKeys,
                ));
                out.push(button(cx + 4.0, h - 27.0, 150.0, tr("gui.done"), Act::Done));
            }
            Page::Language => {
                top = 36.0;
                bottom = h - 53.0;
                out.push(Widget {
                    x: 0.0,
                    y: 4.0,
                    w,
                    h: 9.0,
                    kind: WKind::Text {
                        text: tr(Self::title(page)),
                        color: u32::MAX,
                        centered: true,
                    },
                    list: false,
                });
                self.language_search.x = cx - 100.0;
                self.language_search.y = 17.0;
                let query = self.language_search.value.to_lowercase();
                let current = self
                    .language_choice
                    .clone()
                    .unwrap_or_else(|| s.language.clone());
                if std::mem::take(&mut self.center_language)
                    && let Some(i) = self.languages.iter().position(|l| l.code == current)
                {
                    // AbstractSelectionList.centerScrollOn.
                    self.scroll = (i as f32 * 18.0 + 9.0 - (bottom - top) / 2.0).max(0.0);
                }
                let list_start = out.len();
                let mut y = top + 2.0 - self.scroll;
                for l in &self.languages {
                    if !query.is_empty()
                        && !l.label().to_lowercase().contains(&query)
                        && !l.code.contains(&query)
                    {
                        continue;
                    }
                    out.push(Widget {
                        x: cx - 110.0,
                        y,
                        w: 220.0,
                        h: 18.0,
                        kind: WKind::LanguageRow {
                            label: Text::literal(l.label()),
                            selected: l.code == current,
                            code: l.code.clone(),
                        },
                        list: false,
                    });
                    y += 18.0;
                }
                content = y + self.scroll - top + 2.0;
                out[list_start..].iter_mut().for_each(|w| w.list = true);
                out.push(Widget {
                    x: 0.0,
                    y: h - 45.0,
                    w,
                    h: 9.0,
                    kind: WKind::Text {
                        text: tr("options.languageAccuracyWarning"),
                        color: rgba(0xBA, 0xBA, 0xBA, 255),
                        centered: true,
                    },
                    list: false,
                });
                out.push(button(
                    cx - 154.0,
                    h - 28.0,
                    150.0,
                    tr("options.font"),
                    Act::Push(Page::Font),
                ));
                out.push(button(cx + 4.0, h - 28.0, 150.0, tr("gui.done"), Act::Done));
            }
            // Drawn by `pack_screen`.
            Page::Packs => {}
            _ => {
                let header_input = self.has_settings_search(s) && page != Page::KeyBinds
                    || page == Page::Waypoints;
                if header_input {
                    top = 38.0;
                }
                out.push(Widget {
                    x: 0.0,
                    y: if header_input { 4.0 } else { 12.0 },
                    w,
                    h: 9.0,
                    kind: WKind::Text {
                        text: Self::pack_page_title(s, page)
                            .unwrap_or_else(|| tr(Self::title(page))),
                        color: u32::MAX,
                        centered: true,
                    },
                    list: false,
                });
                let list_start = out.len();
                let mut y = top + 2.0 - self.scroll;
                for row in self.list_rows(s) {
                    match row {
                        Row::Header(key) => {
                            let padding = if y + self.scroll <= top + 2.0 {
                                0.0
                            } else {
                                18.0
                            };
                            let label = tr(key).with_style(&Style {
                                bold: Some(true),
                                underlined: Some(true),
                                ..Style::default()
                            });
                            out.push(Widget {
                                x: 0.0,
                                y: y + 2.0 + padding + 4.0,
                                w,
                                h: 9.0,
                                kind: WKind::Text {
                                    text: label,
                                    color: u32::MAX,
                                    centered: true,
                                },
                                list: false,
                            });
                            y += padding + 18.0;
                        }
                        Row::Note(text) => {
                            out.push(Widget {
                                x: 0.0,
                                y: y + 4.0,
                                w,
                                h: 9.0,
                                kind: WKind::Text {
                                    text: Text::literal(text),
                                    color: 0xFFA0A0A0,
                                    centered: true,
                                },
                                list: false,
                            });
                            y += 16.0;
                        }
                        Row::Big(opt) => {
                            out.push(option_widget(s, opt, cx - 155.0, y + 2.0, 310.0));
                            y += 25.0;
                        }
                        Row::Pair(a, b) => {
                            out.push(option_widget(s, a, cx - 155.0, y + 2.0, 150.0));
                            if let Some(b) = b {
                                out.push(option_widget(s, b, cx + 5.0, y + 2.0, 150.0));
                            }
                            y += 25.0;
                        }
                        Row::Buttons(mut a, b) => {
                            a.x = cx - 155.0;
                            a.y = y + 2.0;
                            out.push(a);
                            if let Some(mut b) = b {
                                b.x = cx + 5.0;
                                b.y = y + 2.0;
                                out.push(b);
                            }
                            y += 25.0;
                        }
                        Row::Four(mut a, mut b, mut c, mut d) => {
                            let mut rx = cx - 155.0;
                            for part in [&mut a, &mut b, &mut c, &mut d] {
                                part.x = rx;
                                part.y = y + 2.0;
                                rx += part.w + 5.0;
                            }
                            out.extend([a, b, c, d]);
                            y += 25.0;
                        }
                    }
                }
                content = y + self.scroll - top + 2.0;
                out[list_start..].iter_mut().for_each(|w| w.list = true);
                let folder = match page {
                    Page::Mods => Some(("horizon.mods.open_folder", Act::OpenModFolder)),
                    Page::ShaderPacks => Some(("pack.openFolder", Act::OpenShaderPackFolder)),
                    Page::ShaderOptions => Some(("controls.reset", Act::ShaderReset)),
                    Page::NativePackOptions(i, _) => {
                        Some(("controls.reset", Act::NativePackReset(i)))
                    }
                    _ => None,
                };
                if let Some((label, act)) = folder {
                    out.push(button(cx - 154.0, h - 27.0, 150.0, tr(label), act));
                    out.push(button(cx + 4.0, h - 27.0, 150.0, tr("gui.done"), Act::Done));
                } else {
                    out.push(done(h - 27.0));
                }
            }
        }
        // Layout may change the offset (language centering), or the list may
        // shrink after a resize/search. Correct the rows in this same frame.
        let previous_scroll = self.scroll;
        self.clamp_scroll(top, bottom, content);
        for widget in &mut out {
            if widget.list {
                widget.y += previous_scroll - self.scroll;
            }
        }
        (out, top, bottom, content)
    }
    fn clamp_scroll(&mut self, top: f32, bottom: f32, content: f32) {
        let max = (content - (bottom - top)).max(0.0);
        self.scroll = self.scroll.clamp(0.0, max);
    }
    pub fn draw(
        &mut self,
        s: &Settings,
        batch: &mut HudBatch,
        atlas: &HudAtlas,
        cursor: (f32, f32),
    ) {
        let (w, h) = (batch.width, batch.height);
        if let Some(error) = &self.resource_error {
            ui::menu_background(batch, atlas, 0.0, 0.0, w, h, self.in_world);
            let title = tr("resourcePack.load_fail");
            batch.text_styled(
                atlas,
                &title,
                ((w - atlas.font.width_text(&title)) / 2.0).floor(),
                30.0,
                u32::MAX,
                true,
            );
            let lines = atlas.font.split(&Text::literal(error), (w - 50.0).max(1.0));
            let limit = ((h - 110.0) / 9.0).max(1.0) as usize;
            for (i, line) in lines.iter().take(limit).enumerate() {
                batch.text_styled(
                    atlas,
                    line,
                    ((w - atlas.font.width_text(line)) / 2.0).floor(),
                    60.0 + i as f32 * 9.0,
                    u32::MAX,
                    true,
                );
            }
            ui::button(
                batch,
                atlas,
                w / 2.0 - 100.0,
                h - 28.0,
                200.0,
                20.0,
                &tr("gui.done"),
                true,
                ui::hovered(cursor, w / 2.0 - 100.0, h - 28.0, 200.0, 20.0),
            );
            return;
        }
        if let Some(level) = Self::graphics_level(self.page()) {
            self.graphics.binding = self.selected_key;
            self.graphics
                .draw(level, s, batch, atlas, cursor, self.in_world);
            return;
        }
        if self.page() == Page::VoltGlass {
            self.volt_glass.binding = self.selected_key;
            self.volt_glass.draw(s, batch, atlas, cursor, self.in_world);
            return;
        }
        if self.page() == Page::ModMenu {
            self.mod_menu.draw(s, batch, atlas, cursor, self.in_world);
            return;
        }
        if matches!(
            self.page(),
            Page::VoiceMenu | Page::VoiceOptions | Page::VoiceGroup
        ) {
            self.draw_voice_menu(s, batch, atlas, cursor);
            return;
        }
        if self.page() == Page::Mods {
            self.draw_mods_glass(s, batch, atlas, cursor);
            return;
        }
        if self.page() == Page::VoltAtlas {
            ui::menu_background(batch, atlas, 0.0, 0.0, w, h, self.in_world);
            let title_t = tr(Self::title(Page::VoltAtlas));
            batch.text_styled(
                atlas,
                &title_t,
                ((w - atlas.font.width_text(&title_t)) / 2.0).floor(),
                10.0,
                u32::MAX,
                true,
            );
            // The master Waypoints toggle wins here too, and no world
            // context means NO waypoints — `is_none_or` used to spill
            // every world's waypoints onto the map whenever the context
            // was missing, and the map ignored the off toggle entirely.
            let wp_list: Vec<(String, [f64; 3], [u8; 3])> = s
                .volt_waypoints
                .entries
                .iter()
                .filter(|wp| {
                    s.extras.waypoints
                        && wp.enabled
                        && self
                            .waypoint_context
                            .as_ref()
                            .is_some_and(|(sc, dm, _)| wp.scope == *sc && wp.dimension == *dm)
                })
                .map(|wp| {
                    (
                        wp.name.clone(),
                        [f64::from(wp.x), f64::from(wp.y), f64::from(wp.z)],
                        wp.color.rgb(),
                    )
                })
                .collect();
            self.world_atlas
                .draw_screen(batch, atlas, &s.extras.volt_qol, &wp_list);
            ui::button(
                batch,
                atlas,
                w - 110.0,
                h - 24.0,
                98.0,
                18.0,
                &tr("gui.done"),
                true,
                ui::hovered(cursor, w - 110.0, h - 24.0, 98.0, 18.0),
            );
            return;
        }
        if self.page() == Page::Packs {
            self.watch_data_packs(atlas, (w, h));
            ui::menu_background(batch, atlas, 0.0, 0.0, w, h, self.in_world);
            let blink = self.pack_focus.elapsed().as_millis() as u64;
            let m = crate::screen_draw::Measure(&atlas.font);
            let mouse = (cursor.0.floor() as i32, cursor.1.floor() as i32);
            let packs = self.packs(atlas, (w, h));
            let mut draws = packs.draw(&m, mouse, blink);
            packs.bind_icons(&mut draws, atlas, &mut batch.patches);
            crate::screen_draw::paint(batch, atlas, &draws);
            return;
        }
        let (widgets, top, bottom, content) = self.layout(s, w, h);
        let in_world = self.in_world;
        ui::menu_background(batch, atlas, 0.0, 0.0, w, h, in_world);
        let list = bottom > top;
        if list {
            ui::list_background(batch, atlas, top, bottom, in_world);
        }
        let visible = |wd: &Widget| !wd.list || (wd.y < bottom && wd.y + wd.h > top);
        let mut tooltip = None;
        for wd in &widgets {
            if !visible(wd) {
                continue;
            }
            let start = batch.vertices.len();
            let hover = ui::hovered(cursor, wd.x, wd.y, wd.w, wd.h)
                && (!wd.list || cursor.1 >= top && cursor.1 < bottom);
            // A pack's option: its label within the widget (the name shortened), and on hover
            // the whole label when it was, then what the pack says of it.
            let shader = s.shader_options.as_ref();
            let shader_option = match &wd.kind {
                WKind::Button {
                    act: Act::ShaderOption(name),
                    ..
                }
                | WKind::ShaderSlider { name, .. } => Some(name),
                _ => None,
            };
            let fitted = shader.zip(shader_option).map(|(o, name)| {
                o.option_label_within(name, wd.w - 8.0, |t| atlas.font.width_text(t))
            });
            if hover && let Some(o) = shader {
                let comment = match (&wd.kind, shader_option) {
                    (_, Some(name)) => o.comment(&format!("option.{name}")),
                    (
                        WKind::Button {
                            act: Act::ShaderScreen(screen),
                            ..
                        },
                        _,
                    ) => o.comment(&format!("screen.{screen}")),
                    (
                        WKind::Button {
                            act: Act::ShaderProfile,
                            ..
                        },
                        _,
                    ) => o.comment("profile"),
                    _ => None,
                };
                let whole = shader_option
                    .filter(|_| fitted.as_ref().is_some_and(|f| f.1))
                    .map(|name| o.option_label(name));
                let lines: Vec<Text> = whole
                    .into_iter()
                    .chain(comment)
                    .flat_map(|t| atlas.font.split(&t, 200.0))
                    .collect();
                if !lines.is_empty() {
                    tooltip = Some(lines);
                }
            }
            if hover {
                let pack_text = match &wd.kind {
                    WKind::Button {
                        act: Act::NativePackOption(pack, option),
                        ..
                    } => s
                        .shader_packs
                        .get(*pack)
                        .and_then(|p| p.options.get(*option))
                        .map(|o| &o.description),
                    WKind::Button {
                        act: Act::Push(Page::NativePackOptions(pack, at)),
                        ..
                    } => s
                        .shader_packs
                        .get(*pack)
                        .and_then(|p| p.pages.get(usize::from(*at)))
                        .map(|p| &p.description),
                    _ => None,
                };
                if let Some(text) = pack_text.filter(|t| !t.is_empty()) {
                    tooltip = Some(atlas.font.split(&Text::literal(text), 170.0));
                }
            }
            if hover {
                if let WKind::Button {
                    act: Act::Extra(item),
                    ..
                } = &wd.kind
                {
                    tooltip = Some(atlas.font.split(&Text::literal(item.description()), 170.0));
                }
                if let WKind::Button {
                    act: Act::VoltCustom(vact),
                    ..
                } = &wd.kind
                {
                    tooltip = Some(atlas.font.split(&Text::literal(vact.description()), 170.0));
                }
                if let WKind::Button {
                    act: Act::Push(page),
                    ..
                } = &wd.kind
                    && let Some(text) = horizon_page_tooltip(*page)
                {
                    tooltip = Some(atlas.font.split(&tr(text), 170.0));
                }
                let key = match &wd.kind {
                    WKind::Button {
                        act: Act::Cycle(opt),
                        ..
                    }
                    | WKind::Slider { opt, .. } => Some(opt.tooltip_key(s)),
                    WKind::Button {
                        act: Act::Push(Page::Language),
                        ..
                    } => Some("options.language.tooltip".into()),
                    WKind::Button {
                        act: Act::Push(Page::Accessibility),
                        ..
                    } => Some("options.accessibility.tooltip".into()),
                    _ => None,
                };
                if let Some(key) = key.filter(|key| lang::has(key)) {
                    tooltip = Some(atlas.font.split(&tr(&key), 170.0));
                }
                if let WKind::Button {
                    act: Act::Cycle(Opt::GraphicsBackend),
                    ..
                } = &wd.kind
                {
                    tooltip = Some(atlas.font.split(&graphics_api_tooltip(s), 170.0));
                }
                if let WKind::Button {
                    act: Act::Cycle(opt),
                    ..
                } = &wd.kind
                    && !opt.available()
                {
                    tooltip = Some(atlas.font.split(&tr("horizon.options.unavailable"), 170.0));
                }
                if let WKind::Button {
                    act: Act::ToggleMod(i),
                    ..
                } = &wd.kind
                    && let Some(installed) = s.mods.installed.get(*i)
                {
                    let description = installed
                        .problem
                        .as_deref()
                        .unwrap_or(&installed.description);
                    tooltip = Some(atlas.font.split(
                        &Text::literal(format!("{}\n{description}", installed.title)),
                        170.0,
                    ));
                }
            }
            match &wd.kind {
                WKind::Button { label, active, act } => {
                    let label = fitted.as_ref().map_or(label, |f| &f.0);
                    ui::button(batch, atlas, wd.x, wd.y, wd.w, wd.h, label, *active, hover);
                    if hover && let Act::Key(name) = act {
                        let conflicts = s.keys.conflicts(name);
                        if !conflicts.is_empty() {
                            let names = conflicts
                                .iter()
                                .map(|c| lang::get(c))
                                .collect::<Vec<_>>()
                                .join(", ");
                            let full = Text::translate(
                                "controls.keybinds.duplicateKeybinds",
                                &[Text::literal(names)],
                            );
                            tooltip = Some(
                                full.plain()
                                    .split('\n')
                                    .map(|l| Text::literal(l.to_owned()))
                                    .collect::<Vec<_>>(),
                            );
                        }
                    }
                }
                WKind::Slider { label, value, opt } => {
                    let dragging = self.dragging == Some(*opt);
                    let shown = self.slider_shown(*opt, *value);
                    ui::slider_dragging(
                        batch,
                        atlas,
                        wd.x,
                        wd.y,
                        wd.w,
                        label,
                        shown,
                        hover || dragging,
                        true,
                        dragging,
                    );
                }
                WKind::ShaderSlider { label, value, name } => {
                    let label = fitted.as_ref().map_or(label, |f| &f.0);
                    let held = self.shader_dragging.as_ref().filter(|(n, _)| n == name);
                    let dragging = held.is_some();
                    ui::slider_dragging(
                        batch,
                        atlas,
                        wd.x,
                        wd.y,
                        wd.w,
                        label,
                        held.map_or(*value, |h| h.1),
                        hover || dragging,
                        true,
                        dragging,
                    );
                }
                WKind::Text {
                    text,
                    color,
                    centered,
                } => {
                    if text.is_empty() {
                        batch.fill(atlas, wd.x, wd.y, wd.w, wd.h, *color);
                    } else if *centered {
                        let tw = atlas.font.width_text(text);
                        batch.text_styled(
                            atlas,
                            text,
                            wd.x + ((wd.w - tw) / 2.0).floor(),
                            wd.y,
                            *color,
                            true,
                        );
                    } else {
                        batch.text_styled(atlas, text, wd.x, wd.y, *color, true);
                    }
                }
                WKind::LanguageRow {
                    label, selected, ..
                } => {
                    let rect = [wd.x, wd.y, wd.w, wd.h];
                    crate::widgets::record_as(
                        &label.plain(),
                        rect,
                        true,
                        crate::widgets::Kind::Row,
                    );
                    crate::widgets::target_as(rect, crate::widgets::Kind::Row);
                    if *selected {
                        batch.fill(atlas, wd.x, wd.y, wd.w, wd.h, u32::MAX);
                        batch.fill(
                            atlas,
                            wd.x + 1.0,
                            wd.y + 1.0,
                            wd.w - 2.0,
                            wd.h - 2.0,
                            rgba(0, 0, 0, 255),
                        );
                    }
                    let tw = atlas.font.width_text(label);
                    batch.text_styled(
                        atlas,
                        label,
                        wd.x + ((wd.w - tw) / 2.0).floor(),
                        wd.y + 2.0 + 7.0 - 4.0,
                        u32::MAX,
                        true,
                    );
                }
            }
            if wd.list && (wd.y < top || wd.y + wd.h > bottom) {
                batch.clip_since(start, 0.0, top, w, bottom);
            }
        }
        if list {
            ui::separators(batch, atlas, top, bottom, in_world);
            let sx = self.scrollbar_x(w);
            ui::scrollbar(batch, atlas, sx, top, bottom, content, self.scroll);
        }
        if self.page() == Page::Language {
            let mut search = self.language_search.clone();
            search.draw(batch, atlas, None);
            if search.value.is_empty() && !search.focused {
                batch.text_styled(
                    atlas,
                    &tr("gui.language.search").with_color(text::GRAY).italic(),
                    search.text_x(),
                    search.text_y(),
                    u32::MAX,
                    true,
                );
            }
            self.language_search = search;
        }
        if self.has_settings_search(s) {
            let mut search = self.settings_search.clone();
            search.draw(batch, atlas, None);
            if search.value.is_empty() && !search.focused {
                batch.text_styled(
                    atlas,
                    &tr("horizon.options.search").with_color(text::GRAY).italic(),
                    search.text_x(),
                    search.text_y(),
                    u32::MAX,
                    true,
                );
            }
            self.settings_search = search;
            if self.page() == Page::KeyBinds {
                let fx = (w / 2.0).floor() + 106.0;
                let fy = 15.0;
                let fw = 84.0;
                let fh = 18.0;
                let flabel = match self.keybind_filter {
                    1 => Text::literal("Show: Conflicts").with_color(text::YELLOW),
                    2 => Text::literal("Show: Unbound").with_color(text::AQUA),
                    _ => Text::literal("Show: All"),
                };
                ui::button(
                    batch,
                    atlas,
                    fx,
                    fy,
                    fw,
                    fh,
                    &flabel,
                    true,
                    ui::hovered(cursor, fx, fy, fw, fh),
                );
            }
        }
        // The on-screen key list: a phone has no hardware key to press, so
        // tapping a binding opens this instead of waiting for one.
        if self.page() == Page::KeyBinds && self.key_picker.is_some() {
            self.draw_key_picker(batch, atlas, (w, h), cursor);
        }
        if matches!(self.page(), Page::Waypoints | Page::VoiceGroup) {
            let mut name_box = self.waypoint_name.clone();
            name_box.draw(batch, atlas, None);
            if name_box.value.is_empty() && !name_box.focused {
                batch.text_styled(
                    atlas,
                    &Text::literal(if self.page() == Page::VoiceGroup {
                        if self.voice_editing_pw {
                            "Password (optional)..."
                        } else {
                            "Group name..."
                        }
                    } else {
                        "Waypoint name (optional)..."
                    })
                    .with_color(text::GRAY)
                    .italic(),
                    name_box.text_x(),
                    name_box.text_y(),
                    u32::MAX,
                    true,
                );
            }
            self.waypoint_name = name_box;
        }
        if let Some(lines) = tooltip {
            ui::tooltip(batch, atlas, &lines, cursor);
        }
    }
    /// The Voice Chat menu: a compact card with switches and volume bars.
    /// Click targets are the plain widgets `layout` made.
    fn draw_voice_menu(
        &mut self,
        s: &Settings,
        batch: &mut HudBatch,
        atlas: &HudAtlas,
        cursor: (f32, f32),
    ) {
        use crate::graphics_style as style;
        use crate::voice_icons::{self, VoiceIcon};
        let (w, h) = (batch.width, batch.height);
        let (widgets, top, bottom, _) = self.layout(s, w, h);
        let in_world = self.in_world;
        ui::menu_background(batch, atlas, 0.0, 0.0, w, h, in_world);
        style::fill(batch, atlas, [0.0, 0.0, w, h], style::VEIL);
        let px = (w / 2.0 - 168.0).floor();
        style::panel(batch, atlas, [px, 6.0, 336.0, (h - 36.0).max(0.0)]);
        style::fill(batch, atlas, [px, 6.0, 336.0, 2.0], style::ACCENT);
        let title = Text::literal(match self.page() {
            Page::VoiceOptions => "VOICE CHAT SETTINGS",
            Page::VoiceGroup => "VOICE CHAT GROUPS",
            _ => "VOICE CHAT",
        });
        let tw = atlas.font.width_text(&title);
        batch.text_styled(atlas, &title, (w - tw) / 2.0, 14.0, style::WHITE, true);
        let v = &s.extras.voice;
        for wd in &widgets {
            if wd.list && (wd.y < top || wd.y + wd.h > bottom) {
                continue;
            }
            match &wd.kind {
                WKind::Button { label, active, act } => {
                    let rect = [wd.x, wd.y, wd.w, wd.h];
                    let hover = ui::hovered(cursor, wd.x, wd.y, wd.w, wd.h);
                    if matches!(act, Act::Done) {
                        style::button(batch, atlas, rect, label, (hover, *active, true));
                        continue;
                    }
                    style::fill(
                        batch,
                        atlas,
                        rect,
                        if hover { style::HOVER } else { style::GROUP },
                    );
                    style::ring(
                        batch,
                        atlas,
                        rect,
                        if hover { style::WHITE } else { style::EDGE },
                    );
                    let ty = wd.y + ((wd.h - 8.0) / 2.0).floor();
                    // The compact icon buttons of the main menu.
                    let icon = match act {
                        Act::VoiceMic => Some((VoiceIcon::Mic, v.mic, true)),
                        Act::VoiceSound => Some((VoiceIcon::Speaker, v.sound, true)),
                        Act::VoiceHudIcon => Some((VoiceIcon::Eye, v.hud_icon, true)),
                        _ => None,
                    };
                    if let (Some((glyph, on, _)), true) = (icon, wd.w < 40.0) {
                        let col = if on {
                            crate::voice_icons::LIGHT
                        } else {
                            style::MUTED
                        };
                        voice_icons::draw(
                            batch,
                            atlas,
                            glyph,
                            wd.x + (wd.w - 16.0) / 2.0,
                            wd.y + 2.0,
                            1.0,
                            col,
                            !on && glyph != VoiceIcon::Eye,
                        );
                        continue;
                    }
                    let switch = match act {
                        Act::VoiceMic => Some(("Microphone", v.mic)),
                        Act::VoiceSound => Some(("Sound", v.sound)),
                        _ => None,
                    };
                    if let Some((name, on)) = switch {
                        let name = Text::literal(name);
                        batch.text_styled(atlas, &name, wd.x + 8.0, ty, style::WHITE, true);
                        let pill = [wd.x + wd.w - 30.0, wd.y + 5.0, 24.0, 10.0];
                        style::switch_pill(batch, atlas, pill, if on { 1.0 } else { 0.0 }, on);
                        continue;
                    }
                    let level = match act {
                        Act::VoiceMicVolume => Some(v.mic_volume),
                        Act::VoiceSpeakerVolume => Some(v.speaker_volume),
                        _ => None,
                    };
                    if let Some(level) = level {
                        let bar = (wd.w - 4.0) * f32::from(level.min(200)) / 200.0;
                        let track = [wd.x + 2.0, wd.y + wd.h - 4.0, bar, 2.0];
                        style::fill(batch, atlas, track, style::ACCENT);
                    }
                    let lw = atlas.font.width_text(label);
                    let lx = wd.x + ((wd.w - lw) / 2.0).floor();
                    batch.text_styled(atlas, label, lx, ty, style::WHITE, true);
                }
                WKind::Text { text, .. } => {
                    let tw = atlas.font.width_text(text);
                    batch.text_styled(atlas, text, (w - tw) / 2.0, wd.y, style::MUTED, true);
                }
                _ => {}
            }
        }
    }
    /// `Page::Mods`, reskinned to the Volt Settings frosted-glass look.
    /// The classic widget geometry is reused untouched — every click
    /// target, `Act` and test fixture stays exactly where `layout` puts
    /// it — only the painting differs: a veiled backdrop, a frosted sheet
    /// behind the list, glass row cards with switch pills, and pill
    /// buttons for Settings/footer actions.
    fn draw_mods_glass(
        &mut self,
        s: &Settings,
        batch: &mut HudBatch,
        atlas: &HudAtlas,
        cursor: (f32, f32),
    ) {
        use crate::graphics_style as style;
        let (w, h) = (batch.width, batch.height);
        let (widgets, top, bottom, content) = self.layout(s, w, h);
        let in_world = self.in_world;
        ui::menu_background(batch, atlas, 0.0, 0.0, w, h, in_world);
        style::fill(batch, atlas, [0.0, 0.0, w, h], style::VEIL);
        let list = bottom > top;
        if list {
            // The frosted sheet behind the scrolling list.
            let px = (w / 2.0 - 170.0).max(4.0);
            let pw = (w - 2.0 * px).min(340.0);
            style::panel(batch, atlas, [px, top + 1.0, pw, bottom - top - 2.0]);
        }
        // Brand corner, as on Volt Settings.
        style::fill(batch, atlas, [10.0, 9.0, 6.0, 6.0], style::ACCENT);
        batch.text_styled(atlas, &Text::literal("Volt"), 19.0, 8.0, style::WHITE, true);
        batch.text_styled(
            atlas,
            &Text::literal("Mods"),
            10.0,
            18.0,
            style::MUTED,
            true,
        );
        // Counter corner: enabled over installed (Volt Replay included).
        let total = s.mods.installed.len() + 2;
        let on_total = (0..s.mods.installed.len())
            .filter(|&i| s.mods.is_on(i))
            .count()
            + usize::from(s.extras.volt_qol.replay_buffer)
            + usize::from(s.extras.voice.enabled);
        let counter = Text::literal(format!("{on_total}/{total} on"));
        let cw = atlas.font.width_text(&counter);
        batch.text_styled(atlas, &counter, w - cw - 10.0, 8.0, style::MUTED, true);
        // The search field. The rows *were* filtered by it, but this page
        // paints its own chrome and returned before the shared header drew
        // the box — so the filter existed and the user never got a search box.
        if self.has_settings_search(s) {
            let mut search = self.settings_search.clone();
            style::panel(
                batch,
                atlas,
                [
                    search.x - 4.0,
                    search.y - 3.0,
                    search.width + 8.0,
                    search.height + 6.0,
                ],
            );
            search.draw(batch, atlas, None);
            if search.value.is_empty() && !search.focused {
                batch.text_styled(
                    atlas,
                    &tr("horizon.options.search")
                        .with_color(style::MUTED)
                        .italic(),
                    search.text_x(),
                    search.text_y(),
                    u32::MAX,
                    true,
                );
            }
            self.settings_search = search;
        }
        let mut tooltip: Option<Vec<Text>> = None;
        for wd in &widgets {
            if wd.list && (wd.y + wd.h <= top || wd.y >= bottom) {
                continue;
            }
            let start = batch.vertices.len();
            let hover = ui::hovered(cursor, wd.x, wd.y, wd.w, wd.h)
                && (!wd.list || cursor.1 >= top && cursor.1 < bottom);
            match &wd.kind {
                WKind::Button { label, active, act } => {
                    let rect = [wd.x, wd.y, wd.w, wd.h];
                    // Rows with a state of their own become glass cards
                    // with a switch pill; everything else is a pill button.
                    let toggle = match act {
                        Act::ToggleMod(i) => s
                            .mods
                            .installed
                            .get(*i)
                            .map(|m| (m.title.clone(), s.mods.is_on(*i))),
                        Act::ToggleVoice => {
                            Some(("Voice Chat 1.0".to_owned(), s.extras.voice.enabled))
                        }
                        Act::VoltCustom(crate::options_volt_pages::VoltAct::QolReplay) => Some((
                            "Volt Replay 1.0.0".to_owned(),
                            s.extras.volt_qol.replay_buffer,
                        )),
                        Act::ToggleVoltMod(id) => {
                            Some((id.meta().title.to_owned(), s.extras.mod_catalog.is_on(*id)))
                        }
                        _ => None,
                    };
                    if let Some((title, on)) = toggle {
                        let face = if hover && *active {
                            style::HOVER
                        } else {
                            style::GROUP
                        };
                        style::fill(batch, atlas, rect, face);
                        style::ring(
                            batch,
                            atlas,
                            rect,
                            if hover && *active {
                                style::WHITE
                            } else {
                                style::EDGE
                            },
                        );
                        let col = if *active { style::WHITE } else { style::MUTED };
                        let ty = wd.y + ((wd.h - 8.0) / 2.0).floor();
                        let pill_w = 24.0;
                        let fitted = style::fit(atlas, &title, wd.w - pill_w - 18.0);
                        let shown = Text::literal(fitted);
                        batch.text_styled(atlas, &shown, wd.x + 6.0, ty, col, true);
                        // A problem or dev marker rides along, muted.
                        let note = match act {
                            Act::ToggleMod(i) => s.mods.installed.get(*i).and_then(|m| {
                                if m.problem.as_deref() == Some(crate::mod_list::NOT_BUILT) {
                                    Some(tr("horizon.mods.not_built"))
                                } else if m.problem.is_some() {
                                    Some(tr("horizon.mods.stopped"))
                                } else if m.dev {
                                    Some(tr("horizon.mods.dev"))
                                } else {
                                    None
                                }
                            }),
                            _ => None,
                        };
                        if let Some(note) = note {
                            let tw = atlas.font.width_text(&shown);
                            let nx = wd.x + 6.0 + tw + 3.0;
                            if nx < wd.x + wd.w - pill_w - 8.0 {
                                batch.text_styled(atlas, &note, nx, ty, style::MUTED, true);
                            }
                        }
                        let pr = [
                            wd.x + wd.w - pill_w - 5.0,
                            wd.y + ((wd.h - 10.0) / 2.0).floor(),
                            pill_w,
                            10.0,
                        ];
                        style::switch_pill(batch, atlas, pr, if on { 1.0 } else { 0.0 }, on);
                    } else {
                        let primary = matches!(act, Act::Done);
                        style::button(batch, atlas, rect, label, (hover, *active, primary));
                    }
                    if hover
                        && let Act::ToggleMod(i) = act
                        && let Some(m) = s.mods.installed.get(*i)
                    {
                        let description = m.problem.as_deref().unwrap_or(&m.description);
                        tooltip =
                            Some(atlas.font.split(
                                &Text::literal(format!("{}\n{description}", m.title)),
                                170.0,
                            ));
                    }
                    if hover && let Act::VoltCustom(vact) = act {
                        tooltip = Some(atlas.font.split(&Text::literal(vact.description()), 170.0));
                    }
                }
                WKind::Text { text, centered, .. } => {
                    if *centered {
                        let tw = atlas.font.width_text(text);
                        batch.text_styled(
                            atlas,
                            text,
                            wd.x + ((wd.w - tw) / 2.0).floor(),
                            wd.y,
                            style::SOFT,
                            true,
                        );
                    } else {
                        batch.text_styled(atlas, text, wd.x, wd.y, style::SOFT, true);
                    }
                }
                _ => {}
            }
            if wd.list && (wd.y < top || wd.y + wd.h > bottom) {
                batch.clip_since(start, 0.0, top, w, bottom);
            }
        }
        if list {
            let sx = self.scrollbar_x(w);
            if let Some((ty, th)) = style::scrollbar_thumb(top, bottom, content, self.scroll) {
                style::scroller(
                    batch,
                    atlas,
                    [sx, top, style::SCROLLER_W, bottom - top],
                    [sx, ty, style::SCROLLER_W, th],
                );
            }
        }
        if let Some(lines) = tooltip {
            ui::tooltip(batch, atlas, &lines, cursor);
        }
    }
    /// Mouse press/drag. Returns events for the game.
    pub fn click(
        &mut self,
        s: &mut Settings,
        atlas: &HudAtlas,
        x: f32,
        y: f32,
        size: (f32, f32),
        framebuffer: [i32; 2],
        drag: bool,
        right: bool,
    ) -> Vec<Event> {
        if self.resource_error.is_some() {
            if !drag
                && !right
                && ui::hovered((x, y), size.0 / 2.0 - 100.0, size.1 - 28.0, 200.0, 20.0)
            {
                self.resource_error = None;
                return vec![Event::ButtonClick];
            }
            return Vec::new();
        }
        if let Some(level) = Self::graphics_level(self.page()) {
            use crate::graphics_ui::Action;
            // Waiting on a key: a mouse button binds, as on Key Binds.
            if self.selected_key.is_some() && !drag {
                let button = if right {
                    winit::event::MouseButton::Right
                } else {
                    winit::event::MouseButton::Left
                };
                return self.bind_mouse(s, button);
            }
            let mut events = Vec::new();
            for action in self
                .graphics
                .click(level, s, (x, y), size, framebuffer, drag, right)
            {
                match action {
                    Action::ButtonClick => events.push(Event::ButtonClick),
                    Action::Changed => events.push(Event::Changed),
                    Action::SliderDrag => events.push(Event::SliderDrag),
                    Action::OpenAdvanced => self.push(Page::GraphicsAdvanced),
                    Action::OpenHdr => self.push(Page::GraphicsHdr),
                    Action::BindKey(name) => self.arm_binding(name),
                    Action::OpenSimple => {
                        if self.stack.len() >= 2
                            && self.stack[self.stack.len() - 2] == Page::Graphics
                        {
                            events.extend(self.back(s));
                        } else {
                            self.stack.pop();
                            self.push(Page::Graphics);
                        }
                    }
                    Action::Done => events.extend(self.back(s)),
                }
            }
            return events;
        }
        if self.page() == Page::VoltGlass {
            use crate::volt_settings_ui::VoltUiAction;
            if self.selected_key.is_some() && !drag {
                let button = if right {
                    winit::event::MouseButton::Right
                } else {
                    winit::event::MouseButton::Left
                };
                return self.bind_mouse(s, button);
            }
            let mut events = Vec::new();
            for action in self
                .volt_glass
                .click(s, (x, y), size, framebuffer, drag, right)
            {
                match action {
                    VoltUiAction::ButtonClick => events.push(Event::ButtonClick),
                    VoltUiAction::Changed => events.push(Event::Changed),
                    VoltUiAction::SliderDrag => events.push(Event::SliderDrag),
                    VoltUiAction::BindKey(name) => self.arm_binding(name),
                    VoltUiAction::OpenModMenu => {
                        self.push(Page::ModMenu);
                    }
                    VoltUiAction::OpenVideoSettings => {
                        self.push(Page::Graphics);
                    }
                    VoltUiAction::OpenShaderPacks => {
                        self.push(Page::ShaderPacks);
                        events.push(Event::ListShaderPacks);
                    }
                    VoltUiAction::OpenWaypointsManager => self.push(Page::Waypoints),
                    VoltUiAction::OpenWorldMap => self.push(Page::VoltAtlas),
                    VoltUiAction::OpenPadBinds => self.push(Page::PadBinds),
                    VoltUiAction::OpenAgent => self.push(Page::Agent),
                    VoltUiAction::OpenTouchEditor => {
                        #[cfg(target_os = "android")]
                        events.push(Event::TouchControls);
                        #[cfg(not(target_os = "android"))]
                        self.push(Page::Touch);
                    }
                    VoltUiAction::Done => events.extend(self.back(s)),
                }
            }
            return events;
        }
        if self.page() == Page::ModMenu {
            use crate::volt_mods::ModMenuAction;
            let mut events = Vec::new();
            for action in self.mod_menu.click(s, atlas, (x, y), size, drag, right) {
                match action {
                    ModMenuAction::ButtonClick => events.push(Event::ButtonClick),
                    ModMenuAction::Changed => events.push(Event::Changed),
                    ModMenuAction::OpenFolder => events.push(Event::OpenModFolder),
                    ModMenuAction::OpenWorldMap => self.push(Page::VoltAtlas),
                    ModMenuAction::OpenKeyBinds => self.push(Page::KeyBinds),
                    ModMenuAction::Done => events.extend(self.back(s)),
                }
            }
            return events;
        }
        if self.page() == Page::VoltAtlas {
            if drag {
                self.world_atlas.pointer_move(size, (x, y));
                return Vec::new();
            }
            if !right && ui::hovered((x, y), size.0 - 110.0, size.1 - 24.0, 98.0, 18.0) {
                let mut ev = vec![Event::ButtonClick];
                ev.extend(self.back(s));
                return ev;
            }
            let (mut changed, sfx) =
                self.world_atlas
                    .pointer_down(&mut s.extras.volt_qol, size, (x, y));
            if let Some(pos) = self.world_atlas.pending_waypoint.take()
                && let Some((scope, dim, _)) = &self.waypoint_context
            {
                s.volt_waypoints.add(
                    scope,
                    &format!("Atlas ({}, {})", pos[0], pos[2]),
                    dim,
                    pos,
                    s.extras.waypoint_new_color,
                );
                changed = true;
            }
            let mut ev = Vec::new();
            if sfx {
                ev.push(Event::ButtonClick);
            }
            if changed {
                ev.push(Event::Changed);
            }
            return ev;
        }
        if self.page() == Page::Packs {
            let mut events = Vec::new();
            if drag {
                self.packs(atlas, size).drag(y as f64);
                return events;
            }
            if right {
                return events;
            }
            let m = crate::screen_draw::Measure(&atlas.font);
            let p = self.packs(atlas, size);
            if p.button_at(&m, x as f64, y as f64) {
                events.push(Event::ButtonClick);
            }
            let before = p.search_focused();
            let action = p.click(&m, x as f64, y as f64);
            if !before && p.search_focused() {
                self.pack_focus = Instant::now();
            }
            match action {
                crate::pack_screen::Action::OpenFolder => events.push(match &self.data_pack_dir {
                    Some(dir) => Event::OpenDataPackFolder(dir.clone()),
                    None => Event::OpenPackFolder,
                }),
                crate::pack_screen::Action::Done => events.extend(self.back(s)),
                crate::pack_screen::Action::None => {}
            }
            return events;
        }
        // The key list is modal: while it is open it takes every tap. A tap
        // that misses the grid is swallowed rather than falling through to the
        // binding list drawn underneath, which used to re-arm the row and make
        // the next press bind it by accident.
        if self.key_picker.is_some() {
            if drag {
                return Vec::new();
            }
            if let Some(events) = self.click_key_picker(s, x, y, size) {
                return events;
            }
            // A tap beside the grid closes the list without binding. Phones
            // have no Escape, so this is the only way back out.
            self.key_picker = None;
            self.selected_key = None;
            return vec![Event::ButtonClick];
        }
        let (widgets, top, bottom, content) = self.layout(s, size.0, size.1);
        let mut events = Vec::new();
        if !drag && self.has_settings_search(s) {
            if self.page() == Page::KeyBinds {
                let fx = (size.0 / 2.0).floor() + 106.0;
                if ui::hovered((x, y), fx, 15.0, 84.0, 18.0) {
                    self.keybind_filter = if right {
                        (self.keybind_filter + 2) % 3
                    } else {
                        (self.keybind_filter + 1) % 3
                    };
                    self.scroll = 0.0;
                    events.push(Event::ButtonClick);
                    return events;
                }
            }
            let search = &mut self.settings_search;
            search.focused = ui::hovered((x, y), search.x, search.y, search.width, search.height);
            if search.focused {
                search.click(atlas, x, false, false);
                self.scroll = 0.0;
                events.push(Event::ButtonClick);
                return events;
            }
        }
        if !drag && matches!(self.page(), Page::Waypoints | Page::VoiceGroup) {
            let nb = &mut self.waypoint_name;
            nb.focused = ui::hovered((x, y), nb.x, nb.y, nb.width, nb.height);
            if nb.focused {
                nb.click(atlas, x, false, false);
                events.push(Event::ButtonClick);
                return events;
            }
        }
        if drag {
            if let Some(previous_y) = self.scrollbar_drag_y {
                if let Some((_, thumb)) = ui::scrollbar_thumb(top, bottom, content, self.scroll) {
                    let max = content - (bottom - top);
                    self.scroll = if y < top {
                        0.0
                    } else if y > bottom {
                        max
                    } else {
                        self.scroll + (y - previous_y) * max / (bottom - top - thumb)
                    };
                    self.clamp_scroll(top, bottom, content);
                    self.scrollbar_drag_y = Some(y);
                } else {
                    self.scrollbar_drag_y = None;
                }
                return events;
            }
            if let Some((name, at)) = &mut self.shader_dragging
                && let Some(wd) = widgets
                    .iter()
                    .find(|wd| matches!(&wd.kind, WKind::ShaderSlider { name: n, .. } if n == name))
                && let Some(options) = &mut s.shader_options
            {
                *at = ui::slider_value(wd.x, wd.w, x);
                options.set_position(name, *at);
            }
            if let Some(opt) = self.dragging
                && let Some(wd) = widgets
                    .iter()
                    .find(|wd| matches!(&wd.kind, WKind::Slider { opt: o, .. } if *o == opt))
            {
                let v = ui::slider_value(wd.x, wd.w, x);
                self.slider_value = Some((opt, v, Instant::now()));
                drag_slider(opt, s, v, &mut events);
            }
            return events;
        }
        // Controller Binds: a click cancels the wait.
        if self.selected_pad_action.take().is_some() {
            return events;
        }
        // Key Binds: a mouse button pressed while waiting binds it.
        if self.selected_key.is_some() {
            let button = if right {
                winit::event::MouseButton::Right
            } else {
                winit::event::MouseButton::Left
            };
            return self.bind_mouse(s, button);
        }
        // AbstractWidget accepts only the primary button. Rebinding above
        // accepts other mouse buttons, but is not a widget activation. A pack's option steps
        // back with the other one.
        if right {
            let name = widgets.iter().find_map(|wd| match &wd.kind {
                WKind::Button {
                    active: true,
                    act: Act::ShaderOption(name),
                    ..
                } if ui::hovered((x, y), wd.x, wd.y, wd.w, wd.h)
                    && !(wd.list && (y < top || y >= bottom)) =>
                {
                    Some(name.clone())
                }
                _ => None,
            });
            if let Some(name) = name
                && let Some(options) = &mut s.shader_options
            {
                options.cycle(&name, true);
                events.push(Event::ButtonClick);
            }
            let native = widgets.iter().find_map(|wd| match wd.kind {
                WKind::Button {
                    active: true,
                    act: Act::NativePackOption(pack, option),
                    ..
                } if ui::hovered((x, y), wd.x, wd.y, wd.w, wd.h)
                    && !(wd.list && (y < top || y >= bottom)) =>
                {
                    Some((pack, option))
                }
                _ => None,
            });
            if let Some((pack, option)) = native
                && let Some(entry) = s.shader_packs.get_mut(pack)
                && entry.step_option(option, true, false)
            {
                events.push(Event::ButtonClick);
                events.push(Event::NativePackOptions(pack));
            }
            return events;
        }
        if ui::scrollbar_thumb(top, bottom, content, self.scroll).is_some()
            && ui::hovered((x, y), self.scrollbar_x(size.0), top, 6.0, bottom - top)
        {
            self.scrollbar_drag_y = Some(y);
            return events;
        }
        for wd in widgets {
            if !ui::hovered((x, y), wd.x, wd.y, wd.w, wd.h) {
                continue;
            }
            if wd.list && (y < top || y >= bottom) {
                continue;
            }
            match wd.kind {
                WKind::Button {
                    active: true, act, ..
                } => {
                    events.push(Event::ButtonClick);
                    match act {
                        Act::Push(p) => {
                            if p == Page::ShaderPacks {
                                events.push(Event::ListShaderPacks);
                            }
                            if p == Page::VoltReplay {
                                events.push(Event::ListReplays);
                            }
                            self.push(p)
                        }
                        Act::Done => events.extend(self.back(s)),
                        Act::MicPermission => events.push(Event::RequestMicrophone),
                        Act::VoiceField(pw) => {
                            if self.voice_editing_pw {
                                self.voice_group_pw = self.waypoint_name.value.clone();
                            } else {
                                self.voice_group_name = self.waypoint_name.value.clone();
                            }
                            self.voice_editing_pw = pw;
                            let next = if pw {
                                self.voice_group_pw.clone()
                            } else {
                                self.voice_group_name.clone()
                            };
                            self.waypoint_name.set_value(&next);
                            self.waypoint_name.focused = true;
                        }
                        Act::VoiceFill(i) => {
                            if let Some(g) = self.voice_view.groups.get(i) {
                                self.voice_group_name = g.name.clone();
                                if !self.voice_editing_pw {
                                    let n = self.voice_group_name.clone();
                                    self.waypoint_name.set_value(&n);
                                }
                            }
                        }
                        Act::VoiceCreate | Act::VoiceJoin => {
                            if self.voice_editing_pw {
                                self.voice_group_pw = self.waypoint_name.value.clone();
                            } else {
                                self.voice_group_name = self.waypoint_name.value.clone();
                            }
                            let name = self.voice_group_name.trim().to_owned();
                            if !name.is_empty() {
                                let password = self.voice_group_pw.clone();
                                events.push(Event::Voice(if matches!(act, Act::VoiceCreate) {
                                    crate::voice::VoiceCmd::Create { name, password }
                                } else {
                                    crate::voice::VoiceCmd::Join { name, password }
                                }));
                            }
                        }
                        Act::VoiceLeave => events.push(Event::Voice(crate::voice::VoiceCmd::Leave)),
                        Act::VoiceRefresh => {
                            events.push(Event::Voice(crate::voice::VoiceCmd::Refresh))
                        }
                        Act::ToggleVoice
                        | Act::VoiceMic
                        | Act::VoiceSound
                        | Act::VoiceMicVolume
                        | Act::VoiceSpeakerVolume
                        | Act::VoiceHudIcon
                        | Act::VoiceHudCorner => {
                            use crate::extras::VoiceConfig;
                            let v = &mut s.extras.voice;
                            match act {
                                Act::ToggleVoice => v.enabled = !v.enabled,
                                Act::VoiceMic => v.mic = !v.mic,
                                Act::VoiceSound => v.sound = !v.sound,
                                Act::VoiceHudIcon => v.cycle_hud_icon(),
                                Act::VoiceHudCorner => v.hud_corner = v.hud_corner.cycle(right),
                                Act::VoiceMicVolume => {
                                    v.mic_volume = VoiceConfig::next_volume(v.mic_volume);
                                }
                                _ => {
                                    v.speaker_volume = VoiceConfig::next_volume(v.speaker_volume);
                                }
                            }
                            if matches!(act, Act::ToggleVoice) && s.extras.voice.enabled {
                                events.push(Event::RequestMicrophone);
                            }
                            events.push(Event::Changed);
                        }
                        Act::Cycle(opt) => {
                            events.extend(self.cycle_option(s, opt, right, framebuffer));
                        }
                        Act::Extra(item) => {
                            if let Some(name) = item.key_name() {
                                self.arm_binding(name);
                            } else {
                                item.cycle(&mut s.extras, right);
                                if matches!(
                                    item,
                                    crate::extras::Item::VoltPreset
                                        | crate::extras::Item::VoltAutoOptimize
                                ) {
                                    s.extras.distant_lod_boost = false;
                                    s.horizon.lod_distance = 0;
                                }
                                if item == crate::extras::Item::VoltShaderEnable
                                    && !s.extras.volt_shaders.enabled
                                {
                                    self.scroll = 0.0;
                                    self.settings_search.set_value("");
                                    self.settings_search.focused = false;
                                }
                                events.push(Event::Changed);
                            }
                        }
                        Act::VoltCustom(vact) => {
                            vact.trigger(&mut s.extras, right);
                            events.push(Event::Changed);
                        }
                        Act::Key(name) => self.arm_binding(name),
                        Act::KeyboardProfile => {
                            s.keypad.enabled = !s.keypad.enabled;
                            self.scroll = 0.0;
                            self.selected_key = None;
                            events.push(Event::Changed);
                        }
                        Act::ResetKey(name) => {
                            if name.starts_with("key.keypad.") {
                                s.keypad.bindings.remove(name);
                            } else {
                                s.keys.set(name, KeyBinds::default_of(name));
                            }
                            events.push(Event::Changed);
                        }
                        Act::ResetKeys => {
                            if s.keypad.enabled {
                                s.keypad.bindings.clear();
                            } else {
                                s.keys.reset_all();
                            }
                            events.push(Event::Changed);
                        }
                        Act::PadKey(action) => self.selected_pad_action = Some(action),
                        Act::ResetPadKey(action) => {
                            s.controller
                                .bind(action, gamepad::PadSettings::default_of(action));
                            events.push(Event::Changed);
                        }
                        Act::ResetPadKeys => {
                            s.controller.reset_bindings();
                            events.push(Event::Changed);
                        }
                        Act::ToggleMod(i) => {
                            s.mods.toggle(i);
                            events.push(Event::Changed);
                        }
                        Act::ToggleVoltMod(id) => {
                            s.extras.mod_catalog.toggle(id);
                            events.push(Event::Changed);
                        }
                        Act::ModSettings(i) => {
                            events.push(Event::ButtonClick);
                            if s.mods.installed.get(i).is_some_and(|m| m.native.is_some()) {
                                self.push(Page::NativeMod(i));
                                events.push(Event::NativeSettings(i));
                            } else {
                                events.push(Event::ModSettings(i));
                            }
                        }
                        Act::WatchReplay(i) => {
                            events.push(Event::ButtonClick);
                            events.push(Event::WatchReplay(i));
                        }
                        Act::NativeKey(i, k) => {
                            self.arm_binding(NATIVE_KEY);
                            self.selected_native_key = Some((i, k));
                        }
                        Act::NativeButton(i, b) => events.push(Event::NativeButton(i, b)),
                        Act::OpenModFolder => events.push(Event::OpenModFolder),
                        Act::PickShaderPack(i) => {
                            if let Some(pack) = s.shader_packs.get(i) {
                                s.horizon.shader_pack = if s.horizon.shader_pack == pack.file {
                                    String::new()
                                } else {
                                    pack.file.clone()
                                };
                                events.push(Event::ShaderPack);
                            }
                        }
                        Act::OpenShaderPackFolder => events.push(Event::OpenShaderPackFolder),
                        Act::ShaderOptions => {
                            s.shader_options = None;
                            self.push(Page::ShaderOptions);
                            events.push(Event::OpenShaderOptions);
                        }
                        Act::ShaderOption(name) => {
                            if let Some(options) = &mut s.shader_options {
                                options.cycle(&name, false);
                            }
                        }
                        Act::ShaderScreen(screen) => {
                            if let Some(options) = &mut s.shader_options {
                                options.path.push(screen);
                                self.scroll = 0.0;
                            }
                        }
                        Act::ShaderProfile => {
                            if let Some(options) = &mut s.shader_options {
                                options.next_profile();
                            }
                        }
                        Act::ShaderReset => {
                            if let Some(options) = &mut s.shader_options {
                                options.reset();
                            }
                        }
                        Act::NativePackOptions(i) => {
                            self.push(Page::NativePackOptions(i, 0));
                        }
                        Act::NativePackOption(pack, option) => {
                            if let Some(entry) = s.shader_packs.get_mut(pack)
                                && entry.step_option(option, false, false)
                            {
                                events.push(Event::NativePackOptions(pack));
                            }
                        }
                        Act::NativePackReset(pack) => {
                            if let Some(entry) = s.shader_packs.get_mut(pack) {
                                entry.reset_options();
                                events.push(Event::NativePackOptions(pack));
                            }
                        }
                        Act::Credits => events.push(Event::Credits),
                        Act::CopyAgentDetails => events.push(Event::CopyAgentDetails),
                        Act::AddWaypoint => {
                            if let Some((scope, dim, pos)) = &self.waypoint_context {
                                let name = self.waypoint_name.value.clone();
                                s.volt_waypoints.add(
                                    scope,
                                    &name,
                                    dim,
                                    *pos,
                                    s.extras.waypoint_new_color,
                                );
                                self.waypoint_name.set_value("");
                                events.push(Event::Changed);
                            }
                        }
                        Act::ClearDeathWaypoints => {
                            if let Some((scope, _, _)) = &self.waypoint_context
                                && s.volt_waypoints.clear_deaths(scope) > 0
                            {
                                events.push(Event::Changed);
                            }
                        }
                        Act::ToggleWaypoint(i) => {
                            if s.volt_waypoints.toggle(i) {
                                events.push(Event::Changed);
                            }
                        }
                        Act::CycleWaypointColor(i) => {
                            if s.volt_waypoints.cycle_color(i, right) {
                                events.push(Event::Changed);
                            }
                        }
                        Act::TeleportWaypoint(i) => events.push(Event::WaypointAction(i)),
                        Act::DeleteWaypoint(i) => {
                            if s.volt_waypoints.remove(i) {
                                events.push(Event::Changed);
                            }
                        }
                        #[cfg(target_os = "android")]
                        Act::TouchControls => events.push(Event::TouchControls),
                        Act::None => {}
                    }
                }
                WKind::ShaderSlider { name, .. } => {
                    let at = ui::slider_value(wd.x, wd.w, x);
                    if let Some(options) = &mut s.shader_options {
                        options.set_position(&name, at);
                    }
                    self.shader_dragging = Some((name, at));
                }
                WKind::Slider { opt, .. } => {
                    self.dragging = Some(opt);
                    let v = ui::slider_value(wd.x, wd.w, x);
                    self.slider_value = Some((opt, v, Instant::now()));
                    drag_slider(opt, s, v, &mut events);
                }
                WKind::LanguageRow { code, .. } => {
                    if self.language_choice.as_deref() == Some(code.as_str()) {
                        events.extend(self.back(s));
                    } else {
                        self.language_choice = Some(code);
                    }
                }
                _ => {}
            }
            break;
        }
        events
    }
    /// Where a slider's handle sits: its own position while held (or until
    /// a delayed one applies), else the option's stepped value.
    fn slider_shown(&self, opt: Opt, value: f32) -> f32 {
        match self.slider_value {
            Some((o, v, at)) if o == opt && slider_unsnapped(o, self.dragging == Some(o), at) => v,
            _ => value,
        }
    }
    pub fn release(&mut self) -> Vec<Event> {
        self.scrollbar_drag_y = None;
        self.world_atlas.dragging = false;
        if let Some(p) = &mut self.pack_screen {
            p.release();
        }
        // AbstractSliderButton suppresses the press sound and plays once on
        // release, even if the pointer has left the widget or its value stayed.
        let slider = self.dragging.take().is_some() | self.shader_dragging.take().is_some();
        let graphics_slider = self.graphics.release();
        let volt_slider = self.volt_glass.release();
        self.mod_menu.release();
        if slider || graphics_slider || volt_slider {
            vec![Event::ButtonClick, Event::Changed]
        } else {
            Vec::new()
        }
    }
    pub fn scroll(&mut self, s: &Settings, size: (f32, f32), amount: f32) {
        let (_, top, bottom, content) = self.layout(s, size.0, size.1);
        self.scroll -= amount * 18.0;
        self.clamp_scroll(top, bottom, content);
    }
    /// `CycleButton.cycleValue` on an option, then what the option changes:
    /// the preset's values, High Contrast's built-in pack.
    fn cycle_option(
        &mut self,
        s: &mut Settings,
        opt: Opt,
        back: bool,
        framebuffer: [i32; 2],
    ) -> Vec<Event> {
        let mut events = Vec::new();
        opt.cycle(s, back, framebuffer);
        if opt == Opt::Preset {
            apply_preset(s);
        }
        if opt == Opt::HighContrast {
            // Options.highContrast: the built-in pack follows the option.
            let on = s.resource_packs.iter().any(|id| id == "high_contrast");
            if on != s.high_contrast {
                s.resource_packs.retain(|id| id != "high_contrast");
                if s.high_contrast {
                    s.resource_packs.push("high_contrast".into());
                }
                // PackSelectionScreen reads the repository each time it
                // opens: the next one starts from this selection.
                self.pack_selection = s.resource_packs.clone();
                self.pack_screen = None;
                events.push(Event::Packs(s.resource_packs.clone()));
            }
        }
        events.push(Event::Changed);
        events
    }
    /// The mouse wheel at the cursor. Over a cycle button it takes the step
    /// (`CycleButton.mouseScrolled`: up goes back) and the list stays put.
    pub fn wheel(
        &mut self,
        s: &mut Settings,
        size: (f32, f32),
        cursor: (f32, f32),
        framebuffer: [i32; 2],
        amount: f32,
    ) -> Vec<Event> {
        let plain = self.resource_error.is_none()
            && Self::graphics_level(self.page()).is_none()
            && !matches!(self.page(), Page::VoltGlass | Page::ModMenu)
            && !(self.pack_screen.is_some() && self.stack.last() == Some(&Page::Packs));
        if !plain {
            self.scroll_at(s, size, cursor, amount);
            return Vec::new();
        }
        let (widgets, top, bottom, _) = self.layout(s, size.0, size.1);
        let hovered = widgets.iter().find_map(|wd| match &wd.kind {
            WKind::Button {
                active: true,
                act: Act::Cycle(opt),
                ..
            } if ui::hovered(cursor, wd.x, wd.y, wd.w, wd.h)
                && !(wd.list && (cursor.1 < top || cursor.1 >= bottom)) =>
            {
                Some(*opt)
            }
            _ => None,
        });
        match hovered {
            Some(opt) if amount != 0.0 => self.cycle_option(s, opt, amount > 0.0, framebuffer),
            Some(_) => Vec::new(),
            None => {
                self.scroll_at(s, size, cursor, amount);
                Vec::new()
            }
        }
    }
    /// The mouse wheel at the cursor.
    pub fn scroll_at(&mut self, s: &Settings, size: (f32, f32), cursor: (f32, f32), amount: f32) {
        if self.resource_error.is_some() {
            return;
        }
        if Self::graphics_level(self.page()).is_some() {
            self.graphics.scroll_sized(s, size, amount);
            return;
        }
        if self.page() == Page::VoltGlass {
            self.volt_glass.scroll(s, size, amount);
            return;
        }
        if self.page() == Page::ModMenu {
            self.mod_menu.scroll(s, size, cursor, amount);
            return;
        }
        if self.page() == Page::VoltAtlas {
            self.world_atlas.scroll(amount);
            return;
        }
        match &mut self.pack_screen {
            Some(p) if self.stack.last() == Some(&Page::Packs) => {
                p.scroll(cursor.0 as f64, cursor.1 as f64, amount as f64)
            }
            _ => self.scroll(s, size, amount),
        }
    }
    /// `VideoSettingsScreen.mouseScrolled`: with Ctrl held the wheel steps the GUI scale
    /// (auto counts as one past the maximum) and the list goes back to the top.
    pub fn video_wheel_gui_scale(
        &mut self,
        s: &mut Settings,
        framebuffer: [i32; 2],
        amount: f32,
    ) -> Vec<Event> {
        let max = i64::from(crate::window::calculate_scale(
            framebuffer,
            0,
            s.force_unicode,
        ));
        let old = if s.gui_scale == 0 {
            max + 1
        } else {
            i64::from(s.gui_scale)
        };
        let step = i64::from(amount > 0.0) - i64::from(amount < 0.0);
        let new = old + step;
        if new == 0 || new > max {
            return Vec::new();
        }
        s.gui_scale = new as u32;
        self.scroll = 0.0;
        vec![Event::Changed]
    }
    /// The pack screen at this GUI size, made on first use.
    fn packs(&mut self, atlas: &HudAtlas, size: (f32, f32)) -> &mut crate::pack_screen::PackScreen {
        let m = crate::screen_draw::Measure(&atlas.font);
        let (w, h) = (size.0 as i32, size.1 as i32);
        match &mut self.pack_screen {
            Some(p) => {
                if p.width != w || p.height != h {
                    p.resize(&m, w, h);
                }
            }
            None => {
                self.pack_focus = Instant::now();
                let title = if self.data_pack_dir.is_some() {
                    "dataPack.title"
                } else {
                    "resourcePack.title"
                };
                let mut screen = crate::pack_screen::PackScreen::new(
                    &m,
                    crate::text::Text::translate(title, &[]),
                    w,
                    h,
                    self.in_world,
                    self.pack_infos.clone(),
                    &self.pack_selection,
                );
                screen.changed = std::mem::take(&mut self.pack_reselected);
                self.pack_screen = Some(screen);
            }
        }
        self.pack_screen.as_mut().expect("made above")
    }
    /// Escape or Done: leave the current page, applying page results.
    pub fn back(&mut self, s: &mut Settings) -> Vec<Event> {
        let mut events = Vec::new();
        // A pack's screen goes back to the one that opened it.
        if self.page() == Page::ShaderOptions
            && let Some(options) = &mut s.shader_options
            && options.path.pop().is_some()
        {
            self.scroll = 0.0;
            return events;
        }
        let page = self.stack.pop().unwrap_or(Page::Main);
        self.scroll = 0.0;
        self.scrollbar_drag_y = None;
        self.dragging = None;
        self.slider_value = None;
        self.selected_key = None;
        self.selected_pad_action = None;
        match page {
            Page::ShaderOptions => {
                if s.shader_options.as_ref().is_some_and(|o| o.changed) {
                    events.push(Event::ShaderOptions);
                } else {
                    s.shader_options = None;
                }
            }
            Page::Language => {
                if let Some(code) = self.language_choice.take()
                    && code != s.language
                {
                    s.language = code.clone();
                    events.push(Event::Language(code));
                }
            }
            Page::Packs => {
                // PackSelectionScreen.onClose: PackSelectionModel.commit.
                let data = self.data_pack_dir.take();
                if let Some(p) = self.pack_screen.take()
                    && p.changed
                {
                    let ids = p.commit();
                    if data.is_some() {
                        events.push(Event::DataPacks(ids));
                    } else {
                        s.resource_packs = ids.clone();
                        self.pack_selection = ids.clone();
                        events.push(Event::Packs(ids));
                    }
                }
            }
            _ => {}
        }
        events.push(Event::Changed);
        if self.stack.is_empty() {
            events.push(Event::Close);
        }
        events
    }
    /// Typed text (the language or settings/mod search box).
    pub fn type_text(&mut self, atlas: &HudAtlas, text: &str) {
        if self.resource_error.is_some() {
            return;
        }
        if Self::graphics_level(self.page()).is_some() {
            self.graphics.type_text(text);
            return;
        }
        if self.page() == Page::VoltGlass {
            self.volt_glass.type_text(text);
            return;
        }
        if self.page() == Page::ModMenu {
            self.mod_menu.type_text(text);
            return;
        }
        if self.page() == Page::Packs
            && let Some(p) = &mut self.pack_screen
        {
            p.type_text(&crate::screen_draw::Measure(&atlas.font), text);
            return;
        }
        if self.page() == Page::Language {
            self.language_search.insert_text(text);
            self.scroll = 0.0;
        } else if self.settings_search_active() {
            self.settings_search.insert_text(text);
            self.scroll = 0.0;
        } else if self.waypoint_name_active() {
            self.waypoint_name.insert_text(text);
        }
    }
    /// Ctrl+A/C/V/X in the language or pack search box; false when neither
    /// is shown with the focus.
    pub fn shortcut(
        &mut self,
        atlas: &HudAtlas,
        shortcut: crate::clipboard::EditShortcut,
        clipboard: &mut dyn crate::clipboard::Clipboard,
    ) -> bool {
        if self.resource_error.is_some() || self.selected_key.is_some() {
            return false;
        }
        if Self::graphics_level(self.page()).is_some() && self.graphics.typing() {
            let _ = self.graphics.search.shortcut(shortcut, clipboard);
            return true;
        }
        if self.page() == Page::VoltGlass && self.volt_glass.typing() {
            let _ = self.volt_glass.search.shortcut(shortcut, clipboard);
            return true;
        }
        if self.page() == Page::ModMenu && self.mod_menu.typing() {
            let _ = self.mod_menu.search.shortcut(shortcut, clipboard);
            return true;
        }
        if self.page() == Page::Packs
            && let Some(p) = &mut self.pack_screen
        {
            let m = crate::screen_draw::Measure(&atlas.font);
            return p.shortcut(&m, shortcut, clipboard);
        }
        if self.page() == Page::Language {
            if self.language_search.shortcut(shortcut, clipboard) {
                self.scroll = 0.0;
            }
            return true;
        }
        if self.settings_search_active() {
            if self.settings_search.shortcut(shortcut, clipboard) {
                self.scroll = 0.0;
            }
            return true;
        }
        if self.waypoint_name_active() {
            let _ = self.waypoint_name.shortcut(shortcut, clipboard);
            return true;
        }
        false
    }
    fn bind_key(&mut self, s: &mut Settings, value: String) -> Vec<Event> {
        let Some(name) = self.selected_key.take() else {
            return Vec::new();
        };
        if name == NATIVE_KEY {
            let (i, k) = self.selected_native_key.take().unwrap_or_default();
            let Some(m) = s.mods.installed.get(i) else {
                return Vec::new();
            };
            let Some([key, ..]) = m.native.as_ref().and_then(|p| p.keys.get(k)) else {
                return Vec::new();
            };
            let keys = s.mods.keys.entry(m.id.clone()).or_default();
            keys.insert(key.clone(), value);
            return vec![Event::Changed];
        }
        if name.starts_with("key.keypad.") {
            s.keypad.set(name, value);
        } else if !s.extras.set_key(name, value.clone()) && !s.horizon.set_key(name, value.clone())
        {
            s.keys.set(name, &value);
        }
        vec![Event::Changed]
    }
    /// The on-screen key list's rectangles: `(key name, x, y, w, h)`, plus the
    /// pager below the grid. Laid out over the middle of the screen so it is
    /// reachable with one thumb.
    fn key_picker_rects(
        &self,
        size: (f32, f32),
    ) -> (Vec<(&'static str, f32, f32, f32, f32)>, [f32; 4], [f32; 4]) {
        let all = keybinds::available_keys();
        let page = self.key_picker.map_or(0, |p| p.page);
        let start = (page * KEY_PICKER_PAGE).min(all.len().saturating_sub(1).max(0));
        let (cols, rows) = (4usize, 8usize);
        let (bw, bh, gap) = (86.0, 18.0, 2.0);
        let grid_w = cols as f32 * bw + (cols as f32 - 1.0) * gap;
        let grid_h = rows as f32 * bh + (rows as f32 - 1.0) * gap;
        let x0 = (size.0 - grid_w) / 2.0;
        let y0 = ((size.1 - grid_h) / 2.0).max(30.0);
        let mut rects = Vec::new();
        for (i, (name, _)) in all.iter().enumerate().skip(start).take(KEY_PICKER_PAGE) {
            let slot = i - start;
            let (cx, cy) = (slot % cols, slot / cols);
            let x = x0 + cx as f32 * (bw + gap);
            let y = y0 + cy as f32 * (bh + gap);
            rects.push((*name, x, y, bw, bh));
        }
        let py = y0 + grid_h + 8.0;
        let prev = [x0, py, 84.0, 18.0];
        let next = [x0 + grid_w - 84.0, py, 84.0, 18.0];
        (rects, prev, next)
    }
    fn draw_key_picker(
        &self,
        batch: &mut HudBatch,
        atlas: &HudAtlas,
        size: (f32, f32),
        cursor: (f32, f32),
    ) {
        // A dark sheet under the grid so the world behind cannot be mistaken
        // for a key.
        let (rects, prev, next) = self.key_picker_rects(size);
        batch.fill(atlas, 0.0, 0.0, size.0, size.1, rgba(0, 0, 0, 140));
        for (name, x, y, w, h) in &rects {
            let label = keybinds::display_name(name);
            let hover = ui::hovered(cursor, *x, *y, *w, *h);
            ui::button(batch, atlas, *x, *y, *w, *h, &label, true, hover);
        }
        for (rect, label) in [
            (
                prev,
                if self.key_picker.map_or(0, |p| p.page) > 0 {
                    "< Prev"
                } else {
                    ""
                },
            ),
            (next, "Next >"),
        ] {
            if label.is_empty() {
                continue;
            }
            let hover = ui::hovered(cursor, rect[0], rect[1], rect[2], rect[3]);
            ui::button(
                batch,
                atlas,
                rect[0],
                rect[1],
                rect[2],
                rect[3],
                &Text::literal(label),
                true,
                hover,
            );
        }
        let hint = Text::literal("Tap a key to bind it").with_color(text::YELLOW);
        let hint_w = atlas.font.width_text(&hint);
        batch.text_styled(atlas, &hint, (size.0 - hint_w) / 2.0, 20.0, u32::MAX, true);
    }
    /// A tap on the key list: bind that key, page, or fall through.
    /// Arms `name` for rebinding, opening the on-screen key list on Android.
    ///
    /// Every way of starting a bind funnels through here: a phone has no
    /// keycodes to offer, so arming without the list left the row waiting for
    /// a mouse button and bound whatever was pressed next. That is what turned
    /// rows into Middle or random buttons.
    fn arm_binding(&mut self, name: &'static str) {
        self.selected_key = Some(name);
        #[cfg(target_os = "android")]
        {
            self.key_picker = Some(KeyPicker::default());
        }
    }
    /// Closes the key list and writes `name` to the binding being edited.
    /// Taps and physical keys both come through here so they store the same
    /// way; with no binding in flight the list just closes.
    fn pick_key(&mut self, s: &mut Settings, name: &str) -> Vec<Event> {
        self.key_picker = None;
        // `bind_key` consumes `selected_key`; without it there is no mapping
        // to write, so close rather than pretend it landed.
        if self.selected_key.is_none() {
            return vec![Event::ButtonClick];
        }
        self.bind_key(s, name.to_string())
    }
    fn click_key_picker(
        &mut self,
        s: &mut Settings,
        x: f32,
        y: f32,
        size: (f32, f32),
    ) -> Option<Vec<Event>> {
        self.key_picker?;
        let (rects, prev, next) = self.key_picker_rects(size);
        for &(name, rx, ry, rw, rh) in &rects {
            if ui::hovered((x, y), rx, ry, rw, rh) {
                return Some(self.pick_key(s, name));
            }
        }
        let mut page = self.key_picker.map_or(0, |p| p.page);
        let pages = keybinds::available_keys()
            .len()
            .div_ceil(KEY_PICKER_PAGE)
            .max(1);
        if ui::hovered((x, y), prev[0], prev[1], prev[2], prev[3]) && page > 0 {
            page -= 1;
        } else if ui::hovered((x, y), next[0], next[1], next[2], next[3]) && page + 1 < pages {
            page += 1;
        } else {
            return None;
        }
        self.key_picker = Some(KeyPicker { page });
        Some(vec![Event::ButtonClick])
    }
    /// Mouse bindings use the same settings and persistence as keyboard bindings.
    pub fn bind_mouse(
        &mut self,
        s: &mut Settings,
        button: winit::event::MouseButton,
    ) -> Vec<Event> {
        self.bind_key(s, keybinds::mouse_name(button))
    }
    /// Keys while the options are open. Returns events; `handled` false lets
    /// Escape fall through.
    pub fn key(
        &mut self,
        s: &mut Settings,
        atlas: &HudAtlas,
        key: winit::keyboard::KeyCode,
        text: Option<&str>,
    ) -> Vec<Event> {
        use winit::keyboard::KeyCode as K;
        if self.resource_error.is_some() {
            if matches!(key, K::Escape | K::Enter | K::NumpadEnter) {
                self.resource_error = None;
            }
            return Vec::new();
        }
        // The on-screen key list is modal: Escape closes it and leaves the
        // binding as it was, rather than backing out of the page. Any other
        // physical key picks its equivalent entry, so a keyboard still binds.
        if self.key_picker.is_some() {
            if key == K::Escape {
                self.key_picker = None;
                self.selected_key = None;
                return Vec::new();
            }
            return match keybinds::key_name(key) {
                Some(name) => self.pick_key(s, name),
                None => Vec::new(),
            };
        }
        if self.page() == Page::Packs
            && let Some(p) = &mut self.pack_screen
        {
            let m = crate::screen_draw::Measure(&atlas.font);
            match key {
                // ConfirmScreen.keyPressed: Escape answers no.
                K::Escape if p.confirming() => {
                    p.cancel_confirm(&m);
                    return Vec::new();
                }
                K::Backspace => {
                    p.erase(&m, 1);
                    return Vec::new();
                }
                _ => {}
            }
        }
        if let Some(action) = self.selected_pad_action.take() {
            // As on Key Binds, Escape unbinds; other keys cancel.
            if key == K::Escape {
                s.controller.bind(action, None);
            }
            return vec![Event::Changed];
        }
        if self.selected_key.is_some() {
            // KeyBindsScreen.keyPressed: Escape unbinds.
            let value = if key == K::Escape {
                "key.keyboard.unknown".to_owned()
            } else {
                keybinds::key_name(key)
                    .unwrap_or("key.keyboard.unknown")
                    .to_owned()
            };
            return self.bind_key(s, value);
        }
        if Self::graphics_level(self.page()).is_some() {
            use crate::graphics_ui::Action;
            let (actions, consumed) = self.graphics.key(s, key, text, false);
            let mut events = Vec::new();
            for action in actions {
                match action {
                    Action::ButtonClick => events.push(Event::ButtonClick),
                    Action::Changed => events.push(Event::Changed),
                    Action::SliderDrag => events.push(Event::SliderDrag),
                    Action::OpenAdvanced => self.push(Page::GraphicsAdvanced),
                    Action::OpenHdr => self.push(Page::GraphicsHdr),
                    Action::BindKey(name) => self.arm_binding(name),
                    Action::OpenSimple => {
                        self.stack.pop();
                        self.push(Page::Graphics);
                    }
                    Action::Done => events.extend(self.back(s)),
                }
            }
            if !consumed && key == K::Escape {
                events.extend(self.back(s));
            }
            return events;
        }
        if self.page() == Page::VoltGlass {
            use crate::volt_settings_ui::VoltUiAction;
            let (actions, consumed) = self.volt_glass.key(s, key, text, false);
            let mut events = Vec::new();
            for action in actions {
                match action {
                    VoltUiAction::ButtonClick => events.push(Event::ButtonClick),
                    VoltUiAction::Changed => events.push(Event::Changed),
                    VoltUiAction::SliderDrag => events.push(Event::SliderDrag),
                    VoltUiAction::BindKey(name) => self.arm_binding(name),
                    VoltUiAction::OpenModMenu => self.push(Page::ModMenu),
                    VoltUiAction::OpenVideoSettings => self.push(Page::Graphics),
                    VoltUiAction::OpenShaderPacks => {
                        self.push(Page::ShaderPacks);
                        events.push(Event::ListShaderPacks);
                    }
                    VoltUiAction::OpenWaypointsManager => self.push(Page::Waypoints),
                    VoltUiAction::OpenWorldMap => self.push(Page::VoltAtlas),
                    VoltUiAction::OpenPadBinds => self.push(Page::PadBinds),
                    VoltUiAction::OpenAgent => self.push(Page::Agent),
                    VoltUiAction::OpenTouchEditor => {
                        #[cfg(target_os = "android")]
                        events.push(Event::TouchControls);
                        #[cfg(not(target_os = "android"))]
                        self.push(Page::Touch);
                    }
                    VoltUiAction::Done => events.extend(self.back(s)),
                }
            }
            if !consumed && key == K::Escape {
                events.extend(self.back(s));
            }
            return events;
        }
        if self.page() == Page::ModMenu {
            use crate::volt_mods::ModMenuAction;
            let (actions, consumed) = self.mod_menu.key(s, key, text, false);
            let mut events = Vec::new();
            for action in actions {
                match action {
                    ModMenuAction::ButtonClick => events.push(Event::ButtonClick),
                    ModMenuAction::Changed => events.push(Event::Changed),
                    ModMenuAction::OpenFolder => events.push(Event::OpenModFolder),
                    ModMenuAction::OpenWorldMap => self.push(Page::VoltAtlas),
                    ModMenuAction::OpenKeyBinds => self.push(Page::KeyBinds),
                    ModMenuAction::Done => events.extend(self.back(s)),
                }
            }
            if !consumed && key == K::Escape {
                events.extend(self.back(s));
            }
            return events;
        }
        if key == K::Escape {
            return self.back(s);
        }
        if self.page() == Page::Language {
            if !self.language_search.key(key, false, false)
                && let Some(t) = text
            {
                let typed: String = t.chars().filter(|c| !c.is_control()).collect();
                if !typed.is_empty() {
                    self.language_search.insert_text(&typed);
                }
            }
            self.scroll = 0.0;
        } else if self.settings_search_active() {
            if !self.settings_search.key(key, false, false)
                && let Some(t) = text
            {
                let typed: String = t.chars().filter(|c| !c.is_control()).collect();
                if !typed.is_empty() {
                    self.settings_search.insert_text(&typed);
                }
            }
            self.scroll = 0.0;
        } else if self.waypoint_name_active() {
            if !self.waypoint_name.key(key, false, false)
                && let Some(t) = text
            {
                let typed: String = t.chars().filter(|c| !c.is_control()).collect();
                if !typed.is_empty() {
                    self.waypoint_name.insert_text(&typed);
                }
            }
        }
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accessibility_sliders_and_toggles_survive_options_round_trip() {
        let mut s = Settings::default();
        for opt in [
            Opt::FovEffects,
            Opt::DarknessPulsing,
            Opt::DamageTilt,
            Opt::PanoramaSpeed,
        ] {
            for position in [0.0, 0.5, 1.0] {
                opt.set_slider(&mut s, position);
                let loaded = Settings::parse(&s.serialize());
                assert_eq!(opt.slider_position(&loaded), Some(position));
                let expected = if matches!(opt, Opt::FovEffects | Opt::DarknessPulsing) {
                    f64::from(position).powi(2)
                } else {
                    f64::from(position)
                };
                assert_eq!(loaded.file.double(opt.file_key().unwrap()), expected);
            }
        }
        assert!(Opt::MonochromeLogo.available());
        for opt in [
            Opt::TextBackground,
            Opt::HideLightningFlashes,
            Opt::HideSplashTexts,
            Opt::MonochromeLogo,
        ] {
            let key = opt.file_key().unwrap();
            let before = s.file.bool(key);
            opt.cycle(&mut s, false, [854, 480]);
            assert_eq!(Settings::parse(&s.serialize()).file.bool(key), !before);
        }
        Opt::TextBackground.cycle(&mut s, false, [854, 480]);
        let chat_only = s.text_background(0.0);
        Opt::TextBackground.cycle(&mut s, false, [854, 480]);
        assert_ne!(s.text_background(0.0), chat_only);
    }

    #[test]
    fn mouse_settings_match_java_26_3_option_order() {
        let mut ui = OptionsUi::default();
        ui.show(Page::Mouse);
        let mut options = Vec::new();
        for row in ui.list_rows(&Settings::default()) {
            if let Row::Pair(a, b) = row {
                options.push(a);
                if let Some(b) = b {
                    options.push(b);
                }
            }
        }
        assert_eq!(
            options,
            vec![
                Opt::Sensitivity,
                Opt::WheelSensitivity,
                Opt::DiscreteScroll,
                Opt::InvertX,
                Opt::InvertY,
                Opt::AllowCursorChanges,
            ]
        );
    }

    #[test]
    fn mouse_settings_round_trip_with_java_defaults() {
        let mut settings = Settings::default();
        assert!(!settings.invert_x);
        assert!(settings.allow_cursor_changes);
        Opt::InvertX.cycle(&mut settings, false, [854, 480]);
        Opt::AllowCursorChanges.cycle(&mut settings, false, [854, 480]);
        let loaded = Settings::parse(&settings.serialize());
        assert!(loaded.invert_x);
        assert!(!loaded.allow_cursor_changes);
        assert!(!loaded.file.bool("allowCursorChanges"));
    }

    #[test]
    fn accessibility_has_all_options_and_disabled_placeholders() {
        let mut s = Settings::default();
        let mut ui = OptionsUi::default();
        ui.show(Page::Accessibility);
        let (widgets, _, _, _) = ui.layout(&s, 480.0, 1200.0);
        let options: Vec<_> = widgets
            .iter()
            .filter_map(|w| match w.kind {
                WKind::Button {
                    act: Act::Cycle(opt),
                    ..
                }
                | WKind::Slider { opt, .. } => Some(opt),
                _ => None,
            })
            .collect();
        assert_eq!(options, ACCESSIBILITY_OPTIONS);
        for &opt in ACCESSIBILITY_OPTIONS {
            let widget = widgets
                .iter()
                .find(|w| match w.kind {
                    WKind::Button {
                        act: Act::Cycle(o), ..
                    }
                    | WKind::Slider { opt: o, .. } => o == opt,
                    _ => false,
                })
                .expect("every accessibility option has a control");
            if !opt.available() {
                assert!(matches!(widget.kind, WKind::Button { active: false, .. }));
                let before = s.serialize();
                opt.cycle(&mut s, false, [854, 480]);
                opt.set_slider(&mut s, 0.0);
                assert_eq!(s.serialize(), before);
            }
        }
        assert!(widgets.iter().any(|w| matches!(
            w.kind,
            WKind::Button {
                act: Act::Push(Page::Controls),
                active: true,
                ..
            }
        )));
    }

    #[test]
    fn controls_match_java_26_3_option_order() {
        let mut ui = OptionsUi::default();
        ui.show(Page::Controls);
        let options =
            ui.list_rows(&Settings::default())
                .into_iter()
                .fold(Vec::new(), |mut options, row| {
                    match row {
                        Row::Big(opt) => options.push(opt),
                        Row::Pair(a, b) => {
                            options.push(a);
                            options.extend(b);
                        }
                        _ => {}
                    }
                    options
                });
        assert_eq!(options, vanilla_control_options());
    }

    #[test]
    fn sprint_window_and_new_control_switches_round_trip() {
        let mut settings = Settings::default();
        set_slider(Opt::SprintWindow, &mut settings, 0.5);
        settings.operator_items_tab = true;
        settings.quit_shortcuts = false;
        settings.ctrl_click_emulates_right_click = true;
        settings.toggle_attack = true;
        settings.toggle_use = true;
        let loaded = Settings::parse(&settings.serialize());
        assert_eq!(loaded.sprint_window, 5);
        assert!(loaded.operator_items_tab);
        assert!(!loaded.quit_shortcuts);
        assert!(loaded.ctrl_click_emulates_right_click);
        assert!(loaded.toggle_attack && loaded.toggle_use);
    }

    #[test]
    fn quit_shortcuts_option_can_be_switched() {
        assert!(Opt::QuitShortcuts.available());
        let s = Settings::default();
        assert_eq!(Opt::QuitShortcuts.caption(), "options.quitShortcuts");
        assert_eq!(
            Opt::QuitShortcuts.tooltip_key(&s),
            "options.quitShortcuts.tooltip"
        );
    }

    #[test]
    fn operator_items_tab_option_can_be_switched() {
        // The creative screen reads it (CreativeModeInventoryScreen.hasPermissions).
        assert!(Opt::OperatorItemsTab.available());
        let mut s = Settings::default();
        assert!(!s.operator_items_tab);
        Opt::OperatorItemsTab.cycle(&mut s, false, [854, 480]);
        assert!(s.operator_items_tab);
    }

    #[test]
    fn render_distance_slider_round_trips_through_extended_options_range() {
        let mut s = Settings::default();
        for (position, distance) in [(0.0, 2), (0.5, 65), (1.0, 128)] {
            set_slider(Opt::RenderDistance, &mut s, position);
            assert_eq!(s.render_distance, distance);
            let reloaded = Settings::parse(&s.serialize());
            assert_eq!(reloaded.render_distance, distance);
            assert_eq!(
                Opt::RenderDistance.slider_position(&reloaded),
                Some(position)
            );
        }
        let mut file = crate::options_file::OptionsFile::default();
        file.set_text("renderDistance", "128").unwrap();
        assert!(file.set_text("renderDistance", "129").is_err());
        assert!(file.set_text("renderDistance", "1").is_err());
        assert_eq!(file.int("renderDistance"), 128);
    }
    fn atlas() -> HudAtlas {
        HudAtlas::build(std::path::Path::new("/nonexistent/horizon-test-assets")).unwrap()
    }

    #[test]
    fn resource_reload_error_blocks_options_until_dismissed() {
        use winit::keyboard::KeyCode;
        let atlas = atlas();
        let mut settings = Settings::default();
        let mut ui = OptionsUi {
            resource_error: Some("broken pack".into()),
            ..Default::default()
        };
        let stack = ui.stack.clone();
        assert!(
            ui.click(
                &mut settings,
                &atlas,
                10.0,
                10.0,
                (480.0, 270.0),
                [960, 540],
                false,
                false
            )
            .is_empty()
        );
        assert!(ui.resource_error.is_some());
        assert!(
            ui.key(&mut settings, &atlas, KeyCode::KeyW, None)
                .is_empty()
        );
        assert!(ui.resource_error.is_some());
        ui.key(&mut settings, &atlas, KeyCode::Escape, None);
        assert!(ui.resource_error.is_none());
        assert_eq!(ui.stack, stack);
        ui.resource_error = Some("broken pack".into());
        assert_eq!(
            ui.click(
                &mut settings,
                &atlas,
                240.0,
                250.0,
                (480.0, 270.0),
                [960, 540],
                false,
                false
            ),
            vec![Event::ButtonClick]
        );
        assert!(ui.resource_error.is_none());
    }

    #[test]
    fn classic_mods_page_toggles_mods_and_keeps_dev_and_invalid_entries_inactive() {
        let atlas = atlas();
        let mut s = Settings::default();
        let mut ui = OptionsUi::default();
        let size = (480.0, 240.0);
        ui.push(Page::Horizon);
        assert!(ui.layout(&s, size.0, size.1).0.iter().any(|w| {
            matches!(
                w.kind,
                WKind::Button {
                    active: true,
                    act: Act::Push(Page::Mods),
                    ..
                }
            )
        }));
        ui.show(Page::Mods);
        let empty = ui.layout(&s, size.0, size.1).0;
        assert!(empty.iter().any(|w| {
            matches!(&w.kind, WKind::Text { text, .. } if text.plain() == "horizon.mods.empty")
        }));
        // The empty page points at the bundled key; the English line behind it
        // is what a player reads, so both halves are checked here.
        let en = crate::lang::Language::load(&[], "en_us");
        assert!(
            en.get("horizon.mods.empty")
                .is_some_and(|line| line.contains(".hmod"))
        );
        let open_folder = empty
            .iter()
            .find(|w| {
                matches!(
                    &w.kind,
                    WKind::Button {
                        act: Act::OpenModFolder,
                        ..
                    }
                )
            })
            .expect("Mods page has an Open Mod Folder button");
        assert_eq!(
            ui.click(
                &mut s,
                &atlas,
                open_folder.x + 1.0,
                open_folder.y + 1.0,
                size,
                [480, 240],
                false,
                false,
            ),
            vec![Event::ButtonClick, Event::OpenModFolder]
        );
        for (id, dev) in [("normal", false), ("dev", true), ("", false)] {
            s.mods.installed.push(crate::mod_list::Installed {
                id: id.into(),
                title: id.into(),
                description: "May show HUD panels.".into(),
                problem: id.is_empty().then(|| "Invalid package".into()),
                dev,
                has_settings: false,
                native: None,
            });
        }
        let (widgets, ..) = ui.layout(&s, size.0, size.1);
        let rows: Vec<_> = widgets
            .iter()
            .filter(|w| {
                matches!(
                    w.kind,
                    WKind::Button {
                        act: Act::ToggleMod(_),
                        ..
                    }
                )
            })
            .collect();
        assert_eq!(rows.len(), 3);
        for (i, row) in rows.iter().enumerate() {
            let events = ui.click(
                &mut s,
                &atlas,
                row.x + 1.0,
                row.y + 1.0,
                size,
                [480, 240],
                false,
                false,
            );
            if i == 0 {
                assert!(events.contains(&Event::Changed));
                assert!(events.contains(&Event::ButtonClick));
            } else {
                assert!(events.is_empty());
            }
        }
        assert!(s.mods.is_on(0));
        assert!(s.mods.is_on(1));
        assert!(!s.mods.is_on(2));
        assert_eq!(s.mods.serialize(), "mod.normal:true\n");
        let row = rows[0];
        ui.click(
            &mut s,
            &atlas,
            row.x + 1.0,
            row.y + 1.0,
            size,
            [480, 240],
            false,
            false,
        );
        assert!(!s.mods.is_on(0));
        assert!(!ui.back(&mut s).contains(&Event::Close));
        assert_eq!(ui.page(), Page::Horizon);
        assert!(!ui.back(&mut s).contains(&Event::Close));
        assert_eq!(ui.page(), Page::Main);
    }

    #[test]
    fn opening_a_native_mods_page_asks_the_game_for_its_labels_again() {
        let atlas = atlas();
        let mut s = Settings::default();
        let mut ui = OptionsUi::default();
        let size = (480.0, 240.0);
        s.mods.installed.push(crate::mod_list::Installed {
            id: "native".into(),
            title: "Native 1.0".into(),
            description: String::new(),
            problem: None,
            dev: false,
            has_settings: false,
            native: Some(crate::mod_list::NativePage::default()),
        });
        ui.show(Page::Mods);
        let (widgets, ..) = ui.layout(&s, size.0, size.1);
        let settings = widgets
            .iter()
            .find(|w| {
                matches!(
                    w.kind,
                    WKind::Button {
                        act: Act::ModSettings(0),
                        ..
                    }
                )
            })
            .expect("a native mod's row has a Settings button");
        let events = ui.click(
            &mut s,
            &atlas,
            settings.x + 1.0,
            settings.y + 1.0,
            size,
            [480, 240],
            false,
            false,
        );
        // Its labels were made with the list, maybe in another language.
        assert_eq!(events.last(), Some(&Event::NativeSettings(0)));
        assert_eq!(ui.page(), Page::NativeMod(0));
    }

    #[test]
    fn a_native_mods_key_shows_and_keeps_the_key_pressed() {
        // #3539: Zoom's key set to R showed another key.
        let atlas = atlas();
        let mut s = Settings::default();
        let mut ui = OptionsUi::default();
        let size = (480.0, 240.0);
        s.mods.installed.push(crate::mod_list::Installed {
            id: "zoom".into(),
            title: "Zoom 2.0.0".into(),
            description: String::new(),
            problem: None,
            dev: false,
            has_settings: false,
            native: Some(crate::mod_list::NativePage {
                keys: vec![["zoom".into(), "Zoom key".into(), "key.keyboard.z".into()]],
                buttons: Vec::new(),
            }),
        });
        ui.show(Page::NativeMod(0));
        let key_label = |ui: &mut OptionsUi, s: &Settings| {
            let (widgets, ..) = ui.layout(s, size.0, size.1);
            widgets.into_iter().find_map(|w| match w.kind {
                WKind::Button {
                    label,
                    act: Act::NativeKey(0, 0),
                    ..
                } => Some((label.plain(), w.x, w.y)),
                _ => None,
            })
        };
        let (label, x, y) = key_label(&mut ui, &s).expect("the key's row");
        assert_eq!(label, "Z");
        ui.click(
            &mut s,
            &atlas,
            x + 1.0,
            y + 1.0,
            size,
            [480, 240],
            false,
            false,
        );
        assert_eq!(
            ui.key(&mut s, &atlas, winit::keyboard::KeyCode::KeyR, Some("r")),
            vec![Event::Changed]
        );
        assert_eq!(key_label(&mut ui, &s).unwrap().0, "R");
        let saved = crate::mod_list::ModList::parse(&s.mods.serialize());
        assert_eq!(saved.keys_of("zoom"), vec![("zoom", "key.keyboard.r")]);
    }

    fn mode(width: i32, rate: f32) -> crate::window::VideoMode {
        crate::window::VideoMode {
            width,
            height: width * 9 / 16,
            red_bits: 8,
            green_bits: 8,
            blue_bits: 8,
            refresh_rate: rate,
        }
    }

    #[test]
    fn video_page_lists_vanilla_display_and_quality_options_in_order() {
        let mut ui = OptionsUi::default();
        ui.show(Page::Video);
        let rows = ui.list_rows(&Settings::default());
        let opts: Vec<Opt> = rows
            .iter()
            .flat_map(|r| match r {
                Row::Big(o) => vec![*o],
                Row::Pair(a, b) => std::iter::once(*a).chain(*b).collect(),
                _ => Vec::new(),
            })
            .collect();
        // VideoSettingsScreen.addOptions: the exclusive mode row, displayOptions, the preset,
        // qualityOptions, then the preferences.
        assert_eq!(
            opts[..9],
            [
                Opt::ExclusiveMode,
                Opt::MaxFps,
                Opt::Vsync,
                Opt::InactivityFps,
                Opt::GuiScale,
                Opt::Fullscreen,
                Opt::ExclusiveFullscreen,
                Opt::Gamma,
                Opt::GraphicsBackend,
            ]
        );
        let at = |o| opts.iter().position(|x| *x == o).unwrap();
        assert_eq!(at(Opt::ImprovedTransparency) + 1, at(Opt::TextureFiltering));
        assert_eq!(at(Opt::TextureFiltering) + 1, at(Opt::MaxAnisotropy));
        assert_eq!(at(Opt::MaxAnisotropy) + 1, at(Opt::WeatherRadius));
    }

    #[test]
    fn exclusive_fullscreen_mode_picks_a_monitor_mode_or_the_current_one() {
        let mut s = Settings::default();
        // No monitor mode: the slider changes nothing.
        Opt::ExclusiveMode.set_slider(&mut s, 1.0);
        assert_eq!(s.file.fullscreen_resolution, None);
        s.video_modes = vec![mode(1280, 60.0), mode(1920, 144.0), mode(2560, 59.94)];
        assert_eq!(s.video_mode_index(), -1);
        // IntRange(-1, 2): the slider's thirds are -1, 0, 1, 2.
        Opt::ExclusiveMode.set_slider(&mut s, 2.0 / 3.0);
        assert_eq!(s.video_mode_index(), 1);
        assert_eq!(Opt::ExclusiveMode.slider_position(&s), Some(2.0 / 3.0));
        Opt::ExclusiveMode.set_slider(&mut s, 1.0);
        assert_eq!(s.video_mode_index(), 2);
        Opt::ExclusiveMode.set_slider(&mut s, 0.0);
        assert_eq!(s.file.fullscreen_resolution, None);
    }

    #[test]
    fn exclusive_fullscreen_and_its_tooltips_follow_the_option() {
        let mut s = Settings::default();
        assert!(!s.file.bool("exclusiveFullscreen"));
        assert_eq!(
            Opt::ExclusiveFullscreen.tooltip_key(&s),
            "options.exclusiveFullscreen.off.tooltip"
        );
        Opt::ExclusiveFullscreen.cycle(&mut s, false, [854, 480]);
        assert!(s.file.bool("exclusiveFullscreen"));
        assert_eq!(
            Opt::ExclusiveFullscreen.tooltip_key(&s),
            "options.exclusiveFullscreen.on.tooltip"
        );
        // The mode row's own tooltip says it only matters with Exclusive Fullscreen.
        assert_eq!(
            Opt::ExclusiveMode.tooltip_key(&s),
            "options.fullscreen.exclusive.mode.tooltip"
        );
    }

    #[test]
    fn the_graphics_api_option_cycles_default_opengl_vulkan_and_asks_for_a_restart() {
        use crate::graphics::GraphicsApi;
        let mut s = Settings::default();
        s.startup_api = s.horizon.api;
        let offered = GraphicsApi::choices();
        let mut seen = vec![s.horizon.api];
        for _ in 1..offered.len() {
            Opt::GraphicsBackend.cycle(&mut s, false, [854, 480]);
            seen.push(s.horizon.api);
        }
        // Dx12 is Horizon's own Graphics page's; this option has the three of vanilla.
        assert!(!seen.contains(&GraphicsApi::Dx12));
        assert_eq!(seen[0], GraphicsApi::Auto);
        if offered.len() == 3 {
            assert_eq!(seen[1..], [GraphicsApi::OpenGl, GraphicsApi::Vulkan]);
            assert_eq!(s.file.name("preferredGraphicsBackend"), "vulkan");
            Opt::GraphicsBackend.cycle(&mut s, false, [854, 480]);
            assert_eq!(s.horizon.api, GraphicsApi::Auto);
            assert_eq!(s.file.name("preferredGraphicsBackend"), "default");
        }
    }

    #[test]
    fn texture_filtering_rows_exist_and_the_presets_set_them() {
        let mut s = Settings::default();
        for (preset, bit, filtering) in [("fast", 1, 0), ("fancy", 1, 1), ("fabulous", 2, 2)] {
            s.graphics_preset = preset.into();
            apply_preset(&mut s);
            assert_eq!(s.file.int("maxAnisotropyBit"), bit, "{preset}");
            assert_eq!(s.file.int("textureFiltering"), filtering, "{preset}");
        }
        assert!(Opt::TextureFiltering.available());
        assert!(Opt::MaxAnisotropy.available());
        // The anisotropy slider only works with Anisotropic filtering (VideoSettingsScreen.tick).
        let grey = |s: &Settings| {
            matches!(
                option_widget(s, Opt::MaxAnisotropy, 0.0, 0.0, 150.0).kind,
                WKind::Button { active: false, .. }
            )
        };
        s.file
            .set("textureFiltering", crate::options_file::V::Int(1));
        assert!(grey(&s));
        s.file
            .set("textureFiltering", crate::options_file::V::Int(2));
        assert!(!grey(&s));
    }

    #[test]
    #[ignore = "requires prepared language data in HORIZON_TEST_RESOURCES; run alone"]
    fn the_new_video_options_read_as_vanilla_words_them() {
        use crate::graphics::GraphicsApi;
        let root = std::path::PathBuf::from(
            std::env::var_os("HORIZON_TEST_RESOURCES").expect("HORIZON_TEST_RESOURCES"),
        );
        lang::set(lang::Language::load(&[&root], "en_us"));
        let mut s = Settings::default();
        assert_eq!(Opt::ExclusiveMode.label(&s).plain(), "Setting unavailable");
        s.video_modes = vec![mode(1280, 60.0), mode(1920, 144.0), mode(2560, 59.94)];
        assert_eq!(
            Opt::ExclusiveMode.label(&s).plain(),
            "Exclusive Fullscreen Mode: Current"
        );
        Opt::ExclusiveMode.set_slider(&mut s, 2.0 / 3.0);
        assert_eq!(
            Opt::ExclusiveMode.label(&s).plain(),
            "Exclusive Fullscreen Mode: 1920x1080@144 (24bit)"
        );
        Opt::ExclusiveMode.set_slider(&mut s, 1.0);
        assert_eq!(
            Opt::ExclusiveMode.label(&s).plain(),
            "Exclusive Fullscreen Mode: 2560x1440@59.94 (24bit)"
        );
        s.horizon.api = GraphicsApi::Vulkan;
        assert_eq!(
            Opt::GraphicsBackend.label(&s).plain(),
            "Graphics API: Prefer Vulkan (Experimental)"
        );
        assert!(
            graphics_api_tooltip(&s)
                .plain()
                .starts_with("Requires a game restart to take effect.\n\n")
        );
        s.startup_api = GraphicsApi::Vulkan;
        assert!(
            graphics_api_tooltip(&s)
                .plain()
                .starts_with("Which graphics API")
        );
        s.file
            .set("maxAnisotropyBit", crate::options_file::V::Int(2));
        s.file
            .set("textureFiltering", crate::options_file::V::Int(2));
        assert_eq!(
            Opt::MaxAnisotropy.label(&s).plain(),
            "Anisotropic Filtering: 4x"
        );
        assert_eq!(
            Opt::TextureFiltering.label(&s).plain(),
            "Texture Filtering: Anisotropic"
        );
    }

    #[test]
    fn option_tooltip_keys_follow_value_dependent_descriptions() {
        let mut s = Settings::default();
        assert_eq!(
            Opt::InactivityFps.tooltip_key(&s),
            "options.inactivityFpsLimit.afk.tooltip"
        );
        s.inactivity_fps_limit = "minimized".into();
        assert_eq!(
            Opt::InactivityFps.tooltip_key(&s),
            "options.inactivityFpsLimit.minimized.tooltip"
        );
        for (value, name) in ["none", "byPlayer", "nearby"].iter().enumerate() {
            s.prioritize_chunk_updates = value as u8;
            assert_eq!(
                Opt::ChunkBuilder.tooltip_key(&s),
                format!("options.prioritizeChunkUpdates.{name}.tooltip")
            );
        }
        assert_eq!(
            Opt::MenuBlur.tooltip_key(&s),
            "options.accessibility.menu_background_blurriness.tooltip"
        );
    }

    #[test]
    #[ignore = "requires prepared language data in HORIZON_TEST_RESOURCES; run alone"]
    fn classic_hover_draws_the_selected_options_wrapped_tooltip() {
        let root = std::path::PathBuf::from(
            std::env::var_os("HORIZON_TEST_RESOURCES").expect("HORIZON_TEST_RESOURCES"),
        );
        lang::set(lang::Language::load(&[&root], "en_us"));
        let atlas = atlas();
        let mut s = Settings::default();
        let mut ui = OptionsUi::default();
        ui.show(Page::Video);
        for mode in ["afk", "minimized"] {
            s.inactivity_fps_limit = mode.into();
            let (widgets, _, _, _) = ui.layout(&s, 480.0, 480.0);
            let option = widgets
                .iter()
                .find(|w| {
                    matches!(
                        w.kind,
                        WKind::Button {
                            act: Act::Cycle(Opt::InactivityFps),
                            ..
                        }
                    )
                })
                .unwrap();
            let cursor = (option.x + 1.0, option.y + 1.0);
            let mut actual = HudBatch::new([480, 480]);
            ui.draw(&s, &mut actual, &atlas, cursor);
            let key = format!("options.inactivityFpsLimit.{mode}.tooltip");
            assert!(lang::has(&key));
            let mut expected = HudBatch::new([480, 480]);
            ui::tooltip(
                &mut expected,
                &atlas,
                &atlas.font.split(&tr(&key), 170.0),
                cursor,
            );
            assert!(!expected.vertices.is_empty());
            let tail = &actual.vertices[actual.vertices.len() - expected.vertices.len()..];
            assert_eq!(
                bytemuck::cast_slice::<_, u8>(tail),
                bytemuck::cast_slice::<_, u8>(&expected.vertices)
            );
        }
    }

    #[test]
    fn classic_video_search_keeps_only_headings_with_matching_options() {
        let mut ui = OptionsUi::default();
        ui.show(Page::Video);
        let settings = Settings::default();
        let headers = |rows: Vec<Row>| {
            rows.into_iter()
                .filter_map(|row| match row {
                    Row::Header(key) => Some(key),
                    _ => None,
                })
                .collect::<Vec<_>>()
        };
        let all_headers = vec![
            "options.video.display.header",
            "options.video.quality.header",
            "options.video.preferences.header",
        ];
        assert_eq!(headers(ui.list_rows(&settings)), all_headers);
        for (opt, header) in [
            (Opt::Fullscreen, all_headers[0]),
            (Opt::RenderDistance, all_headers[1]),
            (Opt::Preset, all_headers[1]),
            (Opt::Autosave, all_headers[2]),
        ] {
            ui.settings_search
                .set_value(&lang::get(opt.caption()).to_uppercase());
            let rows = ui.list_rows(&settings);
            assert_eq!(headers(ui.list_rows(&settings)), vec![header]);
            assert!(rows.iter().any(|row| match row {
                Row::Big(found) => *found == opt,
                Row::Pair(a, b) => *a == opt || *b == Some(opt),
                _ => false,
            }));
            assert!(!rows.iter().any(|row| matches!(row, Row::Buttons(..))));
        }
        ui.settings_search.set_value("no matching video setting");
        let rows = ui.list_rows(&settings);
        assert!(headers(ui.list_rows(&settings)).is_empty());
        assert!(rows.is_empty());
        ui.settings_search.set_value("");
        assert_eq!(headers(ui.list_rows(&settings)), all_headers);
    }

    #[test]
    fn classic_search_emits_each_matching_heading_once_in_section_order() {
        let mut ui = OptionsUi::default();
        ui.settings_search
            .set_value(&lang::get(Opt::Fullscreen.caption()));
        let rows = ui.filter_option_rows(vec![
            Row::Header("empty"),
            Row::Header("display"),
            Row::Pair(Opt::Fullscreen, Some(Opt::Fullscreen)),
            Row::Big(Opt::Fullscreen),
            Row::Header("quality"),
            Row::Big(Opt::Fullscreen),
            Row::Header("trailing empty"),
        ]);
        assert!(matches!(
            rows.as_slice(),
            [
                Row::Header("display"),
                Row::Pair(Opt::Fullscreen, Some(Opt::Fullscreen)),
                Row::Big(Opt::Fullscreen),
                Row::Header("quality"),
                Row::Big(Opt::Fullscreen),
            ]
        ));
    }

    #[test]
    fn classic_video_gui_scale_cycles_on_press_without_dragging() {
        let atlas = atlas();
        let mut s = Settings::default();
        let mut ui = OptionsUi::default();
        ui.show(Page::Video);
        let size = (480.0, 480.0);
        let (widgets, _, _, _) = ui.layout(&s, size.0, size.1);
        let button = widgets
            .iter()
            .find(|wd| {
                matches!(
                    wd.kind,
                    WKind::Button {
                        active: true,
                        act: Act::Cycle(Opt::GuiScale),
                        ..
                    }
                )
            })
            .expect("GUI Scale must be a cycle button in classic Video Settings");
        let (x, y) = (button.x + 1.0, button.y + 1.0);
        assert!(Opt::GuiScale.slider_position(&s).is_none());
        assert!(
            ui.click(&mut s, &atlas, x, y, size, [854, 480], false, true)
                .is_empty()
        );
        assert_eq!(s.gui_scale, 0);
        for expected in [1, 2, 0] {
            assert_eq!(
                ui.click(&mut s, &atlas, x, y, size, [854, 480], false, false),
                vec![Event::ButtonClick, Event::Changed]
            );
            assert_eq!(s.gui_scale, expected);
            assert!(
                ui.click(&mut s, &atlas, x + 100.0, y, size, [854, 480], true, false)
                    .is_empty()
            );
            assert_eq!(s.gui_scale, expected);
            assert!(ui.release().is_empty());
        }
    }

    #[test]
    fn extras_from_horizon_settings_edit_shared_settings_and_return() {
        let atlas = atlas();
        let mut s = Settings::default();
        let mut ui = OptionsUi::default();
        let size = (480.0, 480.0);
        let click = |ui: &mut OptionsUi, s: &mut Settings, act: Act| {
            let (widgets, _, _, _) = ui.layout(s, size.0, size.1);
            let widget = widgets
                .iter()
                .find(
                    |w| matches!(&w.kind, WKind::Button { act: a, active: true, .. } if *a == act),
                )
                .unwrap();
            ui.click(
                s,
                &atlas,
                widget.x + 1.0,
                widget.y + 1.0,
                size,
                [960, 960],
                false,
                false,
            )
        };
        assert_eq!(
            click(&mut ui, &mut s, Act::Push(Page::VoltGlass)),
            vec![Event::ButtonClick]
        );
        assert_eq!(ui.page(), Page::VoltGlass);
        let _ = ui.stack.pop();
        ui.push(Page::Horizon);
        assert_eq!(
            click(&mut ui, &mut s, Act::Push(Page::Extras)),
            vec![Event::ButtonClick]
        );
        assert_eq!(ui.page(), Page::Extras);
        let (widgets, _, _, _) = ui.layout(&s, size.0, size.1);
        assert_eq!(
            widgets
                .iter()
                .filter(|w| matches!(
                    w.kind,
                    WKind::Button {
                        act: Act::Extra(_),
                        ..
                    }
                ))
                .count(),
            crate::extras::rows().iter().filter(|r| r.is_ok()).count()
        );
        assert_eq!(
            click(&mut ui, &mut s, Act::Extra(crate::extras::Item::Sort)),
            vec![Event::ButtonClick, Event::Changed]
        );
        assert!(s.extras.sort);
        assert_eq!(
            click(&mut ui, &mut s, Act::Extra(crate::extras::Item::SortKey)),
            vec![Event::ButtonClick]
        );
        assert_eq!(ui.selected_key, Some(crate::extras::SORT_KEY));
        assert_eq!(
            ui.key(&mut s, &atlas, winit::keyboard::KeyCode::KeyC, None),
            vec![Event::Changed]
        );
        assert_eq!(s.extras.sort_key, "key.keyboard.c");
        assert_eq!(
            crate::extras::Extras::parse(&s.extras.serialize()),
            s.extras
        );
        // In a window too short for the page, the wheel scrolls to its end.
        let short = (480.0, 180.0);
        ui.scroll(&s, short, -1000.0);
        let (_, top, bottom, content) = ui.layout(&s, short.0, short.1);
        assert!(content > bottom - top);
        assert_eq!(ui.scroll, content - (bottom - top));
        assert_eq!(
            ui.key(&mut s, &atlas, winit::keyboard::KeyCode::Escape, None),
            vec![Event::Changed]
        );
        assert_eq!(ui.page(), Page::Horizon);
    }

    #[test]
    fn classic_graphics_presets_set_the_distances() {
        let atlas = atlas();
        let mut s = Settings::default();
        let mut ui = OptionsUi::default();
        ui.show(Page::Video);
        let size = (480.0, 480.0);
        let (widgets, _, _, _) = ui.layout(&s, size.0, size.1);
        let preset = widgets
            .iter()
            .find(|wd| {
                matches!(
                    wd.kind,
                    WKind::Slider {
                        opt: Opt::Preset,
                        ..
                    }
                )
            })
            .expect("the Graphics preset slider is in classic Video Settings");
        // Dragging the slider across its range (GraphicsPreset.apply on each change).
        let y = preset.y + 1.0;
        let mut seen = Vec::new();
        ui.click(
            &mut s,
            &atlas,
            preset.x + 1.0,
            y,
            size,
            [854, 480],
            false,
            false,
        );
        for step in 0..=20 {
            let x = preset.x + preset.w * step as f32 / 20.0;
            ui.click(&mut s, &atlas, x, y, size, [854, 480], true, false);
            seen.push((
                s.graphics_preset.clone(),
                s.render_distance,
                s.simulation_distance,
                s.cloud_range,
            ));
        }
        ui.release();
        for expected in [
            ("fast", 8, 6, 32),
            ("fancy", 16, 12, 64),
            ("fabulous", 32, 12, 128),
        ] {
            assert!(
                seen.iter()
                    .any(|(p, r, d, c)| (p.as_str(), *r, *d, *c) == expected),
                "{expected:?} in {seen:?}"
            );
        }
    }

    #[test]
    fn gui_scale_cycle_handles_reverse_and_out_of_range_saved_values() {
        for (framebuffer, force_unicode, max) in [
            ([854, 480], false, 2),
            ([1920, 1080], false, 4),
            ([1280, 720], true, 4),
            ([3840, 2160], false, 9),
            ([320, 240], false, 1),
        ] {
            let mut s = Settings {
                force_unicode,
                ..Settings::default()
            };
            for expected in (0..=max).rev() {
                Opt::GuiScale.cycle(&mut s, true, framebuffer);
                assert_eq!(s.gui_scale, expected);
            }
            for expected in (1..=max).chain([0]) {
                Opt::GuiScale.cycle(&mut s, false, framebuffer);
                assert_eq!(s.gui_scale, expected);
            }
            s.gui_scale = u32::MAX;
            Opt::GuiScale.cycle(&mut s, false, framebuffer);
            assert_eq!(s.gui_scale, 0);
            s.gui_scale = u32::MAX;
            Opt::GuiScale.cycle(&mut s, true, framebuffer);
            assert_eq!(s.gui_scale, max - 1);
        }
        let mut s = Settings {
            gui_scale: 4,
            ..Settings::default()
        };
        // A resized window supplies a new maximum on the next interaction.
        Opt::GuiScale.cycle(&mut s, true, [854, 480]);
        assert_eq!(s.gui_scale, 1);
    }

    #[test]
    fn classic_buttons_sound_but_disabled_and_nonprimary_clicks_are_silent() {
        let atlas = atlas();
        let mut s = Settings::default();
        let mut ui = OptionsUi::default();
        ui.show(Page::Mouse);
        let size = (480.0, 320.0);
        let (widgets, _, _, _) = ui.layout(&s, size.0, size.1);
        let button = widgets
            .iter()
            .find(|wd| {
                matches!(
                    wd.kind,
                    WKind::Button {
                        active: true,
                        act: Act::Cycle(_),
                        ..
                    }
                )
            })
            .unwrap();
        let (x, y) = (button.x + 1.0, button.y + 1.0);
        assert!(
            ui.click(&mut s, &atlas, x, y, size, [854, 480], false, true)
                .is_empty()
        );
        assert_eq!(
            ui.click(&mut s, &atlas, x, y, size, [854, 480], false, false),
            vec![Event::ButtonClick, Event::Changed]
        );
        assert!(ui.release().is_empty());
        assert!(
            ui.click(&mut s, &atlas, 0.0, 0.0, size, [854, 480], false, false)
                .is_empty()
        );
        ui.show(Page::KeyBinds);
        let (widgets, _, _, _) = ui.layout(&s, size.0, size.1);
        let disabled = widgets
            .iter()
            .find(|wd| matches!(wd.kind, WKind::Button { active: false, .. }))
            .unwrap();
        assert!(
            ui.click(
                &mut s,
                &atlas,
                disabled.x + 1.0,
                disabled.y + 1.0,
                size,
                [854, 480],
                false,
                false
            )
            .is_empty()
        );
    }

    #[test]
    fn classic_sliders_sound_once_on_release_including_unchanged_values() {
        let atlas = atlas();
        let size = (480.0, 320.0);
        let mut s = Settings::default();
        let mut ui = OptionsUi::default();
        ui.show(Page::Sound);
        let (widgets, _, _, _) = ui.layout(&s, size.0, size.1);
        let slider = widgets
            .iter()
            .find(|wd| {
                matches!(
                    wd.kind,
                    WKind::Slider {
                        opt: Opt::Volume(0),
                        ..
                    }
                )
            })
            .unwrap();
        let (x, y) = (slider.x + slider.w - 1.0, slider.y + 1.0);
        assert_eq!(
            ui.click(&mut s, &atlas, x, y, size, [854, 480], false, false),
            vec![Event::SliderDrag]
        );
        assert_eq!(s.master_volume, 1.0);
        assert_eq!(ui.release(), vec![Event::ButtonClick, Event::Changed]);
        assert!(ui.release().is_empty());
        assert_eq!(
            ui.click(&mut s, &atlas, x, y, size, [854, 480], false, false),
            vec![Event::SliderDrag]
        );
        for cx in [-100.0, 250.0, 1000.0] {
            assert_eq!(
                ui.click(&mut s, &atlas, cx, -100.0, size, [854, 480], true, false),
                vec![Event::SliderDrag, Event::Volume(0, s.master_volume)]
            );
        }
        assert_eq!(ui.release(), vec![Event::ButtonClick, Event::Changed]);
        assert!(
            ui.click(&mut s, &atlas, x, y, size, [854, 480], true, false)
                .is_empty()
        );
    }

    #[test]
    fn a_moved_volume_slider_reports_its_category_and_value() {
        let atlas = atlas();
        let size = (480.0, 320.0);
        let mut s = Settings::default();
        let mut ui = OptionsUi::default();
        ui.show(Page::Sound);
        let hostile = SOUND_SOURCES.iter().position(|n| *n == "hostile").unwrap();
        let (widgets, _, _, _) = ui.layout(&s, size.0, size.1);
        let slider = widgets
            .iter()
            .find(|wd| matches!(wd.kind, WKind::Slider { opt: Opt::Volume(i), .. } if i == hostile))
            .unwrap();
        let y = slider.y + 1.0;
        let x = slider.x + 4.0 + (slider.w - 8.0) * 0.5;
        let events = ui.click(&mut s, &atlas, x, y, size, [854, 480], false, false);
        let volume = s.volumes[hostile];
        assert!((volume - 0.5).abs() < 1e-3, "{volume}");
        assert_eq!(
            events,
            vec![Event::SliderDrag, Event::Volume(hostile, volume)]
        );
        // OptionInstance.set: an unchanged value runs no callback.
        assert_eq!(
            ui.click(&mut s, &atlas, x, -50.0, size, [854, 480], true, false),
            vec![Event::SliderDrag]
        );
    }

    #[test]
    fn classic_sliders_follow_the_pointer_and_snap_on_release() {
        let atlas = atlas();
        let size = (480.0, 320.0);
        let mut s = Settings::default();
        let mut ui = OptionsUi::default();
        ui.show(Page::Sound);
        let (widgets, _, _, _) = ui.layout(&s, size.0, size.1);
        let slider = widgets
            .iter()
            .find(|wd| {
                matches!(
                    wd.kind,
                    WKind::Slider {
                        opt: Opt::Volume(0),
                        ..
                    }
                )
            })
            .unwrap();
        let (x, y) = (slider.x + 4.0 + (slider.w - 8.0) * 0.3, slider.y + 1.0);
        ui.click(&mut s, &atlas, x, y, size, [854, 480], false, false);
        let raw = ui::slider_value(slider.x, slider.w, x);
        // Held: the handle stays under the pointer whatever the stepped value.
        assert_eq!(ui.slider_shown(Opt::Volume(0), 0.25), raw);
        assert_eq!(ui.slider_shown(Opt::Volume(1), 0.25), 0.25);
        ui.click(
            &mut s,
            &atlas,
            x + 10.0,
            -50.0,
            size,
            [854, 480],
            true,
            false,
        );
        let raw = ui::slider_value(slider.x, slider.w, x + 10.0);
        assert_eq!(ui.slider_shown(Opt::Volume(0), 0.25), raw);
        ui.release();
        assert_eq!(ui.slider_shown(Opt::Volume(0), 0.25), 0.25);
        // Render distance applies late (applyValueImmediately = false) and
        // keeps its position until then, even once released.
        ui.slider_value = Some((Opt::RenderDistance, 0.51, Instant::now()));
        assert_eq!(ui.slider_shown(Opt::RenderDistance, 0.5), 0.51);
        ui.slider_value = Some((
            Opt::RenderDistance,
            0.51,
            Instant::now() - std::time::Duration::from_millis(600),
        ));
        assert_eq!(ui.slider_shown(Opt::RenderDistance, 0.5), 0.5);
    }

    #[test]
    fn classic_language_rows_and_text_fields_are_silent() {
        let atlas = atlas();
        let mut s = Settings::default();
        let mut ui = OptionsUi {
            languages: languages(),
            ..Default::default()
        };
        ui.show(Page::Language);
        let size = (480.0, 320.0);
        let (widgets, top, bottom, _) = ui.layout(&s, size.0, size.1);
        let row = widgets
            .iter()
            .find(|wd| {
                matches!(wd.kind, WKind::LanguageRow { .. }) && wd.y >= top && wd.y + wd.h <= bottom
            })
            .unwrap();
        assert!(
            ui.click(
                &mut s,
                &atlas,
                row.x + 1.0,
                row.y + 1.0,
                size,
                [854, 480],
                false,
                false
            )
            .is_empty()
        );
        assert!(ui.release().is_empty());
        let search = ui.language_search.clone();
        assert!(
            ui.click(
                &mut s,
                &atlas,
                search.x + 1.0,
                search.y + 1.0,
                size,
                [854, 480],
                false,
                false
            )
            .is_empty()
        );
    }

    #[test]
    fn language_search_hint_does_not_overlap_the_focused_caret() {
        let atlas = atlas();
        let settings = Settings::default();
        let mut ui = OptionsUi::default();
        ui.show(Page::Language);
        let draw_hint = |ui: &mut OptionsUi| {
            let mut batch = HudBatch::new([960, 640]);
            ui.draw(&settings, &mut batch, &atlas, (-1.0, -1.0));
            let search = &ui.language_search;
            batch.vertices.iter().any(|v| {
                v.color == rgba(170, 170, 170, 255)
                    && v.pos[0] >= search.text_x()
                    && v.pos[0] < search.x + search.width
                    && v.pos[1] >= search.text_y()
                    && v.pos[1] < search.y + search.height
            })
        };
        ui.language_search.focused = false;
        assert!(draw_hint(&mut ui));
        ui.language_search.focused = true;
        assert!(!draw_hint(&mut ui));
        ui.language_search.focused = false;
        ui.language_search.set_value("english");
        assert!(!draw_hint(&mut ui));
        ui.language_search.set_value("");
        assert!(draw_hint(&mut ui));
    }

    fn languages() -> Vec<LanguageInfo> {
        (0..30)
            .map(|i| LanguageInfo {
                code: format!("language_{i}"),
                name: format!("Language {i}"),
                region: String::new(),
                bidirectional: false,
            })
            .collect()
    }

    #[test]
    fn classic_scroll_stops_at_both_limits_before_layout() {
        let s = Settings::default();
        let size = (480.0, 120.0);
        for page in [Page::KeyBinds, Page::Chat, Page::Sound, Page::Language] {
            let mut ui = OptionsUi {
                languages: languages(),
                ..Default::default()
            };
            ui.show(page);
            let (_, top, bottom, content) = ui.layout(&s, size.0, size.1);
            let max = content - (bottom - top);
            assert!(max > 4.5, "{page:?}");
            for _ in 0..3 {
                ui.scroll_at(&s, size, (240.0, 60.0), 1000.0);
                assert_eq!(ui.scroll, 0.0, "{page:?}");
            }
            for _ in 0..3 {
                ui.scroll_at(&s, size, (240.0, 60.0), -1000.0);
                assert_eq!(ui.scroll, max, "{page:?}");
            }
            ui.scroll_at(&s, size, (240.0, 60.0), 0.25);
            assert_eq!(ui.scroll, max - 4.5, "{page:?}");
            ui.scroll_at(&s, size, (240.0, 60.0), 1000.0);
            ui.scroll_at(&s, size, (240.0, 60.0), -0.25);
            assert_eq!(ui.scroll, 4.5, "{page:?}");
        }
    }

    #[test]
    fn partially_visible_keybind_rows_are_clipped_and_clickable() {
        let mut atlas = atlas();
        let button = crate::hud::Rect {
            u0: 0.25,
            v0: 0.25,
            u1: 0.5,
            v1: 0.5,
            w: 20,
            h: 20,
        };
        for name in ["button", "button_disabled", "button_highlighted"] {
            atlas
                .sprites
                .insert(format!("gui/sprites/widget/{name}"), button);
        }
        for above in [true, false] {
            let mut s = Settings::default();
            let mut ui = OptionsUi::default();
            ui.show(Page::KeyBinds);
            let mut batch = HudBatch::new([480, 240]);
            let size = (batch.width, batch.height);
            let (widgets, top, bottom, _) = ui.layout(&s, size.0, size.1);
            let row = widgets
                .iter()
                .filter(|w| {
                    matches!(
                        w.kind,
                        WKind::Button {
                            act: Act::Key(_),
                            ..
                        }
                    )
                })
                .nth(10)
                .unwrap();
            let WKind::Button {
                act: Act::Key(key), ..
            } = row.kind
            else {
                unreachable!()
            };
            let row_y = if above { top - 5.0 } else { bottom - 16.0 };
            ui.scroll = row.y - row_y;
            let (x, width, height) = (row.x, row.w, row.h);
            ui.draw(&s, &mut batch, &atlas, (-1.0, -1.0));
            let vertices: Vec<_> = batch
                .vertices
                .iter()
                .filter(|v| {
                    (0.25..=0.5).contains(&v.uv[0])
                        && (0.25..=0.5).contains(&v.uv[1])
                        && v.pos[0] >= x
                        && v.pos[0] <= x + width
                        && v.pos[1] >= row_y
                        && v.pos[1] <= row_y + height
                })
                .collect();
            assert!(!vertices.is_empty());
            let lo = vertices
                .iter()
                .map(|v| v.pos[1])
                .fold(f32::INFINITY, f32::min);
            let hi = vertices
                .iter()
                .map(|v| v.pos[1])
                .fold(f32::NEG_INFINITY, f32::max);
            assert_eq!(lo, row_y.max(top));
            assert_eq!(hi, (row_y + height).min(bottom));
            let hidden_y = if above {
                row_y + 1.0
            } else {
                row_y + height - 1.0
            };
            assert!(
                ui.click(
                    &mut s,
                    &atlas,
                    x + 1.0,
                    hidden_y,
                    size,
                    [480, 240],
                    false,
                    false
                )
                .is_empty()
            );
            assert_eq!(ui.selected_key, None);
            assert_eq!(
                ui.click(
                    &mut s,
                    &atlas,
                    x + 1.0,
                    (lo + hi) / 2.0,
                    size,
                    [480, 240],
                    false,
                    false
                ),
                vec![Event::ButtonClick]
            );
            assert_eq!(ui.selected_key, Some(key));
        }
    }

    #[test]
    fn classic_scrollbar_drag_is_bounded_silent_and_stops_on_release() {
        let atlas = atlas();
        let size = (480.0, 160.0);
        for page in [Page::KeyBinds, Page::PadBinds, Page::Language, Page::Chat] {
            let mut s = Settings::default();
            let mut ui = OptionsUi {
                languages: languages(),
                ..Default::default()
            };
            ui.show(page);
            let (_, top, bottom, content) = ui.layout(&s, size.0, size.1);
            let max = content - (bottom - top);
            assert!(max > 0.0, "{page:?}");
            let x = ui.scrollbar_x(size.0) + 2.0;
            let (_, thumb) = ui::scrollbar_thumb(top, bottom, content, ui.scroll).unwrap();
            let y = top + thumb / 2.0;
            assert!(
                ui.click(&mut s, &atlas, x, y, size, [960, 480], false, true)
                    .is_empty()
            );
            assert_eq!(ui.scrollbar_drag_y, None);
            assert!(
                ui.click(&mut s, &atlas, x, y, size, [960, 480], false, false)
                    .is_empty()
            );
            assert_eq!(ui.scrollbar_drag_y, Some(y));
            let delta = 5.0;
            assert!(
                ui.click(
                    &mut s,
                    &atlas,
                    x - 100.0,
                    y + delta,
                    size,
                    [960, 480],
                    true,
                    false
                )
                .is_empty()
            );
            assert!((ui.scroll - delta * max / (bottom - top - thumb)).abs() < 0.001);
            for (y, expected) in [(bottom + 100.0, max), (top - 100.0, 0.0)] {
                assert!(
                    ui.click(&mut s, &atlas, x, y, size, [960, 480], true, false)
                        .is_empty()
                );
                assert!((ui.scroll - expected).abs() < 0.001, "{page:?}");
            }
            assert!(ui.release().is_empty());
            assert_eq!(ui.scrollbar_drag_y, None);
            assert!(
                ui.click(
                    &mut s,
                    &atlas,
                    x,
                    bottom + 100.0,
                    size,
                    [960, 480],
                    true,
                    false
                )
                .is_empty()
            );
            assert_eq!(ui.scroll, 0.0);
            assert_eq!(s.keys, Settings::default().keys);
            ui.click(&mut s, &atlas, x, top + 1.0, size, [960, 480], false, false);
            assert!(ui.scrollbar_drag_y.is_some());
            ui.show(Page::Mouse);
            assert_eq!(ui.scrollbar_drag_y, None);
        }
    }

    #[test]
    fn extras_and_vanilla_bindings_accept_mouse_buttons() {
        use crate::extras::{Extras, SORT_KEY};
        use winit::event::MouseButton;
        for button in [
            MouseButton::Left,
            MouseButton::Right,
            MouseButton::Middle,
            MouseButton::Back,
            MouseButton::Forward,
        ] {
            for name in [SORT_KEY, crate::graphics::HDR_KEY, "key.jump"] {
                let mut ui = OptionsUi::default();
                let mut s = Settings::default();
                ui.selected_key = Some(name);
                assert_eq!(ui.bind_mouse(&mut s, button), vec![Event::Changed]);
                assert_eq!(ui.selected_key, None);
                let value = keybinds::mouse_name(button);
                match name {
                    SORT_KEY => assert_eq!(s.extras.sort_key, value),
                    crate::graphics::HDR_KEY => assert_eq!(s.horizon.hdr_key, value),
                    _ => assert_eq!(s.keys.get(name), value),
                }
                assert_eq!(Extras::parse(&s.extras.serialize()), s.extras);
                if name != "key.jump" {
                    assert_eq!(s.keys, Settings::default().keys);
                }
                assert!(ui.bind_mouse(&mut s, button).is_empty());
            }
        }
    }

    #[test]
    fn horizon_extra_mouse_binding_consumes_the_click() {
        let atlas = atlas();
        let mut s = Settings::default();
        let mut ui = OptionsUi::default();
        ui.show(Page::Extras);
        for (right, expected) in [(false, "key.mouse.left"), (true, "key.mouse.right")] {
            ui.selected_key = Some(crate::extras::SORT_KEY);
            assert_eq!(
                ui.click(
                    &mut s,
                    &atlas,
                    2.0,
                    2.0,
                    (480.0, 240.0),
                    [960, 480],
                    false,
                    right
                ),
                vec![Event::Changed]
            );
            assert_eq!(s.extras.sort_key, expected);
            assert_eq!(ui.selected_key, None);
            assert_eq!(ui.page(), Page::Extras);
        }
    }

    #[test]
    fn key_rebinding_takes_precedence_over_scrollbar_dragging() {
        let atlas = atlas();
        let mut s = Settings::default();
        let mut ui = OptionsUi::default();
        ui.show(Page::KeyBinds);
        ui.selected_key = Some("key.jump");
        let x = ui.scrollbar_x(480.0) + 2.0;
        assert_eq!(
            ui.click(
                &mut s,
                &atlas,
                x,
                50.0,
                (480.0, 240.0),
                [960, 480],
                false,
                false
            ),
            vec![Event::Changed]
        );
        assert_eq!(s.keys.get("key.jump"), "key.mouse.left");
        assert_eq!(ui.scrollbar_drag_y, None);
        assert!(ui.release().is_empty());
    }

    /// The on-screen list owns the tap: it stores the key picked from the
    /// grid and must not also take the tap itself as a mouse binding.
    #[test]
    fn picking_from_the_key_list_binds_that_key_and_stays_modal() {
        let atlas = atlas();
        let mut s = Settings::default();
        let mut ui = OptionsUi::default();
        ui.show(Page::KeyBinds);
        ui.selected_key = Some("key.jump");
        ui.key_picker = Some(KeyPicker::default());
        let size = (480.0, 240.0);
        let (rects, _, _) = ui.key_picker_rects(size);
        let (name, x, y, w, h) = rects[0];
        assert_eq!(
            ui.click(
                &mut s,
                &atlas,
                x + w / 2.0,
                y + h / 2.0,
                size,
                [960, 480],
                false,
                false
            ),
            vec![Event::Changed]
        );
        assert_eq!(s.keys.get("key.jump"), name);
        assert_ne!(s.keys.get("key.jump"), KeyBinds::default_of("key.jump"));
        assert_eq!(ui.key_picker, None);
        assert_eq!(ui.selected_key, None);

        // A tap beside the grid closes the list instead of reaching the
        // binding rows drawn underneath it.
        let untouched = s.keys.get("key.forward").to_owned();
        ui.selected_key = Some("key.forward");
        ui.key_picker = Some(KeyPicker::default());
        ui.click(&mut s, &atlas, 2.0, 2.0, size, [960, 480], false, false);
        assert_eq!(ui.key_picker, None);
        assert_eq!(ui.selected_key, None);
        assert_eq!(s.keys.get("key.forward"), untouched);
    }

    /// Every key is reachable: the last page holds the final entry and the
    /// pager stops there.
    #[test]
    fn key_list_pages_through_every_available_key() {
        let all = keybinds::available_keys();
        let pages = all.len().div_ceil(KEY_PICKER_PAGE);
        let mut seen: Vec<&str> = Vec::new();
        let mut ui = OptionsUi::default();
        for page in 0..pages {
            ui.key_picker = Some(KeyPicker { page });
            let (rects, _, _) = ui.key_picker_rects((480.0, 720.0));
            seen.extend(rects.iter().map(|(name, ..)| *name));
        }
        assert_eq!(seen.len(), all.len());
        assert!(seen.iter().all(|n| all.iter().any(|(k, _)| k == n)));
        assert!(pages >= 6, "194 keys take {pages} pages");
    }

    #[test]
    fn classic_pages_without_overflow_do_not_scroll() {
        let s = Settings::default();
        for page in [Page::Main, Page::Font, Page::Mouse] {
            let mut ui = OptionsUi::default();
            ui.show(page);
            for amount in [-1000.0, 1000.0, -0.25] {
                ui.scroll(&s, (480.0, 720.0), amount);
                assert_eq!(ui.scroll, 0.0, "{page:?}");
            }
        }
    }

    #[test]
    fn classic_resize_positions_rows_at_the_clamped_offset() {
        let s = Settings::default();
        let mut ui = OptionsUi::default();
        ui.show(Page::KeyBinds);
        ui.scroll(&s, (480.0, 120.0), -1000.0);
        assert!(ui.scroll > 0.0);
        let (widgets, _, _, _) = ui.layout(&s, 480.0, 4000.0);
        assert_eq!(ui.scroll, 0.0);
        let (expected, _, _, _) = ui.layout(&s, 480.0, 4000.0);
        assert_eq!(
            widgets.iter().map(|w| w.y).collect::<Vec<_>>(),
            expected.iter().map(|w| w.y).collect::<Vec<_>>()
        );
    }

    #[test]
    fn language_centering_and_filtering_use_bounded_row_positions() {
        let s = Settings {
            language: "language_29".into(),
            ..Default::default()
        };
        let mut ui = OptionsUi {
            languages: languages(),
            ..Default::default()
        };
        ui.show(Page::Language);
        let (widgets, top, bottom, content) = ui.layout(&s, 480.0, 240.0);
        assert_eq!(ui.scroll, content - (bottom - top));
        let (expected, _, _, _) = ui.layout(&s, 480.0, 240.0);
        assert_eq!(
            widgets.iter().map(|w| w.y).collect::<Vec<_>>(),
            expected.iter().map(|w| w.y).collect::<Vec<_>>()
        );
        ui.language_search.set_value("language_29");
        let (widgets, top, _, _) = ui.layout(&s, 480.0, 240.0);
        assert_eq!(ui.scroll, 0.0);
        assert_eq!(widgets.iter().find(|w| w.list).unwrap().y, top + 2.0);
    }

    #[test]
    fn title_shortcuts_initialize_pages_and_return_directly_to_the_title() {
        let mut ui = OptionsUi::default();
        let mut s = Settings::default();
        for page in [Page::Accessibility, Page::Language] {
            ui.language_choice = Some("de_de".into());
            ui.language_search.set_value("old query");
            ui.open_at(false, page);
            assert_eq!(ui.page(), page);
            assert!(!ui.in_world);
            if page == Page::Language {
                assert_eq!(ui.language_choice, None);
                assert!(ui.language_search.value.is_empty());
                assert!(ui.center_language);
            }
            assert!(ui.back(&mut s).contains(&Event::Close));
            assert_eq!(s.language, "en_us");
            ui.open(false);
            ui.show(page);
            assert!(!ui.back(&mut s).contains(&Event::Close));
            assert_eq!(ui.page(), Page::Main);
        }
        ui.open_at(false, Page::Language);
        ui.language_choice = Some("de_de".into());
        let events = ui.back(&mut s);
        assert!(events.contains(&Event::Language("de_de".into())));
        assert!(events.contains(&Event::Close));
        assert_eq!(s.language, "de_de");
    }

    #[test]
    fn horizon_settings_hang_off_options_and_reach_every_horizon_page() {
        let s = Settings::default();
        let mut ui = OptionsUi::default();
        let pushes = |ui: &mut OptionsUi| -> Vec<Page> {
            let (widgets, _, _, _) = ui.layout(&s, 427.0, 240.0);
            widgets
                .iter()
                .filter_map(|w| match &w.kind {
                    WKind::Button {
                        act: Act::Push(page),
                        active: true,
                        ..
                    } => Some(*page),
                    _ => None,
                })
                .collect()
        };
        // Vanilla's Options surfaces Mod Menu, Volt Settings (frosted-glass hub), and Credits.
        let main = pushes(&mut ui);
        assert!(main.contains(&Page::Graphics));
        assert_eq!(
            &main[main.len() - 3..],
            [Page::Mods, Page::VoltGlass, Page::Credits]
        );
        ui.push(Page::Horizon);
        assert_eq!(
            pushes(&mut ui),
            [
                Page::VoltBoost,
                Page::VoltVisuals,
                Page::VoltQol,
                Page::VoltChat,
                Page::Waypoints,
                Page::Minimap,
                Page::VoltAtlas,
                Page::Graphics,
                Page::GraphicsAdvanced,
                Page::ShaderPacks,
                Page::Controller,
                Page::Extras,
                Page::Touch,
                Page::Mods,
                Page::Agent,
            ]
        );
        // Verify Waypoints and Minimap pages default to Off and expose their master switch.
        for (page, master) in [
            (Page::Waypoints, crate::extras::Item::Waypoints),
            (Page::Minimap, crate::extras::Item::Minimap),
        ] {
            assert_eq!(master.switch(&s.extras), Some(false));
            ui.push(page);
            let (widgets, _, _, _) = ui.layout(&s, 427.0, 240.0);
            assert!(widgets.iter().any(|w| matches!(
                &w.kind,
                WKind::Button {
                    act: Act::Extra(item),
                    active: true,
                    ..
                } if *item == master
            )));
            let _ = ui.stack.pop();
        }
        assert_eq!(s.extras.active_volt_optimizations(), 0);
        ui.push(Page::VoltBoost);
        let (vb_widgets, _, _, _) = ui.layout(&s, 427.0, 240.0);
        assert!(vb_widgets.iter().any(|w| matches!(
            &w.kind,
            WKind::Slider {
                opt: Opt::VoltResolutionScale,
                ..
            }
        )));
        assert!(vb_widgets.iter().any(|w| matches!(
            &w.kind,
            WKind::Button {
                act: Act::Extra(crate::extras::Item::VoltPreset),
                active: true,
                ..
            }
        )));
        let _ = ui.stack.pop();
        // No AI hides the AI Agent page.
        let mut no_ai = Settings::default();
        no_ai.extras.no_ai = true;
        let (widgets, _, _, _) = ui.layout(&no_ai, 427.0, 240.0);
        assert!(!widgets.iter().any(|w| matches!(
            &w.kind,
            WKind::Button {
                act: Act::Push(Page::Agent),
                ..
            }
        )));
        // The AI Agent page: the switch, Copy and the status the game sets.
        ui.push(Page::Agent);
        ui.agent_status = vec!["Waiting for an agent.".into()];
        let (widgets, _, _, _) = ui.layout(&s, 427.0, 240.0);
        let acts: Vec<&Act> = widgets
            .iter()
            .filter_map(|w| match &w.kind {
                WKind::Button { act, .. } => Some(act),
                _ => None,
            })
            .collect();
        assert!(acts.contains(&&Act::Extra(crate::extras::Item::AgentControl)));
        assert!(acts.contains(&&Act::CopyAgentDetails));
        // Vanilla Video & Controls stay clean while Volt Visuals & Volt Settings house all external pages.
        ui.stack = vec![Page::Main, Page::Video];
        let video = pushes(&mut ui);
        assert!(!video.contains(&Page::Graphics));
        assert!(!video.contains(&Page::GraphicsAdvanced));
        ui.stack = vec![Page::Main, Page::Horizon, Page::VoltVisuals];
        let visuals = pushes(&mut ui);
        for page in [
            Page::VoltShaders,
            Page::Graphics,
            Page::GraphicsAdvanced,
            Page::ShaderPacks,
        ] {
            assert!(visuals.contains(&page), "{page:?}");
        }
    }
    #[test]
    fn touch_options_cycle_four_schemes_and_adjust_circle_and_sensitivity() {
        let mut settings = Settings::default();
        for i in 0..crate::touch::Mode::SCHEMES.len() {
            let (mode, split, _) = crate::touch::Mode::SCHEMES[i];
            assert_eq!(settings.touch.mode, mode);
            assert_eq!(settings.touch.crosshair(), i == 0 || i == 3);
            if mode == crate::touch::Mode::Dpad {
                assert_eq!(settings.touch.split_controls, split);
            }
            Opt::TouchMode.cycle(&mut settings, false, [1280, 720]);
        }
        Opt::TouchAnalog.cycle(&mut settings, false, [1280, 720]);
        Opt::TouchSprintButton.cycle(&mut settings, false, [1280, 720]);
        assert!(settings.touch.analog_movement);
        assert!(!settings.touch.visible(crate::touch::Control::Sprint));
        // The movement joystick can be removed and restored from settings.
        assert!(settings.touch.visible(crate::touch::Control::Move));
        Opt::TouchJoystick.cycle(&mut settings, false, [1280, 720]);
        assert!(!settings.touch.visible(crate::touch::Control::Move));
        Opt::TouchJoystick.cycle(&mut settings, false, [1280, 720]);
        assert!(settings.touch.visible(crate::touch::Control::Move));
        Opt::TouchCircleSize.set_slider(&mut settings, 0.75);
        assert_eq!(settings.touch.circle_size, 52.0);
        Opt::TouchHorizontalMargin.set_slider(&mut settings, 0.5);
        Opt::TouchVerticalMargin.set_slider(&mut settings, 1.0);
        assert_eq!(settings.touch.horizontal_margin, 0.06);
        assert_eq!(settings.touch.vertical_margin, 0.12);
        Opt::DebugGuiScale.set_slider(&mut settings, 0.5);
        assert_eq!(settings.file.int("debugGuiScale"), 3);
        Opt::TouchSensitivity.set_slider(&mut settings, 0.0);
        assert!((settings.touch.sensitivity - 0.1).abs() < 0.0001);
        let mut ui = OptionsUi::default();
        ui.push(Page::Touch);
        let (widgets, _, _, _) = ui.layout(&settings, 427.0, 240.0);
        assert!(widgets.iter().any(|w| matches!(
            w.kind,
            WKind::Slider {
                opt: Opt::TouchCircleSize,
                ..
            }
        )));
        for expected in [
            crate::touch::BuiltInPreset::PojavClassic,
            crate::touch::BuiltInPreset::ZalithModern,
            crate::touch::BuiltInPreset::FoldCraft,
            crate::touch::BuiltInPreset::PvpClaw,
            crate::touch::BuiltInPreset::VoltDefault,
        ] {
            Opt::TouchPreset.cycle(&mut settings, false, [1280, 720]);
            assert_eq!(
                crate::touch::BuiltInPreset::detect(&settings.touch),
                Some(expected)
            );
        }
    }

    #[test]
    fn sound_device_button_in_sound_page_and_cycles() {
        let mut s = Settings::default();
        let mut ui = OptionsUi::default();
        ui.show(Page::Sound);
        let rows = ui.list_rows(&s);
        assert!(
            rows.iter().any(|r| matches!(r, Row::Big(Opt::SoundDevice))),
            "Sound page should contain Row::Big(Opt::SoundDevice)"
        );
        assert_eq!(s.sound_device, "");
        let devices = crate::audio::output_devices();
        let count = 1 + devices.len();
        // Cycling forward 'count' times wraps around back to the initial selection ("")
        for _ in 0..count {
            Opt::SoundDevice.cycle(&mut s, false, [854, 480]);
        }
        assert_eq!(s.sound_device, "");
        // Cycling backward 'count' times also wraps around back to ""
        for _ in 0..count {
            Opt::SoundDevice.cycle(&mut s, true, [854, 480]);
        }
        assert_eq!(s.sound_device, "");
    }

    #[test]
    fn volt_shaders_lives_inside_volt_visuals_and_hides_all_customization_when_disabled() {
        let mut s = Settings::default();
        assert!(!s.extras.volt_shaders.enabled);
        let mut ui = OptionsUi::default();
        let (main_widgets, _, _, _) = ui.layout(&s, 427.0, 240.0);
        assert!(
            !main_widgets.iter().any(|w| matches!(
                &w.kind,
                WKind::Button {
                    act: Act::Push(Page::VoltShaders),
                    ..
                }
            )),
            "Volt Shaders lives inside Volt Settings -> Volt Visuals"
        );
        ui.push(Page::Horizon);
        ui.push(Page::VoltVisuals);
        let (vis_widgets, _, _, _) = ui.layout(&s, 427.0, 240.0);
        assert!(
            vis_widgets.iter().any(|w| matches!(
                &w.kind,
                WKind::Button {
                    act: Act::Push(Page::VoltShaders),
                    active: true,
                    ..
                }
            )),
            "Volt Shaders button must appear inside Volt Visuals"
        );

        ui.push(Page::VoltShaders);
        let (off_widgets, _, _, _) = ui.layout(&s, 427.0, 240.0);
        let off_list: Vec<&Widget> = off_widgets.iter().filter(|w| w.list).collect();
        assert_eq!(
            off_list.len(),
            1,
            "when Enable Shaders is OFF, every profile/customization widget must be hidden"
        );
        assert!(matches!(
            &off_list[0].kind,
            WKind::Button {
                act: Act::Extra(crate::extras::Item::VoltShaderEnable),
                active: true,
                ..
            }
        ));

        s.extras.volt_shaders.enabled = true;
        let (on_widgets, _, _, _) = ui.layout(&s, 427.0, 240.0);
        let on_list: Vec<&Widget> = on_widgets.iter().filter(|w| w.list).collect();
        assert!(
            on_list.len() >= 35,
            "enabling Volt Shaders must reveal profiles, moving vegetation, toggles and sliders"
        );
        assert!(on_list.iter().any(|w| matches!(
            &w.kind,
            WKind::Button {
                act: Act::Extra(crate::extras::Item::VoltShaderProfile),
                active: true,
                ..
            }
        )));
        assert!(on_list.iter().any(|w| matches!(
            &w.kind,
            WKind::Slider {
                opt: Opt::VoltShaderWindSpeed,
                ..
            }
        )));
    }
}
