//! The defects of the second Android review (findings F16 to F20), played on the app session
//! as a user plays them.
//!
//! Each expected value comes from the review case or from the standard formula, never from
//! the code under test:
//! - Potassium (normal 4 mEq/L, adult factor 0.3, pediatric factor 0.6, KCL stock 40 mEq /
//!   20 mL), 60 kg, K+ 3.0: adult (4 - 3) x 60 x 0.3 = 18 mEq, 9 mL of KCL, 259 mL with
//!   250 mL IVF. Pediatric (4 - 3) x 60 x 0.6 = 36 mEq, 18 mL of KCL, 268 mL with 250 mL IVF.
//! - Sodium (normal 140 mEq/L, adult factor 0.3), 60 kg, Na+ 130: deficit (140 - 130) x 60 x
//!   0.3 = 180 mEq, maintenance 60 x 2 = 120 mEq, total 300 mEq.
//! - Custom Drip 200 mg in 50 mL = 4000 mcg/mL. 5 mcg/kg/min at 70 kg: 5 x 70 x 60 / 4000 =
//!   5.25 mL/hr.
//! - Weight-Based Dosing, total 300 mg at 20 kg: 300 / 20 = 15 mg/kg. At 10 kg: 15 x 10 =
//!   150 mg. At 120 kg: 15 x 120 = 1800 mg.
//! - Dopamine 800 mcg/mL (200 mg in 250 mL): rate = dose x weight x 60 / 800. A dose of 1e308
//!   at 70 kg gives 1e308 x 70 x 60 / 800, more than the largest double (about 1.8e308).

use icudrip_core::data::DRUGS;
use icudrip_core::session::Session;
use icudrip_core::table::{dosing_table, export_rows};
use icudrip_core::view::{page_lines, Block};

/// The F19 message for a potassium value at or above normal.
const K_NOT_LOW: &str =
    "The K⁺ level is at or above the normal value of 4 mEq/L. There is no deficit to replace.";
/// The F19 message for a sodium value at or above normal.
const NA_NOT_LOW: &str =
    "The Na⁺ level is at or above the normal value of 140 mEq/L. There is no deficit to replace.";
/// The F20 message for text that is not a number.
const NOT_A_NUMBER: &str = "Enter a number.";
/// The F20 message for a result that is not finite.
const TOO_LARGE: &str = "The result is too large to show. Check the values.";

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

// ---------------------------------------------------------------------------------------
// F19: an electrolyte value at or above normal, or 0, gives no result.
// ---------------------------------------------------------------------------------------

#[test]
fn f19_sodium_at_or_above_normal_shows_a_message_and_no_result() {
    // Review case: Na+ 150 at 60 kg showed "Total Replacement 120 mEq".
    for lab in ["150", "140", "140.0", "200"] {
        let l = lines(&play(
            "sodium",
            &[Set("calcWeight", "60"), Set("calcLabValue", lab)],
        ));
        assert!(has(&l, NA_NOT_LOW), "{lab}: no message\n{l:?}");
        for label in ["Na⁺ Deficit", "Maintenance (wt × 2)", "Total Replacement"] {
            assert!(!has(&l, label), "{lab}: {label} shows\n{l:?}");
        }
        assert!(!has(&l, "120 mEq"), "{lab}\n{l:?}");
    }
}

#[test]
fn f19_potassium_at_or_above_normal_shows_a_message_and_no_result() {
    // Review case: K+ 5.5 with 250 mL IVF showed "K+ Deficit 0 mEq, KCL Volume 0 mL".
    for lab in ["5.5", "4", "4.6"] {
        let l = lines(&play(
            "potassium",
            &[
                Set("calcWeight", "60"),
                Set("calcLabValue", lab),
                Set("calcIvfVol", "250"),
            ],
        ));
        assert!(has(&l, K_NOT_LOW), "{lab}: no message\n{l:?}");
        assert!(!has(&l, "K⁺ Deficit"), "{lab}\n{l:?}");
        assert!(!has(&l, "KCL"), "{lab}: mixing rows show\n{l:?}");
        assert!(!has(&l, "Enter IVF Volume"), "{lab}\n{l:?}");
    }
    // Without an IVF volume the message replaces the request for the volume.
    let l = lines(&play(
        "potassium",
        &[Set("calcWeight", "60"), Set("calcLabValue", "5.5")],
    ));
    assert!(has(&l, K_NOT_LOW), "{l:?}");
    assert!(!has(&l, "Enter IVF Volume"), "{l:?}");
}

