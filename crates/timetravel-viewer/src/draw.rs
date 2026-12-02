//! Drawing the timeline on a Canvas 2D surface (BR7.5, BR7.9, NFR10.9; FD T1,
//! T2, T7 to T11; PD8).
//!
//! The page decides nothing here: [`ViewerState::drawing`] builds the drawing
//! plan (a pure list of shapes, in CSS pixels inside the track) and this module
//! replays it. Every row state has its own mark **and** its own words (NFR6.2):
//! ticks, a density band, a hatched unavailable span, a dotted baseline for a
//! waiting row, a dashed one with a square marker for a load failure, and a
//! solid baseline with a round marker for an over-budget row. Text is only ever
//! drawn text; nothing here builds markup. Colours come from the page's design
//! tokens, so the light and dark themes need no code. All ticks of one style
//! are one path filled once (PD8).

use timetravel_viewer_core::{DrawingPlan, Layout, NO_GRID_YET, Shape, ViewerState};
use wasm_bindgen::JsCast;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement};

const FONT: &str =
    "13px system-ui, -apple-system, 'Segoe UI', Roboto, Helvetica, Arial, sans-serif";
const SMALL: &str =
    "11px system-ui, -apple-system, 'Segoe UI', Roboto, Helvetica, Arial, sans-serif";
const MONO: &str = "700 14px ui-monospace, 'SF Mono', Menlo, Consolas, monospace";
const MONO_SMALL: &str = "700 12px ui-monospace, 'SF Mono', Menlo, Consolas, monospace";

/// Where a row state's baseline and its text lines sit in the 36 px row.
const BASELINE: f64 = 31.0;
const TEXT_LINES: [f64; 2] = [10.0, 21.0];

/// The colours, read from the page's CSS custom properties.
struct Palette {
    background: String,
    surface: String,
    text: String,
    muted: String,
    border: String,
    tick: String,
    selected: String,
    focus: String,
    error: String,
}

fn palette(canvas: &HtmlCanvasElement) -> Palette {
    let style =
        web_sys::window().and_then(|window| window.get_computed_style(canvas).ok().flatten());
    let token = |name: &str, fallback: &str| {
        style
            .as_ref()
            .and_then(|style| style.get_property_value(name).ok())
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| fallback.to_owned())
    };
    Palette {
        background: token("--bg", "#FFFFFF"),
        surface: token("--surface", "#F3F5F8"),
        text: token("--text", "#1B1F24"),
        muted: token("--muted", "#4A5260"),
        border: token("--border", "#7A8494"),
        tick: token("--tick", "#3A4350"),
        selected: token("--selected", "#0B57B7"),
        focus: token("--focus", "#B45300"),
        error: token("--error", "#B3261E"),
    }
}

/// Everything one draw needs.
struct Scene<'a> {
    ctx: &'a CanvasRenderingContext2d,
    layout: Layout,
    colors: Palette,
    /// The committed rows, top to bottom.
    rows: Vec<u64>,
}

/// The ticks of the plan, gathered so each style is one path (PD8).
#[derive(Default)]
struct Ticks {
    normal: Vec<(f64, f64)>,
    tall: Vec<(f64, f64)>,
}

