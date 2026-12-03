//! VOLT Launcher, Bypass UI Edition: the launcher's world scene, block widgets
//! and home screen. Everything here is drawn from plain rectangles through
//! [`Ui`], so it is original art, needs no game files, and renders on the host
//! for previews and tests as well as on the phone.

use crate::ui_theme::{Face, Ui, color::hex, color::lerp};

/// A destination on the home screen or hotbar. The Android launcher maps each
/// one to an existing launcher action.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hot {
    Home,
    Play,
    Account,
    Instances,
    Wardrobe,
    Mods,
    Packs,
    Shaders,
    Controls,
    Mouse,
    Files,
    Settings,
    Worlds,
    Servers,
    Replays,
    Shots,
    Logs,
    Boost,
    VoltTools,
    PatchNotes,
}

/// A tappable rectangle `[x, y, w, h]` in dp.
pub type Target = ([f32; 4], Hot);

/// What the big button offers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PlayState {
    Ready,
    Download,
    Retry,
    /// Overall install progress, 0..=1.
    Installing(f32),
}

/// The data the home screen shows.
pub struct HomeView<'a> {
    pub player: &'a str,
    pub account_kind: &'a str,
    pub profile: u32,
    pub played: &'a str,
    pub play: PlayState,
    pub error: Option<&'a str>,
}

pub const VIOLET: u32 = 0x9b4dff;
const TEXT: u32 = 0xf4efff;
const MUTED: u32 = 0xbdb0dc;
const DIM: u32 = 0x8d80ad;
const PANEL: u32 = 0x120c22;
const PANEL_EDGE: u32 = 0x05030b;
const PANEL_LIGHT: u32 = 0x3a2a63;

fn rgb(c: u32) -> u32 {
    hex(c, 255)
}

fn fill(ui: &mut Ui, x: f32, y: f32, w: f32, h: f32, color: u32) {
    ui.rounded(x, y, w, h, 0.0, color);
}

fn noise(column: i32, seed: u32) -> f32 {
    let mut x = (column as u32).wrapping_mul(0x9e37_79b9) ^ seed;
    x ^= x >> 16;
    x = x.wrapping_mul(0x85eb_ca6b);
    x ^= x >> 13;
    (x & 0xff) as f32 / 255.0
}

// ---------------------------------------------------------------- the world

/// Sky and weather choices the launcher's settings expose.
#[derive(Clone, Copy)]
pub struct Scene {
    /// Night sky, or a brighter violet dusk.
    pub night: bool,
    /// Show the rift gate standing on the hills.
    pub gate: bool,
    /// The player's accent colour (`0xRRGGBB`).
    pub accent: u32,
    /// Darken the world so dense pages stay readable (0..=255).
    pub shade: u8,
}

