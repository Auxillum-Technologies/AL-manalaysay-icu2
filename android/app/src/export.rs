//! The dosing table export: an .xlsx workbook with the website export rows.

use std::path::{Path, PathBuf};

use icudrip_core::table::{export_rows, DosingTable};
use rust_xlsxwriter::{Format, Workbook, XlsxError};

pub const XLSX_MIME: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet";

/// The file name for a table, for example "ICU-Drip-dopamine-dosing-table.xlsx".
pub fn file_name(table: &DosingTable) -> String {
    let key: String = table
        .drug
        .key
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect();
    format!("ICU-Drip-{key}-dosing-table.xlsx")
}

/// A cell that is a plain number is written as a number, so a spreadsheet can compute with it.
fn as_number(cell: &str) -> Option<f64> {
    let t = cell.trim();
    let plain = !t.is_empty()
        && t.chars()
            .all(|c| c.is_ascii_digit() || c == '.' || c == '-');
    if plain {
        t.parse::<f64>().ok().filter(|n| n.is_finite())
    } else {
        None
    }
}

/// Writes the workbook into `dir` and returns its path. None when the table has no rows.
pub fn write_xlsx(table: &DosingTable, dir: &Path) -> Result<Option<PathBuf>, XlsxError> {
    let rows = export_rows(table);
    if rows.is_empty() {
        return Ok(None);
    }
    let mut workbook = Workbook::new();
    let sheet = workbook.add_worksheet();
    sheet.set_name("Dosing Table")?;
    let title = Format::new().set_bold().set_font_size(14);
    let bold = Format::new().set_bold();
    let header = Format::new()
        .set_bold()
        .set_background_color("DBEAFE")
        .set_text_wrap();
    // The header row is the first row after the empty row.
    let header_row = rows
        .iter()
        .position(|r| r.is_empty())
        .map(|i| i + 1)
        .unwrap_or(usize::MAX);
    for (r, row) in rows.iter().enumerate() {
        for (c, cell) in row.iter().enumerate() {
            let (r16, c16) = (r as u32, c as u16);
            if r == 0 {
                sheet.write_string_with_format(r16, c16, cell, &title)?;
            } else if r < 4 {
                sheet.write_string_with_format(r16, c16, cell, &bold)?;
            } else if r == header_row {
                sheet.write_string_with_format(r16, c16, cell, &header)?;
            } else if let Some(n) = as_number(cell) {
                sheet.write_number(r16, c16, n)?;
            } else {
                sheet.write_string(r16, c16, cell)?;
            }
        }
    }
    for (c, width) in [18.0, 16.0, 18.0, 18.0, 22.0, 60.0].into_iter().enumerate() {
        sheet.set_column_width(c as u16, width)?;
    }
    std::fs::create_dir_all(dir).map_err(XlsxError::IoError)?;
    let path = dir.join(file_name(table));
    workbook.save(&path)?;
    Ok(Some(path))
}

#[cfg(test)]
mod tests {
    use super::*;
    use icudrip_core::session::Session;

    #[test]
    fn writes_a_workbook_for_a_dopamine_table() {
        let mut s = Session::new();
        s.open("dopamine");
        s.set_field("calcWeight", "70");
        let table = icudrip_core::table::dosing_table(&s).unwrap();
        let dir = std::env::temp_dir().join(format!("icudrip-export-test-{}", std::process::id()));
        let path = write_xlsx(&table, &dir).unwrap().unwrap();
        let bytes = std::fs::read(&path).unwrap();
        // An .xlsx file is a zip archive.
        assert_eq!(&bytes[..2], b"PK");
        assert_eq!(
            path.file_name().unwrap(),
            "ICU-Drip-dopamine-dosing-table.xlsx"
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn numbers_and_text() {
        assert_eq!(as_number("26.25"), Some(26.25));
        assert_eq!(as_number("5 mcg/kg/min"), None);
        assert_eq!(as_number("N/A"), None);
        assert_eq!(as_number(""), None);
    }
}
