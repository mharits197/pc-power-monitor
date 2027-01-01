use chrono::{Local, TimeZone};
use iced::{
    alignment::{Horizontal, Vertical},
    mouse,
    widget::canvas::{self, Action, Event, Frame, Geometry, Path, Program, Stroke, Text},
    Point, Rectangle, Size,
};

use crate::calc::{self, SeriesPoint};
use crate::ui::theme;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Range {
    Day,
    Week,
}

impl Range {
    pub fn label(self) -> &'static str {
        match self {
            Range::Day => "24 JAM",
            Range::Week => "7 HARI",
        }
    }
}

#[derive(Default)]
pub struct ChartState {
    cursor: Option<Point>,
}

pub struct ChartProgram<'a> {
    pub points: &'a [SeriesPoint],
    pub range: Range,
    pub now: i64,
}

impl<Message> Program<Message, iced::Theme> for ChartProgram<'_> {
    type State = ChartState;

    fn update(
        &self,
        state: &mut Self::State,
        event: &Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<Action<Message>> {
        match event {
            Event::Mouse(mouse::Event::CursorMoved { .. })
            | Event::Mouse(mouse::Event::CursorEntered) => {
                state.cursor = cursor.position_in(bounds);
                Some(Action::request_redraw())
            }
            Event::Mouse(mouse::Event::CursorLeft) => {
                state.cursor = None;
                Some(Action::request_redraw())
            }
            _ => None,
        }
    }

    fn draw(
        &self,
        state: &Self::State,
        renderer: &iced::Renderer,
        _theme: &iced::Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let w = bounds.width;
        let h = bounds.height;
        let ml = 42.0;
        let mr = 10.0;
        let mt = 12.0;
        let mb = 26.0;
        let pw = (w - ml - mr).max(1.0);
        let ph = (h - mt - mb).max(1.0);

        let valid: Vec<&SeriesPoint> = self.points.iter().filter(|p| p.w.is_some()).collect();
        if valid.is_empty() {
            frame.fill_text(Text {
                content: "Belum ada sampel. Biarkan aplikasi berjalan — data masuk otomatis."
                    .to_string(),
                position: Point::new(w / 2.0, h / 2.0 - 8.0),
                max_width: (w - 48.0).max(80.0),
                color: theme::muted2(),
                size: iced::Pixels(12.0),
                font: theme::mono(),
                align_x: Horizontal::Center.into(),
                align_y: Vertical::Center,
                ..Default::default()
            });
            return vec![frame.into_geometry()];
        }

        let mut lo = f64::INFINITY;
        let mut hi = f64::NEG_INFINITY;
        let mut sum = 0.0;
        for p in &valid {
            let v = p.w.unwrap();
            lo = lo.min(v);
            hi = hi.max(v);
            sum += v;
        }
        let avg = sum / valid.len() as f64;
        if hi == lo {
            hi = lo + 10.0;
            lo = (lo - 10.0).max(0.0);
        } else {
            let pad = (hi - lo) * 0.08;
            hi += pad;
            lo = (lo - pad).max(0.0);
        }
        let step = nice_step(((hi - lo) / 3.0) as f32).max(1.0) as f64;
        let y_min = (lo / step).floor() * step;
        let mut y_max = (hi / step).ceil() * step;
        if y_max <= y_min {
            y_max = y_min + step;
        }
        let (t0, t1) = match self.range {
            Range::Day => (self.now - 86_400_000, self.now),
            Range::Week => (
                self.points
                    .first()
                    .map(|p| p.t)
                    .unwrap_or(self.now - 7 * 86_400_000),
                self.points
                    .last()
                    .map(|p| p.t + 3_600_000)
                    .unwrap_or(self.now),
            ),
        };
        let span = (t1 - t0).max(1) as f64;
        let x = |t: i64| ml + ((t - t0) as f64 / span) as f32 * pw;
        let y = |v: f64| mt + (1.0 - (v - y_min) / (y_max - y_min)) as f32 * ph;

        // horizontal grid + integer Y labels
        let mut tick = y_min;
        let mut guard = 0;
        while tick <= y_max + step * 0.5 && guard < 12 {
            let gy = y(tick).round() + 0.5;
            frame.fill_rectangle(Point::new(ml, gy), Size::new(pw, 1.0), theme::grid());
            let is_lowest = (tick - y_min).abs() < 1e-6;
            let label = if is_lowest {
                format!("{} W", calc::format_number(tick, 0))
            } else {
                calc::format_number(tick, 0)
            };
            frame.fill_text(Text {
                content: label,
                position: Point::new(ml - 8.0, gy),
                color: theme::muted2(),
                size: iced::Pixels(10.0),
                font: theme::mono(),
                align_x: Horizontal::Right.into(),
                align_y: Vertical::Center,
                ..Default::default()
            });
            tick += step;
            guard += 1;
        }

        // X labels
        let ticks = if pw < 560.0 { 3 } else { 5 };
        for i in 0..=ticks {
            let t = t0 + ((t1 - t0) as f64 * i as f64 / ticks as f64) as i64;
            let (px, ax) = if i == 0 {
                (x(t), Horizontal::Left)
            } else if i == ticks {
                (x(t), Horizontal::Right)
            } else {
                (x(t), Horizontal::Center)
            };
            let label = match self.range {
                Range::Day => calc::hhmm(t),
                Range::Week => day_hour_label(t),
            };
            frame.fill_text(Text {
                content: label,
                position: Point::new(px, h - mb + 8.0),
                color: theme::muted2(),
                size: iced::Pixels(10.0),
                font: theme::mono(),
                align_x: ax.into(),
                align_y: Vertical::Top,
                ..Default::default()
            });
        }

        // segments broken on None and on data gaps
        let max_gap = match self.range {
            Range::Day => 90_000,
            Range::Week => 5_400_000,
        };
        let mut segments: Vec<Vec<(i64, f64)>> = Vec::new();
        let mut seg: Vec<(i64, f64)> = Vec::new();
        let mut last_t: Option<i64> = None;
        for p in self.points {
            match p.w {
                None => {
                    if !seg.is_empty() {
                        segments.push(std::mem::take(&mut seg));
                    }
                    last_t = None;
                }
                Some(v) => {
                    if let Some(lt) = last_t {
                        if p.t - lt > max_gap && !seg.is_empty() {
                            segments.push(std::mem::take(&mut seg));
                        }
                    }
                    seg.push((p.t, v));
                    last_t = Some(p.t);
                }
            }
        }
        if !seg.is_empty() {
            segments.push(seg);
        }

        let baseline = mt + ph;
        for seg in &segments {
            if seg.len() == 1 {
                let (t, v) = seg[0];
                frame.fill(&Path::circle(Point::new(x(t), y(v)), 2.5), theme::blue());
                continue;
            }
            let line_path = Path::new(|b| {
                for (i, &(t, v)) in seg.iter().enumerate() {
                    let pt = Point::new(x(t), y(v));
                    if i == 0 {
                        b.move_to(pt);
                    } else {
                        b.line_to(pt);
                    }
                }
            });
            let area_path = Path::new(|b| {
                let first = seg[0];
                let last = seg[seg.len() - 1];
                b.move_to(Point::new(x(first.0), baseline));
                for &(t, v) in seg {
                    b.line_to(Point::new(x(t), y(v)));
                }
                b.line_to(Point::new(x(last.0), baseline));
                b.close();
            });
            frame.fill(&area_path, theme::palette().chart_fill);
            frame.stroke(
                &line_path,
                Stroke::default()
                    .with_color(theme::blue())
                    .with_width(2.5)
                    .with_line_join(canvas::LineJoin::Round)
                    .with_line_cap(canvas::LineCap::Round),
            );
        }

        // average dashed line + label
        let ay = y(avg);
        let mut dx = ml;
        while dx < ml + pw {
            let seg_w = 4.0f32.min(ml + pw - dx);
            frame.fill_rectangle(
                Point::new(dx, ay.round()),
                Size::new(seg_w, 1.5),
                theme::red(),
            );
            dx += 8.0;
        }
        let label = format!("RATA-RATA {} W", calc::format_number(avg.round(), 0));
        let lw = label.chars().count() as f32 * 6.0 + 6.0;
        let lh = 13.0;
        let above = ay - mt > 18.0;
        let label_y = if above { ay - 6.0 } else { ay + 8.0 };
        let lx = ml + pw - 2.0 - lw;
        let ly = if above { label_y - lh } else { label_y };
        frame.fill_rectangle(Point::new(lx, ly), Size::new(lw, lh), theme::surface());
        frame.fill_text(Text {
            content: label,
            position: Point::new(ml + pw - 4.0, label_y),
            color: theme::red(),
            size: iced::Pixels(10.0),
            font: theme::mono(),
            align_x: Horizontal::Right.into(),
            align_y: if above {
                Vertical::Bottom
            } else {
                Vertical::Top
            },
            ..Default::default()
        });

        // highlight latest point
        if let Some(last) = valid.last() {
            let pt = Point::new(x(last.t), y(last.w.unwrap()));
            frame.fill(&Path::circle(pt, 4.0), theme::red());
        }

        // hover crosshair + tooltip
        if let Some(c) = state.cursor {
            if c.x >= ml - 4.0 && c.x <= ml + pw + 4.0 && c.y >= mt - 4.0 && c.y <= baseline + 4.0 {
                let mut best: Option<(f32, &SeriesPoint)> = None;
                for p in &valid {
                    let px = x(p.t);
                    let d = (px - c.x).abs();
                    if best.map(|(bd, _)| d < bd).unwrap_or(true) {
                        best = Some((d, p));
                    }
                }
                if let Some((_, p)) = best {
                    let px = x(p.t);
                    let py = y(p.w.unwrap());
                    frame.fill_rectangle(
                        Point::new(px.round(), mt),
                        Size::new(1.0, ph),
                        theme::palette().chart_cursor,
                    );
                    frame.fill(&Path::circle(Point::new(px, py), 4.0), theme::red());
                    let text = match self.range {
                        Range::Day => format!(
                            "{} · {} W",
                            calc::hhmmss(p.t),
                            calc::format_number(p.w.unwrap().round(), 0)
                        ),
                        Range::Week => format!(
                            "{} · {} W",
                            day_hour_label(p.t),
                            calc::format_number(p.w.unwrap().round(), 0)
                        ),
                    };
                    let tw = text.chars().count() as f32 * 6.4 + 16.0;
                    let th = 24.0;
                    let tx = (px - tw / 2.0).clamp(ml, (ml + pw - tw).max(ml));
                    let ty = if py - th - 10.0 >= mt {
                        py - th - 10.0
                    } else {
                        (py + 10.0).min(baseline - th)
                    };
                    frame.fill_rectangle(Point::new(tx, ty), Size::new(tw, th), theme::surface());
                    frame.stroke_rectangle(
                        Point::new(tx, ty),
                        Size::new(tw, th),
                        Stroke::default().with_color(theme::blue()).with_width(1.0),
                    );
                    frame.fill_text(Text {
                        content: text,
                        position: Point::new(tx + tw / 2.0, ty + th / 2.0),
                        color: theme::ink(),
                        size: iced::Pixels(11.0),
                        font: theme::mono(),
                        align_x: Horizontal::Center.into(),
                        align_y: Vertical::Center,
                        ..Default::default()
                    });
                }
            }
        }

        vec![frame.into_geometry()]
    }
}

fn nice_step(raw: f32) -> f32 {
    if !raw.is_finite() || raw <= 0.0 {
        return 1.0;
    }
    let mag = 10f32.powf(raw.log10().floor());
    let n = raw / mag;
    let m = if n <= 1.0 {
        1.0
    } else if n <= 2.0 {
        2.0
    } else if n <= 5.0 {
        5.0
    } else {
        10.0
    };
    m * mag
}

fn day_hour_label(t: i64) -> String {
    Local
        .timestamp_millis_opt(t)
        .single()
        .map(|d| d.format("%d/%m %H:00").to_string())
        .unwrap_or_default()
}
