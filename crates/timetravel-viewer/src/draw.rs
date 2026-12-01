//! Drawing the timeline on a Canvas 2D surface (BR7.5, BR7.9, NFR10.9).
//!
//! Everything drawn comes from [`ViewerState`]: the ruler marks, the rows and
//! the ticks at the pixel the viewport gives for each exact position, the
//! selection (a taller tick, a guide line through every row and a circled X
//! on each row that reaches it) and the tick focus (a bracket pair, with an X
//! inside when the focused tick is also the selected one, so it reads `[X]`).
//! Text is only ever drawn text; nothing here builds markup. Colours come from
//! the page's design tokens, so the light and dark themes need no code.

use timetravel_viewer_core::{
    DisplayedGrid, Layout, NO_GRID_YET, ROW_DIVISIONS, ViewerState, Viewport, rows, ruler_marks,
};
use wasm_bindgen::JsCast;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement};

const FONT: &str =
    "13px system-ui, -apple-system, 'Segoe UI', Roboto, Helvetica, Arial, sans-serif";
const MONO: &str = "700 14px ui-monospace, 'SF Mono', Menlo, Consolas, monospace";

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
    }
}

/// Everything one draw needs.
struct Scene<'a> {
    ctx: &'a CanvasRenderingContext2d,
    layout: Layout,
    colors: Palette,
    viewport: Option<&'a Viewport>,
    grid: Option<&'a DisplayedGrid>,
    state: &'a ViewerState,
}

