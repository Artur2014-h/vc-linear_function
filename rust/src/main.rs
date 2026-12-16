//! Линейная функция y = kx + b: вычисления и график.
//!
//! Запуск: cargo run --release

use eframe::egui;
use egui::{
    Align2, Button, CentralPanel, Color32, FontId, Frame, Label, Margin, Painter, Panel, Pos2,
    Rect, RichText, Sense, Stroke, StrokeKind, TextEdit, Vec2,
};

const BG: Color32 = Color32::from_rgb(244, 246, 251);
const PANEL: Color32 = Color32::from_rgb(255, 255, 255);
const TEXT: Color32 = Color32::from_rgb(17, 24, 39);
const MUTED: Color32 = Color32::from_rgb(107, 114, 128);
const ACCENT: Color32 = Color32::from_rgb(37, 99, 235);
const ACCENT_SOFT: Color32 = Color32::from_rgb(239, 246, 255);
const ACCENT_BORDER: Color32 = Color32::from_rgb(219, 234, 254);
const ERROR: Color32 = Color32::from_rgb(185, 28, 28);
const ERROR_SOFT: Color32 = Color32::from_rgb(254, 242, 242);
const ERROR_BORDER: Color32 = Color32::from_rgb(254, 202, 202);
const GRID: Color32 = Color32::from_rgb(229, 231, 235);
const AXIS: Color32 = Color32::from_rgb(75, 85, 99);
const POINT_COLOR: Color32 = Color32::from_rgb(220, 38, 38);
const GUIDE: Color32 = Color32::from_rgb(245, 158, 11);
const FIELD_BG: Color32 = Color32::from_rgb(249, 250, 252);
const FIELD_BORDER: Color32 = Color32::from_rgb(209, 213, 219);
const POINT_SOFT: Color32 = Color32::from_rgb(255, 241, 242);
const POINT_BORDER: Color32 = Color32::from_rgb(254, 205, 211);
const FORMULA_TEXT: Color32 = Color32::from_rgb(30, 58, 138);

#[derive(Clone, Copy, PartialEq, Eq)]
enum ResultKind {
    Info,
    Error,
    Muted,
}

fn result_palette(kind: ResultKind) -> (Color32, Color32, Color32) {
    match kind {
        ResultKind::Info => (ACCENT_SOFT, ACCENT_BORDER, FORMULA_TEXT),
        ResultKind::Error => (ERROR_SOFT, ERROR_BORDER, ERROR),
        ResultKind::Muted => (FIELD_BG, GRID, MUTED),
    }
}

// ---------------------------------------------------------------- числа

fn normalize(text: &str) -> String {
    text.trim()
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'х' => 'x',
            'у' => 'y',
            'к' => 'k',
            '−' => '-',
            ',' => '.',
            _ => c,
        })
        .collect()
}

fn fmt_num(value: f64) -> String {
    let value = if value.abs() < 5e-10 { 0.0 } else { value };
    if value.abs() < 1e15 && (value - value.round()).abs() < 1e-9 {
        return format!("{}", value.round() as i64);
    }
    let text = format!("{:.10}", value);
    let text = text.trim_end_matches('0').trim_end_matches('.');
    if text == "-0" || text.is_empty() {
        "0".to_string()
    } else {
        text.to_string()
    }
}

fn fmt_tick(value: f64) -> String {
    let value = (value * 1e10).round() / 1e10;
    if value.abs() < 1e-12 {
        "0".to_string()
    } else {
        format!("{}", value)
    }
}

fn coef_text(k: f64) -> String {
    if (k - 1.0).abs() < 1e-9 {
        "x".to_string()
    } else if (k + 1.0).abs() < 1e-9 {
        "-x".to_string()
    } else {
        format!("{}x", fmt_num(k))
    }
}

fn formula_text(k: f64, b: f64) -> String {
    if k.abs() < 5e-10 {
        return format!("y = {}", fmt_num(b));
    }
    let mut text = format!("y = {}", coef_text(k));
    if b.abs() >= 5e-10 {
        if b > 0.0 {
            text.push_str(" + ");
            text.push_str(&fmt_num(b));
        } else {
            text.push_str(" - ");
            text.push_str(&fmt_num(-b));
        }
    }
    text
}

