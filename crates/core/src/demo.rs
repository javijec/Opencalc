//! Sample-only worksheet preview; real per-workbook data is a later phase.
//! Preserves the existing shared demo rows deliberately, not a scientific data model.
use crate::types::SheetRow;
pub fn rows() -> Vec<SheetRow> {
    (1..=48).map(|n| {
        let x = n as f64 / 5.;
        let y = (-x / 5.).exp() * (x * 2.).sin();
        SheetRow { index: n, x: format!("{x:.2}"), y: format!("{y:.5}"), z: String::new() }
    }).collect()
}
pub fn edit_cell(rows: &mut [SheetRow], row: i32, column: i32, text: String) {
    let Ok(row) = usize::try_from(row) else { return };
    if let Some(data) = rows.get_mut(row) {
        match column { 0 => data.x = text, 1 => data.y = text, 2 => data.z = text, _ => {} }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn edit() {
        let mut rows = rows();
        edit_cell(&mut rows, 0, 1, "42".into());
        assert_eq!(rows[0].y, "42");
        let before = rows.clone();
        edit_cell(&mut rows, -1, 1, "bad".into());
        edit_cell(&mut rows, 0, 9, "bad".into());
        assert_eq!(before, rows);
    }
}
