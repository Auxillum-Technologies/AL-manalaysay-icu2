//! Parity of the drug list with the website: each scenario of tests/fixtures/catalog.jsonl
//! selects categories and types search text with the website functions, and records the
//! active pill, the visible cards, the empty state, and the clear button after each action,
//! and the page text at the end. The app drug list must show the same.

use std::fs;
use std::path::Path;

use icudrip_core::catalog::Catalog;
use icudrip_core::view::{page_lines, Block};
use serde_json::{json, Value};

fn strs(v: &Value) -> Vec<String> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|x| x.as_str().unwrap().to_string())
        .collect()
}

// Reads what the screen shows: the active pill and the drug cards come from `page()`.
fn record(c: &Catalog) -> Value {
    let page = c.page();
    let Block::Choices(pills) = &page[0] else {
        panic!("the first block is not the category pills")
    };
    let active: Vec<&str> = pills
        .iter()
        .filter(|p| p.active)
        .map(|p| p.action.arg.as_str())
        .collect();
    let visible: Vec<&str> = match &page[1] {
        Block::Choices(cards) => cards.iter().map(|d| d.action.arg.as_str()).collect(),
        _ => Vec::new(),
    };
    let empty = matches!(&page[1], Block::Card { .. });
    json!({ "active": active, "visible": visible, "empty": empty, "clear": c.search_clear_visible() })
}

fn check(sc: &Value) -> Result<(), String> {
    let actions = sc["cat_actions"].as_array().unwrap();
    let after = sc["cat_after"].as_array().unwrap();
    assert_eq!(actions.len() + 1, after.len());
    let mut c = Catalog::new();
    if after[0] != record(&c) {
        return Err(format!("start: website {}, app {}", after[0], record(&c)));
    }
    for (i, (action, expected)) in actions.iter().zip(&after[1..]).enumerate() {
        let a = strs(action);
        match a[0].as_str() {
            "category" => c.select_category(&a[1]),
            "search" => c.set_search(&a[1]),
            "clear" => c.clear_search(),
            other => return Err(format!("unknown action {}", other)),
        }
        if *expected != record(&c) {
            return Err(format!(
                "after action {} {:?}: website {}, app {}",
                i,
                a,
                expected,
                record(&c)
            ));
        }
    }
    let expected = strs(&sc["cat_lines"]);
    let actual = page_lines(&c.page());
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
fn drug_list_matches_the_website() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/catalog.jsonl");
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
    eprintln!("{} drug list scenarios match the website", total);
}