fn unknown_formula_text(b: f64) -> String {
    if b.abs() < 5e-10 {
        "y = kx".to_string()
    } else if b > 0.0 {
        format!("y = kx + {}", fmt_num(b))
    } else {
        format!("y = kx - {}", fmt_num(-b))
    }
}

fn parse_number(text: &str, name: &str) -> Result<f64, String> {
    let raw = text.replace(',', ".");
    match raw.parse::<f64>() {
        Ok(value) if value.is_finite() => Ok(value),
        Ok(_) => Err(format!("В поле {name} должно быть конечное число.")),
        Err(_) => Err(format!("В поле {name} должно быть число.")),
    }
}

// ---------------------------------------------------------------- график

fn nice_step(span: f64, target: i32) -> f64 {
    let raw = span / (target.max(1) as f64);
    if raw <= 0.0 || !raw.is_finite() {
        return 1.0;
    }
    let mag = 10f64.powf(raw.log10().floor());
    for m in [1.0, 2.0, 5.0, 10.0] {
        if raw <= m * mag * (1.0 + 1e-9) {
            return m * mag;
        }
    }
    10.0 * mag
}

fn ticks(lo: f64, hi: f64, step: f64) -> Vec<f64> {
    if step <= 0.0 || !step.is_finite() {
        return Vec::new();
    }
    let first = (lo / step - 1e-9).ceil() * step;
    let mut out = Vec::new();
    let mut value = first;
    let limit = hi + step * 1e-9;
    let mut guard = 0;
    while value <= limit && guard < 500 {
        out.push((value * 1e12).round() / 1e12);
        value += step;
        guard += 1;
    }
    out
}

fn dashed_line(painter: &Painter, a: Pos2, b: Pos2, color: Color32, dash: f32, gap: f32, width: f32) {
    let delta = b - a;
    let len = delta.length();
    if len < 1.0 {
        return;
    }
    let dir = delta * (1.0 / len);
    let mut t = 0.0f32;
    while t < len {
        let end = (t + dash).min(len);
        painter.line_segment([a + dir * t, a + dir * end], Stroke::new(width, color));
        t += dash + gap;
    }
}

fn draw_badge(
    painter: &Painter,
    pos: Pos2,
    align: Align2,
    text: &str,
    font: FontId,
    color: Color32,
    fill: Color32,
    border: Color32,
) {
    let galley = painter.layout_no_wrap(text.to_string(), font, color);
    let size = galley.size();
    if size.x <= 0.0 || size.y <= 0.0 {
        return;
    }
    let origin = align.anchor_size(pos, size).min;
    let bg = Rect::from_min_size(origin - Vec2::new(6.0, 4.0), size + Vec2::new(12.0, 8.0));
    painter.rect_filled(bg, 4.0, fill);
    painter.rect_stroke(bg, 4.0, Stroke::new(1.0, border), StrokeKind::Inside);
    painter.galley(origin, galley, color);
}