/// The animated voxel world behind every launcher screen.
pub fn draw_scene(ui: &mut Ui, w: f32, h: f32, t: f32, scene: Scene) {
    let accent = rgb(scene.accent);
    let (top, mid, low) = if scene.night {
        (0x05030f, 0x150b33, 0x3b1d6e)
    } else {
        (0x1b1250, 0x4d2c93, 0xb45fc4)
    };
    const BANDS: usize = 28;
    for i in 0..BANDS {
        let f = i as f32 / (BANDS - 1) as f32;
        let color = if f < 0.55 {
            lerp(rgb(top), rgb(mid), f / 0.55)
        } else {
            lerp(rgb(mid), rgb(low), (f - 0.55) / 0.45)
        };
        let band = h / BANDS as f32;
        fill(ui, 0.0, i as f32 * band, w, band + 1.0, color);
    }

    // Square stars.
    for i in 0..70u32 {
        let x = w * noise(i as i32, 0x51a7);
        let y = h * 0.6 * noise(i as i32, 0x90d1);
        let twinkle = 0.55 + 0.45 * (t * (0.6 + (i % 5) as f32 * 0.3) + i as f32).sin();
        let size = if i % 11 == 0 { 3.0 } else { 1.6 };
        fill(
            ui,
            x,
            y,
            size,
            size,
            hex(0xe9dcff, (170.0 * twinkle).max(0.0) as u8),
        );
    }

    // Aurora: columns of thin light that sway slowly.
    let step = (w / 40.0).max(10.0);
    let mut x = 0.0;
    let mut i = 0;
    while x < w {
        let wave = (x * 0.012 + t * 0.35).sin() * 0.5 + (x * 0.031 - t * 0.2).sin() * 0.3;
        let y = h * (0.17 + 0.07 * wave);
        let alpha = 16.0 + 14.0 * noise(i, 0xa0a0);
        fill(
            ui,
            x,
            y,
            step,
            h * 0.045,
            (accent & 0x00ff_ffff) | ((alpha as u32) << 24),
        );
        fill(
            ui,
            x,
            y + h * 0.045,
            step,
            h * 0.03,
            hex(0x4fd8ff, (alpha * 0.45) as u8),
        );
        x += step;
        i += 1;
    }

    // A square moon with a stepped halo.
    let (mx, my, m) = (w * 0.30, h * 0.12, (h * 0.075).max(24.0));
    for (grow, a) in [(0.55, 10), (0.30, 18), (0.12, 34)] {
        let g = m * grow;
        fill(
            ui,
            mx - g,
            my - g,
            m + 2.0 * g,
            m + 2.0 * g,
            hex(0xcdb5ff, a),
        );
    }
    fill(ui, mx, my, m, m, rgb(0xede4ff));
    let p = m / 5.0;
    for (cx, cy) in [(1.0, 1.0), (3.0, 2.0), (2.0, 3.0), (2.0, 1.0)] {
        fill(ui, mx + cx * p, my + cy * p, p, p, rgb(0xc9b8ee));
    }

    // Floating islands, bobbing.
    for (k, (fx, fy, cols)) in [(0.13, 0.33, 6), (0.83, 0.22, 8), (0.60, 0.13, 4)]
        .into_iter()
        .enumerate()
    {
        let bs = (w / 90.0).max(7.0);
        let x = w * fx;
        let y = h * fy + (t * 0.6 + k as f32 * 2.1).sin() * 4.0;
        for c in 0..cols {
            let edge = c.min(cols - 1 - c);
            let depth = 1 + edge.min(2) + (noise(c, 77 + k as u32) * 2.0) as i32;
            let bx = x + c as f32 * bs;
            fill(ui, bx, y, bs + 0.5, bs * 0.45, rgb(0x6a47b8));
            for d in 0..depth {
                let shade = if (c + d) % 2 == 0 { 0x2a1b4a } else { 0x231640 };
                fill(
                    ui,
                    bx,
                    y + bs * 0.45 + d as f32 * bs,
                    bs + 0.5,
                    bs + 0.5,
                    rgb(shade),
                );
            }
        }
        // A crystal on each island.
        let cx = x + bs * (cols / 2) as f32;
        fill(ui, cx, y - bs * 1.4, bs * 0.6, bs * 1.4, accent);
        fill(
            ui,
            cx + bs * 0.6,
            y - bs * 0.8,
            bs * 0.4,
            bs * 0.8,
            rgb(0xd4b3ff),
        );
    }

    // Two far ridges of blocks.
    let bs = (w / 44.0).max(10.0);
    for (speed, base, amp, color, seed) in [
        (0.8, 0.62, 5.0, 0x261653, 0x11u32),
        (1.8, 0.72, 4.0, 0x1a0f3b, 0x29u32),
    ] {
        let scroll: f32 = t * speed;
        let first = (scroll / bs).floor() as i32;
        let frac = scroll - first as f32 * bs;
        for i in 0..(w / bs) as i32 + 2 {
            let n = (noise(first + i, seed) + noise(first + i + 1, seed)) * 0.5;
            let y = h * base - (n * amp).round() * bs;
            let x = i as f32 * bs - frac;
            fill(ui, x, y, bs + 0.5, h - y, rgb(color));
            fill(ui, x, y, bs + 0.5, 2.0, hex(0x8e6be0, 70));
        }
    }

    // The rift gate: a dark stone frame around a moving violet field.
    if scene.gate {
        let g = (h / 28.0).max(12.0);
        let (cols, rows) = (6, 8);
        let gx = w * 0.64;
        let gy = h * 0.76 - rows as f32 * g;
        for (grow, a) in [(1.6, 14), (0.8, 24)] {
            let e = g * grow;
            fill(
                ui,
                gx - e,
                gy - e,
                cols as f32 * g + 2.0 * e,
                rows as f32 * g + 2.0 * e,
                (accent & 0x00ff_ffff) | (a << 24),
            );
        }
        for r in 0..rows {
            for c in 0..cols {
                let (x, y) = (gx + c as f32 * g, gy + r as f32 * g);
                if r == 0 || r == rows - 1 || c == 0 || c == cols - 1 {
                    fill(ui, x, y, g, g, rgb(0x0d0718));
                    fill(ui, x + 1.5, y + 1.5, g - 3.0, g - 3.0, rgb(0x1c1030));
                    fill(
                        ui,
                        x + g * 0.3,
                        y + g * 0.3,
                        g * 0.22,
                        g * 0.22,
                        rgb(0x34205a),
                    );
                } else {
                    let wave = ((r as f32 * 0.9 + c as f32 * 1.3 - t * 2.4).sin() + 1.0) * 0.5;
                    fill(ui, x, y, g, g, lerp(rgb(0x3c1189), accent, wave));
                    fill(
                        ui,
                        x + g * 0.5,
                        y,
                        g * 0.5,
                        g * 0.5,
                        hex(0xe7d2ff, (60.0 * wave) as u8),
                    );
                }
            }
        }
    }

    // Foreground: grass-topped blocks and square trees.
    let fs = (w / 30.0).max(18.0);
    for i in 0..(w / fs) as i32 + 1 {
        let n = (noise(i, 0xbeef) + noise(i + 1, 0xbeef)) * 0.5;
        let y = h * 0.86 - (n * 2.4).round() * fs * 0.7;
        let x = i as f32 * fs;
        if i % 7 == 2 {
            fill(
                ui,
                x + fs * 0.36,
                y - fs * 1.4,
                fs * 0.28,
                fs * 1.4,
                rgb(0x2b1838),
            );
            fill(
                ui,
                x - fs * 0.4,
                y - fs * 2.2,
                fs * 1.8,
                fs * 0.9,
                rgb(0x3d2075),
            );
            fill(ui, x, y - fs * 2.9, fs, fs * 0.8, rgb(0x4b2891));
        }
        let mut d = 0;
        while y + (d as f32) * fs < h {
            let by = y + d as f32 * fs;
            let shade = if (i + d) % 2 == 0 { 0x180e2b } else { 0x140b25 };
            fill(ui, x, by, fs + 0.5, fs + 0.5, rgb(shade));
            for s in 0..3 {
                let sx = noise(i * 31 + d * 7 + s, 0x1234) * (fs - 4.0);
                let sy = noise(i * 17 + d * 11 + s, 0x4321) * (fs - 4.0);
                fill(ui, x + sx, by + sy, 3.0, 3.0, rgb(0x2a1a47));
            }
            d += 1;
        }
        fill(ui, x, y, fs + 0.5, fs * 0.22, rgb(0x6d3fc4));
        fill(ui, x, y, fs + 0.5, 2.0, rgb(0xa97bf0));
        for s in 0..3 {
            let sx = s as f32 * fs / 3.0;
            let drip = noise(i * 5 + s, 0x77) * fs * 0.2;
            fill(ui, x + sx, y + fs * 0.22, fs / 3.0, drip, rgb(0x55309c));
        }
    }

    // Rising motes.
    for i in 0..26 {
        let speed = 8.0 + 14.0 * noise(i, 0x600d);
        let x = w * noise(i, 0xf00d) + (t * 0.7 + i as f32).sin() * 8.0;
        let y = h - (t * speed + h * noise(i, 0xcafe)) % h;
        let size = 2.0 + (i % 3) as f32;
        fill(ui, x, y, size, size, hex(0xc9a2ff, 120));
    }

    if scene.shade > 0 {
        fill(ui, 0.0, 0.0, w, h, hex(0x07040f, scene.shade));
    }
}

