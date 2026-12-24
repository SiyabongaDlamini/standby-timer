use crate::theme::Rgba;
use objc2_app_kit::{NSBezierPath, NSLineCapStyle, NSLineJoinStyle};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use std::f64::consts::{FRAC_PI_2, TAU};

pub fn fill_rounded_rect(x: f64, y: f64, w: f64, h: f64, r: f64, color: Rgba) {
    let rect = CGRect::new(CGPoint::new(x, y), CGSize::new(w, h));
    let path = NSBezierPath::bezierPathWithRoundedRect_xRadius_yRadius(rect, r, r);
    color.set_fill();
    path.fill();
}

pub fn stroke_rounded_rect(x: f64, y: f64, w: f64, h: f64, r: f64, width: f64, color: Rgba) {
    let rect = CGRect::new(CGPoint::new(x, y), CGSize::new(w, h));
    let path = NSBezierPath::bezierPathWithRoundedRect_xRadius_yRadius(rect, r, r);
    path.setLineWidth(width);
    color.set_stroke();
    path.stroke();
}

pub fn fill_circle(cx: f64, cy: f64, radius: f64, color: Rgba) {
    let rect = CGRect::new(
        CGPoint::new(cx - radius, cy - radius),
        CGSize::new(radius * 2.0, radius * 2.0),
    );
    let path = NSBezierPath::bezierPathWithOvalInRect(rect);
    color.set_fill();
    path.fill();
}

pub fn stroke_circle(cx: f64, cy: f64, radius: f64, width: f64, color: Rgba) {
    let rect = CGRect::new(
        CGPoint::new(cx - radius, cy - radius),
        CGSize::new(radius * 2.0, radius * 2.0),
    );
    let path = NSBezierPath::bezierPathWithOvalInRect(rect);
    path.setLineWidth(width);
    color.set_stroke();
    path.stroke();
}

/// Draws a smooth circular progress arc starting at 12 o'clock and sweeping clockwise (in flipped view coords).
pub fn stroke_progress_arc(
    cx: f64,
    cy: f64,
    radius: f64,
    progress: f64,
    width: f64,
    color: Rgba,
) {
    let clamped = progress.clamp(0.0, 1.0);
    if clamped <= 0.001 {
        return;
    }
    let steps = ((clamped * 96.0).ceil() as usize).max(4);
    let start = -FRAC_PI_2;
    let span = clamped * TAU;

    let path = NSBezierPath::bezierPath();
    path.setLineWidth(width);
    path.setLineCapStyle(NSLineCapStyle::Round);
    path.setLineJoinStyle(NSLineJoinStyle::Round);

    for i in 0..=steps {
        let t = (i as f64) / (steps as f64);
        let a = start + t * span;
        let pt = CGPoint::new(cx + radius * a.cos(), cy + radius * a.sin());
        if i == 0 {
            path.moveToPoint(pt);
        } else {
            path.lineToPoint(pt);
        }
    }

    color.set_stroke();
    path.stroke();
}

pub fn draw_line(x1: f64, y1: f64, x2: f64, y2: f64, width: f64, color: Rgba) {
    let path = NSBezierPath::bezierPath();
    path.setLineWidth(width);
    path.setLineCapStyle(NSLineCapStyle::Round);
    path.moveToPoint(CGPoint::new(x1, y1));
    path.lineToPoint(CGPoint::new(x2, y2));
    color.set_stroke();
    path.stroke();
}

/// Pure vector Play triangle (Apple SF-style optical offset)
pub fn draw_play(cx: f64, cy: f64, size: f64, color: Rgba) {
    let r = size * 0.48;
    let ox = size * 0.07;
    let path = NSBezierPath::bezierPath();
    path.setLineJoinStyle(NSLineJoinStyle::Round);
    path.moveToPoint(CGPoint::new(cx - r * 0.72 + ox, cy - r));
    path.lineToPoint(CGPoint::new(cx + r * 0.95 + ox, cy));
    path.lineToPoint(CGPoint::new(cx - r * 0.72 + ox, cy + r));
    path.closePath();
    color.set_fill();
    path.fill();
}

/// Pure vector Pause icon (two rounded bars)
pub fn draw_pause(cx: f64, cy: f64, size: f64, color: Rgba) {
    let bw = (size * 0.26).max(2.0);
    let bh = size * 0.90;
    let gap = size * 0.16;
    fill_rounded_rect(cx - gap - bw, cy - bh * 0.5, bw, bh, bw * 0.45, color);
    fill_rounded_rect(cx + gap, cy - bh * 0.5, bw, bh, bw * 0.45, color);
}

/// Pure vector Stop icon (rounded square, matching Apple iOS StandBy alarm Stop)
pub fn draw_stop(cx: f64, cy: f64, size: f64, color: Rgba) {
    let side = size * 0.76;
    fill_rounded_rect(cx - side * 0.5, cy - side * 0.5, side, side, side * 0.22, color);
}