fn paint_graph(
    painter: &Painter,
    rect: Rect,
    k: Option<f64>,
    b: f64,
    point: Option<(f64, f64)>,
    formula: &str,
    note: &str,
) {
    painter.rect_filled(rect, 6.0, PANEL);
    painter.rect_stroke(rect, 6.0, Stroke::new(1.0, GRID), StrokeKind::Inside);

    let left = rect.min.x + 64.0;
    let right = rect.max.x - 30.0;
    let top = rect.min.y + 30.0;
    let bottom = rect.max.y - 50.0;
    let plot_w = right - left;
    let plot_h = bottom - top;
    if plot_w < 40.0 || plot_h < 40.0 {
        return;
    }

    let mut xs = vec![-10.0, 10.0];
    let mut ys = match k {
        Some(k) => vec![k * -10.0 + b, k * 10.0 + b],
        None => vec![-10.0, 10.0],
    };
    if let Some((px, py)) = point {
        xs.extend([px - 4.0, px + 4.0]);
        ys.extend([py - 4.0, py + 4.0]);
    }

    let mut xmin = xs.iter().copied().fold(f64::INFINITY, f64::min);
    let mut xmax = xs.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let mut ymin = ys.iter().copied().fold(f64::INFINITY, f64::min);
    let mut ymax = ys.iter().copied().fold(f64::NEG_INFINITY, f64::max);

    let pad_x = if (xmax - xmin).abs() > 1e-12 {
        (xmax - xmin) * 0.08
    } else {
        1.0
    };
    let pad_y = if (ymax - ymin).abs() > 1e-12 {
        (ymax - ymin) * 0.08
    } else {
        1.0
    };
    xmin -= pad_x;
    xmax += pad_x;
    ymin -= pad_y;
    ymax += pad_y;

    let scale = ((plot_w as f64) / (xmax - xmin)).min((plot_h as f64) / (ymax - ymin));
    if !scale.is_finite() || scale <= 0.0 {
        return;
    }
    let xc = (xmin + xmax) / 2.0;
    let yc = (ymin + ymax) / 2.0;
    xmin = xc - (plot_w as f64 / scale) / 2.0;
    xmax = xc + (plot_w as f64 / scale) / 2.0;
    ymin = yc - (plot_h as f64 / scale) / 2.0;
    ymax = yc + (plot_h as f64 / scale) / 2.0;

    let sx = |x: f64| left + ((x - xmin) * scale) as f32;
    let sy = |y: f64| top + ((ymax - y) * scale) as f32;

    let step_x = nice_step(xmax - xmin, ((plot_w / 90.0) as i32).max(3));
    let step_y = nice_step(ymax - ymin, ((plot_h / 60.0) as i32).max(3));
    let ticks_x = ticks(xmin, xmax, step_x);
    let ticks_y = ticks(ymin, ymax, step_y);

    let grid_stroke = Stroke::new(1.0, GRID);
    for t in &ticks_x {
        let x = sx(*t);
        painter.line_segment([Pos2::new(x, top), Pos2::new(x, bottom)], grid_stroke);
    }
    for t in &ticks_y {
        let y = sy(*t);
        painter.line_segment([Pos2::new(left, y), Pos2::new(right, y)], grid_stroke);
    }

    let axis_y = if ymin <= 0.0 && 0.0 <= ymax {
        sy(0.0)
    } else {
        bottom
    };
    let axis_x = if xmin <= 0.0 && 0.0 <= xmax {
        sx(0.0)
    } else {
        left
    };
    let axis_stroke = Stroke::new(1.5, AXIS);
    painter.line_segment([Pos2::new(left, axis_y), Pos2::new(right + 8.0, axis_y)], axis_stroke);
    painter.arrow(Pos2::new(right + 2.0, axis_y), Vec2::new(10.0, 0.0), axis_stroke);
    painter.line_segment([Pos2::new(axis_x, bottom), Pos2::new(axis_x, top - 8.0)], axis_stroke);
    painter.arrow(Pos2::new(axis_x, top + 2.0), Vec2::new(0.0, -10.0), axis_stroke);

    painter.text(
        Pos2::new(right - 6.0, axis_y - 14.0),
        Align2::RIGHT_CENTER,
        "x",
        FontId::proportional(11.0),
        AXIS,
    );
    painter.text(
        Pos2::new(axis_x + 10.0, top + 4.0),
        Align2::LEFT_TOP,
        "y",
        FontId::proportional(11.0),
        AXIS,
    );

    for t in &ticks_x {
        painter.text(
            Pos2::new(sx(*t), bottom + 8.0),
            Align2::CENTER_TOP,
            fmt_tick(*t),
            FontId::proportional(9.0),
            MUTED,
        );
    }
    for t in &ticks_y {
        painter.text(
            Pos2::new(left - 8.0, sy(*t)),
            Align2::RIGHT_CENTER,
            fmt_tick(*t),
            FontId::proportional(9.0),
            MUTED,
        );
    }

    if let Some(k) = k {
        painter.line_segment(
            [
                Pos2::new(sx(xmin), sy(k * xmin + b)),
                Pos2::new(sx(xmax), sy(k * xmax + b)),
            ],
            Stroke::new(2.5, ACCENT),
        );
    }

    if let Some((px, py)) = point {
        let x = sx(px);
        let y = sy(py);
        if x >= left - 40.0 && x <= right + 40.0 && y >= top - 40.0 && y <= bottom + 40.0 {
            dashed_line(&painter, Pos2::new(x, y), Pos2::new(x, axis_y), GUIDE, 4.0, 4.0, 1.0);
            dashed_line(&painter, Pos2::new(x, y), Pos2::new(axis_x, y), GUIDE, 4.0, 4.0, 1.0);
            painter.circle(
                Pos2::new(x, y),
                5.0,
                POINT_COLOR,
                Stroke::new(1.5, Color32::WHITE),
            );
            let label = format!("({}; {})", fmt_num(px), fmt_num(py));
            draw_badge(
                &painter,
                Pos2::new(x + 10.0, y - 10.0),
                Align2::LEFT_BOTTOM,
                &label,
                FontId::proportional(10.0),
                POINT_COLOR,
                POINT_SOFT,
                POINT_BORDER,
            );
        }
    }

    if !note.is_empty() {
        let lines: Vec<&str> = note.lines().collect();
        let center_y = (top + bottom) / 2.0;
        let start_y = center_y - ((lines.len().saturating_sub(1)) as f32) * 9.0;
        for (i, line) in lines.iter().enumerate() {
            painter.text(
                Pos2::new((left + right) / 2.0, start_y + i as f32 * 18.0),
                Align2::CENTER_CENTER,
                *line,
                FontId::proportional(12.0),
                Color32::from_rgb(156, 163, 175),
            );
        }
    }

    draw_badge(
        &painter,
        Pos2::new(left + 8.0, top + 6.0),
        Align2::LEFT_TOP,
        formula,
        FontId::proportional(13.0),
        TEXT,
        ACCENT_SOFT,
        ACCENT_BORDER,
    );
}

