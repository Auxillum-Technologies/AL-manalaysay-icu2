//! Parity of the math calculator with the website: each scenario of
//! tests/fixtures/mathcalc.jsonl presses keys with the website `mathCalcInput` and records
//! the display and the history line after each key. The app calculator must show the same.

use std::fs;
use std::path::Path;

use icudrip_core::mathcalc::MathCalc;
use serde_json::Value;

fn strs(v: &Value) -> Vec<String> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|x| x.as_str().unwrap().to_string())
        .collect()
}

#[test]
fn math_calculator_matches_the_website() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/mathcalc.jsonl");
    let mut total = 0;
    let mut failures = Vec::new();
    for line in fs::read_to_string(&path)
        .unwrap()
        .lines()
        .filter(|l| !l.trim().is_empty())
    {
        let sc: Value = serde_json::from_str(line).unwrap();
        let keys = strs(&sc["mc_keys"]);
        let after = sc["mc_after"].as_array().unwrap();
        assert_eq!(keys.len(), after.len());
        total += 1;
        let mut calc = MathCalc::new();
        for (i, (key, expected)) in keys.iter().zip(after).enumerate() {
            calc.input(key);
            let expected = strs(expected);
            let actual = vec![calc.display().to_string(), calc.history().to_string()];
            if expected != actual {
                failures.push(format!(
                    "{} / key {} ({:?}): website {:?}, app {:?}",
                    sc["name"], i, key, expected, actual
                ));
                break;
            }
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
    eprintln!("{} math calculator scenarios match the website", total);
}