/// Pure vector Reset circular arrow (SF Symbols arrow.counterclockwise style)
#[allow(dead_code)]
pub fn draw_reset(cx: f64, cy: f64, size: f64, color: Rgba) {
    let r = size * 0.42;
    let lw = (size * 0.14).max(1.3);
    let path = NSBezierPath::bezierPath();
    path.setLineWidth(lw);
    path.setLineCapStyle(NSLineCapStyle::Round);
    let steps = 28;
    // Start near 10:30 o'clock and sweep clockwise ~290 degrees
    let start = -FRAC_PI_2 - 0.55;
    let end = start + TAU * 0.80;
    for i in 0..=steps {
        let a = start + (i as f64 / steps as f64) * (end - start);
        let pt = CGPoint::new(cx + r * a.cos(), cy + r * a.sin());
        if i == 0 {
            path.moveToPoint(pt);
        } else {
            path.lineToPoint(pt);
        }
    }
    color.set_stroke();
    path.stroke();

    // Crisp counter-clockwise arrowhead tangent to arc at `start`
    let ax = cx + r * start.cos();
    let ay = cy + r * start.sin();
    // Tangent pointing counter-clockwise at `start` is (sin(start), -cos(start))
    let tx = start.sin();
    let ty = -start.cos();
    let nx = start.cos();
    let ny = start.sin();
    let head_len = size * 0.28;
    // Two wings angled back along (-t +/- n)
    let w1x = ax + (-tx * 0.85 + nx * 0.65) * head_len;
    let w1y = ay + (-ty * 0.85 + ny * 0.65) * head_len;
    let w2x = ax + (-tx * 0.55 - nx * 0.90) * head_len;
    let w2y = ay + (-ty * 0.55 - ny * 0.90) * head_len;

    let head = NSBezierPath::bezierPath();
    head.setLineWidth(lw);
    head.setLineCapStyle(NSLineCapStyle::Round);
    head.setLineJoinStyle(NSLineJoinStyle::Round);
    head.moveToPoint(CGPoint::new(w1x, w1y));
    head.lineToPoint(CGPoint::new(ax, ay));
    head.lineToPoint(CGPoint::new(w2x, w2y));
    head.stroke();
}

/// Pure vector Crescent Moon (clean geometric Apple SF-style crescent)
pub fn draw_moon(cx: f64, cy: f64, size: f64, color: Rgba, filled: bool) {
    let r = size * 0.43;
    // Two intersecting circles of radius r and r_in = 0.85*r offset to top-right
    let dx = r * 0.48;
    let dy = -r * 0.28;
    let r_in = r * 0.84;

    // Exact circle-circle intersection points
    let d = (dx * dx + dy * dy).sqrt();
    let a = (r * r - r_in * r_in + d * d) / (2.0 * d);
    let h = (r * r - a * a).max(0.0).sqrt();
    let xm = cx + a * dx / d;
    let ym = cy + a * dy / d;
    let ix1 = xm + h * (-dy / d);
    let iy1 = ym + h * (dx / d);
    let ix2 = xm - h * (-dy / d);
    let iy2 = ym - h * (dx / d);

    let icx = cx + dx;
    let icy = cy + dy;

    let a_out_1 = (iy1 - cy).atan2(ix1 - cx);
    let mut a_out_2 = (iy2 - cy).atan2(ix2 - cx);
    // Sweep the long outer arc going counter-clockwise/clockwise away from (dx, dy)
    let mid_dir = (-dy).atan2(-dx);
    let norm = |mut ang: f64| {
        while ang < 0.0 { ang += TAU; }
        while ang >= TAU { ang -= TAU; }
        ang
    };
    let o1 = norm(a_out_1);
    let mut o2 = norm(a_out_2);
    let md = norm(mid_dir);
    let ccw_contains = if o2 >= o1 { md >= o1 && md <= o2 } else { md >= o1 || md <= o2 };
    if ccw_contains {
        if o2 < o1 { o2 += TAU; }
    } else {
        if o2 > o1 { o2 -= TAU; }
    }
    a_out_2 = o2;

    let path = NSBezierPath::bezierPath();
    path.setLineWidth((size * 0.13).max(1.2));
    path.setLineCapStyle(NSLineCapStyle::Round);
    path.setLineJoinStyle(NSLineJoinStyle::Round);

    let steps = 24;
    for i in 0..=steps {
        let ang = o1 + (i as f64 / steps as f64) * (a_out_2 - o1);
        let pt = CGPoint::new(cx + r * ang.cos(), cy + r * ang.sin());
        if i == 0 {
            path.moveToPoint(pt);
        } else {
            path.lineToPoint(pt);
        }
    }

    // Inner arc back from (ix2, iy2) to (ix1, iy1) along the shorter inner arc
    let i2 = norm((iy2 - icy).atan2(ix2 - icx));
    let mut i1 = norm((iy1 - icy).atan2(ix1 - icx));
    let mut diff = i1 - i2;
    if diff > std::f64::consts::PI {
        diff -= TAU;
    } else if diff < -std::f64::consts::PI {
        diff += TAU;
    }
    i1 = i2 + diff;
    for i in 1..=steps {
        let ang = i2 + (i as f64 / steps as f64) * (i1 - i2);
        path.lineToPoint(CGPoint::new(icx + r_in * ang.cos(), icy + r_in * ang.sin()));
    }
    path.closePath();

    if filled {
        color.set_fill();
        path.fill();
    } else {
        color.set_stroke();
        path.stroke();
    }
}

