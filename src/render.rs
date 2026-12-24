use crate::icons::*;
use crate::state::*;
use crate::theme::*;
use chrono::{Datelike, NaiveDate};
use objc2::AnyThread;
use objc2_app_kit::{NSBezierPath, NSGradient, NSGraphicsContext};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use std::f64::consts::{FRAC_PI_2, TAU};

pub fn render_standby(state: &mut AppState, width: f64, height: f64) {
    state.hit_targets.clear();

    let theme = Theme::resolve(
        state.config.night_mode,
        state.config.accent,
        state.config.opacity,
    );
    let scale = (height / 212.0).clamp(0.76, 1.32);
    let outer_r = (32.0 * scale).clamp(24.0, 38.0);

    // 1. Deep translucent OLED obsidian glass (clipped cleanly to the NSVisualEffectView mask)
    fill_rounded_rect(0.0, 0.0, width, height, outer_r, theme.glass_bg);

    // Whisper-subtle Apple edge hairline inside the squircle
    stroke_rounded_rect(
        0.5,
        0.5,
        width - 1.0,
        height - 1.0,
        outer_r - 0.5,
        0.75,
        theme.outer_border,
    );

    let now = state.now_parts();

    // 2. Render active Apple StandBy View
    match state.config.view_mode {
        ViewMode::Widgets => render_widgets_view(state, &now, &theme, width, height, scale),
        ViewMode::Clock => render_clock_view(state, &now, &theme, width, height, scale),
        ViewMode::Focus => render_standby_timer_view(state, &theme, width, height, scale),
    }

    // 3. Dynamic Island Live Activity pill (when timer/stopwatch runs while on Clock view)
    if state.config.view_mode == ViewMode::Clock
        && state.has_live_activity()
        && state.hover_alpha < 0.35
    {
        render_live_activity_pill(state, &theme, width, scale);
    }

    // 4. Hover-only minimalist Apple chrome bar (invisible when idle)
    if state.hover_alpha > 0.01 {
        render_hover_chrome(state, &theme, width, height, scale, state.hover_alpha);
    }
}

// ============================================================================
// VIEW 1: APPLE STANDBY DUAL WIDGET STACKS
// ============================================================================

fn render_widgets_view(
    state: &mut AppState,
    now: &TimeParts,
    theme: &Theme,
    width: f64,
    height: f64,
    scale: f64,
) {
    let pad = 16.0 * scale;
    let gap = 14.0 * scale;
    let card_w = (width - pad * 2.0 - gap) * 0.5;
    let card_h = height - pad * 2.0;
    let card_r = 24.0 * scale;

    let left_rect = Rect::new(pad, pad, card_w, card_h);
    let right_rect = Rect::new(pad + card_w + gap, pad, card_w, card_h);

    // Left Smart Stack: Analog dial sits directly on obsidian glass (exact real iOS StandBy);
    // Digital/World sit inside subtle dark Apple widget tile.
    match state.config.left_widget {
        LeftWidget::AnalogClock => {
            let cx = left_rect.x + left_rect.w * 0.5;
            let cy = left_rect.y + left_rect.h * 0.5;
            let radius = (left_rect.w.min(left_rect.h) * 0.485).max(38.0);
            draw_apple_analog_dial(now, theme, cx, cy, radius, scale, false);
        }
        LeftWidget::DigitalClock => {
            fill_rounded_rect(left_rect.x, left_rect.y, left_rect.w, left_rect.h, card_r, theme.card_bg);
            draw_digital_clock_widget(state, now, theme, left_rect, scale);
        }
        LeftWidget::WorldClock => {
            fill_rounded_rect(left_rect.x, left_rect.y, left_rect.w, left_rect.h, card_r, theme.card_bg);
            draw_world_clock_widget(now, theme, left_rect, scale);
        }
    }

    // Right Smart Stack: Clean Apple widget tile
    fill_rounded_rect(right_rect.x, right_rect.y, right_rect.w, right_rect.h, card_r, theme.card_bg);
    match state.config.right_widget {
        RightWidget::FocusTimer => draw_standby_timer_widget(state, theme, right_rect, scale),
        RightWidget::Stopwatch => draw_stopwatch_widget(state, theme, right_rect, scale),
        RightWidget::Calendar => draw_calendar_widget(now, theme, right_rect, scale),
    }

    // Subtle edge stack indicator dots (appear softly on hover, just like iOS Smart Stacks)
    if state.hover_alpha > 0.02 {
        let dot_alpha = state.hover_alpha * 0.85;
        draw_vertical_stack_dots(
            state,
            8.0 * scale,
            height * 0.5,
            LeftWidget::COUNT,
            state.config.left_widget.index(),
            theme,
            scale,
            dot_alpha,
            true,
        );
        draw_vertical_stack_dots(
            state,
            width - 8.0 * scale,
            height * 0.5,
            RightWidget::COUNT,
            state.config.right_widget.index(),
            theme,
            scale,
            dot_alpha,
            false,
        );
    }
}

fn draw_vertical_stack_dots(
    state: &mut AppState,
    cx: f64,
    cy: f64,
    count: usize,
    active: usize,
    theme: &Theme,
    scale: f64,
    alpha: f64,
    is_left: bool,
) {
    let spacing = 9.0 * scale;
    let total_h = (count.saturating_sub(1) as f64) * spacing;
    let start_y = cy - total_h * 0.5;
    for i in 0..count {
        let dy = start_y + (i as f64) * spacing;
        let is_active = i == active;
        let r = if is_active { 2.3 * scale } else { 1.7 * scale };
        let col = if is_active {
            theme.primary.with_alpha(alpha)
        } else {
            theme.tertiary.with_alpha(alpha * 0.75)
        };
        fill_circle(cx, dy, r, col);
        state.hit_targets.push(HitTarget {
            rect: Rect::new(cx - 7.0 * scale, dy - 4.5 * scale, 14.0 * scale, 9.0 * scale),
            action: if is_left {
                Action::SetLeftWidget(i)
            } else {
                Action::SetRightWidget(i)
            },
        });
    }
}

