//! Parity with the website: each fixture scenario (made by
//! android/tools/website-oracle/fixtures.js from the website app.js) replays its steps on
//! the app session, and the screen text must equal the text of the website page.
//!
//! A scenario with an "app" record is a deliberate difference (a captain decision). The app
//! must show the "app" page, which the oracle made from the website with the expected steps,
//! and that page must differ from the website page.

use std::fs;
use std::path::Path;

use icudrip_core::js;
use icudrip_core::limits;
use icudrip_core::session::Session;
use icudrip_core::view::{page_lines, Block};
use serde_json::Value;

fn replay(steps: &[Value]) -> Result<Session, String> {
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
                    return Err(format!("the app panel has no field {}", a[1]));
                }
            }
            "call" => {
                if !s.act(a[1], a.get(2).copied().unwrap_or("")) {
                    return Err(format!(
                        "the app has no action {}({})",
                        a[1],
                        a.get(2).unwrap_or(&"")
                    ));
                }
            }
            other => return Err(format!("unknown step {}", other)),
        }
    }
    Ok(s)
}

fn first_difference(expected: &[String], actual: &[String]) -> String {
    let i = expected
        .iter()
        .zip(actual)
        .take_while(|(e, a)| e == a)
        .count();
    let from = i.saturating_sub(3);
    format!(
        "first difference at line {}:\n  website: {:?}\n  app:     {:?}",
        i,
        &expected[from..(i + 4).min(expected.len())],
        &actual[from..(i + 4).min(actual.len())]
    )
}

pub fn check_scenario(sc: &Value) -> Result<(), String> {
    let steps = sc["steps"].as_array().unwrap();
    let s = replay(steps)?;
    let expect = match sc.get("app") {
        Some(app) => {
            if app.get("lines") == sc.get("lines") && app.get("header") == sc.get("header") {
                return Err(format!(
                    "the recorded difference ({}) is not visible on the page",
                    app["reason"]
                ));
            }
            app
        }
        None => sc,
    };
    if let Some(header) = expect.get("header") {
        let expected: Vec<String> = header
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap().to_string())
            .collect();
        let actual: Vec<String> = s
            .header()
            .map(|h| h.iter().map(|x| x.to_string()).collect())
            .unwrap_or_default();
        if expected != actual {
            return Err(format!("header: website {:?}, app {:?}", expected, actual));
        }
    }
    if let Some(lines) = expect.get("lines") {
        let expected: Vec<String> = lines
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap().to_string())
            .collect();
        // The weight warning above 300 kg and the message for a weight or a dose of 0 or less
        // are app-only lines (see limits.rs).
        let actual: Vec<String> = page_lines(&s.page())
            .into_iter()
            .filter(|l| !limits::is_app_only_line(l))
            .collect();
        if expected != actual {
            return Err(first_difference(&expected, &actual));
        }
    }
    if let Some(marker) = expect.get("marker").and_then(Value::as_str) {
        let actual = s.page().iter().find_map(|b| match b {
            Block::RangeBar { percent, .. } => Some(format!("{}%", js::to_string(*percent))),
            _ => None,
        });
        if actual.as_deref() != Some(marker) {
            return Err(format!(
                "dose range marker: website {}, app {:?}",
                marker, actual
            ));
        }
    }
    Ok(())
}

#[test]
fn every_fixture_scenario_matches_the_website() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let mut total = 0;
    let mut failures = Vec::new();
    let mut files: Vec<_> = fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    files.sort();
    for path in files
        .iter()
        .filter(|p| p.extension().is_some_and(|e| e == "jsonl"))
    {
        for line in fs::read_to_string(path)
            .unwrap()
            .lines()
            .filter(|l| !l.trim().is_empty())
        {
            let sc: Value = serde_json::from_str(line).unwrap();
            // Suites with their own checks (for example the dosing tables) have no page lines.
            if sc.get("lines").is_none() && sc.get("header").is_none() {
                continue;
            }
            total += 1;
            if let Err(e) = check_scenario(&sc) {
                failures.push(format!(
                    "{} / {}: {}",
                    path.file_name().unwrap().to_string_lossy(),
                    sc["name"],
                    e
                ));
            }
        }
    }
    assert!(total > 0, "no fixture scenarios found in {}", dir.display());
    if !failures.is_empty() {
        let shown: Vec<_> = failures.iter().take(8).cloned().collect();
        panic!(
            "{} of {} scenarios differ from the website:\n\n{}",
            failures.len(),
            total,
            shown.join("\n\n")
        );
    }
    eprintln!("{} scenarios match the website", total);
}