// ---------------------------------------------------------------- окно

struct App {
    fk: String,
    fb: String,
    x: String,
    y: String,
    last_k: String,
    last_b: String,

    formula_k: Option<f64>,
    formula_b: Option<f64>,
    k_solved: Option<f64>,
    point: Option<(f64, f64)>,

    result_text: String,
    result_kind: ResultKind,
    styled: bool,
}

impl App {
    fn new() -> Self {
        let mut app = Self {
            fk: "2".to_string(),
            fb: "3".to_string(),
            x: String::new(),
            y: String::new(),
            last_k: String::new(),
            last_b: String::new(),
            formula_k: None,
            formula_b: None,
            k_solved: None,
            point: None,
            result_text: String::new(),
            result_kind: ResultKind::Info,
            styled: false,
        };
        app.apply_formula_now();
        app
    }

    fn set_result(&mut self, text: impl Into<String>, kind: ResultKind) {
        self.result_text = text.into();
        self.result_kind = kind;
    }

    fn read_formula(&self) -> Result<(Option<f64>, f64), String> {
        let k_text = normalize(&self.fk);
        if k_text.is_empty() {
            return Err("Введите k — число или букву k.".to_string());
        }
        let k = if k_text == "k" {
            None
        } else {
            Some(parse_number(&k_text, "k")?)
        };

        let b_text = normalize(&self.fb);
        let b = if b_text.is_empty() || b_text == "+" || b_text == "-" {
            0.0
        } else {
            parse_number(&b_text, "b")?
        };

        Ok((k, b))
    }

    fn apply_formula_now(&mut self) {
        self.last_k = self.fk.clone();
        self.last_b = self.fb.clone();

        let (k, b) = match self.read_formula() {
            Ok(value) => value,
            Err(message) => {
                self.formula_k = None;
                self.formula_b = None;
                self.k_solved = None;
                self.point = None;
                self.set_result(message, ResultKind::Error);
                return;
            }
        };

        if self.formula_b.is_none() || k != self.formula_k || Some(b) != self.formula_b {
            self.formula_k = k;
            self.formula_b = Some(b);
            self.k_solved = None;
            self.point = None;
        }

        if let Some(k) = k {
            self.set_result(
                format!(
                    "Функция: {}\nВведите x, y или оба значения.",
                    formula_text(k, b)
                ),
                ResultKind::Info,
            );
        } else {
            self.set_result(
                "k пока неизвестен.\nВведите x и y и нажмите «Найти k».",
                ResultKind::Muted,
            );
        }
    }

    fn ensure_formula(&mut self) -> Result<(Option<f64>, f64), ()> {
        if self.fk != self.last_k || self.fb != self.last_b {
            self.apply_formula_now();
        }
        match self.formula_b {
            Some(b) => Ok((self.formula_k, b)),
            None => Err(()),
        }
    }