impl Scene<'_> {
    fn text(&self, text: &str, x: f64, y: f64, color: &str, font: &str, align: &str) {
        self.ctx.set_fill_style_str(color);
        self.ctx.set_font(font);
        self.ctx.set_text_align(align);
        self.ctx.set_text_baseline("middle");
        self.ctx.fill_text(text, x, y).ok();
    }

    fn width_of(&self, text: &str, font: &str) -> f64 {
        self.ctx.set_font(font);
        self.ctx.measure_text(text).map_or(0.0, |m| m.width())
    }

    fn line(&self, from: (f64, f64), to: (f64, f64), color: &str, width: f64) {
        self.ctx.begin_path();
        self.ctx.set_stroke_style_str(color);
        self.ctx.set_line_width(width);
        self.ctx.move_to(from.0, from.1);
        self.ctx.line_to(to.0, to.1);
        self.ctx.stroke();
    }

    fn dash(&self, on: f64, off: f64) {
        let _ = self
            .ctx
            .set_line_dash(&js_sys::Array::of2(&on.into(), &off.into()));
    }

    fn solid(&self) {
        let _ = self.ctx.set_line_dash(&js_sys::Array::new());
    }

    /// The canvas x of a pixel of the track.
    fn cx(&self, x: f64) -> f64 {
        self.layout.label_width + x
    }

    /// The top of a row, by its division.
    fn top(&self, division: u64) -> Option<f64> {
        let row = self.rows.iter().position(|&row| row == division)?;
        Some(self.layout.row_top(row))
    }

    /// The text cut into at most `lines` lines of at most `width` pixels, the
    /// last ending in an ellipsis when words were left out.
    fn wrap(&self, text: &str, width: f64, lines: usize, font: &str) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        let mut current = String::new();
        let mut used = 0_usize;
        for word in text.split_whitespace() {
            let candidate = if current.is_empty() {
                word.to_owned()
            } else {
                format!("{current} {word}")
            };
            if current.is_empty() || self.width_of(&candidate, font) <= width {
                current = candidate;
                used += 1;
                continue;
            }
            out.push(std::mem::take(&mut current));
            if out.len() == lines {
                break;
            }
            current = word.to_owned();
            used += 1;
        }
        if out.len() < lines && !current.is_empty() {
            out.push(current);
        }
        if used < text.split_whitespace().count()
            && let Some(last) = out.last_mut()
        {
            while !last.is_empty() && self.width_of(&format!("{last}…"), font) > width {
                last.pop();
            }
            last.push('…');
        }
        out
    }

    /// Text of a row state inside `[x0, x1]` of the row at `top`.
    fn state_text(&self, text: &str, (x0, x1): (f64, f64), top: f64, color: &str) {
        let width = (x1 - x0 - 12.0).max(0.0);
        if width < 20.0 {
            return;
        }
        self.ctx.save();
        self.ctx.begin_path();
        self.ctx
            .rect(self.cx(x0), top, x1 - x0, self.layout.row_height);
        self.ctx.clip();
        for (line, y) in self
            .wrap(text, width, TEXT_LINES.len(), SMALL)
            .iter()
            .zip(TEXT_LINES)
        {
            self.text(line, self.cx(x0) + 6.0, top + y, color, SMALL, "left");
        }
        self.ctx.restore();
    }

    /// The static scaffolding: a band for every row, the frame around them.
    fn draw_rows(&self) {
        let layout = &self.layout;
        for row in 0..self.rows.len() {
            let top = layout.row_top(row);
            self.ctx.set_fill_style_str(&self.colors.surface);
            self.ctx.fill_rect(
                layout.label_width,
                top,
                layout.track_width,
                layout.row_height,
            );
            self.line(
                (layout.label_width, top),
                (layout.label_width + layout.track_width, top),
                &self.colors.border,
                1.0,
            );
        }
        let bottom = layout.rows_bottom();
        for x in [layout.label_width, layout.width()] {
            self.line(
                (x, layout.ruler_height()),
                (x, bottom),
                &self.colors.border,
                1.0,
            );
        }
        self.line(
            (layout.label_width, bottom),
            (layout.width(), bottom),
            &self.colors.border,
            1.0,
        );
        let line = layout.ruler_line_height;
        self.text("Bar", 0.0, line / 2.0, &self.colors.muted, FONT, "left");
        self.text("Beat", 0.0, line * 1.5, &self.colors.muted, FONT, "left");
    }

    /// The scrollbar strip under the rows (T11).
    fn draw_scrollbar(&self, x: f64, width: f64) {
        let layout = &self.layout;
        let (top, height) = (layout.scrollbar_top(), Layout::SCROLLBAR_HEIGHT);
        self.ctx.set_fill_style_str(&self.colors.surface);
        self.ctx.fill_rect(
            layout.label_width,
            top + 3.0,
            layout.track_width,
            height - 6.0,
        );
        self.ctx.set_fill_style_str(&self.colors.border);
        self.ctx
            .fill_rect(self.cx(x), top + 3.0, width, height - 6.0);
    }

    /// The ruler shapes: bar and beat marks, frame labels, the hidden-labels
    /// note (T2, A6). `mark` is the text of the mark a frame label follows.
    fn draw_ruler_shape(&self, shape: &Shape, mark: &mut String) {
        let layout = &self.layout;
        let line = layout.ruler_line_height;
        match shape {
            Shape::RulerBar { x, label } => {
                let x = self.cx(*x);
                self.line((x, 0.0), (x, line), &self.colors.border, 1.0);
                self.text(label, x + 6.0, line / 2.0, &self.colors.text, MONO, "left");
                label.clone_into(mark);
            }
            Shape::RulerBeat { x, label } => {
                let x = self.cx(*x);
                self.line(
                    (x, line),
                    (x, layout.rows_bottom()),
                    &self.colors.border,
                    1.0,
                );
                self.text(label, x + 4.0, line * 1.5, &self.colors.text, MONO, "left");
                label.clone_into(mark);
            }
            Shape::RulerFrame { x, beat, label } => {
                let (y, gap) = if *beat {
                    (line * 1.5, 4.0)
                } else {
                    (line / 2.0, 6.0)
                };
                let at = self.cx(*x) + gap + self.width_of(mark, MONO) + 8.0;
                self.text(label, at, y, &self.colors.muted, MONO_SMALL, "left");
            }
            Shape::BeatLabelsHidden { text } => {
                self.text(
                    text,
                    layout.width() - 8.0,
                    line * 1.5,
                    &self.colors.muted,
                    FONT,
                    "right",
                );
            }
            _ => {}
        }
    }

    /// The row-state shapes (T1): each has its own mark and its own words.
    fn draw_state_shape(&self, shape: &Shape) {
        let layout = &self.layout;
        match shape {
            Shape::DensityBand { division, text } => {
                let Some(top) = self.top(*division) else {
                    return;
                };
                self.ctx.set_global_alpha(0.2);
                self.ctx.set_fill_style_str(&self.colors.tick);
                self.ctx.fill_rect(
                    layout.label_width,
                    top + 4.0,
                    layout.track_width,
                    layout.row_height - 8.0,
                );
                self.ctx.set_global_alpha(1.0);
                self.text(
                    text,
                    self.cx(layout.track_width / 2.0),
                    top + layout.row_height / 2.0,
                    &self.colors.text,
                    SMALL,
                    "center",
                );
            }
            Shape::Hatched {
                division,
                x0,
                x1,
                text,
                ..
            } => {
                if let Some(top) = self.top(*division) {
                    self.hatch(*x0, *x1, top);
                    self.state_text(text, (*x0, *x1), top, &self.colors.text);
                }
            }
            Shape::Waiting {
                division,
                x0,
                x1,
                text,
            } => {
                if let Some(top) = self.top(*division) {
                    self.dash(2.0, 5.0);
                    self.baseline((*x0, *x1), top, &self.colors.muted);
                    self.solid();
                    self.state_text(text, (*x0, *x1), top, &self.colors.muted);
                }
            }
            Shape::LoadFailed {
                division,
                x0,
                x1,
                text,
            } => {
                if let Some(top) = self.top(*division) {
                    self.dash(10.0, 4.0);
                    self.baseline((*x0, *x1), top, &self.colors.error);
                    self.solid();
                    self.ctx.set_fill_style_str(&self.colors.error);
                    self.ctx
                        .fill_rect(self.cx(*x0), top + BASELINE - 4.0, 8.0, 8.0);
                    self.state_text(text, (*x0 + 10.0, *x1), top, &self.colors.error);
                }
            }
            Shape::OverBudget {
                division,
                x0,
                x1,
                text,
                ..
            } => {
                let Some(top) = self.top(*division) else {
                    return;
                };
                // Solid baseline, round marker: both over-budget kinds (the
                // text says which).
                self.baseline((*x0, *x1), top, &self.colors.focus);
                self.ctx.begin_path();
                self.ctx.set_fill_style_str(&self.colors.focus);
                self.ctx
                    .arc(
                        self.cx(*x0) + 5.0,
                        top + BASELINE,
                        4.0,
                        0.0,
                        std::f64::consts::TAU,
                    )
                    .ok();
                self.ctx.fill();
                self.state_text(text, (*x0 + 10.0, *x1), top, &self.colors.text);
            }
            _ => {}
        }
    }

    fn baseline(&self, (x0, x1): (f64, f64), top: f64, color: &str) {
        self.line(
            (self.cx(x0), top + BASELINE),
            (self.cx(x1), top + BASELINE),
            color,
            2.0,
        );
    }

    /// Diagonal hatching over `[x0, x1]` of a row (an unavailable span).
    fn hatch(&self, x0: f64, x1: f64, top: f64) {
        let height = self.layout.row_height;
        self.ctx.save();
        self.ctx.begin_path();
        self.ctx
            .rect(self.cx(x0), top + 2.0, (x1 - x0).max(0.0), height - 4.0);
        self.ctx.clip();
        self.ctx.set_global_alpha(0.12);
        self.ctx.set_fill_style_str(&self.colors.tick);
        self.ctx.fill_rect(self.cx(x0), top, x1 - x0, height);
        self.ctx.set_global_alpha(0.7);
        self.ctx.begin_path();
        self.ctx.set_stroke_style_str(&self.colors.border);
        self.ctx.set_line_width(1.0);
        let mut x = self.cx(x0) - height;
        while x < self.cx(x1) {
            self.ctx.move_to(x, top + height);
            self.ctx.line_to(x + height, top);
            x += 7.0;
        }
        self.ctx.stroke();
        self.ctx.restore();
    }

    /// One frame of the single-frame inset (T7): a mark, taller and in the
    /// selection colour when a tick lies on it, and its label.
    fn frame_mark(&self, x: f64, label: Option<&str>, has_tick: bool) {
        let top = self.layout.inset_top();
        let x = self.cx(x);
        let (from, to, color, width) = if has_tick {
            (top + 22.0, top + 50.0, &self.colors.selected, 2.0)
        } else {
            (top + 30.0, top + 46.0, &self.colors.tick, 1.0)
        };
        self.line((x, from), (x, to), color, width);
        if let Some(label) = label {
            self.text(
                label,
                x,
                top + 64.0,
                &self.colors.text,
                MONO_SMALL,
                "center",
            );
        }
    }

    fn draw_ticks(&self, ticks: &Ticks) {
        let layout = &self.layout;
        self.ctx.begin_path();
        for &(x, top) in &ticks.normal {
            self.ctx.rect(x - 1.0, top + 11.0, 2.0, 14.0);
        }
        self.ctx.set_fill_style_str(&self.colors.tick);
        self.ctx.fill();
        self.ctx.begin_path();
        for &(x, top) in &ticks.tall {
            self.ctx
                .rect(x - 1.5, top + 3.0, 3.0, layout.row_height - 6.0);
        }
        self.ctx.set_fill_style_str(&self.colors.selected);
        self.ctx.fill();
    }

    /// The guide line, the selection markers and the focus brackets, as the
    /// plan supplies them (T9): a circled X on each row that reaches the
    /// selection, `[X]` where the focused tick is the selected one.
    fn draw_supplied(&self, plan: &DrawingPlan) {
        let layout = &self.layout;
        let both: Vec<(u64, f64)> = plan
            .shapes
            .iter()
            .filter_map(|shape| match shape {
                Shape::SelectionMarker {
                    division,
                    x,
                    also_focused: true,
                } => Some((*division, *x)),
                _ => None,
            })
            .collect();
        for shape in &plan.shapes {
            match shape {
                Shape::GuideLine { x } => {
                    let x = self.cx(*x);
                    self.dash(4.0, 3.0);
                    self.line(
                        (x, layout.ruler_height()),
                        (x, layout.rows_bottom()),
                        &self.colors.selected,
                        2.0,
                    );
                    self.solid();
                }
                Shape::SelectionMarker {
                    division,
                    x,
                    also_focused: false,
                } => {
                    if let Some(top) = self.top(*division) {
                        let (x, y) = (self.cx(*x), top + layout.row_height / 2.0);
                        self.ctx.begin_path();
                        self.ctx.set_fill_style_str(&self.colors.background);
                        self.ctx.set_stroke_style_str(&self.colors.selected);
                        self.ctx.set_line_width(2.0);
                        self.ctx.arc(x, y, 11.0, 0.0, std::f64::consts::TAU).ok();
                        self.ctx.fill();
                        self.ctx.stroke();
                        self.text("X", x, y, &self.colors.selected, MONO, "center");
                    }
                }
                Shape::FocusBracket { division, x } => {
                    if let Some(top) = self.top(*division) {
                        let selected_too = both.contains(&(*division, *x));
                        self.focus_bracket(self.cx(*x), top, selected_too);
                    }
                }
                Shape::FocusSpanBracket { division, x0, x1 } => {
                    if let Some(top) = self.top(*division) {
                        // Around the hatched area, which the plan clipped to the
                        // track.
                        self.dashed_bracket(self.cx(*x0), self.cx(*x1), top);
                    }
                }
                Shape::FocusStatusBracket { division } => {
                    if let Some(top) = self.top(*division) {
                        // Around the row's label cell: its words are spoken and
                        // shown outside the canvas (FD F1, F4).
                        self.dashed_bracket(1.0, layout.label_width - 1.0, top);
                    }
                }
                _ => {}
            }
        }
    }

    /// A dashed focus bracket from `left` to `right` (canvas pixels) around a
    /// row's cell: the span's hatched area or the row's label (FD F4). The dash
    /// and the focus colour are the cue, so it differs from the hatching and the
    /// solid borders around it by shape as well as colour.
    fn dashed_bracket(&self, left: f64, right: f64, row_top: f64) {
        let (top, bottom) = (row_top + 3.0, row_top + self.layout.row_height - 3.0);
        self.ctx.set_stroke_style_str(&self.colors.focus);
        self.ctx.set_line_width(2.0);
        self.dash(5.0, 3.0);
        self.ctx
            .stroke_rect(left, top, (right - left).max(0.0), bottom - top);
        self.solid();
    }

    /// The focus bracket: `[ | ]` around the focused tick, with an X inside
    /// (`[X]`) when that tick is also the selected one.
    fn focus_bracket(&self, x: f64, row_top: f64, selected_too: bool) {
        let (top, bottom) = (row_top + 5.0, row_top + self.layout.row_height - 5.0);
        for side in [-1.0, 1.0] {
            self.ctx.begin_path();
            self.ctx.set_stroke_style_str(&self.colors.focus);
            self.ctx.set_line_width(2.0);
            self.ctx.move_to(x + side * 9.0, top);
            self.ctx.line_to(x + side * 14.0, top);
            self.ctx.line_to(x + side * 14.0, bottom);
            self.ctx.line_to(x + side * 9.0, bottom);
            self.ctx.stroke();
        }
        if selected_too {
            self.ctx.set_fill_style_str(&self.colors.background);
            self.ctx
                .fill_rect(x - 7.0, top + 2.0, 14.0, bottom - top - 4.0);
            self.text(
                "X",
                x,
                (top + bottom) / 2.0,
                &self.colors.selected,
                MONO,
                "center",
            );
        }
    }

    /// The previous-result border and label, at full strength (T10).
    fn draw_previous(&self, shape: &Shape) {
        let layout = &self.layout;
        let line = layout.ruler_line_height;
        match shape {
            Shape::PreviousBorder => {
                self.ctx.set_stroke_style_str(&self.colors.selected);
                self.ctx.set_line_width(3.0);
                self.ctx
                    .stroke_rect(1.5, 1.5, layout.width() - 3.0, layout.height() - 3.0);
            }
            Shape::PreviousLabel { text } => {
                let width = self.width_of(text, FONT) + 12.0;
                self.ctx.set_fill_style_str(&self.colors.background);
                self.ctx
                    .fill_rect(layout.width() - width - 6.0, 3.0, width, line - 6.0);
                self.text(
                    text,
                    layout.width() - 12.0,
                    line / 2.0,
                    &self.colors.selected,
                    FONT,
                    "right",
                );
            }
            _ => {}
        }
    }

    /// Replays the plan: the grid shapes at the plan's strength (75% for a
    /// previous result), the previous-result border and label at full strength,
    /// then what U6 supplies.
    fn replay(&self, plan: &DrawingPlan) {
        let strength = plan
            .shapes
            .iter()
            .find_map(|shape| match shape {
                Shape::GridStrength { percent } => Some(f64::from(*percent) / 100.0),
                _ => None,
            })
            .unwrap_or(1.0);
        let (mut mark, mut ticks) = (String::new(), Ticks::default());
        for shape in &plan.shapes {
            match shape {
                Shape::PreviousBorder | Shape::PreviousLabel { .. } => {
                    self.ctx.set_global_alpha(1.0);
                    self.draw_previous(shape);
                    continue;
                }
                Shape::ScrollbarThumb { x, width } => {
                    self.ctx.set_global_alpha(1.0);
                    self.draw_scrollbar(*x, *width);
                    continue;
                }
                Shape::Tick { division, x, tall } => {
                    if let Some(top) = self.top(*division) {
                        let point = (self.cx(*x), top);
                        if *tall {
                            ticks.tall.push(point);
                        } else {
                            ticks.normal.push(point);
                        }
                    }
                    continue;
                }
                Shape::FrameMark {
                    x, label, has_tick, ..
                } => {
                    self.ctx.set_global_alpha(1.0);
                    self.frame_mark(*x, label.as_deref(), *has_tick);
                    continue;
                }
                _ => {}
            }
            self.ctx.set_global_alpha(strength);
            self.draw_ruler_shape(shape, &mut mark);
            self.draw_state_shape(shape);
        }
        self.ctx.set_global_alpha(strength);
        self.draw_ticks(&ticks);
        self.ctx.set_global_alpha(1.0);
        if self.layout.inset {
            self.text(
                "Frame",
                0.0,
                self.layout.inset_top() + 64.0,
                &self.colors.muted,
                FONT,
                "left",
            );
        }
        self.draw_supplied(plan);
    }
}

