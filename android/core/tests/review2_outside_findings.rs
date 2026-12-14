//! Two defects that the Android review 2 fixes found outside their scope (X1 and X2), played
//! on the app session as a user plays them.
//!
//! X1 takes its rule from review finding F18 (and F6): a unit change clears the number in
//! that unit, and the same unit again keeps it. X2 takes its rule from review finding F19: a
//! value with no deficit shows a message and no replacement result.
//!
//! Each expected value comes from the standard formula, never from the code under test:
//! - Tablets: 500 mg ÷ 250 mg/tab = 2 tablets. 500 g ÷ 250 mg/tab = 2000 tablets.
//!   0.5 g ÷ 250 mg/tab = 500 mg ÷ 250 mg/tab = 2 tablets. 2 tablets × 250 mg/tab = 500 mg.
//! - Liquids: (250 mg ÷ 125 mg) × 5 mL = 10 mL. With 125 g: (250 ÷ 125000) × 5 = 0.01 mL.
//! - Injections: (500 mg ÷ 1000 mg) × 10 mL = 5 mL.
//! - Weight-Based Dosing: 15 mg/kg × 20 kg = 300 mg. 300 mg ÷ 20 kg = 15 mg/kg.
//! - Bicarbonate: full correction = base deficit × kg × 0.3, half correction = full ÷ 2.
//!   5 mEq/L at 70 kg: 5 × 70 × 0.3 = 105 mEq, half 52.5 mEq. A base deficit of 0 is no
//!   deficit: 0 × 70 × 0.3 = 0 mEq.

use icudrip_core::session::Session;
use icudrip_core::view::page_lines;

/// The X2 message for a base deficit of 0, worded as the F19 message.
const NO_BASE_DEFICIT: &str = "The base deficit is 0 mEq/L. There is no deficit to replace.";

enum Step<'a> {
    Set(&'a str, &'a str),
    Call(&'a str, &'a str),
}
use Step::{Call, Set};

fn play(drug: &str, steps: &[Step]) -> Session {
    let mut s = Session::new();
    assert!(s.open(drug), "no drug {drug}");
    for step in steps {
        match step {
            Set(id, text) => assert!(s.set_field(id, text), "{drug}: no field {id}"),
            Call(name, arg) => assert!(s.act(name, arg), "{drug}: action {name}({arg}) refused"),
        }
    }
    s
}

fn lines(s: &Session) -> Vec<String> {
    page_lines(&s.page())
}

fn has(lines: &[String], text: &str) -> bool {
    lines.iter().any(|l| l == text)
}

/// The line after `label`, for example the value of a result card.
fn after<'a>(lines: &'a [String], label: &str) -> Option<&'a str> {
    let i = lines.iter().position(|l| l == label)?;
    lines.get(i + 1).map(String::as_str)
}

/// The user picks `unit` in the unit select `id`, as a tap on the unit choice does.
fn pick(s: &mut Session, id: &str, unit: &str) {
    assert!(
        s.act("setBasicInput", &format!("{id}={unit}")),
        "{id}={unit}"
    );
}

// ---------------------------------------------------------------------------------------
// X1: a basic formula unit change clears the number in that unit.
// ---------------------------------------------------------------------------------------

fn tablets_500_mg() -> Session {
    play(
        "tabletCalc",
        &[
            Set("basicPrescribedDose", "500"),
            Set("basicAvailableDose", "250"),
        ],
    )
}

#[test]
fn x1_the_tablet_case_gives_2_tablets() {
    let l = lines(&tablets_500_mg());
    assert_eq!(after(&l, "Required Tablet Quantity"), Some("2"), "{l:?}");
}