/// Iconic Apple iOS StandBy Analog Dial
fn draw_apple_analog_dial(
    now: &TimeParts,
    theme: &Theme,
    cx: f64,
    cy: f64,
    radius: f64,
    scale: f64,
    show_date_complication: bool,
) {
    let dial_bg = if theme.night_mode {
        Rgba::new(0.03, 0.006, 0.006, 0.92)
    } else {
        Rgba::new(0.035, 0.036, 0.040, 0.92)
    };
    fill_circle(cx, cy, radius, dial_bg);

    // 60 crisp ticks
    for i in 0..60 {
        let angle = (i as f64 / 60.0) * TAU - FRAC_PI_2;
        let is_hour = i % 5 == 0;
        let outer = radius - 3.5 * scale;
        let inner = outer - if is_hour { 5.8 * scale } else { 2.6 * scale };
        let col = if is_hour {
            theme.primary.with_alpha(0.86)
        } else {
            theme.tertiary.with_alpha(0.50)
        };
        let lw = if is_hour { 1.45 * scale } else { 0.85 * scale };
        draw_line(
            cx + inner * angle.cos(),
            cy + inner * angle.sin(),
            cx + outer * angle.cos(),
            cy + outer * angle.sin(),
            lw,
            col,
        );
    }

    // Crisp Apple SF Pro Rounded numerals (1..12)
    let num_font = apple_font((radius * 0.19).clamp(8.5, 16.0), Weight::Semibold, FontDesign::Rounded);
    let num_r = radius - 20.5 * scale;
    for h in 1..=12 {
        let angle = ((h % 12) as f64 / 12.0) * TAU - FRAC_PI_2;
        let nx = cx + num_r * angle.cos();
        let ny = cy + num_r * angle.sin();
        draw_text_centered_at(
            &h.to_string(),
            nx,
            ny,
            24.0 * scale,
            &num_font,
            theme.primary.with_alpha(0.94),
            0.0,
            None,
        );
    }

    // Optional Apple StandBy date complication inside the dial at 3 o'clock with crisp clearance from "3"
    if show_date_complication {
        let dx = cx + radius * 0.34;
        let dy = cy;
        let df = apple_font((radius * 0.125).clamp(8.5, 12.5), Weight::Bold, FontDesign::Rounded);
        draw_text_centered_at(
            &format!("{} {}", now.weekday_short, now.day),
            dx,
            dy,
            radius * 0.50,
            &df,
            theme.accent,
            0.2,
            None,
        );
    }

    // Smooth continuous hands
    let sec_exact = now.second as f64 + (now.millis as f64) / 1000.0;
    let min_exact = now.minute as f64 + sec_exact / 60.0;
    let hour_exact = (now.hour24 % 12) as f64 + min_exact / 60.0;

    let hour_a = (hour_exact / 12.0) * TAU - FRAC_PI_2;
    let min_a = (min_exact / 60.0) * TAU - FRAC_PI_2;
    let sec_a = (sec_exact / 60.0) * TAU - FRAC_PI_2;

    draw_line(
        cx,
        cy,
        cx + radius * 0.49 * hour_a.cos(),
        cy + radius * 0.49 * hour_a.sin(),
        3.4 * scale,
        theme.primary,
    );
    draw_line(
        cx,
        cy,
        cx + radius * 0.74 * min_a.cos(),
        cy + radius * 0.74 * min_a.sin(),
        2.3 * scale,
        theme.primary,
    );

    fill_circle(cx, cy, 3.4 * scale, theme.primary);

    // Iconic Apple orange/accent sweeping second hand
    let sec_col = if theme.night_mode {
        theme.accent
    } else {
        Rgba::new(1.0, 0.584, 0.0, 1.0) // Apple Watch / StandBy #FF9500
    };
    draw_line(
        cx - radius * 0.19 * sec_a.cos(),
        cy - radius * 0.19 * sec_a.sin(),
        cx + radius * 0.84 * sec_a.cos(),
        cy + radius * 0.84 * sec_a.sin(),
        1.25 * scale,
        sec_col,
    );
    fill_circle(cx, cy, 2.3 * scale, sec_col);
    fill_circle(cx, cy, 1.0 * scale, dial_bg);
}

fn draw_digital_clock_widget(
    state: &AppState,
    now: &TimeParts,
    theme: &Theme,
    rect: Rect,
    scale: f64,
) {
    let cx = rect.x + rect.w * 0.5;
    let day_font = apple_font(11.0 * scale, Weight::Semibold, FontDesign::Default);
    draw_text_centered_at(
        &format!("{}  {} {}", now.weekday_short, now.month_short, now.day),
        cx,
        rect.y + 34.0 * scale,
        rect.w - 20.0 * scale,
        &day_font,
        theme.accent,
        0.9,
        None,
    );

    let time_font = apple_font(52.0 * scale, Weight::Bold, FontDesign::Rounded);
    draw_text_centered_at(
        &format!("{}:{}", now.hour_str, now.minute_str),
        cx,
        rect.y + rect.h * 0.55,
        rect.w - 14.0 * scale,
        &time_font,
        theme.primary,
        -1.5,
        None,
    );

    if let Some(ap) = now.ampm {
        let ap_font = apple_font(11.5 * scale, Weight::Semibold, FontDesign::Default);
        draw_text_centered_at(
            ap,
            cx,
            rect.y + rect.h - 28.0 * scale,
            rect.w - 20.0 * scale,
            &ap_font,
            theme.secondary,
            0.8,
            None,
        );
    } else if !state.config.use_24h {
        // handled above
    }
}

fn draw_world_clock_widget(now: &TimeParts, theme: &Theme, rect: Rect, scale: f64) {
    let x = rect.x + 18.0 * scale;
    let w = rect.w - 36.0 * scale;

    let tag_font = apple_font(10.5 * scale, Weight::Semibold, FontDesign::Default);
    draw_text(
        "LOCAL",
        CGRect::new(CGPoint::new(x, rect.y + 20.0 * scale), CGSize::new(w, 16.0 * scale)),
        &tag_font,
        theme.accent,
        Align::Left,
        1.0,
        None,
    );

    let time_font = apple_font(36.0 * scale, Weight::Bold, FontDesign::Tabular);
    draw_text(
        &format!("{}:{}", now.hour_str, now.minute_str),
        CGRect::new(CGPoint::new(x, rect.y + 46.0 * scale), CGSize::new(w, 46.0 * scale)),
        &time_font,
        theme.primary,
        Align::Left,
        -0.8,
        None,
    );

    let sub_font = apple_font(12.0 * scale, Weight::Medium, FontDesign::Default);
    draw_text(
        &format!("{}  {} {}", now.weekday_short, now.month_short, now.day),
        CGRect::new(CGPoint::new(x, rect.y + 98.0 * scale), CGSize::new(w, 18.0 * scale)),
        &sub_font,
        theme.secondary,
        Align::Left,
        0.3,
        None,
    );

    let tz_font = apple_font(11.0 * scale, Weight::Medium, FontDesign::Tabular);
    draw_text(
        &now.tz_offset,
        CGRect::new(CGPoint::new(x, rect.y + rect.h - 32.0 * scale), CGSize::new(w, 18.0 * scale)),
        &tz_font,
        theme.tertiary.with_alpha(0.75),
        Align::Left,
        0.5,
        None,
    );
}

