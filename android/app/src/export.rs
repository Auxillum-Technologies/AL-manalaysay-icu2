//! The dosing table export: an .xlsx workbook with the website export rows.

use std::path::{Path, PathBuf};

use icudrip_core::table::{export_rows, DosingTable};
use rust_xlsxwriter::{Format, Workbook, XlsxError};

pub const XLSX_MIME: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet";

/// The file name for a table, for example "ICU-Drip-norepinephrine-dosing-table.xlsx".
/// It uses the generic drug name, never the drug key, which is a brand name for some drugs
/// ("levophed", "cordarone", "isoket", "precedex"; Android 0.1 review finding F7).
pub fn file_name(table: &DosingTable) -> String {
    format!("ICU-Drip-{}-dosing-table.xlsx", slug(table.drug.name))
}

/// Lowercase ASCII letters and digits, with one "-" for each run of other characters.
/// A subscript digit is a digit ("MgSO₄" gives "mgso4").
fn slug(name: &str) -> String {
    let mut out = String::new();
    for c in name.chars() {
        let c = match c {
            '₀'..='₉' => char::from(b'0' + (c as u32 - '₀' as u32) as u8),
            c => c.to_ascii_lowercase(),
        };
        if c.is_ascii_alphanumeric() {
            out.push(c);
        } else if !out.is_empty() && !out.ends_with('-') {
            out.push('-');
        }
    }
    out.trim_end_matches('-').to_string()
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

    /// Opens `drug`, plays `steps`, and returns its dosing table.
    fn table_for(drug: &str, steps: &[(&str, &str)]) -> DosingTable {
        let mut s = Session::new();
        assert!(s.open(drug), "{drug}");
        for (id, v) in steps {
            assert!(s.set_field(id, v), "{drug} {id}");
        }
        icudrip_core::table::dosing_table(&s).expect("table")
    }

    // Android 0.1 review finding F7: the file name uses the generic drug name, never a
    // brand key (levophed, cordarone, isoket, precedex).
    #[test]
    fn the_file_name_uses_the_generic_name() {
        for (drug, steps, name) in [
            ("levophed", vec![("calcWeight", "70")], "norepinephrine"),
            ("cordarone", vec![], "amiodarone"),
            ("isoket", vec![], "isosorbide-dinitrate"),
            ("precedex", vec![("calcWeight", "70")], "dexmedetomidine"),
            ("dopamine", vec![("calcWeight", "70")], "dopamine"),
            ("magnesium", vec![], "mgso4"),
            ("heparin", vec![], "heparin"),
            (
                "tabletCalc",
                vec![("basicAvailableDose", "500")],
                "tablet-calculation",
            ),
            (
                "ivFlowRate",
                vec![("basicTotalVol", "1000")],
                "iv-flow-rate-ml-hr",
            ),
        ] {
            let t = table_for(drug, &steps);
            assert_eq!(
                file_name(&t),
                format!("ICU-Drip-{name}-dosing-table.xlsx"),
                "{drug}"
            );
        }
    }

    /// The cells of the first sheet by reference ("A1"): text, or the number of a number cell.
    #[derive(Debug, PartialEq)]
    enum Cell {
        Text(String),
        Number(f64),
    }

    fn read_cells(path: &Path) -> (String, std::collections::BTreeMap<String, Cell>) {
        use std::io::Read;
        let mut zip = zip::ZipArchive::new(std::fs::File::open(path).unwrap()).unwrap();
        let mut part = |name: &str| {
            let mut text = String::new();
            zip.by_name(name)
                .unwrap()
                .read_to_string(&mut text)
                .unwrap();
            text
        };
        let workbook = part("xl/workbook.xml");
        let shared = part("xl/sharedStrings.xml");
        let sheet = part("xl/worksheets/sheet1.xml");
        let doc = roxmltree::Document::parse(&workbook).unwrap();
        let sheet_name = doc
            .descendants()
            .find(|n| n.has_tag_name("sheet"))
            .and_then(|n| n.attribute("name"))
            .unwrap()
            .to_string();
        let doc = roxmltree::Document::parse(&shared).unwrap();
        let strings: Vec<String> = doc
            .descendants()
            .filter(|n| n.has_tag_name("si"))
            .map(|si| {
                si.descendants()
                    .filter(|n| n.has_tag_name("t"))
                    .filter_map(|t| t.text())
                    .collect()
            })
            .collect();
        let doc = roxmltree::Document::parse(&sheet).unwrap();
        let mut cells = std::collections::BTreeMap::new();
        for c in doc.descendants().filter(|n| n.has_tag_name("c")) {
            assert!(
                !c.children().any(|n| n.has_tag_name("f")),
                "a cell has a formula"
            );
            let reference = c.attribute("r").unwrap().to_string();
            let Some(v) = c
                .children()
                .find(|n| n.has_tag_name("v"))
                .and_then(|n| n.text())
            else {
                continue;
            };
            let cell = match c.attribute("t") {
                Some("s") => Cell::Text(strings[v.parse::<usize>().unwrap()].clone()),
                None | Some("n") => Cell::Number(v.parse().unwrap()),
                Some(other) => panic!("cell {reference} has type {other}"),
            };
            cells.insert(reference, cell);
        }
        (sheet_name, cells)
    }

    // Android 0.1 review finding F13: read the cells of the written file back. Expected
    // values from the formula: Dopamine 800 mcg/mL (200 mg in 250 mL), 55 kg,
    // 1 mcg/kg/min: 1 x 55 x 60 / 800 = 4.125 mL/hr, shown as 4.13. Macro drip (15 gtt/mL):
    // 4.125 x 15 / 60 = 1.03125 gtt/min, shown as 1.03.
    #[test]
    fn the_workbook_cells_hold_the_table() {
        let table = table_for("dopamine", &[("calcWeight", "55")]);
        let dir = std::env::temp_dir().join(format!("icudrip-cells-test-{}", std::process::id()));
        let path = write_xlsx(&table, &dir).unwrap().unwrap();
        let (sheet, cells) = read_cells(&path);
        std::fs::remove_dir_all(&dir).unwrap();
        let text = |r: &str| match cells.get(r) {
            Some(Cell::Text(t)) => t.clone(),
            other => panic!("{r}: {other:?}"),
        };
        assert_eq!(sheet, "Dosing Table");
        assert_eq!(text("A1"), "Al ICU Calculator - Bedside Dosing Table");
        assert_eq!(text("A2"), "Medication: Dopamine (Dopamine HCl)");
        assert!(text("A3").contains("800 mcg/mL"), "{}", text("A3"));
        assert_eq!(text("A4"), "Patient Weight: 55 kg");
        assert!(!cells.keys().any(|r| r.ends_with('5') && r.len() == 2));
        assert_eq!(text("A6"), "Dose (mcg/kg/min)");
        assert_eq!(text("B6"), "Flow Rate (mL/hr)");
        let row = (7..40)
            .find(|r| cells.get(&format!("A{r}")) == Some(&Cell::Text("1 mcg/kg/min".into())))
            .expect("a row for 1 mcg/kg/min");
        assert_eq!(cells.get(&format!("B{row}")), Some(&Cell::Number(4.13)));
        assert_eq!(cells.get(&format!("C{row}")), Some(&Cell::Number(1.03)));
        assert_eq!(cells.get(&format!("D{row}")), Some(&Cell::Number(4.13)));
        assert_eq!(text(&format!("F{row}")), "(1 * 55 * 60) / 800 = 4.13 mL/hr");
    }

    #[test]
    fn numbers_and_text() {
        assert_eq!(as_number("26.25"), Some(26.25));
        assert_eq!(as_number("5 mcg/kg/min"), None);
        assert_eq!(as_number("N/A"), None);
        assert_eq!(as_number(""), None);
    }
}
