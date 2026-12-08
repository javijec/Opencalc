//! MDI arrangement in logical pixels, without any renderer.
use crate::types::DocumentWindow;

pub fn tile(documents: &mut [DocumentWindow], width: i32, height: i32) {
    let n = documents.len();
    if n == 0 || width <= 0 || height <= 0 { return; }
    let cols = (if n < 3 { n } else { 2 }).min(width as usize);
    let rows = n.div_ceil(cols);
    let boundary = |i: usize, count: usize, extent: i32| {
        (i as i64 * i64::from(extent) / count as i64) as i32
    };
    for (i, d) in documents.iter_mut().enumerate() {
        let col = i % cols;
        let row = i / cols;
        let g = &mut d.geometry;
        g.px = boundary(col, cols, width);
        g.py = boundary(row, rows, height).min(height - 1);
        g.w = (boundary(col + 1, cols, width) - g.px).max(1);
        g.h = (boundary(row + 1, rows, height) - g.py).max(1);
        d.minimized = false;
        d.maximized = false;
    }
}
pub fn cascade(documents: &mut [DocumentWindow], width: i32, height: i32) {
    if width <= 0 || height <= 0 || documents.is_empty() { return; }
    let steps = documents.len().saturating_sub(1).max(1) as i64;
    let margin_x = 20.min(width / 10);
    let margin_y = 20.min(height / 10);
    let step_x = 30.min(i64::from((width / 3 - margin_x).max(0)) / steps) as i32;
    let step_y = 30.min(i64::from((height / 3 - margin_y).max(0)) / steps) as i32;
    for (i, d) in documents.iter_mut().enumerate() {
        let g = &mut d.geometry;
        g.px = margin_x + i as i32 * step_x;
        g.py = margin_y + i as i32 * step_y;
        g.w = g.w.clamp(1, width - g.px);
        g.h = g.h.clamp(1, height - g.py);
        d.minimized = false;
        d.maximized = false;
    }
}