/// Compact Apple iOS StandBy Timer Widget (matching real StandBy Live Activity orange digits + circular Pause & X buttons)
fn draw_standby_timer_widget(state: &mut AppState, theme: &Theme, rect: Rect, scale: f64) {
    let pad = 16.0 * scale;
    let timer_col = if theme.night_mode {
        theme.accent
    } else if state.timer_finished {
        let pulse = 0.55 + 0.45 * state.finish_pulse_phase.sin();
        theme.danger_red.with_alpha(pulse)
    } else {
        theme.accent
    };

    // Subtle top label ("Timer" or "25 min")
    let mins = state.timer_total_ms / 60_000;
    let hdr = if state.timer_finished {
        "Timer Done".to_string()
    } else if state.timer_running {
        format!("{} min", mins)
    } else {
        format!("Timer · {} min", mins)
    };
    let hdr_font = apple_font(11.5 * scale, Weight::Medium, FontDesign::Default);
    draw_text(
        &hdr,
        CGRect::new(
            CGPoint::new(rect.x + pad, rect.y + 18.0 * scale),
            CGSize::new(rect.w - pad * 2.0, 18.0 * scale),
        ),
        &hdr_font,
        theme.secondary,
        Align::Left,
        0.0,
        None,
    );

    // Bold StandBy Orange countdown digits
    let time_text = state.format_timer();
    let fsize = if time_text.len() > 5 { 34.0 * scale } else { 44.0 * scale };
    let t_font = apple_font(fsize, Weight::Semibold, FontDesign::Tabular);
    draw_text(
        &time_text,
        CGRect::new(
            CGPoint::new(rect.x + pad - 1.0, rect.y + 42.0 * scale),
            CGSize::new(rect.w - pad * 2.0 + 4.0, 54.0 * scale),
        ),
        &t_font,
        timer_col,
        Align::Left,
        -1.0 * scale,
        None,
    );

    // Bottom row: iconic Apple circular Pause/Play button (with progress arc) + circular Cancel/Reset (X)
    let btn_r = 18.0 * scale;
    let btn_y = rect.y + rect.h - 32.0 * scale;

    // 1. Orange circular Pause/Play button with outer live progress ring
    let p_cx = rect.x + pad + btn_r;
    let p_rect = Rect::new(p_cx - btn_r, btn_y - btn_r, btn_r * 2.0, btn_r * 2.0);
    let p_hover = p_rect.contains(state.cursor_x, state.cursor_y);
    fill_circle(
        p_cx,
        btn_y,
        btn_r,
        timer_col.with_alpha(if p_hover { 0.34 } else { 0.22 }),
    );
    stroke_circle(p_cx, btn_y, btn_r - 1.2 * scale, 2.2 * scale, timer_col.with_alpha(0.20));
    stroke_progress_arc(p_cx, btn_y, btn_r - 1.2 * scale, state.timer_progress(), 2.2 * scale, timer_col);
    if state.timer_finished {
        draw_stop(p_cx, btn_y, 13.0 * scale, timer_col);
    } else if state.timer_running {
        draw_pause(p_cx, btn_y, 13.0 * scale, timer_col);
    } else {
        draw_play(p_cx, btn_y, 13.0 * scale, timer_col);
    }
    state.hit_targets.push(HitTarget {
        rect: p_rect,
        action: Action::TimerToggle,
    });

    // 2. Dark gray circular Cancel / Reset (X) button right next to Pause
    let x_cx = p_cx + btn_r * 2.0 + 10.0 * scale;
    let x_rect = Rect::new(x_cx - btn_r, btn_y - btn_r, btn_r * 2.0, btn_r * 2.0);
    fill_circle(
        x_cx,
        btn_y,
        btn_r,
        if x_rect.contains(state.cursor_x, state.cursor_y) {
            theme.pill_hover_bg
        } else {
            theme.pill_bg
        },
    );
    draw_close_icon(x_cx, btn_y, 13.0 * scale, theme.primary.with_alpha(0.88));
    state.hit_targets.push(HitTarget {
        rect: x_rect,
        action: Action::TimerReset,
    });

    // 3. Subtle +5m quick adjust circle only on hover (keeps idle widget 100% pure StandBy!)
    if state.hover_alpha > 0.05 {
        let plus_r = 13.0 * scale;
        let plus_cx = rect.x + rect.w - pad - plus_r;
        let plus_rect = Rect::new(plus_cx - plus_r, btn_y - plus_r, plus_r * 2.0, plus_r * 2.0);
        fill_circle(
            plus_cx,
            btn_y,
            plus_r,
            if plus_rect.contains(state.cursor_x, state.cursor_y) {
                theme.pill_hover_bg.with_alpha(0.24 * state.hover_alpha)
            } else {
                theme.pill_bg.with_alpha(0.14 * state.hover_alpha)
            },
        );
        let af = apple_font(9.5 * scale, Weight::Semibold, FontDesign::Tabular);
        draw_text_centered_at(
            "+5",
            plus_cx,
            btn_y,
            24.0 * scale,
            &af,
            theme.secondary.with_alpha(0.85 * state.hover_alpha),
            0.0,
            None,
        );
        state.hit_targets.push(HitTarget {
            rect: plus_rect,
            action: Action::TimerAdjust(300),
        });
    }
}

fn draw_stopwatch_widget(state: &mut AppState, theme: &Theme, rect: Rect, scale: f64) {
    let pad = 16.0 * scale;
    let hdr_font = apple_font(11.5 * scale, Weight::Medium, FontDesign::Default);
    draw_text(
        "Stopwatch",
        CGRect::new(
            CGPoint::new(rect.x + pad, rect.y + 18.0 * scale),
            CGSize::new(rect.w - pad * 2.0, 18.0 * scale),
        ),
        &hdr_font,
        theme.secondary,
        Align::Left,
        0.0,
        None,
    );

    let sw_text = state.format_stopwatch();
    let fsize = if sw_text.len() > 7 { 30.0 * scale } else { 36.0 * scale };
    let t_font = apple_font(fsize, Weight::Semibold, FontDesign::Tabular);
    draw_text(
        &sw_text,
        CGRect::new(
            CGPoint::new(rect.x + pad - 1.0, rect.y + 46.0 * scale),
            CGSize::new(rect.w - pad * 2.0 + 4.0, 48.0 * scale),
        ),
        &t_font,
        theme.primary,
        Align::Left,
        -0.8 * scale,
        None,
    );

    let btn_r = 18.0 * scale;
    let btn_y = rect.y + rect.h - 32.0 * scale;

    let p_cx = rect.x + pad + btn_r;
    let p_rect = Rect::new(p_cx - btn_r, btn_y - btn_r, btn_r * 2.0, btn_r * 2.0);
    let p_hover = p_rect.contains(state.cursor_x, state.cursor_y);
    fill_circle(
        p_cx,
        btn_y,
        btn_r,
        theme.accent.with_alpha(if p_hover { 0.34 } else { 0.22 }),
    );
    if state.stopwatch_running {
        draw_pause(p_cx, btn_y, 13.0 * scale, theme.accent);
    } else {
        draw_play(p_cx, btn_y, 13.0 * scale, theme.accent);
    }
    state.hit_targets.push(HitTarget {
        rect: p_rect,
        action: Action::StopwatchToggle,
    });

    let x_cx = p_cx + btn_r * 2.0 + 10.0 * scale;
    let x_rect = Rect::new(x_cx - btn_r, btn_y - btn_r, btn_r * 2.0, btn_r * 2.0);
    fill_circle(
        x_cx,
        btn_y,
        btn_r,
        if x_rect.contains(state.cursor_x, state.cursor_y) {
            theme.pill_hover_bg
        } else {
            theme.pill_bg
        },
    );
    draw_close_icon(x_cx, btn_y, 13.0 * scale, theme.primary.with_alpha(0.88));
    state.hit_targets.push(HitTarget {
        rect: x_rect,
        action: Action::StopwatchReset,
    });
}