#[test]
fn f19_the_message_needs_no_weight() {
    let l = lines(&play("sodium", &[Set("calcLabValue", "150")]));
    assert!(has(&l, NA_NOT_LOW), "{l:?}");
    let l = lines(&play("potassium", &[Set("calcLabValue", "5.5")]));
    assert!(has(&l, K_NOT_LOW), "{l:?}");
}

#[test]
fn f19_a_lab_value_of_0_gives_no_result() {
    // Review cases: K+ 0 at 70 kg showed "K+ Deficit 84 mEq, KCL Volume 42 mL";
    // Na+ 0 at 70 kg showed "Total Replacement 3080 mEq".
    let l = lines(&play(
        "potassium",
        &[
            Set("calcWeight", "70"),
            Set("calcLabValue", "0"),
            Set("calcIvfVol", "250"),
        ],
    ));
    assert!(!has(&l, "K⁺ Deficit"), "{l:?}");
    assert!(
        !l.iter().any(|x| x.contains("84") || x.contains("42 mL")),
        "{l:?}"
    );
    let l = lines(&play(
        "sodium",
        &[Set("calcWeight", "70"), Set("calcLabValue", "0")],
    ));
    assert!(!has(&l, "Total Replacement"), "{l:?}");
    assert!(!l.iter().any(|x| x.contains("3080")), "{l:?}");
}

#[test]
fn f19_a_lab_value_of_0_follows_the_partial_zero_rule() {
    // "0" and "0." may be the start of a value below 1: no result and no message, as for a
    // weight or a dose. No message says that the value is at or above normal either.
    for typed in ["0", "0.", ".0", "00"] {
        let l = lines(&play(
            "sodium",
            &[Set("calcWeight", "70"), Set("calcLabValue", typed)],
        ));
        assert!(!has(&l, "Total Replacement"), "{typed:?}\n{l:?}");
        assert!(!has(&l, NA_NOT_LOW), "{typed:?}\n{l:?}");
        assert!(
            !l.iter()
                .any(|x| x == "Value must not be negative. Check this field."),
            "{typed:?}\n{l:?}"
        );
    }
}

#[test]
fn f19_a_value_below_normal_keeps_the_result() {
    let l = lines(&play(
        "sodium",
        &[Set("calcWeight", "60"), Set("calcLabValue", "130")],
    ));
    assert!(!has(&l, NA_NOT_LOW));
    assert_eq!(after(&l, "Na⁺ Deficit"), Some("180 mEq"), "{l:?}");
    assert_eq!(after(&l, "Maintenance (wt × 2)"), Some("120 mEq"), "{l:?}");
    assert_eq!(after(&l, "Total Replacement"), Some("300 mEq"), "{l:?}");

    let l = lines(&play(
        "potassium",
        &[
            Set("calcWeight", "60"),
            Set("calcLabValue", "3"),
            Set("calcIvfVol", "250"),
        ],
    ));
    assert!(!has(&l, K_NOT_LOW));
    assert_eq!(after(&l, "K⁺ Deficit"), Some("18"), "{l:?}");
    assert!(has(&l, "9 mL") && has(&l, "259 mL"), "{l:?}");
}

// ---------------------------------------------------------------------------------------
// F17: a patient type change keeps the potassium IVF volume.
// ---------------------------------------------------------------------------------------