// ------------------------------------------------------------ block widgets

/// A bevelled block: dark outline, lit top and left, shaded bottom.
pub fn block(ui: &mut Ui, r: [f32; 4], face: u32, light: u32, dark: u32) {
    let [x, y, w, h] = r;
    fill(ui, x, y, w, h, rgb(PANEL_EDGE));
    fill(ui, x + 2.0, y + 2.0, w - 4.0, h - 4.0, face);
    fill(ui, x + 2.0, y + 2.0, w - 4.0, 2.0, light);
    fill(ui, x + 2.0, y + 4.0, 2.0, h - 8.0, light);
    fill(ui, x + 2.0, y + h - 5.0, w - 4.0, 3.0, dark);
    fill(ui, x + w - 4.0, y + 4.0, 2.0, h - 9.0, dark);
}

fn panel(ui: &mut Ui, r: [f32; 4]) {
    block(
        ui,
        r,
        hex(PANEL, 232),
        hex(PANEL_LIGHT, 255),
        hex(0x0a0614, 255),
    );
}

/// Original 8×8 pixel icons, one byte per row.
fn icon_rows(hot: Hot) -> [u8; 8] {
    match hot {
        Hot::Home => [0x18, 0x3c, 0x7e, 0xff, 0x66, 0x66, 0x6e, 0x6e],
        Hot::Play => [0x60, 0x78, 0x7c, 0x7f, 0x7f, 0x7c, 0x78, 0x60],
        Hot::Account | Hot::Wardrobe => [0x3c, 0x3c, 0x3c, 0x18, 0x7e, 0xff, 0xff, 0xc3],
        Hot::Instances => [0x18, 0x66, 0x81, 0xe7, 0x99, 0x99, 0x66, 0x18],
        Hot::Mods => [0x30, 0x30, 0x78, 0xfe, 0xff, 0x7e, 0x78, 0x78],
        Hot::Packs => [0xff, 0x99, 0xff, 0x81, 0xbd, 0x81, 0x81, 0xff],
        Hot::Shaders => [0x18, 0x99, 0x7e, 0x3c, 0x3c, 0x7e, 0x99, 0x18],
        Hot::Controls => [0x00, 0x7e, 0xdb, 0x81, 0xdb, 0xff, 0xc3, 0x00],
        Hot::Mouse => [0x3c, 0x5a, 0x5a, 0x7e, 0x42, 0x42, 0x42, 0x3c],
        Hot::Files => [0x70, 0x88, 0xfe, 0x81, 0x81, 0x81, 0x81, 0xff],
        Hot::Settings => [0x18, 0xdb, 0x7e, 0x66, 0x66, 0x7e, 0xdb, 0x18],
        Hot::Worlds => [0x3c, 0x6a, 0xf5, 0xf1, 0x8f, 0xcf, 0x66, 0x3c],
        Hot::Servers => [0xff, 0xb1, 0xff, 0x00, 0xff, 0xb1, 0xff, 0x24],
        Hot::Replays => [0xff, 0xdb, 0xff, 0x91, 0x99, 0x9d, 0x99, 0xff],
        Hot::Shots => [0x18, 0x7e, 0xc3, 0x99, 0xbd, 0x99, 0xc3, 0xff],
        Hot::Logs => [0x7e, 0x42, 0x5a, 0x42, 0x5e, 0x42, 0x5a, 0x7e],
        Hot::Boost => [0x1c, 0x38, 0x70, 0xfe, 0x1c, 0x38, 0x60, 0x40],
        Hot::VoltTools => [0xc3, 0xc3, 0x66, 0x66, 0x3c, 0x3c, 0x18, 0x18],
        Hot::PatchNotes => [0xfc, 0x86, 0xbb, 0x81, 0xbd, 0x81, 0xbd, 0xff],
    }
}