fn draw_calendar_widget(now: &TimeParts, theme: &Theme, rect: Rect, scale: f64) {
    let px = rect.x + 15.0 * scale;
    let py = rect.y + 15.0 * scale;
    let inner_w = rect.w - 30.0 * scale;

    let hdr_font = apple_font(9.5 * scale, Weight::Bold, FontDesign::Default);
    draw_text(
        &format!("{} {}", now.month_upper, now.year),
        CGRect::new(CGPoint::new(px, py), CGSize::new(inner_w, 15.0 * scale)),
        &hdr_font,
        if theme.night_mode { theme.accent } else { theme.danger_red },
        Align::Left,
        0.8,
        None,
    );

    let days_hdr = ["S", "M", "T", "W", "T", "F", "S"];
    let col_w = inner_w / 7.0;
    let dow_y = py + 19.0 * scale;
    let dow_font = apple_font(8.5 * scale, Weight::Semibold, FontDesign::Default);
    for (i, d) in days_hdr.iter().enumerate() {
        draw_text_centered_at(
            d,
            px + col_w * (i as f64 + 0.5),
            dow_y + 5.0 * scale,
            col_w,
            &dow_font,
            theme.tertiary.with_alpha(0.72),
            0.0,
            None,
        );
    }

    let first_of_month = NaiveDate::from_ymd_opt(now.year, now.month, 1).unwrap();
    let start_col = first_of_month.weekday().num_days_from_sunday() as usize;
    let next_month_first = if now.month == 12 {
        NaiveDate::from_ymd_opt(now.year + 1, 1, 1).unwrap()
    } else {
        NaiveDate::from_ymd_opt(now.year, now.month + 1, 1).unwrap()
    };
    let days_in_month = (next_month_first - first_of_month).num_days() as u32;

    let grid_top = dow_y + 16.0 * scale;
    let rows = ((start_col as u32 + days_in_month + 6) / 7).max(5) as f64;
    let row_h = ((rect.y + rect.h - 12.0 * scale - grid_top) / rows).clamp(15.0 * scale, 22.0 * scale);
    let cell_font = apple_font(10.0 * scale, Weight::Medium, FontDesign::Tabular);
    let today_font = apple_font(10.0 * scale, Weight::Bold, FontDesign::Tabular);

    for day in 1..=days_in_month {
        let idx = start_col + (day - 1) as usize;
        let col = idx % 7;
        let row = idx / 7;
        let cx = px + col_w * (col as f64 + 0.5);
        let cy = grid_top + row_h * (row as f64 + 0.5);

        if day == now.day {
            let pill_r = (row_h * 0.44).min(col_w * 0.46);
            fill_circle(
                cx,
                cy,
                pill_r,
                if theme.night_mode { theme.accent } else { theme.danger_red },
            );
            draw_text_centered_at(
                &day.to_string(),
                cx,
                cy,
                col_w,
                &today_font,
                Rgba::new(0.05, 0.05, 0.06, 1.0),
                0.0,
                None,
            );
        } else {
            draw_text_centered_at(
                &day.to_string(),
                cx,
                cy,
                col_w,
                &cell_font,
                theme.primary.with_alpha(0.84),
                0.0,
                None,
            );
        }
    }
}

// ============================================================================
// VIEW 2: ALL 5 REAL APPLE iOS STANDBY CLOCK FACES
// ============================================================================

