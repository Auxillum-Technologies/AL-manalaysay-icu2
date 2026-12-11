//! Parity of the Quick Reference panel with the website: each scenario of
//! tests/fixtures/quickref.jsonl types values into the website converter inputs and
//! records every input value and both result texts after each value, and the page text
//! at the end. The app panel must show the same.

use std::fs;
use std::path::Path;

use icudrip_core::quickref::{QuickRef, FIELD_IDS};
use icudrip_core::view::page_lines;
use serde_json::Value;

fn strs(v: &Value) -> Vec<String> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|x| x.as_str().unwrap().to_string())
        .collect()
}

fn snapshot(q: &QuickRef) -> Vec<String> {
    let mut out: Vec<String> = FIELD_IDS
        .iter()
        .map(|id| q.value(id).unwrap().to_string())
        .collect();
    out.push(q.map_result().to_string());
    out.push(q.pedia_bp_result().to_string());
    out
}

fn check(sc: &Value) -> Result<(), String> {
    let actions = sc["qr_actions"].as_array().unwrap();
    let after = sc["qr_after"].as_array().unwrap();
    assert_eq!(actions.len() + 1, after.len());
    let mut q = QuickRef::new();
    if strs(&after[0]) != snapshot(&q) {
        return Err(format!(
            "start: website {:?}, app {:?}",
            strs(&after[0]),
            snapshot(&q)
        ));
    }
    for (i, (action, expected)) in actions.iter().zip(&after[1..]).enumerate() {
        let a = strs(action);
        if !q.set_field(&a[0], &a[1]) {
            return Err(format!("the app panel has no field {}", a[0]));
        }
        if strs(expected) != snapshot(&q) {
            return Err(format!(
                "after action {} {:?}: website {:?}, app {:?}",
                i,
                a,
                strs(expected),
                snapshot(&q)
            ));
        }
    }
    let expected = strs(&sc["qr_lines"]);
    let actual = page_lines(&q.page());
    if expected != actual {
        let i = expected
            .iter()
            .zip(&actual)
            .take_while(|(e, a)| e == a)
            .count();
        return Err(format!(
            "page line {}: website {:?}, app {:?}",
            i,
            &expected[i..(i + 3).min(expected.len())],
            &actual[i..(i + 3).min(actual.len())]
        ));
    }
    Ok(())
}

#[test]
fn quick_reference_matches_the_website() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/quickref.jsonl");
    let mut total = 0;
    let mut failures = Vec::new();
    for line in fs::read_to_string(&path)
        .unwrap()
        .lines()
        .filter(|l| !l.trim().is_empty())
    {
        let sc: Value = serde_json::from_str(line).unwrap();
        total += 1;
        if let Err(e) = check(&sc) {
            failures.push(format!("{}: {}", sc["name"], e));
        }
    }
    assert!(total > 0, "no scenarios in {}", path.display());
    if !failures.is_empty() {
        panic!(
            "{} of {} scenarios differ from the website:\n{}",
            failures.len(),
            total,
            failures[..failures.len().min(8)].join("\n")
        );
    }
    eprintln!("{} quick reference scenarios match the website", total);
}

#[test]
fn unknown_field_is_refused() {
    assert!(!QuickRef::new().set_field("calcWeight", "70"));
}