/// Draw `hot`'s icon in a square of `size` dp centred on `(cx, cy)`.
pub fn icon(ui: &mut Ui, hot: Hot, cx: f32, cy: f32, size: f32, color: u32) {
    let p = size / 8.0;
    for (row, bits) in icon_rows(hot).into_iter().enumerate() {
        for col in 0..8 {
            if bits & (0x80 >> col) != 0 {
                fill(
                    ui,
                    cx - size / 2.0 + col as f32 * p,
                    cy - size / 2.0 + row as f32 * p,
                    p,
                    p,
                    color,
                );
            }
        }
    }
}

fn centered(ui: &mut Ui, face: Face, size: f32, r: [f32; 4], color: u32, text: &str) {
    let fitted = ui.fit_text(face, size, text, (r[2] - 6.0).max(4.0));
    let w = ui.measure(face, size, &fitted);
    let line = (size * 1.45).round();
    ui.text(
        face,
        size,
        r[0] + (r[2] - w) / 2.0,
        r[1] + (r[3] - line) / 2.0,
        color,
        &fitted,
    );
}

/// VOLT's block lettering for the wordmark and the big button: 5×7 cells,
/// one byte per row. Only the letters those words need.
fn glyph(ch: char) -> [u8; 7] {
    match ch {
        'A' => [0x0e, 0x11, 0x11, 0x1f, 0x11, 0x11, 0x11],
        'D' => [0x1e, 0x11, 0x11, 0x11, 0x11, 0x11, 0x1e],
        'E' => [0x1f, 0x10, 0x10, 0x1e, 0x10, 0x10, 0x1f],
        'L' => [0x10, 0x10, 0x10, 0x10, 0x10, 0x10, 0x1f],
        'N' => [0x11, 0x19, 0x19, 0x15, 0x13, 0x13, 0x11],
        'O' => [0x0e, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0e],
        'P' => [0x1e, 0x11, 0x11, 0x1e, 0x10, 0x10, 0x10],
        'R' => [0x1e, 0x11, 0x11, 0x1e, 0x14, 0x12, 0x11],
        'T' => [0x1f, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04],
        'V' => [0x11, 0x11, 0x11, 0x0a, 0x0a, 0x04, 0x04],
        'W' => [0x11, 0x11, 0x11, 0x15, 0x15, 0x1b, 0x11],
        'Y' => [0x11, 0x11, 0x0a, 0x04, 0x04, 0x04, 0x04],
        _ => [0; 7],
    }
}

/// Width of `text` in block lettering with cells `p` dp wide.
fn block_width(text: &str, p: f32) -> f32 {
    (text.chars().count() as f32 * 6.0 - 1.0) * p
}

fn block_text(ui: &mut Ui, text: &str, x: f32, y: f32, p: f32, color: u32) {
    for (i, ch) in text.chars().enumerate() {
        for (row, bits) in glyph(ch).into_iter().enumerate() {
            for col in 0..5 {
                if bits & (0x10 >> col) != 0 {
                    let gx = x + (i * 6 + col) as f32 * p;
                    fill(ui, gx, y + row as f32 * p, p, p, color);
                }
            }
        }
    }
}

