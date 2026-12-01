//! The draw count, in the test-and-measurement build only.
//!
//! This module is compiled only with the `measure` feature, which is off by
//! default, so the shipped viewer contains neither this code nor the attribute
//! name. The count is a plain read-only attribute on the timeline element: the
//! number of completed grid draws. The frame-rate script and the viewer checks
//! wait for it to rise to know that a redraw has finished.

use web_sys::HtmlCanvasElement;

/// Records one more completed draw on the timeline element.
pub fn mark_draw_complete(canvas: &HtmlCanvasElement) {
    let count = canvas
        .get_attribute("data-draw-count")
        .and_then(|text| text.parse::<u64>().ok())
        .unwrap_or(0)
        + 1;
    canvas
        .set_attribute("data-draw-count", &count.to_string())
        .ok();
}