fn render_clock_view(
    state: &mut AppState,
    now: &TimeParts,
    theme: &Theme,
    width: f64,
    height: f64,
    scale: f64,
) {
    match state.config.clock_face {
        ClockFace::Digital => {
            // Exact Apple iOS StandBy Digital: huge bold SF Pro Rounded numerals + crisp top-right date
            let time_str = format!("{}:{}", now.hour_str, now.minute_str);
            let t_font = apple_font(118.0 * scale, Weight::Bold, FontDesign::Rounded);
            draw_text_centered_at(
                &time_str,
                width * 0.5,
                height * 0.54,
                width - 28.0 * scale,
                &t_font,
                theme.primary,
                -3.0 * scale,
                None,
            );

            // Real Apple StandBy top-right corner date ("THU 24")
            if state.hover_alpha < 0.35 {
                let d_font = apple_font(12.5 * scale, Weight::Bold, FontDesign::Rounded);
                draw_text(
                    &format!("{} {}", now.weekday_short, now.day),
                    CGRect::new(
                        CGPoint::new(width - 110.0 * scale, 16.0 * scale),
                        CGSize::new(88.0 * scale, 18.0 * scale),
                    ),
                    &d_font,
                    theme.accent.with_alpha(1.0 - state.hover_alpha * 2.8),
                    Align::Right,
                    0.8,
                    None,
                );
            }
        }
        ClockFace::Float => {
            // Exact Apple iOS StandBy Float: oversized bubbly heavy SF Pro Rounded numerals filling the canvas
            let time_str = format!("{}:{}", now.hour_str, now.minute_str);
            let font = apple_font(132.0 * scale, Weight::Black, FontDesign::Rounded);
            let col = theme.accent;
            draw_text_centered_at(
                &time_str,
                width * 0.5,
                height * 0.52,
                width - 12.0 * scale,
                &font,
                col,
                -5.0 * scale,
                Some((col.with_alpha(0.18), 14.0 * scale)),
            );
        }
        ClockFace::Analog => {
            // Exact Apple iOS StandBy Analog: full-height centered watch dial with date complication at 3 o'clock
            let dial_r = height * 0.435;
            draw_apple_analog_dial(now, theme, width * 0.5, height * 0.5, dial_r, scale, true);
        }
        ClockFace::Solar => {
            // Exact Apple iOS StandBy Solar: smooth radial ambient solar glow + sleek luminous numerals
            let outer_r = (32.0 * scale).clamp(24.0, 38.0);
            let full_rect = CGRect::new(CGPoint::new(0.0, 0.0), CGSize::new(width, height));
            let glow_col = if theme.night_mode {
                Rgba::new(1.0, 0.12, 0.08, 0.24)
            } else {
                theme.accent.with_alpha(0.20)
            };
            if let Some(grad) = NSGradient::initWithStartingColor_endingColor(
                NSGradient::alloc(),
                &glow_col.to_ns_color(),
                &Rgba::new(0.0, 0.0, 0.0, 0.0).to_ns_color(),
            ) {
                let clip = NSBezierPath::bezierPathWithRoundedRect_xRadius_yRadius(
                    full_rect,
                    outer_r,
                    outer_r,
                );
                if let Some(ctx) = NSGraphicsContext::currentContext() {
                    ctx.saveGraphicsState();
                    clip.addClip();
                    grad.drawInRect_relativeCenterPosition(full_rect, CGPoint::new(0.0, 0.08));
                    ctx.restoreGraphicsState();
                }
            }

            let time_str = format!("{}:{}", now.hour_str, now.minute_str);
            let font = apple_font(112.0 * scale, Weight::Semibold, FontDesign::Default);
            let text_col = if theme.night_mode {
                theme.accent
            } else {
                theme.primary
            };
            draw_text_centered_at(
                &time_str,
                width * 0.5,
                height * 0.52,
                width - 24.0 * scale,
                &font,
                text_col,
                1.2 * scale,
                Some((theme.accent.with_alpha(0.45), 18.0 * scale)),
            );

            if state.hover_alpha < 0.35 {
                let d_font = apple_font(11.5 * scale, Weight::Semibold, FontDesign::Default);
                draw_text(
                    &format!("{} {}", now.weekday_short, now.day),
                    CGRect::new(
                        CGPoint::new(width - 110.0 * scale, 16.0 * scale),
                        CGSize::new(88.0 * scale, 18.0 * scale),
                    ),
                    &d_font,
                    theme.secondary.with_alpha(1.0 - state.hover_alpha * 2.8),
                    Align::Right,
                    1.0,
                    None,
                );
            }
        }
        ClockFace::World => {
            // Exact Apple iOS StandBy World Clock: dotted world map + glowing local pin + sleek time
            draw_world_map_dots(width, height, scale, now.utc_offset_hours, theme);

            let time_str = format!("{}:{}", now.hour_str, now.minute_str);
            let t_font = apple_font(54.0 * scale, Weight::Bold, FontDesign::Rounded);
            draw_text(
                &time_str,
                CGRect::new(
                    CGPoint::new(24.0 * scale, height - 74.0 * scale),
                    CGSize::new(210.0 * scale, 60.0 * scale),
                ),
                &t_font,
                theme.primary,
                Align::Left,
                -1.2 * scale,
                None,
            );

            let tz_font = apple_font(11.5 * scale, Weight::Semibold, FontDesign::Default);
            draw_text(
                &format!("LOCAL  {}", now.tz_offset),
                CGRect::new(
                    CGPoint::new(26.0 * scale, height - 92.0 * scale),
                    CGSize::new(190.0 * scale, 18.0 * scale),
                ),
                &tz_font,
                theme.accent,
                Align::Left,
                0.9,
                None,
            );
        }
    }

    // Subtle right-edge face selector dots (only softly visible on hover to stay 100% clean)
    if state.hover_alpha > 0.02 {
        let dot_alpha = state.hover_alpha * 0.88;
        let spacing = 9.0 * scale;
        let total_h = (ClockFace::COUNT - 1) as f64 * spacing;
        let start_y = height * 0.5 - total_h * 0.5;
        let cx = width - 13.0 * scale;
        for i in 0..ClockFace::COUNT {
            let dy = start_y + (i as f64) * spacing;
            let active = i == state.config.clock_face.index();
            fill_circle(
                cx,
                dy,
                if active { 2.4 * scale } else { 1.7 * scale },
                if active {
                    theme.primary.with_alpha(dot_alpha)
                } else {
                    theme.tertiary.with_alpha(dot_alpha * 0.7)
                },
            );
            state.hit_targets.push(HitTarget {
                rect: Rect::new(cx - 8.0 * scale, dy - 4.5 * scale, 16.0 * scale, 9.0 * scale),
                action: Action::SetClockFace(i),
            });
        }
    }
}

/// Stylised Apple StandBy dot-matrix world map silhouette
fn draw_world_map_dots(w: f64, h: f64, scale: f64, utc_offset_hours: f64, theme: &Theme) {
    // 32x14 compact world continent bitmap (1 = land dot)
    const MAP: [&str; 14] = [
        "....######......###.....########",
        "..##########...#####..##########",
        "...########...##################",
        "....######....#################.",
        ".....####.....################..",
        "......###.....##############....",
        ".......##......#####..#####.....",
        "........####....#####...##......",
        "........#####...#####....##.....",
        ".........####....###......###...",
        ".........###.....###......####..",
        "..........##......#.......####..",
        "..........#................##...",
        "................................",
    ];
    let rows = MAP.len();
    let cols = 32usize;
    let margin_x = 22.0 * scale;
    let margin_y = 20.0 * scale;
    let map_w = w - margin_x * 2.0;
    let map_h = h - margin_y * 2.0;
    let step_x = map_w / (cols as f64 - 1.0);
    let step_y = map_h / (rows as f64 - 1.0);
    let dot_r = 1.65 * scale;

    let dot_col = if theme.night_mode {
        theme.accent.with_alpha(0.24)
    } else {
        Rgba::new(0.45, 0.56, 0.72, 0.28)
    };

    for (r, line) in MAP.iter().enumerate() {
        for (c, ch) in line.bytes().enumerate() {
            if ch == b'#' {
                let x = margin_x + c as f64 * step_x;
                let y = margin_y + r as f64 * step_y;
                fill_circle(x, y, dot_r, dot_col);
            }
        }
    }

    // Glowing local longitude pin computed from laptop's real UTC offset (-12..+12 -> 0..1)
    let lon_norm = ((utc_offset_hours + 12.0) / 24.0).clamp(0.06, 0.94);
    let pin_x = margin_x + lon_norm * map_w;
    let pin_y = margin_y + map_h * 0.52;
    fill_circle(pin_x, pin_y, 8.5 * scale, theme.accent.with_alpha(0.22));
    fill_circle(pin_x, pin_y, 3.6 * scale, theme.accent);
}

// ============================================================================
// VIEW 3: EXACT APPLE iOS STANDBY TIMER LIVE ACTIVITY
// ============================================================================