fn left(ui: &mut Ui, face: Face, size: f32, x: f32, y: f32, width: f32, color: u32, text: &str) {
    let fitted = ui.fit_text(face, size, text, width.max(4.0));
    ui.text(face, size, x, y, color, &fitted);
}

// ------------------------------------------------------------------ hotbar

/// The nine hotbar slots, the launcher's main navigation.
pub const HOTBAR: [(Hot, &str); 9] = [
    (Hot::Home, "Home"),
    (Hot::Instances, "Worldset"),
    (Hot::Mods, "Mods"),
    (Hot::Packs, "Packs"),
    (Hot::Shaders, "Shaders"),
    (Hot::Controls, "Controls"),
    (Hot::Mouse, "Mouse"),
    (Hot::Files, "Files"),
    (Hot::Settings, "Settings"),
];

/// Height of the hotbar in dp.
pub const HOTBAR_H: f32 = 60.0;

/// Draw the hotbar centred in `width` with its top at `y`.
pub fn hotbar(ui: &mut Ui, width: f32, y: f32, selected: Hot, accent: u32, out: &mut Vec<Target>) {
    let slot = ((width - 20.0) / HOTBAR.len() as f32).min(74.0);
    let total = slot * HOTBAR.len() as f32 + 8.0;
    let x = (width - total) / 2.0;
    block(
        ui,
        [x, y, total, HOTBAR_H],
        hex(0x0b0716, 238),
        hex(0x4a3880, 255),
        rgb(0x030208),
    );
    for (i, (hot, label)) in HOTBAR.into_iter().enumerate() {
        let r = [x + 4.0 + i as f32 * slot, y + 4.0, slot, HOTBAR_H - 8.0];
        let on = hot == selected;
        let inner = [r[0] + 1.0, r[1], r[2] - 2.0, r[3]];
        block(
            ui,
            inner,
            if on {
                lerp(rgb(PANEL), rgb(accent), 0.55)
            } else {
                hex(0x1b1231, 255)
            },
            if on { rgb(0xf1e6ff) } else { rgb(0x0a0614) },
            if on { rgb(0xcaa6ff) } else { rgb(0x35275a) },
        );
        let labelled = slot >= 54.0;
        let color = if on { rgb(TEXT) } else { rgb(MUTED) };
        let cy = r[1] + if labelled { 19.0 } else { r[3] / 2.0 };
        icon(
            ui,
            hot,
            r[0] + slot / 2.0,
            cy,
            20.0_f32.min(slot - 14.0),
            color,
        );
        if labelled {
            centered(
                ui,
                Face::LauncherMedium,
                10.5,
                [r[0], r[1] + 33.0, slot, 15.0],
                color,
                label,
            );
        }
        out.push((r, hot));
    }
}

// -------------------------------------------------------------------- home

fn brand(ui: &mut Ui, x: f32, y: f32, accent: u32) {
    block(
        ui,
        [x, y, 46.0, 46.0],
        rgb(accent),
        rgb(0xe4ccff),
        rgb(0x4a1c99),
    );
    icon(ui, Hot::Boost, x + 23.0, y + 23.0, 26.0, rgb(0xffffff));
    block_text(ui, "VOLT", x + 60.0, y + 5.0, 3.0, rgb(0x4a1c99));
    block_text(ui, "VOLT", x + 58.0, y + 3.0, 3.0, rgb(TEXT));
    ui.text(
        Face::Medium,
        11.0,
        x + 58.0,
        y + 31.0,
        rgb(0xc8a4ff),
        "BYPASS UI EDITION",
    );
}

fn player_card(ui: &mut Ui, r: [f32; 4], view: &HomeView, accent: u32, out: &mut Vec<Target>) {
    panel(ui, r);
    let head = [r[0] + 7.0, r[1] + 7.0, r[3] - 14.0, r[3] - 14.0];
    block(ui, head, rgb(accent), rgb(0xe4ccff), rgb(0x4a1c99));
    let initial = view
        .player
        .chars()
        .next()
        .map(|c| c.to_uppercase().to_string())
        .unwrap_or_else(|| "?".to_owned());
    centered(ui, Face::Display, 18.0, head, rgb(0xffffff), &initial);
    let x = head[0] + head[2] + 10.0;
    let width = r[0] + r[2] - x - 8.0;
    left(
        ui,
        Face::LauncherMedium,
        15.0,
        x,
        r[1] + 6.0,
        width,
        rgb(TEXT),
        view.player,
    );
    let kind = format!("{} account", view.account_kind);
    left(
        ui,
        Face::LauncherRegular,
        11.0,
        x,
        r[1] + 29.0,
        width,
        rgb(0xc8a4ff),
        &kind,
    );
    out.push((r, Hot::Account));
}

