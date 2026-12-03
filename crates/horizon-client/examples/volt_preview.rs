//! Render the VOLT launcher home screen to PNG on the host, with the same
//! drawing code the phone runs, through a small software rasterizer.
//! `cargo run -p horizon-client --no-default-features --example volt_preview -- OUTDIR`
//! The 3D player model is Android-only, so a flat block figure stands in.

use horizon_client::hud::{HudAtlas, HudBatch, HudVertex};
use horizon_client::ui_theme::{Ui, color::hex, reset_atlas};
use horizon_client::volt_world::{self as world, HomeView, PlayState, Scene};

fn raster(
    atlas: &[u8],
    aw: u32,
    ah: u32,
    tri: &[HudVertex],
    scale: f32,
    out: &mut [u8],
    w: u32,
    h: u32,
) {
    let p: Vec<[f32; 2]> = tri
        .iter()
        .map(|v| [v.pos[0] * scale, v.pos[1] * scale])
        .collect();
    let edge = |a: [f32; 2], b: [f32; 2], x: f32, y: f32| {
        (b[0] - a[0]) * (y - a[1]) - (b[1] - a[1]) * (x - a[0])
    };
    let area = edge(p[0], p[1], p[2][0], p[2][1]);
    if area == 0.0 {
        return;
    }
    let min_x = p
        .iter()
        .map(|v| v[0])
        .fold(f32::MAX, f32::min)
        .floor()
        .max(0.0) as u32;
    let max_x = p
        .iter()
        .map(|v| v[0])
        .fold(f32::MIN, f32::max)
        .ceil()
        .min(w as f32) as u32;
    let min_y = p
        .iter()
        .map(|v| v[1])
        .fold(f32::MAX, f32::min)
        .floor()
        .max(0.0) as u32;
    let max_y = p
        .iter()
        .map(|v| v[1])
        .fold(f32::MIN, f32::max)
        .ceil()
        .min(h as f32) as u32;
    let color = tri[0].color.to_le_bytes();
    for y in min_y..max_y {
        for x in min_x..max_x {
            let (cx, cy) = (x as f32 + 0.5, y as f32 + 0.5);
            let b = [
                edge(p[1], p[2], cx, cy) / area,
                edge(p[2], p[0], cx, cy) / area,
                edge(p[0], p[1], cx, cy) / area,
            ];
            if b.iter().any(|v| *v < -1e-4) {
                continue;
            }
            let u: f32 = (0..3).map(|i| b[i] * tri[i].uv[0]).sum();
            let v: f32 = (0..3).map(|i| b[i] * tri[i].uv[1]).sum();
            let tx = ((u * aw as f32) as u32).min(aw - 1);
            let ty = ((v * ah as f32) as u32).min(ah - 1);
            let t = &atlas[((ty * aw + tx) * 4) as usize..][..4];
            let alpha = t[3] as f32 / 255.0 * color[3] as f32 / 255.0;
            let d = &mut out[((y * w + x) * 4) as usize..][..4];
            for c in 0..3 {
                let src = t[c] as f32 * color[c] as f32 / 255.0;
                d[c] = (src * alpha + d[c] as f32 * (1.0 - alpha)).round() as u8;
            }
            d[3] = 255;
        }
    }
}

fn render(path: &str, size: [u32; 2], play: PlayState) {
    reset_atlas();
    let mut atlas =
        HudAtlas::build(std::path::Path::new("/nonexistent/volt-preview")).expect("atlas");
    let mut batch = HudBatch::new(size);
    let scale = batch.scale;
    {
        let mut ui = Ui::mobile(&atlas, &mut batch, (0.0, 0.0));
        let (w, h) = (ui.w, ui.h);
        world::draw_scene(
            &mut ui,
            w,
            h,
            3.0,
            Scene {
                night: true,
                gate: true,
                accent: world::VIOLET,
                shade: 0,
            },
        );
        ui.blocky = true;
        let view = HomeView {
            player: "Steve",
            account_kind: "Offline",
            profile: 0,
            played: "0 h",
            play,
            error: None,
        };
        let layout = world::home(&mut ui, w, h, 0.8, world::VIOLET, &view);
        // Stand-in for the Android 3D player model.
        let [x, y, aw, ah] = layout.avatar;
        let u = (ah / 34.0).min(7.0);
        let (cx, base) = (x + aw / 2.0, y + ah);
        for (dx, dy, bw, bh, c) in [
            (-4.0, 32.0, 8.0, 8.0, 0xb98a6a),
            (-4.0, 32.0, 8.0, 2.5, 0x3b2418),
            (-4.0, 24.0, 8.0, 12.0, 0x5b2fb0),
            (-8.0, 24.0, 4.0, 12.0, 0x4a2590),
            (4.0, 24.0, 4.0, 12.0, 0x4a2590),
            (-4.0, 12.0, 3.9, 12.0, 0x24304f),
            (0.1, 12.0, 3.9, 12.0, 0x1d2742),
        ] {
            ui.rounded(cx + dx * u, base - dy * u, bw * u, bh * u, 0.0, hex(c, 255));
        }
        ui.finish();
    }
    for patch in batch.patches.drain(..) {
        for row in 0..patch.height {
            let at = (((patch.y + row) * atlas.width + patch.x) * 4) as usize;
            let from = (row * patch.width * 4) as usize;
            let len = (patch.width * 4) as usize;
            atlas.pixels[at..at + len].copy_from_slice(&patch.rgba[from..from + len]);
        }
    }
    let [w, h] = size;
    let mut out = vec![0u8; (w * h * 4) as usize];
    for tri in batch.vertices.chunks_exact(3) {
        raster(
            &atlas.pixels,
            atlas.width,
            atlas.height,
            tri,
            scale,
            &mut out,
            w,
            h,
        );
    }
    let file = std::io::BufWriter::new(std::fs::File::create(path).expect("create png"));
    let mut encoder = png::Encoder::new(file, w, h);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder
        .write_header()
        .expect("png header")
        .write_image_data(&out)
        .expect("png data");
}

fn main() {
    let dir = std::env::args().nth(1).unwrap_or_else(|| ".".to_owned());
    render(
        &format!("{dir}/volt-home-landscape.png"),
        [2400, 1080],
        PlayState::Ready,
    );
    render(
        &format!("{dir}/volt-home-installing.png"),
        [1600, 720],
        PlayState::Installing(0.45),
    );
    render(
        &format!("{dir}/volt-home-portrait.png"),
        [1080, 2400],
        PlayState::Download,
    );
}