fn render_standby_timer_view(
    state: &mut AppState,
    theme: &Theme,
    width: f64,
    height: f64,
    scale: f64,
) {
    let is_timer = state.config.focus_submode == FocusSubmode::Timer;
    let running = if is_timer {
        state.timer_running
    } else {
        state.stopwatch_running
    };

    // Authentic Apple StandBy orange (or red in Night Mode / finished pulse)
    let timer_col = if theme.night_mode {
        theme.accent
    } else if is_timer && state.timer_finished {
        let pulse = 0.55 + 0.45 * state.finish_pulse_phase.sin();
        theme.danger_red.with_alpha(pulse)
    } else {
        theme.accent
    };

    let pad_x = 24.0 * scale;

    // ------------------------------------------------------------------------
    // RIGHT-DOMINANT HUGE APPLE STANDBY DIGITS (1-to-1 with real iOS StandBy Timer)
    // ------------------------------------------------------------------------
    let readout = if is_timer {
        state.format_timer()
    } else {
        state.format_stopwatch()
    };

    // Subtle right-aligned label above digits ("Timer" / "25 min" / "Stopwatch")
    let label_text = if is_timer {
        if state.timer_finished {
            "Timer Done".to_string()
        } else {
            let mins = state.timer_total_ms / 60_000;
            if running {
                format!("{} min Timer", mins)
            } else {
                format!("Paused · {} min", mins)
            }
        }
    } else if running {
        "Stopwatch".to_string()
    } else {
        "Stopwatch · Paused".to_string()
    };

    let lbl_font = apple_font(13.0 * scale, Weight::Medium, FontDesign::Default);
    draw_text(
        &label_text,
        CGRect::new(
            CGPoint::new(width * 0.36, height * 0.20),
            CGSize::new(width * 0.64 - pad_x, 20.0 * scale),
        ),
        &lbl_font,
        timer_col.with_alpha(0.78),
        Align::Right,
        0.2,
        None,
    );

    // Massive Apple StandBy countdown digits aligned cleanly on the right
    let dig_size = if readout.len() > 6 {
        58.0 * scale
    } else if readout.len() > 5 {
        66.0 * scale
    } else {
        84.0 * scale
    };
    let dig_font = apple_font(dig_size, Weight::Regular, FontDesign::Tabular);
    let dig_y = height * 0.54 - dig_size * 0.58;
    draw_text(
        &readout,
        CGRect::new(
            CGPoint::new(width * 0.30, dig_y),
            CGSize::new(width * 0.70 - pad_x, dig_size * 1.25),
        ),
        &dig_font,
        timer_col,
        Align::Right,
        -2.0 * scale,
        None,
    );

    // ------------------------------------------------------------------------
    // LEFT ICONIC APPLE CIRCULAR BUTTONS: [ (||) Orange Pause/Play ] [ (X) Gray Cancel ]
    // ------------------------------------------------------------------------
    let btn_r = 25.0 * scale;
    let btn_cy = height * 0.56;
    let pause_cx = pad_x + btn_r;
    let cancel_cx = pause_cx + btn_r * 2.0 + 12.0 * scale;

    // 1. Orange Circular Pause / Play button with subtle progress ring around its edge
    let pause_rect = Rect::new(
        pause_cx - btn_r,
        btn_cy - btn_r,
        btn_r * 2.0,
        btn_r * 2.0,
    );
    let pause_hover = pause_rect.contains(state.cursor_x, state.cursor_y);
    fill_circle(
        pause_cx,
        btn_cy,
        btn_r,
        timer_col.with_alpha(if pause_hover { 0.34 } else { 0.22 }),
    );
    let prog = if is_timer {
        state.timer_progress()
    } else {
        ((state.stopwatch_elapsed_ms % 60_000) as f64) / 60_000.0
    };
    stroke_circle(pause_cx, btn_cy, btn_r - 1.5 * scale, 2.8 * scale, timer_col.with_alpha(0.18));
    if prog > 0.002 {
        stroke_progress_arc(pause_cx, btn_cy, btn_r - 1.5 * scale, prog, 2.8 * scale, timer_col);
    }
    if is_timer && state.timer_finished {
        draw_stop(pause_cx, btn_cy, 17.0 * scale, timer_col);
    } else if running {
        draw_pause(pause_cx, btn_cy, 17.0 * scale, timer_col);
    } else {
        draw_play(pause_cx, btn_cy, 17.0 * scale, timer_col);
    }
    state.hit_targets.push(HitTarget {
        rect: pause_rect,
        action: if is_timer {
            Action::TimerToggle
        } else {
            Action::StopwatchToggle
        },
    });

    // 2. Dark Gray Circular Cancel / Reset (X) button right beside Pause
    let cancel_rect = Rect::new(
        cancel_cx - btn_r,
        btn_cy - btn_r,
        btn_r * 2.0,
        btn_r * 2.0,
    );
    let cancel_hover = cancel_rect.contains(state.cursor_x, state.cursor_y);
    fill_circle(
        cancel_cx,
        btn_cy,
        btn_r,
        if cancel_hover {
            theme.pill_hover_bg
        } else {
            theme.pill_bg
        },
    );
    draw_close_icon(cancel_cx, btn_cy, 16.5 * scale, theme.primary.with_alpha(0.90));
    state.hit_targets.push(HitTarget {
        rect: cancel_rect,
        action: if is_timer {
            Action::TimerReset
        } else {
            Action::StopwatchReset
        },
    });

    // ------------------------------------------------------------------------
    // HOVER-ONLY PRESETS & MODE CONTROLS (completely hidden when idle!)
    // ------------------------------------------------------------------------
    if state.hover_alpha > 0.02 {
        let a = state.hover_alpha;
        let chip_y = height - 34.0 * scale;
        let chip_h = 20.0 * scale;
        let c_font = apple_font(9.5 * scale, Weight::Semibold, FontDesign::Tabular);

        // Bottom-left: Today's accumulated total + Timer/Stopwatch switch
        let mode_w = 64.0 * scale;
        let mode_rect = Rect::new(pad_x, chip_y, mode_w, chip_h);
        fill_rounded_rect(
            pad_x,
            chip_y,
            mode_w,
            chip_h,
            chip_h * 0.5,
            if mode_rect.contains(state.cursor_x, state.cursor_y) {
                theme.pill_hover_bg.with_alpha(0.24 * a)
            } else {
                theme.pill_bg.with_alpha(0.14 * a)
            },
        );
        draw_text_centered_at(
            if is_timer { "Stopwatch" } else { "Timer" },
            pad_x + mode_w * 0.5,
            chip_y + chip_h * 0.5,
            mode_w,
            &c_font,
            theme.primary.with_alpha(0.82 * a),
            0.0,
            None,
        );
        state.hit_targets.push(HitTarget {
            rect: mode_rect,
            action: Action::SetFocusSubmode(if is_timer {
                FocusSubmode::Stopwatch
            } else {
                FocusSubmode::Timer
            }),
        });

        let tot_font = apple_font(9.5 * scale, Weight::Medium, FontDesign::Tabular);
        draw_text(
            &format!("Today {}", state.format_focused_today()),
            CGRect::new(
                CGPoint::new(pad_x + mode_w + 10.0 * scale, chip_y + 3.0 * scale),
                CGSize::new(96.0 * scale, 16.0 * scale),
            ),
            &tot_font,
            theme.secondary.with_alpha(0.75 * a),
            Align::Left,
            0.2,
            None,
        );

        // Bottom-right: Quick presets (15m, 25m, 45m, 60m) in Timer mode
        if is_timer {
            let presets: [u64; 4] = [15, 25, 45, 60];
            let pw = 35.0 * scale;
            let pgap = 5.0 * scale;
            let total_pw = presets.len() as f64 * pw + (presets.len() - 1) as f64 * pgap;
            let start_x = width - pad_x - total_pw;

            for (i, mins) in presets.iter().enumerate() {
                let px = start_x + i as f64 * (pw + pgap);
                let prect = Rect::new(px, chip_y, pw, chip_h);
                let selected = state.timer_total_ms == mins * 60 * 1000;
                let hovered = prect.contains(state.cursor_x, state.cursor_y);
                let bg = if selected {
                    timer_col.with_alpha(0.24 * a)
                } else if hovered {
                    theme.pill_hover_bg.with_alpha(0.24 * a)
                } else {
                    theme.pill_bg.with_alpha(0.14 * a)
                };
                fill_rounded_rect(px, chip_y, pw, chip_h, chip_h * 0.5, bg);
                draw_text_centered_at(
                    &format!("{}m", mins),
                    px + pw * 0.5,
                    chip_y + chip_h * 0.5,
                    pw,
                    &c_font,
                    if selected {
                        timer_col.with_alpha(a)
                    } else {
                        theme.secondary.with_alpha(0.85 * a)
                    },
                    0.0,
                    None,
                );
                state.hit_targets.push(HitTarget {
                    rect: prect,
                    action: Action::TimerPreset(*mins),
                });
            }
        }
    }
}