fn quest_card(ui: &mut Ui, r: [f32; 4], hot: Hot, title: &str, sub: &str, accent: u32) {
    panel(ui, r);
    let side = (r[3] - 14.0).min(40.0);
    let tile = [r[0] + 8.0, r[1] + (r[3] - side) / 2.0, side, side];
    block(
        ui,
        tile,
        lerp(rgb(PANEL), rgb(accent), 0.40),
        rgb(0x8d66d8),
        rgb(0x160d2c),
    );
    icon(
        ui,
        hot,
        tile[0] + side / 2.0,
        tile[1] + side / 2.0,
        side * 0.55,
        rgb(TEXT),
    );
    let x = tile[0] + side + 10.0;
    let width = r[0] + r[2] - x - 8.0;
    if r[3] >= 52.0 {
        let top = r[1] + (r[3] - 38.0) / 2.0;
        left(ui, Face::Display, 15.0, x, top, width, rgb(TEXT), title);
        left(
            ui,
            Face::LauncherRegular,
            11.0,
            x,
            top + 22.0,
            width,
            rgb(DIM),
            sub,
        );
    } else {
        left(
            ui,
            Face::Display,
            14.0,
            x,
            r[1] + (r[3] - 20.0) / 2.0,
            width,
            rgb(TEXT),
            title,
        );
    }
}

fn tile(ui: &mut Ui, r: [f32; 4], hot: Hot, label: &str) {
    panel(ui, r);
    let labelled = r[3] >= 44.0;
    let cy = r[1]
        + if labelled {
            r[3] / 2.0 - 7.0
        } else {
            r[3] / 2.0
        };
    icon(
        ui,
        hot,
        r[0] + r[2] / 2.0,
        cy,
        18.0_f32.min(r[3] - 12.0),
        rgb(0xcfb2ff),
    );
    if labelled {
        centered(
            ui,
            Face::LauncherMedium,
            11.0,
            [r[0], cy + 11.0, r[2], 16.0],
            rgb(TEXT),
            label,
        );
    }
}

fn play_button(ui: &mut Ui, r: [f32; 4], view: &HomeView, accent: u32, t: f32) {
    let [x, y, w, h] = r;
    if let PlayState::Installing(fraction) = view.play {
        let fraction = fraction.clamp(0.0, 1.0);
        panel(ui, r);
        let text = format!("BUILDING WORLD  {:.0}%", fraction * 100.0);
        centered(
            ui,
            Face::Display,
            17.0,
            [x, y + 6.0, w, 28.0],
            rgb(TEXT),
            &text,
        );
        // Progress as a row of blocks being placed.
        let cells = 20;
        let cell = (w - 28.0) / cells as f32;
        for i in 0..cells {
            let done = (i as f32) < fraction * cells as f32;
            fill(
                ui,
                x + 14.0 + i as f32 * cell,
                y + h - 20.0,
                cell - 2.0,
                9.0,
                if done { rgb(accent) } else { rgb(0x2a1d48) },
            );
        }
        return;
    }
    let pulse = (t * 2.0).sin() * 0.5 + 0.5;
    let grow = 3.0 + 3.0 * pulse;
    fill(
        ui,
        x - grow,
        y - grow,
        w + 2.0 * grow,
        h + 2.0 * grow,
        (rgb(accent) & 0x00ff_ffff) | ((40 + (30.0 * pulse) as u32) << 24),
    );
    block(ui, r, rgb(accent), rgb(0xdcbcff), rgb(0x4c1d95));
    // Block grain on the button face.
    for i in 0..26 {
        let gx = x + 8.0 + noise(i, 0x9a1) * (w - 22.0);
        let gy = y + 8.0 + noise(i, 0x3b7) * (h - 22.0);
        fill(ui, gx, gy, 6.0, 6.0, hex(0x2c0a66, 46));
    }
    let label = match view.play {
        PlayState::Ready => "PLAY",
        PlayState::Download => "DOWNLOAD",
        PlayState::Retry => "RETRY",
        PlayState::Installing(_) => unreachable!("drawn above"),
    };
    let p = 4.0;
    let tw = block_width(label, p);
    let start = x + (w - tw - 36.0) / 2.0;
    let text_y = y + (h - 7.0 * p) / 2.0;
    icon(
        ui,
        Hot::Play,
        start + 12.0,
        y + h / 2.0,
        24.0,
        rgb(0xffffff),
    );
    block_text(ui, label, start + 38.0, text_y + 3.0, p, rgb(0x3a1478));
    block_text(ui, label, start + 36.0, text_y, p, rgb(0xffffff));
}

/// A grass block platform for the player to stand on.
fn platform(ui: &mut Ui, cx: f32, y: f32, accent: u32) {
    let s = 26.0;
    let x = cx - s * 2.5;
    for i in 0..5 {
        let bx = x + i as f32 * s;
        fill(ui, bx, y, s, s, rgb(PANEL_EDGE));
        fill(ui, bx + 1.0, y + 1.0, s - 2.0, s - 2.0, rgb(0x2b1a4a));
        fill(ui, bx + 1.0, y + 1.0, s - 2.0, 7.0, rgb(accent));
        fill(ui, bx + 1.0, y + 1.0, s - 2.0, 2.0, rgb(0xd9bcff));
        fill(
            ui,
            bx + 6.0 + (i % 3) as f32 * 4.0,
            y + 15.0,
            4.0,
            4.0,
            rgb(0x4a3077),
        );
    }
}

