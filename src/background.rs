use eframe::egui::{Color32, Painter, Rect, Shape, vec2};
use eframe::epaint::{Mesh, Vertex, WHITE_UV};

use crate::model::{Background, GradientStop};
use crate::theme::{BG, mix};

pub(crate) fn parse_hex_color(input: &str) -> Option<Color32> {
    let trimmed = input.trim().strip_prefix('#').unwrap_or(input.trim());
    let expanded;
    let hex = if trimmed.len() == 3 {
        expanded = trimmed.chars().flat_map(|c| [c, c]).collect::<String>();
        expanded.as_str()
    } else if trimmed.len() == 6 {
        trimmed
    } else {
        return None;
    };
    if !hex.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
    let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
    let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
    Some(Color32::from_rgb(r, g, b))
}

pub(crate) fn normalize_hex(input: &str) -> Option<String> {
    let color = parse_hex_color(input)?;
    Some(format!(
        "#{:02x}{:02x}{:02x}",
        color.r(),
        color.g(),
        color.b()
    ))
}

pub(crate) fn paint_background(painter: &Painter, rect: Rect, background: &Background) {
    match background {
        Background::Solid { color } => {
            let fill = parse_hex_color(color).unwrap_or(BG);
            painter.rect_filled(rect, 0.0, fill);
        }
        Background::Gradient { angle, stops } => {
            paint_gradient(painter, rect, *angle, stops);
        }
    }
}

fn paint_gradient(painter: &Painter, rect: Rect, angle: f32, stops: &[GradientStop]) {
    if stops.is_empty() {
        painter.rect_filled(rect, 0.0, BG);
        return;
    }
    let mut parsed: Vec<(f32, Color32)> = stops
        .iter()
        .filter_map(|stop| {
            parse_hex_color(&stop.color)
                .map(|color| (stop.position.clamp(0.0, 100.0) / 100.0, color))
        })
        .collect();
    parsed.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
    if parsed.is_empty() {
        painter.rect_filled(rect, 0.0, BG);
        return;
    }
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return;
    }
    let theta = angle.to_radians();
    let dir = vec2(theta.sin(), -theta.cos());
    let center = rect.center();
    let corners = [
        rect.left_top(),
        rect.right_top(),
        rect.right_bottom(),
        rect.left_bottom(),
    ];
    let mut min_s = f32::INFINITY;
    let mut max_s = f32::NEG_INFINITY;
    for corner in corners {
        let delta = corner - center;
        let s = delta.x * dir.x + delta.y * dir.y;
        min_s = min_s.min(s);
        max_s = max_s.max(s);
    }
    if max_s - min_s < 0.001 {
        painter.rect_filled(rect, 0.0, parsed[0].1);
        return;
    }
    let perp = vec2(-dir.y, dir.x);
    let reach = rect.width().hypot(rect.height());
    let bands = 32;
    let mut mesh = Mesh::default();
    for i in 0..bands {
        let t0 = i as f32 / bands as f32;
        let t1 = (i + 1) as f32 / bands as f32;
        let s0 = min_s + (max_s - min_s) * t0;
        let s1 = min_s + (max_s - min_s) * t1;
        let p0 = center + dir * s0;
        let p1 = center + dir * s1;
        let a0 = p0 - perp * reach;
        let b0 = p0 + perp * reach;
        let a1 = p1 - perp * reach;
        let b1 = p1 + perp * reach;
        let c0 = sample_stops(&parsed, t0);
        let c1 = sample_stops(&parsed, t1);
        let base = mesh.vertices.len() as u32;
        mesh.vertices.push(Vertex {
            pos: a0,
            uv: WHITE_UV,
            color: c0,
        });
        mesh.vertices.push(Vertex {
            pos: b0,
            uv: WHITE_UV,
            color: c0,
        });
        mesh.vertices.push(Vertex {
            pos: b1,
            uv: WHITE_UV,
            color: c1,
        });
        mesh.vertices.push(Vertex {
            pos: a1,
            uv: WHITE_UV,
            color: c1,
        });
        mesh.indices
            .extend([base, base + 1, base + 2, base, base + 2, base + 3]);
    }
    painter.with_clip_rect(rect).add(Shape::mesh(mesh));
}

fn sample_stops(stops: &[(f32, Color32)], t: f32) -> Color32 {
    if t <= stops[0].0 {
        return stops[0].1;
    }
    if let Some(&(_, color)) = stops.last() {
        if t >= stops[stops.len() - 1].0 {
            return color;
        }
    }
    for pair in stops.windows(2) {
        let (p0, c0) = pair[0];
        let (p1, c1) = pair[1];
        if t >= p0 && t <= p1 {
            let local = if (p1 - p0).abs() < f32::EPSILON {
                0.0
            } else {
                (t - p0) / (p1 - p0)
            };
            return mix(c0, c1, local);
        }
    }
    stops[stops.len() - 1].1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_normalizes_hex_colors() {
        assert_eq!(
            parse_hex_color("#ff0000"),
            Some(Color32::from_rgb(255, 0, 0))
        );
        assert_eq!(
            parse_hex_color("3b82f6"),
            Some(Color32::from_rgb(59, 130, 246))
        );
        assert_eq!(
            parse_hex_color("#abc"),
            Some(Color32::from_rgb(0xaa, 0xbb, 0xcc))
        );
        assert_eq!(normalize_hex("#ABC"), Some("#aabbcc".to_owned()));
        assert_eq!(parse_hex_color("invalid"), None);
        assert_eq!(parse_hex_color("#12345"), None);
    }

    #[test]
    fn formats_unix_dates() {
        assert_eq!(crate::data::format_unix_date(0), "");
        assert_eq!(crate::data::format_unix_date(1_767_225_600), "Jan 1, 2026");
    }
}
