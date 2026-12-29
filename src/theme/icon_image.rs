use eframe::egui::{self, Vec2};

/// Builds the window/taskbar icon procedurally, so no binary image is needed.
pub(crate) fn app_icon() -> egui::IconData {
    const SIZE: usize = 128;
    let rgba = render_app_icon_rgba(SIZE);
    egui::IconData {
        rgba,
        width: SIZE as u32,
        height: SIZE as u32,
    }
}

/// Renders the procedural app icon as PNG bytes (used for Linux desktop integration).
pub(crate) fn app_icon_png(size: u32) -> Result<Vec<u8>, String> {
    use image::ImageEncoder as _;
    let rgba = render_app_icon_rgba(size as usize);
    let mut png = Vec::new();
    let encoder = image::codecs::png::PngEncoder::new(&mut png);
    encoder
        .write_image(&rgba, size, size, image::ExtendedColorType::Rgba8)
        .map_err(|err| format!("Could not encode app icon: {err}"))?;
    Ok(png)
}

pub(crate) fn render_app_icon_rgba(size: usize) -> Vec<u8> {
    let scale = size as f32 / 128.0;
    let stroke = 7.5 * scale;
    let check = [
        Vec2::new(35.0 * scale, 65.0 * scale),
        Vec2::new(54.0 * scale, 84.0 * scale),
        Vec2::new(94.0 * scale, 42.0 * scale),
    ];
    let mut rgba = Vec::with_capacity(size * size * 4);

    for y in 0..size {
        for x in 0..size {
            let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
            let center = Vec2::splat(size as f32 * 0.5);
            let half = Vec2::splat(size as f32 * 0.44);
            let d_rect = rounded_box_sdf(p - center, half, 27.0 * scale);
            let coverage_rect = (0.6 * scale - d_rect).clamp(0.0, 1.0);

            if coverage_rect <= 0.0 {
                rgba.extend_from_slice(&[0, 0, 0, 0]);
                continue;
            }

            let t = (y as f32 / (size - 1) as f32).clamp(0.0, 1.0);
            let top = [0.95_f32, 0.50, 0.32];
            let bottom = [0.86_f32, 0.37, 0.22];
            let cream = [0.98_f32, 0.95, 0.90];

            let d_check = distance_to_polyline(p, &check) - stroke;
            let coverage_check = (0.6 * scale - d_check).clamp(0.0, 1.0);
            let rgb: Vec<f32> = (0..3)
                .map(|channel| {
                    let fill = top[channel] + (bottom[channel] - top[channel]) * t;
                    fill + (cream[channel] - fill) * coverage_check
                })
                .collect();

            for channel in rgb {
                rgba.push((channel.clamp(0.0, 1.0) * 255.0).round() as u8);
            }
            rgba.push((coverage_rect * 255.0).round() as u8);
        }
    }

    rgba
}

/// Signed distance to a rounded box centered at the origin.
pub(crate) fn rounded_box_sdf(p: Vec2, half: Vec2, radius: f32) -> f32 {
    let q = Vec2::new(p.x.abs() - half.x + radius, p.y.abs() - half.y + radius);
    let outside = Vec2::new(q.x.max(0.0), q.y.max(0.0)).length();
    outside + q.x.max(q.y).min(0.0) - radius
}

pub(crate) fn distance_to_polyline(p: Vec2, points: &[Vec2]) -> f32 {
    points
        .windows(2)
        .map(|pair| distance_to_segment(p, pair[0], pair[1]))
        .fold(f32::INFINITY, f32::min)
}

pub(crate) fn distance_to_segment(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_sq()).clamp(0.0, 1.0);
    (p - (a + ab * t)).length()
}
