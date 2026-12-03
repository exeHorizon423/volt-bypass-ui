//! Voice chat on the game thread: the `volt:voice` channel, the settings
//! hand-off to `horizon_client::voice`, and the microphone badges.

use super::*;
use horizon_client::voice::{VoiceSettingsView, register_payload};
use horizon_client::voice_icons::{self, VoiceIcon};
use horizon_protocol::packets::play::Serverbound as S;

impl Game<'_> {
    /// The host part of the address the player joined with.
    pub(super) fn voice_server_host(&self) -> String {
        let addr = self.server_address().unwrap_or("");
        if let Some(rest) = addr.strip_prefix('[') {
            return rest.split(']').next().unwrap_or("").to_owned();
        }
        addr.rsplit_once(':')
            .map_or(addr, |(host, _)| host)
            .to_owned()
    }

    pub(super) fn tick_voice(&mut self) {
        let v = &self.settings.extras.voice;
        let external = self.server_address().is_some();
        let joined = self.remote.as_ref().is_some_and(|r| r.joined);
        let view = VoiceSettingsView {
            enabled: v.enabled,
            mic: v.mic,
            sound: v.sound,
            mic_volume: v.mic_volume,
            speaker_volume: v.speaker_volume,
        };
        let enabled = v.enabled;
        // The server delivers `volt:voice` only to clients that list it.
        if enabled && external && joined && self.voice.needs_register() {
            self.send(S::CustomPayload(
                horizon_protocol::packets::configuration::CustomPayload {
                    channel: "minecraft:register".into(),
                    data: register_payload(),
                },
            ));
        }
        self.voice.tick(&view);
        for data in self.voice.take_outgoing() {
            self.send(S::CustomPayload(
                horizon_protocol::packets::configuration::CustomPayload {
                    channel: horizon_client::voice::CHANNEL.into(),
                    data,
                },
            ));
        }
        self.ui.options.voice_view = self.voice.view.clone();
    }

    /// Draws the player's own badge is done in `draw_extras`; this draws the
    /// icons over other players' heads: red slash when muted, green while
    /// they talk.
    pub(super) fn draw_voice_player_icons(&self, batch: &mut HudBatch) {
        let v = &self.settings.extras.voice;
        let Some(remote) = self.remote.as_ref() else {
            return;
        };
        if !v.enabled || self.title.is_some() || !self.voice.connected() {
            return;
        }
        let Some((cam, yaw, pitch, fov)) = self.locator_camera else {
            return;
        };
        for mob in &self.mobs {
            let Some(&uuid) = remote.level_players.get(&(mob.id as i32)) else {
                continue;
            };
            if mob.death_time > 0 || mob.is_invisible() {
                continue;
            }
            let talking = self.voice.is_talking(uuid);
            let muted = self
                .voice
                .flags_of(uuid)
                .is_some_and(horizon_client::voice::VoiceClient::is_muted);
            if !talking && !muted {
                continue;
            }
            let p = horizon_client::volt_features::project_waypoint(
                cam,
                yaw,
                pitch,
                fov,
                batch.width,
                batch.height,
                [mob.position.x, mob.position.y + 2.7, mob.position.z],
            );
            if !p.in_front || !p.on_screen || p.distance > 48.0 || p.distance < 0.5 {
                continue;
            }
            let (x, y) = (p.screen_x - 8.0, p.screen_y - 16.0);
            let (col, off) = if muted {
                (voice_icons::LIGHT, true)
            } else {
                (voice_icons::GREEN, false)
            };
            batch.fill(
                &self.gui.atlas,
                x - 2.0,
                y - 1.0,
                20.0,
                18.0,
                horizon_client::hud::rgba(12, 12, 18, 150),
            );
            voice_icons::draw(batch, &self.gui.atlas, VoiceIcon::Mic, x, y, 1.0, col, off);
        }
    }
}