// ============================================================================
// DYNAMIC ISLAND LIVE ACTIVITY PILL & HOVER CHROME
// ============================================================================

fn render_live_activity_pill(state: &mut AppState, theme: &Theme, width: f64, scale: f64) {
    let pw = 74.0 * scale;
    let ph = 22.0 * scale;
    let px = (width - pw) * 0.5;
    let py = 11.0 * scale;

    let accent = if state.timer_finished && !theme.night_mode {
        let pulse = 0.55 + 0.45 * state.finish_pulse_phase.sin();
        theme.danger_red.with_alpha(pulse)
    } else {
        theme.accent
    };

    fill_rounded_rect(px, py, pw, ph, ph * 0.5, Rgba::new(0.0, 0.0, 0.0, 0.85));
    stroke_rounded_rect(px, py, pw, ph, ph * 0.5, 0.75, accent.with_alpha(0.48));

    let ring_r = 5.8 * scale;
    let rcx = px + 14.0 * scale;
    let rcy = py + ph * 0.5;
    stroke_circle(rcx, rcy, ring_r, 1.8 * scale, theme.ring_track);
    stroke_progress_arc(rcx, rcy, ring_r, state.live_activity_progress(), 1.8 * scale, accent);

    let font = apple_font(11.0 * scale, Weight::Semibold, FontDesign::Tabular);
    let label = if state.timer_finished {
        "STOP".to_string()
    } else {
        state.live_activity_text()
    };
    draw_text_centered_at(
        &label,
        px + 46.0 * scale,
        rcy,
        46.0 * scale,
        &font,
        accent,
        0.2,
        None,
    );

    state.hit_targets.push(HitTarget {
        rect: Rect::new(px, py, pw, ph),
        action: if state.timer_finished {
            Action::TimerReset
        } else {
            Action::JumpToFocus
        },
    });
}