#[test]
fn x1_a_prescribed_unit_change_clears_the_prescribed_dose() {
    // Defect case: g kept "500" and showed 2000 tablets.
    let mut s = tablets_500_mg();
    pick(&mut s, "basicPrescribedUnit", "g");
    assert_eq!(s.field("basicPrescribedUnit"), Some("g"));
    assert_eq!(s.field("basicPrescribedDose"), Some(""));
    let l = lines(&s);
    assert!(!has(&l, "Required Tablet Quantity"), "{l:?}");
    assert!(!l.iter().any(|x| x.contains("2000")), "{l:?}");
    // The other number stays.
    assert_eq!(s.field("basicAvailableDose"), Some("250"));
}

#[test]
fn x1_an_available_unit_change_clears_the_available_dose() {
    let mut s = tablets_500_mg();
    pick(&mut s, "basicAvailableUnit", "mcg");
    assert_eq!(s.field("basicAvailableDose"), Some(""));
    let l = lines(&s);
    assert!(!has(&l, "Required Tablet Quantity"), "{l:?}");
    assert_eq!(s.field("basicPrescribedDose"), Some("500"));
}

#[test]
fn x1_the_same_unit_keeps_the_number() {
    let mut s = tablets_500_mg();
    // "mg" is the start unit of each select.
    pick(&mut s, "basicPrescribedUnit", "mg");
    pick(&mut s, "basicAvailableUnit", "mg");
    assert_eq!(s.field("basicPrescribedDose"), Some("500"));
    assert_eq!(s.field("basicAvailableDose"), Some("250"));
    assert_eq!(after(&lines(&s), "Required Tablet Quantity"), Some("2"));
}

#[test]
fn x1_a_unit_before_its_number_gives_a_result_in_that_unit() {
    let s = play(
        "tabletCalc",
        &[
            Call("setBasicInput", "basicPrescribedUnit=g"),
            Set("basicPrescribedDose", "0.5"),
            Set("basicAvailableDose", "250"),
        ],
    );
    assert_eq!(s.field("basicPrescribedDose"), Some("0.5"));
    assert_eq!(after(&lines(&s), "Required Tablet Quantity"), Some("2"));
}

#[test]
fn x1_a_kept_unit_after_a_mode_change_is_the_same_unit() {
    // The unit that the user picked survives a mode change (app.js setBasicUnit), so a pick
    // of that unit again is no change.
    let mut s = play(
        "tabletCalc",
        &[
            Call("setBasicInput", "basicPrescribedUnit=g"),
            Call("setCalcMode", "rateToDose"),
            Call("setCalcMode", "doseToRate"),
            Set("basicPrescribedDose", "0.5"),
            Set("basicAvailableDose", "250"),
        ],
    );
    assert_eq!(s.field("basicPrescribedUnit"), Some("g"));
    pick(&mut s, "basicPrescribedUnit", "g");
    assert_eq!(s.field("basicPrescribedDose"), Some("0.5"));
    pick(&mut s, "basicPrescribedUnit", "mg");
    assert_eq!(s.field("basicPrescribedDose"), Some(""));
}

#[test]
fn x1_the_tablet_reverse_mode_clears_only_the_available_dose() {
    let mut s = play(
        "tabletCalc",
        &[
            Call("setCalcMode", "rateToDose"),
            Set("basicGivenTabs", "2"),
            Set("basicAvailableDose", "250"),
        ],
    );
    assert_eq!(after(&lines(&s), "Delivered Total Dose"), Some("500"));
    pick(&mut s, "basicAvailableUnit", "g");
    assert_eq!(s.field("basicAvailableDose"), Some(""));
    assert_eq!(s.field("basicGivenTabs"), Some("2"));
    assert!(!has(&lines(&s), "Delivered Total Dose"));
}

#[test]
fn x1_a_liquid_available_unit_change_clears_the_available_dose() {
    // Defect case: g kept "125" and showed 0.01 mL in place of 10 mL.
    let mut s = play(
        "liquidCalc",
        &[
            Set("basicPrescribedDose", "250"),
            Set("basicAvailableDose", "125"),
            Set("basicAvailVol", "5"),
        ],
    );
    assert_eq!(after(&lines(&s), "Required Liquid Volume"), Some("10"));
    pick(&mut s, "basicAvailableUnit", "g");
    assert_eq!(s.field("basicAvailableDose"), Some(""));
    let l = lines(&s);
    assert!(!has(&l, "Required Liquid Volume"), "{l:?}");
    assert!(!has(&l, "0.01"), "{l:?}");
    assert_eq!(s.field("basicPrescribedDose"), Some("250"));
    assert_eq!(s.field("basicAvailVol"), Some("5"));
}