#[test]
fn f17_a_patient_type_change_keeps_the_ivf_volume() {
    let s = play(
        "potassium",
        &[
            Set("calcWeight", "60"),
            Set("calcLabValue", "3"),
            Set("calcIvfVol", "250"),
            Call("setPatientType", "pedia"),
        ],
    );
    assert_eq!(s.field("calcIvfVol"), Some("250"));
    let l = lines(&s);
    assert!(!has(&l, "Enter IVF Volume"), "{l:?}");
    assert_eq!(after(&l, "K⁺ Deficit"), Some("36"), "{l:?}");
    assert!(has(&l, "18 mL") && has(&l, "268 mL"), "{l:?}");

    // Back to adult: the volume stays.
    let mut s = s;
    assert!(s.act("setPatientType", "adult"));
    assert_eq!(s.field("calcIvfVol"), Some("250"));
    assert_eq!(after(&lines(&s), "K⁺ Deficit"), Some("18"));
}

#[test]
fn f17_a_new_calculator_still_starts_with_an_empty_ivf_volume() {
    // Captain decision O2: every input resets when a calculator opens.
    let mut s = play(
        "potassium",
        &[Set("calcWeight", "60"), Set("calcIvfVol", "250")],
    );
    assert!(s.open("potassium"));
    assert_eq!(s.field("calcIvfVol"), Some(""));
}

// ---------------------------------------------------------------------------------------
// F18: a Custom Drip unit change clears the number in that unit.
// ---------------------------------------------------------------------------------------

fn custom_drip_5_mcg() -> Session {
    play(
        "customDrip",
        &[
            Set("customDrugAmount", "200"),
            Set("customTotalVol", "50"),
            Set("calcWeight", "70"),
            Set("calcDose", "5"),
        ],
    )
}

#[test]
fn f18_the_review_case_gives_5_25_ml_per_hour() {
    let l = lines(&custom_drip_5_mcg());
    assert_eq!(after(&l, "Calculated Flow Rate"), Some("5.25"), "{l:?}");
}

#[test]
fn f18_a_dose_unit_change_clears_the_dose() {
    // Review case: mg/kg/min kept "5" and showed 5250 mL/hr.
    let mut s = custom_drip_5_mcg();
    assert!(s.act("setBasicInput", "customDoseUnit=mg/kg/min"));
    assert_eq!(s.field("calcDose"), Some(""));
    let l = lines(&s);
    assert!(!has(&l, "Calculated Flow Rate"), "{l:?}");
    assert!(!l.iter().any(|x| x.contains("5250")), "{l:?}");
    // The other inputs stay.
    assert_eq!(s.field("customDrugAmount"), Some("200"));
    assert_eq!(s.field("customTotalVol"), Some("50"));
    assert_eq!(s.field("calcWeight"), Some("70"));
}

#[test]
fn f18_a_drug_unit_change_clears_the_drug_amount() {
    // Review case: grams kept "200" and showed 0.01 mL/hr.
    let mut s = custom_drip_5_mcg();
    assert!(s.act("setBasicInput", "customDrugUnit=g"));
    assert_eq!(s.field("customDrugAmount"), Some(""));
    let l = lines(&s);
    assert!(!has(&l, "Calculated Flow Rate"), "{l:?}");
    assert!(!l.iter().any(|x| x.contains("4000 mg/mL")), "{l:?}");
    assert_eq!(s.field("calcDose"), Some("5"));
}

#[test]
fn f18_the_same_unit_keeps_the_number() {
    let mut s = custom_drip_5_mcg();
    // "mg" and "mcg/kg/min" are the start units.
    assert!(s.act("setBasicInput", "customDrugUnit=mg"));
    assert!(s.act("setBasicInput", "customDoseUnit=mcg/kg/min"));
    assert_eq!(s.field("customDrugAmount"), Some("200"));
    assert_eq!(s.field("calcDose"), Some("5"));
    assert_eq!(after(&lines(&s), "Calculated Flow Rate"), Some("5.25"));
}

#[test]
fn f18_a_dose_unit_change_keeps_the_flow_rate() {
    // The flow rate is in mL/hr in each dose unit, so it keeps its meaning.
    // 5.25 mL/hr x 4000 mcg/mL / (70 kg x 60) = 5 mcg/kg/min = 0.005 mg/kg/min.
    let mut s = play(
        "customDrip",
        &[
            Call("setCalcMode", "rateToDose"),
            Set("customDrugAmount", "200"),
            Set("customTotalVol", "50"),
            Set("calcWeight", "70"),
            Set("calcRate", "5.25"),
        ],
    );
    assert_eq!(after(&lines(&s), "Delivered Dose"), Some("5"));
    assert!(s.act("setBasicInput", "customDoseUnit=mg/kg/min"));
    assert_eq!(s.field("calcRate"), Some("5.25"));
    assert_eq!(after(&lines(&s), "Delivered Dose"), Some("0.005"));
}