    fn read_number(text: &str, name: &str) -> Result<f64, String> {
        let raw = normalize(text);
        if raw.is_empty() {
            return Err(format!("Введите значение {name}."));
        }
        match raw.parse::<f64>() {
            Ok(value) if value.is_finite() => Ok(value),
            Ok(_) => Err(format!("Значение {name} должно быть конечным числом.")),
            Err(_) => Err(format!(
                "«{raw}» — это не число.\nВведите число для {name}."
            )),
        }
    }

    fn current_formula_text(&self) -> String {
        match self.formula_b {
            None => "y = kx + b".to_string(),
            Some(b) => match self.formula_k.or(self.k_solved) {
                Some(k) => formula_text(k, b),
                None => unknown_formula_text(b),
            },
        }
    }

    fn find_y(&mut self) {
        let (formula_k, b) = match self.ensure_formula() {
            Ok(value) => value,
            Err(()) => return,
        };
        let k = match formula_k.or(self.k_solved) {
            Some(k) => k,
            None => {
                self.set_result(
                    "Сначала найдите k: введите x и y и нажмите «Найти k».",
                    ResultKind::Error,
                );
                return;
            }
        };
        let x = match Self::read_number(&self.x, "x") {
            Ok(value) => value,
            Err(message) => {
                self.set_result(message, ResultKind::Error);
                return;
            }
        };
        let y = k * x + b;
        self.point = Some((x, y));
        self.set_result(
            format!("x = {}\ny = {}", fmt_num(x), fmt_num(y)),
            ResultKind::Info,
        );
    }

    fn find_x(&mut self) {
        let (formula_k, b) = match self.ensure_formula() {
            Ok(value) => value,
            Err(()) => return,
        };
        let k = match formula_k.or(self.k_solved) {
            Some(k) => k,
            None => {
                self.set_result(
                    "Сначала найдите k: введите x и y и нажмите «Найти k».",
                    ResultKind::Error,
                );
                return;
            }
        };
        let y = match Self::read_number(&self.y, "y") {
            Ok(value) => value,
            Err(message) => {
                self.set_result(message, ResultKind::Error);
                return;
            }
        };

        if k.abs() < 1e-12 {
            if (y - b).abs() < 1e-9 {
                self.set_result(
                    format!(
                        "При k = 0 прямая горизонтальна: y = {}.\nПодходит любое x.",
                        fmt_num(b)
                    ),
                    ResultKind::Muted,
                );
            } else {
                self.set_result(
                    format!(
                        "При k = 0 значение y всегда равно {}.\nТакого x не существует.",
                        fmt_num(b)
                    ),
                    ResultKind::Muted,
                );
            }
            return;
        }

        let x = (y - b) / k;
        self.point = Some((x, y));
        self.set_result(
            format!("y = {}\nx = {}", fmt_num(y), fmt_num(x)),
            ResultKind::Info,
        );
    }

    fn find_k(&mut self) {
        let (formula_k, b) = match self.ensure_formula() {
            Ok(value) => value,
            Err(()) => return,
        };
        let x = match Self::read_number(&self.x, "x") {
            Ok(value) => value,
            Err(message) => {
                self.set_result(message, ResultKind::Error);
                return;
            }
        };
        let y = match Self::read_number(&self.y, "y") {
            Ok(value) => value,
            Err(message) => {
                self.set_result(message, ResultKind::Error);
                return;
            }
        };

        if x.abs() < 1e-12 {
            let text = match formula_k {
                None => "При x = 0 коэффициент k не влияет на y.\nПопробуйте другой x.".to_string(),
                Some(k) => format!(
                    "k = {} (из формулы).\nПри x = 0 по точке k не определить.",
                    fmt_num(k)
                ),
            };
            self.set_result(
                text,
                if formula_k.is_none() {
                    ResultKind::Error
                } else {
                    ResultKind::Info
                },
            );
            return;
        }

        let k_found = (y - b) / x;
        self.point = Some((x, y));
        if formula_k.is_none() {
            self.k_solved = Some(k_found);
            self.set_result(
                format!(
                    "k = {}\nПрямая: {}",
                    fmt_num(k_found),
                    formula_text(k_found, b)
                ),
                ResultKind::Info,
            );
        } else {
            let k = formula_k.unwrap();
            let text = if (k * x + b - y).abs() < 1e-9 {
                format!(
                    "k = {}\nТочка лежит на прямой {}.",
                    fmt_num(k_found),
                    formula_text(k, b)
                )
            } else {
                format!(
                    "k = {}\nПо формуле k = {}; точка не лежит на прямой.",
                    fmt_num(k_found),
                    fmt_num(k)
                )
            };
            self.set_result(text, ResultKind::Info);
        }
    }

