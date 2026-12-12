//! Parity of the bedside dosing tables with the website: each scenario of
//! tests/fixtures/table.jsonl (made by android/tools/website-oracle/suites/table.js from the
//! website app.js) replays its calculator steps on the app session. The table data, the
//! modal text, and the export cells must equal what the website makes.
//!
//! A scenario fails when the app panel does not have a field that the website panel has
//! (a step types into it, or the table reads it).
//!
//! A scenario with an "appTable" record is a deliberate difference (Android 0.1 review
//! findings F2, F3, F4). The oracle made that record from the website table with an
//! independent rule. The app must show the "appTable" table, and that table must differ
//! from the website table.

use std::fs;
use std::path::Path;

use icudrip_core::js;
use icudrip_core::session::Session;
use icudrip_core::table::{dosing_table, export_rows, table_data, DosingTable};
use icudrip_core::view::normalize_line;
use serde_json::Value;

enum Outcome {
    Pass,
    Fail(String),
}

fn strings(v: &Value) -> Vec<String> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|x| x.as_str().unwrap().to_string())
        .collect()
}

fn replay(steps: &[Value]) -> Result<Session, Outcome> {
    let mut s = Session::new();
    for step in steps {
        let a: Vec<&str> = step
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap())
            .collect();
        match a[0] {
            "set" => {
                if !s.set_field(a[1], a[2]) {
                    return Err(Outcome::Fail(format!(
                        "the app panel has no field {}",
                        a[1]
                    )));
                }
            }
            "call" => {
                if !s.act(a[1], a.get(2).copied().unwrap_or("")) {
                    return Err(Outcome::Fail(format!(
                        "the app has no action {}({})",
                        a[1],
                        a.get(2).unwrap_or(&"")
                    )));
                }
            }
            other => return Err(Outcome::Fail(format!("unknown step {}", other))),
        }
    }
    Ok(s)
}

fn same<T: PartialEq + std::fmt::Debug>(what: &str, expected: T, actual: T) -> Result<(), String> {
    if expected == actual {
        Ok(())
    } else {
        Err(format!(
            "{}:\n  website: {:?}\n  app:     {:?}",
            what, expected, actual
        ))
    }
}

fn first_difference(what: &str, expected: &[String], actual: &[String]) -> Result<(), String> {
    if expected == actual {
        return Ok(());
    }
    let i = expected
        .iter()
        .zip(actual)
        .take_while(|(e, a)| e == a)
        .count();
    Err(format!(
        "{}: first difference at line {} of {} (app {}):\n  website: {:?}\n  app:     {:?}",
        what,
        i,
        expected.len(),
        actual.len(),
        expected.get(i),
        actual.get(i)
    ))
}

fn check_data(expected: &Value, t: &DosingTable) -> Result<(), String> {
    same(
        "concentration label",
        expected["concLabel"].as_str().unwrap(),
        t.conc_label.as_str(),
    )?;
    same(
        "weight",
        expected["weight"].as_str().map(str::to_string),
        t.weight.map(js::to_string),
    )?;
    same(
        "dose unit",
        expected.get("doseUnit").and_then(Value::as_str),
        t.dose_unit.as_deref(),
    )?;
    same(
        "custom headers",
        expected.get("customHeaders").map(strings),
        t.custom_headers.as_ref().map(|h| h.to_vec()),
    )?;
    same(
        "message",
        expected.get("message").and_then(Value::as_str),
        t.message.as_deref(),
    )?;
    let rows = expected["rows"].as_array().unwrap();
    same("row count", rows.len(), t.rows.len())?;
    for (i, (e, r)) in rows.iter().zip(&t.rows).enumerate() {
        let e: Vec<Option<String>> = e
            .as_array()
            .unwrap()
            .iter()
            .map(|x| x.as_str().map(str::to_string))
            .collect();
        let mut expected_row: Vec<String> = e.iter().take(8).map(|x| x.clone().unwrap()).collect();
        // Columns: null means that the column equals its formatted field.
        for (c, x) in e.iter().skip(8).enumerate() {
            expected_row.push(x.clone().unwrap_or_else(|| expected_row[2 + c].clone()));
        }
        let mut actual_row = vec![
            js::to_string(r.dose),
            js::to_string(r.rate),
            r.dose_text.clone(),
            r.rate_text.clone(),
            r.macro_text.clone(),
            r.micro_text.clone(),
            r.hourly_text.clone(),
            r.proof.clone(),
        ];
        if let Some(cols) = &r.cols {
            actual_row.extend(cols.iter().cloned());
        }
        same(&format!("row {}", i), expected_row, actual_row)?;
    }
    Ok(())
}