/// The cards down the left side and the tiles down the right.
const CARDS: [Hot; 4] = [Hot::Instances, Hot::Mods, Hot::Wardrobe, Hot::Shaders];
const TILES: [(Hot, &str); 8] = [
    (Hot::Worlds, "Worlds"),
    (Hot::Servers, "Servers"),
    (Hot::Replays, "Replays"),
    (Hot::Shots, "Shots"),
    (Hot::Logs, "Logs"),
    (Hot::Boost, "Boost"),
    (Hot::VoltTools, "Volt+ Tools"),
    (Hot::PatchNotes, "Patch notes"),
];

fn card_text(hot: Hot, view: &HomeView) -> (&'static str, String) {
    match hot {
        Hot::Instances => (
            "WORLDSET",
            if view.profile == 0 {
                "Main profile".to_owned()
            } else {
                format!("Profile {}", view.profile)
            },
        ),
        Hot::Mods => ("MOD FORGE", "Built-in and added".to_owned()),
        Hot::Wardrobe => ("WARDROBE", "Skin and cape".to_owned()),
        _ => ("SHADER SKIES", "Light and water".to_owned()),
    }
}

/// Where the home screen left room for the player model, and what was tappable.
pub struct HomeLayout {
    pub avatar: [f32; 4],
    pub targets: Vec<Target>,
}