impl Scene<'_> {
    fn text(&self, text: &str, x: f64, y: f64, color: &str, font: &str, align: &str) {
        self.ctx.set_fill_style_str(color);
        self.ctx.set_font(font);
        self.ctx.set_text_align(align);
        self.ctx.set_text_baseline("middle");
        self.ctx.fill_text(text, x, y).ok();
    }

    fn line(&self, from: (f64, f64), to: (f64, f64), color: &str, width: f64) {
        self.ctx.begin_path();
        self.ctx.set_stroke_style_str(color);
        self.ctx.set_line_width(width);
        self.ctx.move_to(from.0, from.1);
        self.ctx.line_to(to.0, to.1);
        self.ctx.stroke();
    }

    /// The canvas x of a position, if it is visible.
    fn x_of(&self, tick_time: &timetravel_viewer_core::Ratio) -> Option<f64> {
        let viewport = self.viewport?;
        viewport
            .contains(tick_time)
            .then(|| self.layout.label_width + viewport.x(tick_time, self.layout.track_width))
    }

    /// The canvas x of a tick of the grid, if it is visible.
    fn tick_x(&self, index: usize) -> Option<f64> {
        let tick = self.grid?.ticks().get(index)?;
        self.x_of(tick.time())
    }

    fn draw_ruler(&self) {
        let layout = &self.layout;
        let line = layout.ruler_line_height;
        self.text("Bar", 0.0, line / 2.0, &self.colors.muted, FONT, "left");
        self.text("Beat", 0.0, line * 1.5, &self.colors.muted, FONT, "left");
        let (Some(grid), Some(viewport)) = (self.grid, self.viewport) else {
            self.text(
                NO_GRID_YET,
                layout.label_width + 8.0,
                line / 2.0,
                &self.colors.text,
                FONT,
                "left",
            );
            return;
        };
        let marks = ruler_marks(grid, viewport, layout.track_width);
        for mark in &marks.bars {
            let x = layout.label_width + mark.x;
            self.line((x, 0.0), (x, line), &self.colors.border, 1.0);
            self.text(
                &mark.label,
                x + 6.0,
                line / 2.0,
                &self.colors.text,
                MONO,
                "left",
            );
        }
        for mark in &marks.beats {
            let x = layout.label_width + mark.x;
            self.line((x, line), (x, layout.height()), &self.colors.border, 1.0);
            self.text(
                &mark.label,
                x + 4.0,
                line * 1.5,
                &self.colors.text,
                MONO,
                "left",
            );
        }
    }

    fn draw_rows(&self) {
        let layout = &self.layout;
        for (row, spec) in rows().iter().enumerate() {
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
            self.text(
                &spec.label,
                0.0,
                top + layout.row_height / 2.0,
                &self.colors.muted,
                FONT,
                "left",
            );
        }
        let bottom = layout.height();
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
    }

    fn selected_index(&self) -> Option<usize> {
        let selection = self.state.navigation().selection()?;
        self.grid?.find(&selection.key)
    }

    fn draw_ticks(&self) {
        let Some(grid) = self.grid else { return };
        let layout = &self.layout;
        let selected = self.selected_index();
        for row in 0..ROW_DIVISIONS.len() {
            let top = layout.row_top(row);
            for &index in grid.row_ticks(row) {
                let Some(x) = self.tick_x(index) else {
                    continue;
                };
                let (rise, height, width, color) = if Some(index) == selected {
                    (3.0, layout.row_height - 6.0, 3.0, &self.colors.selected)
                } else {
                    (11.0, 14.0, 2.0, &self.colors.tick)
                };
                self.ctx.set_fill_style_str(color);
                self.ctx
                    .fill_rect(x - width / 2.0, top + rise, width, height);
            }
        }
    }

    /// The guide line through every row, and the circled X on each row that
    /// reaches the selected position.
    fn draw_selection(&self) {
        let (Some(grid), Some(index)) = (self.grid, self.selected_index()) else {
            return;
        };
        let Some(x) = self.tick_x(index) else { return };
        let Some(tick) = grid.ticks().get(index) else {
            return;
        };
        let layout = &self.layout;
        let _ = self
            .ctx
            .set_line_dash(&js_sys::Array::of2(&4.0.into(), &3.0.into()));
        self.line(
            (x, layout.ruler_height()),
            (x, layout.height()),
            &self.colors.selected,
            2.0,
        );
        let _ = self.ctx.set_line_dash(&js_sys::Array::new());
        let focus_row = self
            .state
            .navigation()
            .focus()
            .map(|focus| (focus.row, &focus.key));
        for (row, division) in ROW_DIVISIONS.iter().enumerate() {
            if !tick.reaches(*division) {
                continue;
            }
            // A focused and selected tick is drawn as [X] by the focus pass.
            if focus_row == Some((row, tick.key())) {
                continue;
            }
            let y = layout.row_top(row) + layout.row_height / 2.0;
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

    /// The focus bracket: `[ | ]` around the focused tick, with an X inside
    /// (`[X]`) when that tick is also the selected one.
    fn draw_focus(&self) {
        let (Some(grid), Some(focus)) = (self.grid, self.state.navigation().focus()) else {
            return;
        };
        let Some(index) = grid.find(&focus.key) else {
            return;
        };
        let Some(x) = self.tick_x(index) else { return };
        let layout = &self.layout;
        let (top, bottom) = (
            layout.row_top(focus.row) + 5.0,
            layout.row_top(focus.row) + layout.row_height - 5.0,
        );
        let color = &self.colors.focus;
        for side in [-1.0, 1.0] {
            self.ctx.begin_path();
            self.ctx.set_stroke_style_str(color);
            self.ctx.set_line_width(2.0);
            self.ctx.move_to(x + side * 9.0, top);
            self.ctx.line_to(x + side * 14.0, top);
            self.ctx.line_to(x + side * 14.0, bottom);
            self.ctx.line_to(x + side * 9.0, bottom);
            self.ctx.stroke();
        }
        let selected_here = self
            .state
            .navigation()
            .selection()
            .is_some_and(|selection| selection.key == focus.key);
        if selected_here {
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
    let layout = Layout::STANDARD;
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
    let colors = palette(canvas);
    ctx.set_fill_style_str(&colors.background);
    ctx.fill_rect(0.0, 0.0, layout.width(), layout.height());
    let scene = Scene {
        ctx: &ctx,
        layout,
        colors,
        viewport: state.viewport(),
        grid: state.grid(),
        state,
    };
    scene.draw_rows();
    scene.draw_ruler();
    scene.draw_ticks();
    scene.draw_selection();
    scene.draw_focus();
}
