//! Pixel-art voice chat icons (microphone, speaker, eye) drawn with plain
//! rectangles, so the menu and the in-game HUD badge look the same and need
//! no texture. All icons fit a 16 x 16 box; `scale` stretches it.

use crate::hud::{HudAtlas, HudBatch, rgba};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VoiceIcon {
    Mic,
    Speaker,
    Eye,
}

pub const RED: u32 = 0xFF4B4BE6; // rgba(230, 75, 75)
pub const LIGHT: u32 = 0xFFF2F2F2;
pub const GREEN: u32 = 0xFF6EDC5A; // rgba(90, 220, 110)

fn px(batch: &mut HudBatch, atlas: &HudAtlas, ox: f32, oy: f32, s: f32, r: [f32; 4], c: u32) {
    batch.fill(atlas, ox + r[0] * s, oy + r[1] * s, r[2] * s, r[3] * s, c);
}

/// Draws `icon` with its top-left at `(x, y)`. `off` adds the red slash
/// ("muted" / "disabled"). `color` is the icon's own colour.
pub fn draw(
    batch: &mut HudBatch,
    atlas: &HudAtlas,
    icon: VoiceIcon,
    x: f32,
    y: f32,
    scale: f32,
    color: u32,
    off: bool,
) {
    let s = scale;
    match icon {
        VoiceIcon::Mic => {
            px(batch, atlas, x, y, s, [5.0, 1.0, 6.0, 8.0], color);
            px(batch, atlas, x, y, s, [4.0, 3.0, 1.0, 5.0], color);
            px(batch, atlas, x, y, s, [11.0, 3.0, 1.0, 5.0], color);
            px(batch, atlas, x, y, s, [3.0, 7.0, 1.0, 3.0], color);
            px(batch, atlas, x, y, s, [12.0, 7.0, 1.0, 3.0], color);
            px(batch, atlas, x, y, s, [4.0, 10.0, 8.0, 1.0], color);
            px(batch, atlas, x, y, s, [7.0, 11.0, 2.0, 3.0], color);
            px(batch, atlas, x, y, s, [4.0, 14.0, 8.0, 1.0], color);
        }
        VoiceIcon::Speaker => {
            px(batch, atlas, x, y, s, [2.0, 6.0, 3.0, 4.0], color);
            px(batch, atlas, x, y, s, [5.0, 5.0, 2.0, 6.0], color);
            px(batch, atlas, x, y, s, [7.0, 3.0, 2.0, 10.0], color);
            px(batch, atlas, x, y, s, [11.0, 6.0, 1.0, 4.0], color);
            px(batch, atlas, x, y, s, [13.0, 4.0, 1.0, 8.0], color);
        }
        VoiceIcon::Eye => {
            px(batch, atlas, x, y, s, [3.0, 5.0, 10.0, 1.0], color);
            px(batch, atlas, x, y, s, [1.0, 6.0, 2.0, 4.0], color);
            px(batch, atlas, x, y, s, [13.0, 6.0, 2.0, 4.0], color);
            px(batch, atlas, x, y, s, [3.0, 10.0, 10.0, 1.0], color);
            px(batch, atlas, x, y, s, [6.0, 6.0, 4.0, 4.0], color);
        }
    }
    if off {
        // A red diagonal from the top right to the bottom left.
        for i in 0..14 {
            let d = i as f32;
            px(batch, atlas, x, y, s, [14.0 - d, 1.0 + d, 2.0, 2.0], RED);
        }
    }
}

/// The in-game badge: a dark rounded plate with the microphone. Muted (or
/// voice off) shows the red slash. Returns its size so the caller can
/// reserve room in a screen corner.
pub const BADGE: f32 = 20.0;

pub fn draw_badge(
    batch: &mut HudBatch,
    atlas: &HudAtlas,
    x: f32,
    y: f32,
    muted: bool,
    talking: bool,
) {
    batch.fill(atlas, x, y, BADGE, BADGE, rgba(12, 12, 18, 170));
    let edge = if muted {
        RED
    } else if talking {
        GREEN
    } else {
        rgba(255, 255, 255, 60)
    };
    batch.fill(atlas, x, y, BADGE, 1.0, edge);
    batch.fill(atlas, x, y + BADGE - 1.0, BADGE, 1.0, edge);
    batch.fill(atlas, x, y, 1.0, BADGE, edge);
    batch.fill(atlas, x + BADGE - 1.0, y, 1.0, BADGE, edge);
    let col = if talking && !muted { GREEN } else { LIGHT };
    draw(
        batch,
        atlas,
        VoiceIcon::Mic,
        x + 2.0,
        y + 2.0,
        1.0,
        col,
        muted,
    );
}