// ---------------------------------------------------------------------------------------
// F16: the Weight-Based Dosing table works in the "Total Dose -> Dose/kg" mode.
// ---------------------------------------------------------------------------------------

#[test]
fn f16_the_reverse_mode_table_uses_the_calculated_dose_per_kg() {
    let s = play(
        "weightDoseBasic",
        &[
            Call("setCalcMode", "rateToDose"),
            Set("basicTotalGivenDose", "300"),
            Set("basicWeight", "20"),
        ],
    );
    let l = lines(&s);
    assert_eq!(after(&l, "Delivered Dose per kg"), Some("15"), "{l:?}");
    let t = dosing_table(&s).expect("a table");
    assert_eq!(t.message, None);
    let rows = export_rows(&t);
    let row = |kg: &str| {
        rows.iter()
            .find(|r| r.first().map(String::as_str) == Some(kg))
            .unwrap_or_else(|| panic!("no row {kg}: {rows:?}"))
            .clone()
    };
    assert_eq!(row("10 kg")[1], "150 mg");
    assert_eq!(row("120 kg")[1], "1800 mg");
    assert_eq!(row("10 kg")[3], "15 mg/kg");
}

#[test]
fn f16_the_reverse_mode_table_follows_the_total_dose_unit() {
    // 300 mcg at 20 kg: 15 mcg/kg. At 10 kg: 150 mcg = 0.15 mg. The unit goes before the
    // dose: a unit change clears the dose in that unit (Android review 2 defect X1).
    let s = play(
        "weightDoseBasic",
        &[
            Call("setCalcMode", "rateToDose"),
            Set("basicTotalGivenUnit", "mcg"),
            Set("basicTotalGivenDose", "300"),
            Set("basicWeight", "20"),
        ],
    );
    let rows = export_rows(&dosing_table(&s).expect("a table"));
    let r = rows
        .iter()
        .find(|r| r.first().map(String::as_str) == Some("10 kg"))
        .expect("10 kg row");
    assert_eq!(r[1], "150 mcg");
    assert_eq!(r[2], "0.15 mg");
}

/// The field of each input that a table message can ask for.
const TABLE_INPUTS: [(&str, &[&str]); 9] = [
    ("the available dose per tablet", &["basicAvailableDose"]),
    ("the available dose", &["basicAvailableDose"]),
    ("the available volume", &["basicAvailVol"]),
    ("the total volume", &["basicTotalVol"]),
    ("the drop factor", &["basicDropFactor"]),
    ("the dose per kilogram", &["basicDosePerKg"]),
    ("the total given dose", &["basicTotalGivenDose"]),
    ("the patient weight", &["basicWeight", "calcWeight"]),
    ("the fentanyl concentration", &["fentanylConc"]),
];

#[test]
fn f16_no_table_message_asks_for_a_field_that_the_mode_does_not_have() {
    for d in DRUGS.iter().filter(|d| d.formula.is_basic()) {
        for mode in ["doseToRate", "rateToDose"] {
            let s = play(d.key, &[Call("setCalcMode", mode)]);
            let Some(t) = dosing_table(&s) else { continue };
            let Some(m) = t.message else { continue };
            let asked = m
                .strip_prefix("Enter ")
                .and_then(|x| x.strip_suffix(" in the calculator first."))
                .unwrap_or_else(|| panic!("{} {mode}: message {m:?}", d.key));
            for name in asked.split(" and ") {
                let (_, ids) = TABLE_INPUTS
                    .iter()
                    .find(|(n, _)| *n == name)
                    .unwrap_or_else(|| panic!("{} {mode}: unknown input {name:?}", d.key));
                assert!(
                    ids.iter().any(|id| s.field(id).is_some()),
                    "{} {mode}: the table asks for {name}, a field that this mode does not have",
                    d.key
                );
            }
        }
    }
}