    // ------------------------------------------------------------ интерфейс

    fn controls_ui(&mut self, ui: &mut egui::Ui) {
        ui.add(Label::new(
            RichText::new("Линейная функция")
                .size(20.0)
                .strong()
                .color(TEXT),
        ));
        ui.add(Label::new(
            RichText::new("y = kx + b  •  вычисления и график")
                .size(10.0)
                .color(MUTED),
        ));
        ui.add_space(14.0);

        ui.add(Label::new(
            RichText::new("ФОРМУЛА").size(9.0).strong().color(MUTED),
        ));
        Frame::new()
            .fill(ACCENT_SOFT)
            .stroke(Stroke::new(1.0, ACCENT_BORDER))
            .corner_radius(8.0)
            .inner_margin(Margin::symmetric(12, 10))
            .show(ui, |ui| {
                ui.add(Label::new(
                    RichText::new(self.current_formula_text())
                        .font(FontId::monospace(19.0))
                        .strong()
                        .color(FORMULA_TEXT),
                ));
            });
        ui.add_space(8.0);
        ui.add(Label::new(
            RichText::new("Формула только показывается.\nk и b меняются в полях ниже.")
                .size(9.0)
                .color(MUTED),
        ));
        ui.separator();
        ui.add_space(4.0);

        ui.add(Label::new(
            RichText::new("ПАРАМЕТРЫ").size(9.0).strong().color(MUTED),
        ));

        egui::Grid::new("params")
            .num_columns(2)
            .spacing([10.0, 6.0])
            .show(ui, |ui| {
                ui.add(Label::new(RichText::new("k =").size(14.0).strong().color(TEXT)));
                ui.add(
                    TextEdit::singleline(&mut self.fk)
                        .desired_width(230.0)
                        .font(FontId::proportional(15.0))
                        .text_color(TEXT),
                );
                ui.end_row();

                ui.add(Label::new(RichText::new("b =").size(14.0).strong().color(TEXT)));
                ui.add(
                    TextEdit::singleline(&mut self.fb)
                        .desired_width(230.0)
                        .font(FontId::proportional(15.0))
                        .text_color(TEXT),
                );
                ui.end_row();

                ui.end_row();

                ui.add(Label::new(RichText::new("x =").size(14.0).strong().color(TEXT)));
                ui.add(
                    TextEdit::singleline(&mut self.x)
                        .desired_width(230.0)
                        .font(FontId::proportional(15.0))
                        .text_color(TEXT),
                );
                ui.end_row();

                ui.add(Label::new(RichText::new("y =").size(14.0).strong().color(TEXT)));
                ui.add(
                    TextEdit::singleline(&mut self.y)
                        .desired_width(230.0)
                        .font(FontId::proportional(15.0))
                        .text_color(TEXT),
                );
                ui.end_row();
            });

        if self.fk != self.last_k || self.fb != self.last_b {
            self.apply_formula_now();
        }

        ui.add_space(8.0);
        ui.add(Label::new(
            RichText::new("k — число или буква k · b — любое число\nпустое b считается нулём")
                .size(9.0)
                .color(MUTED),
        ));
        ui.add_space(14.0);

        let button_size = Vec2::new(320.0, 38.0);
        if ui
            .add(
                Button::new(RichText::new("Найти y  по x").size(12.0).strong().color(Color32::WHITE))
                    .fill(ACCENT)
                    .min_size(button_size),
            )
            .clicked()
        {
            self.find_y();
        }
        if ui
            .add(
                Button::new(RichText::new("Найти x  по y").size(12.0).strong().color(Color32::WHITE))
                    .fill(ACCENT)
                    .min_size(button_size),
            )
            .clicked()
        {
            self.find_x();
        }
        if ui
            .add(
                Button::new(
                    RichText::new("Найти k  по x и y")
                        .size(12.0)
                        .strong()
                        .color(Color32::WHITE),
                )
                .fill(ACCENT)
                .min_size(button_size),
            )
            .clicked()
        {
            self.find_k();
        }

        ui.add_space(14.0);
        let (fill, border, fg) = result_palette(self.result_kind);
        Frame::new()
            .fill(fill)
            .stroke(Stroke::new(1.0, border))
            .corner_radius(8.0)
            .inner_margin(Margin::symmetric(12, 10))
            .show(ui, |ui| {
                ui.add(Label::new(
                    RichText::new(self.result_text.clone()).size(12.0).color(fg),
                ));
            });
    }