#[test]
fn x1_an_injection_prescribed_unit_change_clears_the_prescribed_dose() {
    let mut s = play(
        "injectionCalc",
        &[
            Set("basicPrescribedDose", "500"),
            Set("basicAvailableDose", "1000"),
            Set("basicAvailVol", "10"),
        ],
    );
    assert_eq!(after(&lines(&s), "Required Injectable Volume"), Some("5"));
    pick(&mut s, "basicPrescribedUnit", "mcg");
    assert_eq!(s.field("basicPrescribedDose"), Some(""));
    assert!(!has(&lines(&s), "Required Injectable Volume"));
    assert_eq!(s.field("basicAvailableDose"), Some("1000"));
}

#[test]
fn x1_a_dose_per_kg_unit_change_clears_the_dose_per_kg() {
    // Defect case: mcg/kg kept "15" and showed 300 mcg in place of 300 mg.
    let mut s = play(
        "weightDoseBasic",
        &[Set("basicDosePerKg", "15"), Set("basicWeight", "20")],
    );
    let l = lines(&s);
    assert_eq!(after(&l, "Required Total Dose"), Some("300"), "{l:?}");
    pick(&mut s, "basicDosePerKgUnit", "mcg");
    assert_eq!(s.field("basicDosePerKg"), Some(""));
    let l = lines(&s);
    assert!(!has(&l, "Required Total Dose"), "{l:?}");
    // The weight stays: its unit is kg in each dose unit.
    assert_eq!(s.field("basicWeight"), Some("20"));
}

#[test]
fn x1_a_total_given_unit_change_clears_the_total_given_dose() {
    // Defect case: g kept "300" and showed 15 g/kg in place of 15 mg/kg.
    let mut s = play(
        "weightDoseBasic",
        &[
            Call("setCalcMode", "rateToDose"),
            Set("basicTotalGivenDose", "300"),
            Set("basicWeight", "20"),
        ],
    );
    let l = lines(&s);
    assert_eq!(after(&l, "Delivered Dose per kg"), Some("15"), "{l:?}");
    pick(&mut s, "basicTotalGivenUnit", "g");
    assert_eq!(s.field("basicTotalGivenDose"), Some(""));
    let l = lines(&s);
    assert!(!has(&l, "Delivered Dose per kg"), "{l:?}");
    assert!(!has(&l, "g/kg"), "{l:?}");
    assert_eq!(s.field("basicWeight"), Some("20"));
}

#[test]
fn x1_a_unit_change_with_an_empty_number_changes_only_the_unit() {
    let mut s = play("tabletCalc", &[Set("basicAvailableDose", "250")]);
    pick(&mut s, "basicPrescribedUnit", "mcg");
    assert_eq!(s.field("basicPrescribedUnit"), Some("mcg"));
    assert_eq!(s.field("basicPrescribedDose"), Some(""));
    assert_eq!(s.field("basicAvailableDose"), Some("250"));
}

#[test]
fn x1_parity_still_checks_a_basic_result_for_each_unit() {
    // The basic suite typed each number before its unit. The X1 rule then clears that number,
    // so no fixture would check a result for mcg or g. Each unit select must keep one
    // website result that the app shows, for each unit.
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/basic.jsonl");
    let text = std::fs::read_to_string(path).expect("basic.jsonl");
    let selects = [
        ("basicPrescribedUnit", "Calculated Result:"),
        ("basicAvailableUnit", "Calculated Result:"),
        ("basicDosePerKgUnit", "Calculated Result:"),
        ("basicTotalGivenUnit", "Calculated Result:"),
    ];
    for (select, result) in selects {
        for unit in ["mg", "mcg", "g"] {
            let checked = text.lines().any(|line| {
                let sc: serde_json::Value = serde_json::from_str(line).expect("json");
                let sets_unit = sc["steps"].as_array().is_some_and(|steps| {
                    steps
                        .iter()
                        .any(|st| st[0] == "set" && st[1] == select && st[2] == unit)
                });
                let app = if sc["app"].is_object() {
                    &sc["app"]
                } else {
                    &sc
                };
                sets_unit
                    && app["lines"]
                        .as_array()
                        .is_some_and(|l| l.iter().any(|x| x == result))
            });
            assert!(checked, "no basic result is checked for {select}={unit}");
        }
    }
}