/// The parts of a table record that the app shows.
const SHOWN: [&str; 5] = ["data", "opened", "sub", "modal", "csv"];

fn check_scenario(sc: &Value) -> Outcome {
    let s = match replay(sc["steps"].as_array().unwrap()) {
        Ok(s) => s,
        Err(o) => return o,
    };
    let expect = match sc.get("appTable") {
        Some(app) => {
            if SHOWN.iter().all(|k| app.get(*k) == sc.get(*k)) {
                return Outcome::Fail(format!(
                    "the recorded difference ({}) is not visible in the table",
                    app["reason"]
                ));
            }
            app
        }
        None => sc,
    };
    // The app must have each field that the website table reads.
    for id in sc["fields"].as_object().unwrap().keys() {
        if s.field(id).is_none() {
            return Outcome::Fail(format!(
                "the app panel has no field {} that the table reads",
                id
            ));
        }
    }
    let result = (|| -> Result<(), String> {
        check_data(&expect["data"], &table_data(&s))?;
        let table = dosing_table(&s);
        same(
            "modal opens",
            expect["opened"].as_bool().unwrap(),
            table.is_some(),
        )?;
        let sub = table
            .as_ref()
            .map(|t| normalize_line(&t.subtitle()))
            .unwrap_or_default();
        same("subtitle", expect["sub"].as_str().unwrap(), sub.as_str())?;
        let lines = table.as_ref().map(DosingTable::lines).unwrap_or_default();
        first_difference("modal text", &strings(&expect["modal"]), &lines)?;
        let expected_csv: Vec<Vec<String>> = match expect["csv"].as_array() {
            Some(rows) => rows.iter().map(strings).collect(),
            None => Vec::new(),
        };
        let actual_csv = export_rows(&table_data(&s));
        same("export row count", expected_csv.len(), actual_csv.len())?;
        // The lines above the empty row: title, medication, concentration, and weight.
        let info_rows = expected_csv
            .iter()
            .position(Vec::is_empty)
            .unwrap_or(expected_csv.len());
        for (i, (e, a)) in expected_csv.iter().zip(&actual_csv).enumerate() {
            // The website writes the lines above the table without quotes, so a comma in the
            // text (for example "10,000 IU") splits the line into two CSV cells. The app
            // keeps each of these lines in one cell: compare the line text.
            if i < info_rows {
                same(&format!("export line {}", i), vec![e.join(",")], a.clone())?;
            } else {
                same(&format!("export row {}", i), e, a)?;
            }
        }
        Ok(())
    })();
    match result {
        Ok(()) => Outcome::Pass,
        Err(e) => Outcome::Fail(e),
    }
}

#[test]
fn every_dosing_table_matches_the_website() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/table.jsonl");
    let text = fs::read_to_string(&path).unwrap();
    let mut passed = 0;
    let mut failures = Vec::new();
    for line in text.lines().filter(|l| !l.trim().is_empty()) {
        let sc: Value = serde_json::from_str(line).unwrap();
        let name = sc["name"].as_str().unwrap().to_string();
        if sc.get("error").is_some() {
            failures.push(format!("{}: the website table threw {}", name, sc["error"]));
            continue;
        }
        match check_scenario(&sc) {
            Outcome::Pass => passed += 1,
            Outcome::Fail(e) => failures.push(format!("{}: {}", name, e)),
        }
    }
    let total = passed + failures.len();
    assert!(total > 0, "no scenarios in {}", path.display());
    if !failures.is_empty() {
        let shown: Vec<_> = failures.iter().take(8).cloned().collect();
        panic!(
            "{} of {} dosing tables differ from the website:\n\n{}",
            failures.len(),
            total,
            shown.join("\n\n")
        );
    }
    eprintln!("{} of {} dosing tables match the website", passed, total);
}