/// Draw the home screen over the world. The caller draws the player model into
/// [`HomeLayout::avatar`] afterwards.
pub fn home(ui: &mut Ui, w: f32, h: f32, t: f32, accent: u32, view: &HomeView) -> HomeLayout {
    let mut out = Vec::new();
    let m = 12.0;
    let portrait = w < 620.0;

    brand(ui, m, m, accent);
    let card_w = if portrait {
        (w - 190.0 - 2.0 * m).clamp(150.0, 230.0)
    } else {
        238.0
    };
    player_card(
        ui,
        [w - m - card_w, m, card_w, 52.0],
        view,
        accent,
        &mut out,
    );

    let hotbar_y = h - HOTBAR_H - 8.0;
    hotbar(ui, w, hotbar_y, Hot::Home, accent, &mut out);

    let play_w = if portrait {
        (w - 2.0 * m).min(360.0)
    } else {
        (w * 0.30).clamp(240.0, 340.0)
    };
    let play_h = 62.0;
    let top = m + 62.0;

    let (play_y, avatar_bottom) = if portrait {
        // Cards and tiles stack under the button.
        let tiles_h = 2.0 * 46.0 + 6.0;
        let cards_h = 2.0 * 48.0 + 6.0;
        let tiles_y = hotbar_y - 10.0 - tiles_h;
        let cards_y = tiles_y - 8.0 - cards_h;
        let half = (w - 2.0 * m - 6.0) / 2.0;
        for (i, hot) in CARDS.into_iter().enumerate() {
            let r = [
                m + (i % 2) as f32 * (half + 6.0),
                cards_y + (i / 2) as f32 * 54.0,
                half,
                48.0,
            ];
            let (title, sub) = card_text(hot, view);
            quest_card(ui, r, hot, title, &sub, accent);
            out.push((r, hot));
        }
        let quarter = (w - 2.0 * m - 18.0) / 4.0;
        for (i, (hot, label)) in TILES.into_iter().enumerate() {
            let r = [
                m + (i % 4) as f32 * (quarter + 6.0),
                tiles_y + (i / 4) as f32 * 52.0,
                quarter,
                46.0,
            ];
            tile(ui, r, hot, label);
            out.push((r, hot));
        }
        let play_y = cards_y - 24.0 - play_h;
        (play_y, play_y - 8.0)
    } else {
        let side = ((w - play_w) / 2.0 - m - 20.0).clamp(150.0, 236.0);
        let region = hotbar_y - 10.0 - top;
        let card_h = ((region - 3.0 * 8.0) / 4.0).clamp(36.0, 66.0);
        for (i, hot) in CARDS.into_iter().enumerate() {
            let r = [m, top + i as f32 * (card_h + 8.0), side, card_h];
            let (title, sub) = card_text(hot, view);
            quest_card(ui, r, hot, title, &sub, accent);
            out.push((r, hot));
        }
        let tile_w = ((side - 6.0) / 2.0).min(104.0);
        let tile_h = ((region - 3.0 * 6.0) / 4.0).clamp(32.0, 62.0);
        let grid_x = w - m - 2.0 * tile_w - 6.0;
        for (i, (hot, label)) in TILES.into_iter().enumerate() {
            let r = [
                grid_x + (i % 2) as f32 * (tile_w + 6.0),
                top + (i / 2) as f32 * (tile_h + 6.0),
                tile_w,
                tile_h,
            ];
            tile(ui, r, hot, label);
            out.push((r, hot));
        }
        let play_y = hotbar_y - 22.0 - play_h;
        (play_y, play_y - 8.0)
    };

    // The player stands on a block above the button.
    let platform_y = avatar_bottom - 30.0;
    platform(ui, w / 2.0, platform_y, accent);
    let avatar_top = top + 2.0;
    let avatar_w = (w * 0.30).clamp(150.0, 300.0);
    let avatar = [
        (w - avatar_w) / 2.0,
        avatar_top,
        avatar_w,
        (platform_y - avatar_top + 2.0).max(40.0),
    ];

    let play = [(w - play_w) / 2.0, play_y, play_w, play_h];
    play_button(ui, play, view, accent, t);
    if !matches!(view.play, PlayState::Installing(_)) {
        // First, so it wins any overlap.
        out.insert(0, (play, Hot::Play));
        let note = format!("Native build 26.3  •  {} played", view.played);
        centered(
            ui,
            Face::LauncherRegular,
            11.0,
            [play[0], play_y + play_h + 3.0, play_w, 15.0],
            rgb(MUTED),
            &note,
        );
    }

    if let Some(error) = view.error
        && !matches!(view.play, PlayState::Installing(_))
    {
        let width = (w * 0.62).max(260.0).min(w - 2.0 * m);
        let r = [(w - width) / 2.0, play_y - 52.0, width, 42.0];
        panel(ui, r);
        centered(ui, Face::LauncherRegular, 12.0, r, rgb(0xff8f9f), error);
    }

    HomeLayout {
        avatar,
        targets: out,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hud::{HudAtlas, HudBatch};

    fn view(play: PlayState) -> HomeView<'static> {
        HomeView {
            player: "Steve",
            account_kind: "Offline",
            profile: 0,
            played: "0 h",
            play,
            error: None,
        }
    }

    fn layout(size: [u32; 2], play: PlayState) -> (HomeLayout, f32, f32) {
        let atlas = HudAtlas::build(std::path::Path::new("/nonexistent/volt-test")).unwrap();
        let mut batch = HudBatch::new(size);
        let mut ui = Ui::mobile(&atlas, &mut batch, (0.0, 0.0));
        let (w, h) = (ui.w, ui.h);
        (home(&mut ui, w, h, 0.0, VIOLET, &view(play)), w, h)
    }

    /// Landscape phones, a tablet, a small screen and portrait.
    const SIZES: [[u32; 2]; 5] = [
        [2400, 1080],
        [1600, 720],
        [2560, 1600],
        [1280, 720],
        [1080, 2400],
    ];

    #[test]
    fn every_destination_is_on_screen_and_none_overlap() {
        let all = [
            Hot::Play,
            Hot::Account,
            Hot::Home,
            Hot::Instances,
            Hot::Mods,
            Hot::Wardrobe,
            Hot::Packs,
            Hot::Shaders,
            Hot::Controls,
            Hot::Mouse,
            Hot::Files,
            Hot::Settings,
            Hot::Worlds,
            Hot::Servers,
            Hot::Replays,
            Hot::Shots,
            Hot::Logs,
            Hot::Boost,
            Hot::VoltTools,
            Hot::PatchNotes,
        ];
        for size in SIZES {
            let (layout, w, h) = layout(size, PlayState::Ready);
            for hot in all {
                assert!(
                    layout.targets.iter().any(|(_, x)| *x == hot),
                    "{size:?} lacks {hot:?}"
                );
            }
            for (i, (a, ah)) in layout.targets.iter().enumerate() {
                assert!(
                    a[0] >= 0.0 && a[1] >= 0.0 && a[0] + a[2] <= w + 0.5 && a[1] + a[3] <= h + 0.5,
                    "{size:?} {ah:?} off screen: {a:?} in {w}x{h}"
                );
                for (b, bh) in &layout.targets[i + 1..] {
                    let overlap = a[0] < b[0] + b[2] - 0.5
                        && b[0] < a[0] + a[2] - 0.5
                        && a[1] < b[1] + b[3] - 0.5
                        && b[1] < a[1] + a[3] - 0.5;
                    assert!(!overlap, "{size:?} {ah:?} {a:?} overlaps {bh:?} {b:?}");
                }
            }
        }
    }

    #[test]
    fn play_cannot_be_tapped_while_installing() {
        let (layout, ..) = layout([2400, 1080], PlayState::Installing(0.4));
        assert!(layout.targets.iter().all(|(_, hot)| *hot != Hot::Play));
    }
}