fn render_hover_chrome(
    state: &mut AppState,
    theme: &Theme,
    width: f64,
    height: f64,
    scale: f64,
    alpha: f64,
) {
    let bar_h = 22.0 * scale;
    let bar_y = 7.0 * scale;
    let side_pad = 14.0 * scale;

    // Left capsule: StandBy View Switcher (Widgets | Clock | Timer)
    let views = [
        (ViewMode::Widgets, "Widgets"),
        (ViewMode::Clock, "Clock"),
        (ViewMode::Focus, "Timer"),
    ];
    let item_w = 50.0 * scale;
    let left_w = item_w * 3.0 + 4.0;
    fill_rounded_rect(
        side_pad,
        bar_y,
        left_w,
        bar_h,
        bar_h * 0.5,
        Rgba::new(0.04, 0.04, 0.05, 0.88 * alpha),
    );
    stroke_rounded_rect(
        side_pad,
        bar_y,
        left_w,
        bar_h,
        bar_h * 0.5,
        0.75,
        theme.outer_border.with_alpha(0.18 * alpha),
    );

    let tab_font = apple_font(9.5 * scale, Weight::Semibold, FontDesign::Default);
    for (i, (mode, label)) in views.iter().enumerate() {
        let tx = side_pad + 2.0 + (i as f64) * item_w;
        let rect = Rect::new(tx, bar_y, item_w, bar_h);
        let active = state.config.view_mode == *mode;
        let hovered = rect.contains(state.cursor_x, state.cursor_y);
        if active {
            fill_rounded_rect(
                tx + 1.0,
                bar_y + 2.0,
                item_w - 2.0,
                bar_h - 4.0,
                (bar_h - 4.0) * 0.5,
                theme.accent_dim.with_alpha(0.32 * alpha),
            );
        } else if hovered {
            fill_rounded_rect(
                tx + 1.0,
                bar_y + 2.0,
                item_w - 2.0,
                bar_h - 4.0,
                (bar_h - 4.0) * 0.5,
                theme.pill_bg.with_alpha(0.16 * alpha),
            );
        }
        let col = if active {
            theme.accent.with_alpha(alpha)
        } else {
            theme.primary.with_alpha(0.78 * alpha)
        };
        draw_text_centered_at(label, tx + item_w * 0.5, bar_y + bar_h * 0.5, item_w, &tab_font, col, 0.1, None);
        state.hit_targets.push(HitTarget {
            rect,
            action: Action::SetView(*mode),
        });
    }

    // Right capsule: [Night Mode] [Accent] [Opacity] [24h] [Sound] [Size] [Hide]
    let btn_sz = 20.0 * scale;
    let btn_gap = 3.0 * scale;
    let btn_count = 7usize;
    let right_w = (btn_count as f64) * btn_sz + ((btn_count - 1) as f64) * btn_gap + 10.0 * scale;
    let right_x = width - side_pad - right_w;

    fill_rounded_rect(
        right_x,
        bar_y,
        right_w,
        bar_h,
        bar_h * 0.5,
        Rgba::new(0.04, 0.04, 0.05, 0.88 * alpha),
    );
    stroke_rounded_rect(
        right_x,
        bar_y,
        right_w,
        bar_h,
        bar_h * 0.5,
        0.75,
        theme.outer_border.with_alpha(0.18 * alpha),
    );

    let b_cy = bar_y + bar_h * 0.5;
    let mut bx = right_x + 5.0 * scale;

    // 1. Night Mode
    {
        let r = Rect::new(bx, bar_y + 1.0, btn_sz, btn_sz);
        if r.contains(state.cursor_x, state.cursor_y) || state.config.night_mode {
            fill_circle(
                bx + btn_sz * 0.5,
                b_cy,
                btn_sz * 0.45,
                if state.config.night_mode {
                    theme.accent.with_alpha(0.26 * alpha)
                } else {
                    theme.pill_hover_bg.with_alpha(0.20 * alpha)
                },
            );
        }
        draw_moon(
            bx + btn_sz * 0.5,
            b_cy,
            10.5 * scale,
            if state.config.night_mode {
                theme.accent.with_alpha(alpha)
            } else {
                theme.primary.with_alpha(0.82 * alpha)
            },
            state.config.night_mode,
        );
        state.hit_targets.push(HitTarget {
            rect: r,
            action: Action::ToggleNightMode,
        });
        bx += btn_sz + btn_gap;
    }

    // 2. Accent color
    {
        let r = Rect::new(bx, bar_y + 1.0, btn_sz, btn_sz);
        if r.contains(state.cursor_x, state.cursor_y) {
            fill_circle(bx + btn_sz * 0.5, b_cy, btn_sz * 0.45, theme.pill_hover_bg.with_alpha(0.20 * alpha));
        }
        let (ar, ag, ab) = state.config.accent.rgb();
        fill_circle(bx + btn_sz * 0.5, b_cy, 4.3 * scale, Rgba::new(ar, ag, ab, alpha));
        stroke_circle(bx + btn_sz * 0.5, b_cy, 5.7 * scale, 0.9, theme.primary.with_alpha(0.45 * alpha));
        state.hit_targets.push(HitTarget {
            rect: r,
            action: Action::CycleAccent,
        });
        bx += btn_sz + btn_gap;
    }

    // 3. Opacity
    {
        let r = Rect::new(bx, bar_y + 1.0, btn_sz, btn_sz);
        if r.contains(state.cursor_x, state.cursor_y) {
            fill_circle(bx + btn_sz * 0.5, b_cy, btn_sz * 0.45, theme.pill_hover_bg.with_alpha(0.20 * alpha));
        }
        draw_opacity_icon(bx + btn_sz * 0.5, b_cy, 10.0 * scale, theme.primary.with_alpha(0.82 * alpha));
        state.hit_targets.push(HitTarget {
            rect: r,
            action: Action::CycleOpacity,
        });
        bx += btn_sz + btn_gap;
    }

    // 4. 24h / 12h
    {
        let r = Rect::new(bx, bar_y + 1.0, btn_sz, btn_sz);
        if r.contains(state.cursor_x, state.cursor_y) {
            fill_circle(bx + btn_sz * 0.5, b_cy, btn_sz * 0.45, theme.pill_hover_bg.with_alpha(0.20 * alpha));
        }
        let tf = apple_font(8.2 * scale, Weight::Bold, FontDesign::Tabular);
        draw_text_centered_at(
            if state.config.use_24h { "24" } else { "12" },
            bx + btn_sz * 0.5,
            b_cy,
            btn_sz,
            &tf,
            theme.primary.with_alpha(0.84 * alpha),
            -0.3,
            None,
        );
        state.hit_targets.push(HitTarget {
            rect: r,
            action: Action::Toggle24h,
        });
        bx += btn_sz + btn_gap;
    }

    // 5. Sound
    {
        let r = Rect::new(bx, bar_y + 1.0, btn_sz, btn_sz);
        if r.contains(state.cursor_x, state.cursor_y) {
            fill_circle(bx + btn_sz * 0.5, b_cy, btn_sz * 0.45, theme.pill_hover_bg.with_alpha(0.20 * alpha));
        }
        draw_sound_icon(
            bx + btn_sz * 0.5,
            b_cy,
            10.0 * scale,
            theme.primary.with_alpha(if state.config.sound_enabled { 0.84 } else { 0.42 } * alpha),
            state.config.sound_enabled,
        );
        state.hit_targets.push(HitTarget {
            rect: r,
            action: Action::ToggleSound,
        });
        bx += btn_sz + btn_gap;
    }

    // 6. Size
    {
        let r = Rect::new(bx, bar_y + 1.0, btn_sz, btn_sz);
        if r.contains(state.cursor_x, state.cursor_y) {
            fill_circle(bx + btn_sz * 0.5, b_cy, btn_sz * 0.45, theme.pill_hover_bg.with_alpha(0.20 * alpha));
        }
        draw_size_icon(bx + btn_sz * 0.5, b_cy, 10.0 * scale, theme.primary.with_alpha(0.82 * alpha));
        state.hit_targets.push(HitTarget {
            rect: r,
            action: Action::CycleSize,
        });
        bx += btn_sz + btn_gap;
    }

    // 7. Hide
    {
        let r = Rect::new(bx, bar_y + 1.0, btn_sz, btn_sz);
        if r.contains(state.cursor_x, state.cursor_y) {
            fill_circle(bx + btn_sz * 0.5, b_cy, btn_sz * 0.45, theme.danger_red.with_alpha(0.32 * alpha));
        }
        draw_close_icon(bx + btn_sz * 0.5, b_cy, 9.5 * scale, theme.primary.with_alpha(0.82 * alpha));
        state.hit_targets.push(HitTarget {
            rect: r,
            action: Action::HideWindow,
        });
    }

    // Bottom clock-face switcher pill in Clock view on hover
    if state.config.view_mode == ViewMode::Clock {
        let fp_w = 64.0 * scale;
        let fp_h = 18.0 * scale;
        let fp_x = (width - fp_w) * 0.5;
        let fp_y = height - 28.0 * scale;
        let fp_rect = Rect::new(fp_x, fp_y, fp_w, fp_h);
        fill_rounded_rect(
            fp_x,
            fp_y,
            fp_w,
            fp_h,
            fp_h * 0.5,
            Rgba::new(0.04, 0.04, 0.05, (if fp_rect.contains(state.cursor_x, state.cursor_y) { 0.90 } else { 0.78 }) * alpha),
        );
        stroke_rounded_rect(
            fp_x,
            fp_y,
            fp_w,
            fp_h,
            fp_h * 0.5,
            0.75,
            theme.outer_border.with_alpha(0.20 * alpha),
        );
        let f_font = apple_font(8.5 * scale, Weight::Semibold, FontDesign::Default);
        draw_text_centered_at(
            state.config.clock_face.name(),
            fp_x + fp_w * 0.5,
            fp_y + fp_h * 0.5,
            fp_w,
            &f_font,
            theme.primary.with_alpha(0.88 * alpha),
            1.0,
            None,
        );
        state.hit_targets.push(HitTarget {
            rect: fp_rect,
            action: Action::CycleClockFace,
        });
    }

    // Subtle home-indicator pill on hover
    let pill_w = 42.0 * scale;
    let pill_h = 3.0 * scale;
    fill_rounded_rect(
        (width - pill_w) * 0.5,
        height - 7.0 * scale,
        pill_w,
        pill_h,
        pill_h * 0.5,
        theme.primary.with_alpha(0.22 * alpha),
    );
}