fn context(canvas: &HtmlCanvasElement) -> Option<CanvasRenderingContext2d> {
    canvas
        .get_context("2d")
        .ok()
        .flatten()
        .and_then(|context| context.dyn_into::<CanvasRenderingContext2d>().ok())
}

/// Draws the whole timeline for the current state.
pub fn draw(canvas: &HtmlCanvasElement, state: &ViewerState) {
    let Some(ctx) = context(canvas) else { return };
    let layout = state.layout();
    let ratio = web_sys::window().map_or(1.0, |window| window.device_pixel_ratio().max(1.0));
    // Resizing the backing store clears it, so only do it when it changes.
    let (wide, high) = (
        (layout.width() * ratio).round() as u32,
        (layout.height() * ratio).round() as u32,
    );
    if canvas.width() != wide {
        canvas.set_width(wide);
    }
    if canvas.height() != high {
        canvas.set_height(high);
    }
    ctx.set_transform(ratio, 0.0, 0.0, ratio, 0.0, 0.0).ok();
    ctx.set_global_alpha(1.0);
    let colors = palette(canvas);
    ctx.set_fill_style_str(&colors.background);
    ctx.fill_rect(0.0, 0.0, layout.width(), layout.height());
    let scene = Scene {
        ctx: &ctx,
        layout,
        colors,
        rows: state.session().row_list().committed().to_vec(),
    };
    scene.draw_rows();
    if state.viewport().is_none() {
        scene.text(
            NO_GRID_YET,
            layout.label_width + 8.0,
            layout.ruler_line_height / 2.0,
            &scene.colors.text,
            FONT,
            "left",
        );
        return;
    }
    scene.replay(&state.drawing());
}