// ---------------------------------------------------------------------------------------
// X2: a Bicarbonate base deficit of 0 shows a message and no result.
// ---------------------------------------------------------------------------------------

#[test]
fn x2_a_base_deficit_still_gives_both_corrections() {
    let l = lines(&play(
        "bicarb",
        &[Set("calcWeight", "70"), Set("calcBaseDeficit", "5")],
    ));
    assert_eq!(after(&l, "Full Correction"), Some("105 mEq"), "{l:?}");
    assert_eq!(after(&l, "Half Correction"), Some("52.5 mEq"), "{l:?}");
    assert!(!has(&l, NO_BASE_DEFICIT), "{l:?}");
}

#[test]
fn x2_a_base_deficit_of_0_shows_a_message_and_no_result() {
    // Defect case: 0 mEq/L at 70 kg showed "Full Correction 0 mEq, Half Correction 0 mEq".
    for bd in ["0", "0.0", "00", ".0"] {
        let l = lines(&play(
            "bicarb",
            &[Set("calcWeight", "70"), Set("calcBaseDeficit", bd)],
        ));
        assert!(has(&l, NO_BASE_DEFICIT), "{bd}: no message\n{l:?}");
        for label in ["Full Correction", "Half Correction", "0 mEq"] {
            assert!(!has(&l, label), "{bd}: {label} shows\n{l:?}");
        }
    }
}

#[test]
fn x2_the_message_shows_also_without_a_weight() {
    // As the F19 message: there is nothing to replace at any weight.
    let l = lines(&play("bicarb", &[Set("calcBaseDeficit", "0")]));
    assert!(has(&l, NO_BASE_DEFICIT), "{l:?}");
}

#[test]
fn x2_the_message_comes_after_the_fields_and_before_the_note() {
    let l = lines(&play(
        "bicarb",
        &[Set("calcWeight", "70"), Set("calcBaseDeficit", "0")],
    ));
    let msg = l
        .iter()
        .position(|x| x == NO_BASE_DEFICIT)
        .expect("message");
    let field = l.iter().position(|x| x == "Base Deficit").expect("field");
    assert!(field < msg, "{l:?}");
    assert!(
        l.last()
            .is_some_and(|x| x.starts_with("Full correction = ")),
        "{l:?}"
    );
}

#[test]
fn x2_a_number_replaces_the_message() {
    let mut s = play(
        "bicarb",
        &[Set("calcWeight", "70"), Set("calcBaseDeficit", "0")],
    );
    assert!(s.set_field("calcBaseDeficit", "5"));
    let l = lines(&s);
    assert!(!has(&l, NO_BASE_DEFICIT), "{l:?}");
    assert_eq!(after(&l, "Full Correction"), Some("105 mEq"), "{l:?}");
}

#[test]
fn x2_an_empty_or_negative_base_deficit_shows_no_x2_message() {
    // Empty is no value yet. A negative value has its own message (review finding F1).
    for bd in ["", "-3", "-0"] {
        let l = lines(&play(
            "bicarb",
            &[Set("calcWeight", "70"), Set("calcBaseDeficit", bd)],
        ));
        assert!(!has(&l, NO_BASE_DEFICIT), "{bd}\n{l:?}");
        assert!(!has(&l, "Full Correction"), "{bd}\n{l:?}");
    }
}