// ---------------------------------------------------------------------------------------
// F20: no "Infinity", and a message for text that is not a number.
// ---------------------------------------------------------------------------------------

fn shows_infinity(lines: &[String]) -> bool {
    lines
        .iter()
        .any(|l| l.contains("Infinity") || l.contains("NaN"))
}

#[test]
fn f20_a_result_that_is_not_finite_shows_a_message() {
    for (drug, steps, result) in [
        (
            "dopamine",
            vec![Set("calcWeight", "70"), Set("calcDose", "1e308")],
            "Flow Rate",
        ),
        (
            "dopamine",
            vec![Set("calcWeight", "1e308"), Set("calcDose", "5")],
            "Flow Rate",
        ),
        // 1e308 mL over 0.5 hours: 2e308 mL/hr.
        (
            "ivFlowRate",
            vec![Set("basicTotalVol", "1e308"), Set("basicTimeHours", "0.5")],
            "IV Infusion Flow Rate",
        ),
    ] {
        let l = lines(&play(drug, &steps));
        assert!(!shows_infinity(&l), "{drug}: {l:?}");
        assert!(has(&l, TOO_LARGE), "{drug}: no message\n{l:?}");
        assert!(!has(&l, result), "{drug}: {result} shows\n{l:?}");
    }
}

#[test]
fn f20_a_table_with_values_that_are_not_finite_has_no_rows() {
    // Review case: weight 1e308 gave "Infinity mL/hr" in each row.
    let s = play(
        "dopamine",
        &[Set("calcWeight", "1e308"), Set("calcDose", "5")],
    );
    let t = dosing_table(&s).expect("a table");
    assert!(t.rows.is_empty(), "{:?}", t.rows.first());
    assert!(export_rows(&t).is_empty());
    assert!(t.message.is_some());
    // 1e308 mg/kg x 120 kg is not finite.
    let s = play("weightDoseBasic", &[Set("basicDosePerKg", "1e308")]);
    let t = dosing_table(&s).expect("a table");
    assert!(t.rows.is_empty(), "{:?}", t.rows.first());
    assert!(t.message.is_some());
}

#[test]
fn f20_a_large_finite_result_still_shows() {
    // 1000 mcg/kg/min at 300 kg: 1000 x 300 x 60 / 800 = 22500 mL/hr.
    let l = lines(&play(
        "dopamine",
        &[Set("calcWeight", "300"), Set("calcDose", "1000")],
    ));
    assert_eq!(after(&l, "Flow Rate"), Some("22500"), "{l:?}");
    assert!(!has(&l, TOO_LARGE));
}

#[test]
fn f20_text_that_is_not_a_number_shows_a_message() {
    for typed in ["5 mg", "1.2.3", "+5", "1e400", "abc", "25,000"] {
        let s = play(
            "dopamine",
            &[Set("calcWeight", "70"), Set("calcDose", typed)],
        );
        // The browser rule stays: the field stores nothing.
        assert_eq!(s.field("calcDose"), Some(""), "{typed:?}");
        let l = lines(&s);
        assert!(has(&l, NOT_A_NUMBER), "{typed:?}: no message\n{l:?}");
        assert!(!has(&l, "Flow Rate"), "{typed:?}");
        // The message comes right after the dose field, whose suffix is the dose unit.
        let i = l.iter().position(|x| x == NOT_A_NUMBER).unwrap();
        assert_eq!(l[i - 1], "mcg/kg/min", "{typed:?}\n{l:?}");
    }
}

#[test]
fn f20_text_on_its_way_to_a_number_shows_no_message() {
    // The user may still be typing: ".", "-" and "-." can still become a number.
    for typed in ["", ".", "-", "-.", "5.", "5e"] {
        let l = lines(&play(
            "dopamine",
            &[Set("calcWeight", "70"), Set("calcDose", typed)],
        ));
        assert!(!has(&l, NOT_A_NUMBER), "{typed:?}\n{l:?}");
    }
}