/// Pure vector Opacity icon (half-filled circle)
pub fn draw_opacity_icon(cx: f64, cy: f64, size: f64, color: Rgba) {
    let r = size * 0.42;
    stroke_circle(cx, cy, r, (size * 0.13).max(1.2), color);
    // Fill left semicircle
    let path = NSBezierPath::bezierPath();
    let steps = 16;
    for i in 0..=steps {
        let a = FRAC_PI_2 + (i as f64 / steps as f64) * std::f64::consts::PI;
        let pt = CGPoint::new(cx + r * a.cos(), cy + r * a.sin());
        if i == 0 {
            path.moveToPoint(pt);
        } else {
            path.lineToPoint(pt);
        }
    }
    path.closePath();
    color.set_fill();
    path.fill();
}

/// Pure vector Resize / Expand corners icon
pub fn draw_size_icon(cx: f64, cy: f64, size: f64, color: Rgba) {
    let d = size * 0.38;
    let arm = size * 0.28;
    let lw = (size * 0.13).max(1.2);
    let path = NSBezierPath::bezierPath();
    path.setLineWidth(lw);
    path.setLineCapStyle(NSLineCapStyle::Round);
    path.setLineJoinStyle(NSLineJoinStyle::Round);

    // Top-right corner
    path.moveToPoint(CGPoint::new(cx + d - arm, cy - d));
    path.lineToPoint(CGPoint::new(cx + d, cy - d));
    path.lineToPoint(CGPoint::new(cx + d, cy - d + arm));

    // Bottom-left corner
    path.moveToPoint(CGPoint::new(cx - d + arm, cy + d));
    path.lineToPoint(CGPoint::new(cx - d, cy + d));
    path.lineToPoint(CGPoint::new(cx - d, cy + d - arm));

    color.set_stroke();
    path.stroke();
}

/// Pure vector Speaker / Mute icon
pub fn draw_sound_icon(cx: f64, cy: f64, size: f64, color: Rgba, enabled: bool) {
    let s = size * 0.44;
    let path = NSBezierPath::bezierPath();
    path.setLineJoinStyle(NSLineJoinStyle::Round);
    path.moveToPoint(CGPoint::new(cx - s * 0.85, cy - s * 0.35));
    path.lineToPoint(CGPoint::new(cx - s * 0.35, cy - s * 0.35));
    path.lineToPoint(CGPoint::new(cx + s * 0.18, cy - s * 0.82));
    path.lineToPoint(CGPoint::new(cx + s * 0.18, cy + s * 0.82));
    path.lineToPoint(CGPoint::new(cx - s * 0.35, cy + s * 0.35));
    path.lineToPoint(CGPoint::new(cx - s * 0.85, cy + s * 0.35));
    path.closePath();
    color.set_fill();
    path.fill();

    let lw = (size * 0.12).max(1.1);
    if enabled {
        // Sound wave arc
        let wave = NSBezierPath::bezierPath();
        wave.setLineWidth(lw);
        wave.setLineCapStyle(NSLineCapStyle::Round);
        let r = s * 0.52;
        for i in 0..=10 {
            let a = -0.65 + (i as f64 / 10.0) * 1.30;
            let pt = CGPoint::new(cx + s * 0.32 + r * a.cos(), cy + r * a.sin());
            if i == 0 {
                wave.moveToPoint(pt);
            } else {
                wave.lineToPoint(pt);
            }
        }
        color.set_stroke();
        wave.stroke();
    } else {
        draw_line(cx + s * 0.40, cy - s * 0.36, cx + s * 0.92, cy + s * 0.36, lw, color);
        draw_line(cx + s * 0.92, cy - s * 0.36, cx + s * 0.40, cy + s * 0.36, lw, color);
    }
}

/// Pure vector Close 'x' icon
pub fn draw_close_icon(cx: f64, cy: f64, size: f64, color: Rgba) {
    let d = size * 0.32;
    let lw = (size * 0.14).max(1.25);
    draw_line(cx - d, cy - d, cx + d, cy + d, lw, color);
    draw_line(cx + d, cy - d, cx - d, cy + d, lw, color);
}