    fn graph_ui(&mut self, ui: &mut egui::Ui) {
        let (response, painter) = ui.allocate_painter(ui.available_size(), Sense::hover());
        let k = self.formula_k.or(self.k_solved);
        let b = self.formula_b.unwrap_or(0.0);
        let note = if self.formula_b.is_none() {
            "Проверьте параметры —\nздесь появится график"
        } else if k.is_none() {
            "k неизвестен.\nВведите x и y и нажмите «Найти k»"
        } else {
            ""
        };
        let formula = self.current_formula_text();
        paint_graph(&painter, response.rect, k, b, self.point, &formula, note);
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        if !self.styled {
            let ctx = ui.ctx();
            ctx.set_theme(egui::Theme::Light);
            ctx.set_visuals(egui::Visuals::light());
            ctx.all_styles_mut(|style| {
                style.visuals.window_fill = BG;
                style.visuals.panel_fill = BG;
                style.visuals.faint_bg_color = GRID;
                style.visuals.extreme_bg_color = FIELD_BG;
                style.visuals.text_edit_bg_color = Some(FIELD_BG);
                style.visuals.widgets.inactive.bg_fill = FIELD_BG;
                style.visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, FIELD_BORDER);
                style.visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, ACCENT);
                style.visuals.widgets.active.bg_stroke = Stroke::new(1.5, ACCENT);
                style.visuals.selection.bg_fill = ACCENT_SOFT;
                style.visuals.selection.stroke = Stroke::new(1.0, ACCENT);
                style.spacing.item_spacing = Vec2::new(8.0, 6.0);
                style.spacing.button_padding = Vec2::new(12.0, 8.0);
            });
            self.styled = true;
        }

        Panel::left("controls")
            .exact_size(390.0)
            .resizable(false)
            .frame(
                Frame::new()
                    .fill(PANEL)
                    .inner_margin(Margin::symmetric(24, 20)),
            )
            .show(ui, |ui| self.controls_ui(ui));

        CentralPanel::default()
            .frame(Frame::new().fill(BG).inner_margin(Margin::same(18)))
            .show(ui, |ui| self.graph_ui(ui));
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Линейная функция y = kx + b")
            .with_inner_size([1140.0, 740.0])
            .with_min_inner_size([980.0, 720.0]),
        ..Default::default()
    };

    eframe::run_native(
        "linear_function",
        options,
        Box::new(|_cc| Ok(Box::new(App::new()) as Box<dyn eframe::App>)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formula_cases() {
        assert_eq!(formula_text(2.0, 3.0), "y = 2x + 3");
        assert_eq!(formula_text(2.0, -3.0), "y = 2x - 3");
        assert_eq!(formula_text(1.0, 0.0), "y = x");
        assert_eq!(formula_text(0.0, 5.0), "y = 5");
        assert_eq!(unknown_formula_text(3.0), "y = kx + 3");
        assert_eq!(unknown_formula_text(0.0), "y = kx");
    }

    #[test]
    fn russian_input_is_normalized() {
        assert_eq!(normalize(" к "), "k");
        assert_eq!(normalize("−3"), "-3");
        assert_eq!(normalize("2,5"), "2.5");
    }

    #[test]
    fn calculation_cases() {
        let k = 2.0;
        let b = 3.0;
        assert_eq!(fmt_num(k * 4.0 + b), "11");
        assert_eq!(fmt_num(k * 4.0 - 3.0), "5");
        assert_eq!(fmt_num((11.0 - 3.0) / 4.0), "2");
    }
}