#[test]
fn f20_a_number_replaces_the_message() {
    let mut s = play(
        "dopamine",
        &[Set("calcWeight", "70"), Set("calcDose", "abc")],
    );
    assert!(has(&lines(&s), NOT_A_NUMBER));
    assert!(s.set_field("calcDose", "5"));
    let l = lines(&s);
    assert!(!has(&l, NOT_A_NUMBER));
    // 5 x 70 x 60 / 800 = 26.25 mL/hr.
    assert_eq!(after(&l, "Flow Rate"), Some("26.25"));
}

#[test]
fn f20_a_finite_result_from_a_value_that_is_not_finite_does_not_show() {
    // Fresh review finding: 1e308 mg in 50 mL gives an infinite concentration, and the flow
    // rate 5 x 70 x 60 / Infinity is 0. A result of 0 mL/hr from that concentration is wrong.
    let l = lines(&play(
        "customDrip",
        &[
            Set("customDrugAmount", "1e308"),
            Set("customTotalVol", "50"),
            Set("calcWeight", "70"),
            Set("calcDose", "5"),
        ],
    ));
    assert!(has(&l, TOO_LARGE), "no message\n{l:?}");
    assert!(!has(&l, "Calculated Flow Rate"), "{l:?}");
}

#[test]
fn f20_a_result_that_is_not_a_number_shows_a_message() {
    // Fresh review finding: weight 1e308 and rate 1e308 give Infinity / Infinity, which is
    // not a number. The website writes it as "—".
    let s = play(
        "dopamine",
        &[
            Call("setCalcMode", "rateToDose"),
            Set("calcWeight", "1e308"),
            Set("calcRate", "1e308"),
        ],
    );
    let page = s.page();
    let l = page_lines(&page);
    assert!(has(&l, TOO_LARGE), "no message\n{l:?}");
    assert!(!l.iter().any(|x| x.contains('—')), "{l:?}");
    assert!(
        !page
            .iter()
            .any(|b| matches!(b, Block::Button { action, .. } if action.name == "openDosingTable")),
        "the table button shows\n{l:?}"
    );
}

#[test]
fn f20_an_action_drops_the_message_for_text_that_is_not_a_number() {
    // Fresh review finding: the app shows the stored value of each field after an action
    // (a unit or a preset), so text that is not a number is gone from the screen. The
    // message must go too.
    for (drug, steps) in [
        (
            "customDrip",
            vec![
                Set("calcWeight", "abc"),
                Call("setBasicInput", "customDoseUnit=mcg/kg/hr"),
            ],
        ),
        (
            "weightDoseBasic",
            vec![
                Set("basicDosePerKg", "abc"),
                Call("setBasicInput", "basicWeight=20"),
            ],
        ),
    ] {
        let s = play(drug, &steps);
        let l = lines(&s);
        assert!(!has(&l, NOT_A_NUMBER), "{drug}: {l:?}");
    }
}

#[test]
fn f18_parity_still_checks_a_custom_drip_result_for_each_drug_unit() {
    // Fresh review finding: the suite typed the drug amount before the unit, so the F18 rule
    // cleared it and no fixture checked a Custom Drip result for mcg, g, or units.
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/custom_drip.jsonl"
    );
    let text = std::fs::read_to_string(path).expect("custom_drip.jsonl");
    for unit in ["mg", "mcg", "g", "units"] {
        let checked = text.lines().any(|line| {
            let sc: serde_json::Value = serde_json::from_str(line).expect("json");
            let sets_unit = sc["steps"].as_array().is_some_and(|steps| {
                steps
                    .iter()
                    .any(|st| st[0] == "set" && st[1] == "customDrugUnit" && st[2] == unit)
            });
            let app = if sc["app"].is_object() {
                &sc["app"]
            } else {
                &sc
            };
            sets_unit
                && app["lines"].as_array().is_some_and(|l| {
                    l.iter()
                        .any(|x| x == "Calculated Flow Rate" || x == "Delivered Dose")
                })
        });
        assert!(
            checked,
            "no Custom Drip result is checked for drug unit {unit}"
        );
    }
}
