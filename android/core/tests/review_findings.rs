//! The defects of the Android 0.1 review (findings F1, F2, F3, F4, F6, F7, F10), played on
//! the app session as a user plays them.
//!
//! Each expected value comes from the review case or from the standard formula, never from
//! the code under test:
//! - Dopamine 800 mcg/mL (200 mg in 250 mL), 55 kg, 1 mcg/kg/min: 1 x 55 x 60 / 800 =
//!   4.125 mL/hr, shown as 4.13.
//! - Potassium, adult factor 0.3, 60 kg, K+ 3.0: (4 - 3) x 60 x 0.3 = 18 mEq, which is 9 mL
//!   of the 40 mEq / 20 mL stock. With 250 mL IVF the total is 259 mL.
//! - Heparin 40 units/mL, 80 kg, 18 units/kg/hr: 18 x 80 / 40 = 36 mL/hr.

use icudrip_core::session::Session;
use icudrip_core::table::{dosing_table, export_rows, table_data};
use icudrip_core::view::page_lines;

/// The message after a field with a negative value (review finding F1).
const NEGATIVE: &str = "Value must not be negative. Check this field.";
/// The message of a table that needs the patient weight (review finding F2).
const NEED_WEIGHT: &str = "Enter the patient weight in the calculator first.";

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

/// `true` when a line shows a negative number: a "-" right before a digit, at the start of
/// the line or after a space, "(" or "×". A range such as "10-20" has a digit before the "-".
fn shows_negative_number(lines: &[String]) -> bool {
    lines.iter().any(|l| {
        let c: Vec<char> = l.chars().collect();
        (0..c.len().saturating_sub(1)).any(|i| {
            c[i] == '-'
                && c[i + 1].is_ascii_digit()
                && (i == 0 || matches!(c[i - 1], ' ' | '(' | '×'))
        })
    })
}

fn has(lines: &[String], text: &str) -> bool {
    lines.iter().any(|l| l == text)
}

// ---------------------------------------------------------------------------------------
// F1: a negative value in any numeric field shows a message and no result.
// ---------------------------------------------------------------------------------------

/// The review cases: the calculator, the steps, and the result label that must not show.
fn negative_cases() -> Vec<(&'static str, Vec<Step<'static>>, &'static str)> {
    vec![
        // Dopamine rate -10: "Current Dose -1.9048 mcg/kg/min".
        (
            "dopamine",
            vec![
                Call("setCalcMode", "rateToDose"),
                Set("calcWeight", "70"),
                Set("calcRate", "-10"),
            ],
            "Current Dose",
        ),
        // IV flow total volume -1000 over 8 hours: "-125 mL/hr".
        (
            "ivFlowRate",
            vec![Set("basicTotalVol", "-1000"), Set("basicTimeHours", "8")],
            "IV Infusion Flow Rate",
        ),
        // Fentanyl concentration -10 with 2 mL: "-20 mcg".
        (
            "fentanyl",
            vec![Set("fentanylConc", "-10"), Set("fentanylVol", "2")],
            "Delivered Fentanyl Dose",
        ),
        // Fentanyl reverse: "-5 mL" in a "1 mL Tuberculin Syringe".
        (
            "fentanyl",
            vec![
                Call("setCalcMode", "rateToDose"),
                Set("fentanylConc", "-10"),
                Set("fentanylDose", "50"),
            ],
            "Required Volume to Draw",
        ),
        // Potassium lab value -3: 126 mEq.
        (
            "potassium",
            vec![Set("calcWeight", "60"), Set("calcLabValue", "-3")],
            "K⁺ Deficit",
        ),
        // Potassium IVF volume -250: "Total Vol -241 mL".
        (
            "potassium",
            vec![
                Set("calcWeight", "60"),
                Set("calcLabValue", "3"),
                Set("calcIvfVol", "-250"),
            ],
            "K⁺ Deficit",
        ),
        // Bicarbonate base deficit -10: -210 mEq.
        (
            "bicarb",
            vec![Set("calcWeight", "70"), Set("calcBaseDeficit", "-10")],
            "Full Correction",
        ),
        // Sodium lab value -140.
        (
            "sodium",
            vec![Set("calcWeight", "70"), Set("calcLabValue", "-140")],
            "Na⁺ Deficit",
        ),
    ]
}

#[test]
fn f1_a_negative_value_shows_the_message_and_no_result() {
    for (drug, steps, result) in negative_cases() {
        let l = lines(&play(drug, &steps));
        assert!(has(&l, NEGATIVE), "{drug}: no message\n{l:?}");
        assert!(!has(&l, result), "{drug}: result {result} shows\n{l:?}");
        assert!(
            !shows_negative_number(&l),
            "{drug}: a negative number shows\n{l:?}"
        );
    }
}

#[test]
fn f1_the_message_comes_right_after_the_field() {
    let s = play(
        "bicarb",
        &[Set("calcWeight", "70"), Set("calcBaseDeficit", "-10")],
    );
    let l = lines(&s);
    let i = l.iter().position(|x| x == NEGATIVE).unwrap();
    // The base deficit field has the suffix "mEq/L".
    assert_eq!(l[i - 1], "mEq/L");
    // The field keeps the text that the user typed.
    assert_eq!(s.field("calcBaseDeficit"), Some("-10"));
}

#[test]
fn f1_a_negative_tablet_strength_gives_no_table_rows() {
    let s = play("tabletCalc", &[Set("basicAvailableDose", "-250")]);
    let t = table_data(&s);
    assert!(t.rows.is_empty(), "{:?}", t.rows.first());
    assert!(export_rows(&t).is_empty());
    assert!(has(&lines(&s), NEGATIVE));
}

#[test]
fn f1_zero_in_another_field_shows_no_negative_message() {
    // The partial-zero rule stays: "0" is not negative.
    for typed in ["0", "0.", ".0", "00"] {
        let l = lines(&play(
            "bicarb",
            &[Set("calcWeight", "70"), Set("calcBaseDeficit", typed)],
        ));
        assert!(!has(&l, NEGATIVE), "{typed:?}");
    }
    // "-0" is a negative sign, as for the dose.
    let l = lines(&play(
        "bicarb",
        &[Set("calcWeight", "70"), Set("calcBaseDeficit", "-0")],
    ));
    assert!(has(&l, NEGATIVE));
}

// ---------------------------------------------------------------------------------------
// F10: a number that is not finite ("1e400") is empty.
// ---------------------------------------------------------------------------------------

#[test]
fn f10_a_number_too_large_for_a_double_is_empty() {
    for (id, other, other_value) in [
        ("calcDose", "calcWeight", "70"),
        ("calcWeight", "calcDose", "5"),
    ] {
        for typed in ["1e400", "-1e400", "1E309"] {
            let s = play("dopamine", &[Set(other, other_value), Set(id, typed)]);
            assert_eq!(s.field(id), Some(""), "{id} {typed}");
            let l = lines(&s);
            assert!(
                !l.iter().any(|x| x.contains("Infinity")),
                "{id} {typed}: {l:?}"
            );
            assert!(!has(&l, "Flow Rate"), "{id} {typed}");
        }
    }
}

// ---------------------------------------------------------------------------------------
// F2: the dosing table never uses 70 kg for a blank weight.
// ---------------------------------------------------------------------------------------

#[test]
fn f2_a_weight_drug_table_without_a_weight_asks_for_the_weight() {
    for (drug, steps) in [
        ("dopamine", vec![]),
        ("dopamine", vec![Set("calcWeight", "0")]),
        ("dopamine", vec![Set("calcWeight", "-50")]),
        (
            "levophed",
            vec![Call("setVolume", "100cc"), Call("setConc", "1")],
        ),
        ("precedex", vec![]),
    ] {
        let s = play(drug, &steps);
        let t = dosing_table(&s).expect("the table screen opens with the message");
        assert_eq!(t.message.as_deref(), Some(NEED_WEIGHT), "{drug}");
        assert!(t.rows.is_empty(), "{drug}");
        assert_eq!(t.weight, None, "{drug}");
        assert!(!t.lines().iter().any(|l| l.contains("70 kg")), "{drug}");
        assert!(export_rows(&t).is_empty(), "{drug}");
    }
}

#[test]
fn f2_a_weight_drug_table_uses_the_typed_weight() {
    let s = play("dopamine", &[Set("calcWeight", "55")]);
    let t = dosing_table(&s).unwrap();
    assert_eq!(t.message, None);
    assert_eq!(t.weight, Some(55.0));
    let row = t
        .rows
        .iter()
        .find(|r| r.dose == 1.0)
        .expect("a row for 1 mcg/kg/min");
    assert_eq!(row.rate_text, "4.13");
    let export = export_rows(&t);
    assert!(export
        .iter()
        .any(|r| r == &vec!["Patient Weight: 55 kg".to_string()]));
}

#[test]
fn f2_a_table_without_a_weight_field_has_no_weight_row() {
    // Heparin units/hr, Isoket (mg/hr), Vasopressin (units/min), and the formula tables.
    for (drug, steps) in [
        ("heparin", vec![]),
        ("isoket", vec![]),
        ("vasopressin", vec![]),
        ("lidocaine", vec![]),
        ("fentanyl", vec![]),
        ("tabletCalc", vec![Set("basicAvailableDose", "500")]),
        ("ivFlowRate", vec![Set("basicTotalVol", "750")]),
    ] {
        let s = play(drug, &steps);
        let t = dosing_table(&s).expect("table");
        assert!(!t.rows.is_empty(), "{drug}: no rows");
        assert_eq!(t.weight, None, "{drug}");
        assert!(
            !t.info().iter().any(|(label, _)| *label == "Patient Weight"),
            "{drug}"
        );
        assert!(!t.subtitle().contains("Weight"), "{drug}: {}", t.subtitle());
        let export = export_rows(&t);
        assert!(
            !export
                .iter()
                .flatten()
                .any(|c| c.starts_with("Patient Weight")),
            "{drug}"
        );
        // The export keeps the title, medication, concentration, an empty row, and headers.
        assert_eq!(export[3], Vec::<String>::new(), "{drug}");
    }
}

// ---------------------------------------------------------------------------------------
// F3: blank inputs never take an example value.
// ---------------------------------------------------------------------------------------

#[test]
fn f3_a_formula_table_without_its_inputs_asks_for_them() {
    for (drug, steps, message) in [
        (
            "tabletCalc",
            vec![],
            "Enter the available dose per tablet in the calculator first.",
        ),
        (
            "liquidCalc",
            vec![],
            "Enter the available dose and the available volume in the calculator first.",
        ),
        (
            "liquidCalc",
            vec![Set("basicAvailableDose", "250")],
            "Enter the available volume in the calculator first.",
        ),
        (
            "injectionCalc",
            vec![Set("basicAvailVol", "4")],
            "Enter the available dose in the calculator first.",
        ),
        (
            "ivFlowRate",
            vec![],
            "Enter the total volume in the calculator first.",
        ),
        (
            "dropRate",
            vec![Set("basicTotalVol", "0")],
            "Enter the total volume in the calculator first.",
        ),
        (
            "weightDoseBasic",
            vec![],
            "Enter the dose per kilogram in the calculator first.",
        ),
        (
            "fentanyl",
            vec![Set("fentanylConc", "")],
            "Enter the fentanyl concentration in the calculator first.",
        ),
        (
            "fentanyl",
            vec![Set("fentanylConc", "0")],
            "Enter the fentanyl concentration in the calculator first.",
        ),
    ] {
        let s = play(drug, &steps);
        let t = dosing_table(&s).expect("the table screen opens with the message");
        assert_eq!(
            t.message.as_deref(),
            Some(message),
            "{drug} {}",
            steps.len()
        );
        assert!(t.rows.is_empty(), "{drug}");
        assert!(export_rows(&t).is_empty(), "{drug}");
        for example in [
            "250 mg/tab",
            "125 mg",
            "1000 mg",
            "1000 mL",
            "500 mL",
            "15 mg/kg",
            "50 mcg/mL",
        ] {
            assert!(
                !t.lines().iter().any(|l| l.contains(example)),
                "{drug}: {example}"
            );
        }
    }
}

#[test]
fn f3_fentanyl_without_a_concentration_asks_for_it() {
    for (conc, steps) in [
        ("", vec![Set("fentanylVol", "2")]),
        ("0", vec![Set("fentanylVol", "2")]),
        (
            "",
            vec![
                Call("setCalcMode", "rateToDose"),
                Set("fentanylDose", "100"),
            ],
        ),
    ] {
        let mut s = play("fentanyl", &steps);
        assert!(s.set_field("fentanylConc", conc));
        let l = lines(&s);
        assert!(
            has(&l, "Enter Concentration or Tap a Preset"),
            "{conc:?}: {l:?}"
        );
        assert!(!has(&l, "Delivered Fentanyl Dose"), "{conc:?}");
        assert!(!has(&l, "Required Volume to Draw"), "{conc:?}");
        // The website used 50 mcg/mL: 2 mL x 50 = 100 mcg, 100 mcg / 50 = 2 mL.
        assert!(!has(&l, "50 mcg/mL"), "{conc:?}: {l:?}");
    }
}

#[test]
fn f3_a_cleared_fentanyl_concentration_stays_empty_after_a_mode_change() {
    let mut s = play("fentanyl", &[Set("fentanylConc", "")]);
    assert!(s.act("setCalcMode", "rateToDose"));
    assert_eq!(s.field("fentanylConc"), Some(""));
    // A typed concentration still works: 100 mcg / 10 mcg/mL = 10 mL.
    assert!(s.set_field("fentanylConc", "10"));
    assert!(s.set_field("fentanylDose", "100"));
    let l = lines(&s);
    let i = l
        .iter()
        .position(|x| x == "Required Volume to Draw")
        .unwrap();
    assert_eq!(l[i + 1], "10");
}

#[test]
fn f3_the_potassium_ivf_volume_starts_empty_and_is_needed() {
    let s = play(
        "potassium",
        &[Set("calcWeight", "60"), Set("calcLabValue", "3")],
    );
    assert_eq!(s.field("calcIvfVol"), Some(""));
    let l = lines(&s);
    assert!(!has(&l, "K⁺ Deficit"), "{l:?}");
    assert!(!l.iter().any(|x| x.contains("250 mL")), "{l:?}");
    assert!(has(&l, "Enter IVF Volume"), "{l:?}");

    let s = play(
        "potassium",
        &[
            Set("calcWeight", "60"),
            Set("calcLabValue", "3"),
            Set("calcIvfVol", "250"),
        ],
    );
    let l = lines(&s);
    let i = l.iter().position(|x| x == "K⁺ Deficit").unwrap();
    assert_eq!(l[i + 1], "18");
    assert!(has(&l, "9 mL"));
    assert!(has(&l, "259 mL"));
}

// ---------------------------------------------------------------------------------------
// F4: the electrolyte and Custom Drip calculators have no dosing table.
// ---------------------------------------------------------------------------------------

#[test]
fn f4_electrolyte_and_custom_drip_calculators_have_no_table() {
    for (drug, steps) in [
        (
            "potassium",
            vec![Set("calcWeight", "60"), Set("calcLabValue", "3")],
        ),
        ("sodium", vec![Set("calcWeight", "70")]),
        ("bicarb", vec![Set("calcWeight", "70")]),
        (
            "customDrip",
            vec![
                Set("customDrugAmount", "200"),
                Set("customTotalVol", "50"),
                Set("calcWeight", "70"),
            ],
        ),
    ] {
        let s = play(drug, &steps);
        assert!(dosing_table(&s).is_none(), "{drug}");
        let t = table_data(&s);
        assert!(t.rows.is_empty(), "{drug}: {:?}", t.rows.first());
        assert!(export_rows(&t).is_empty(), "{drug}");
    }
}

// ---------------------------------------------------------------------------------------
// F6: a heparin mode change clears the dose.
// ---------------------------------------------------------------------------------------

#[test]
fn f6_a_heparin_mode_change_clears_the_dose() {
    // Review case: 1000 units/hr, then units/kg/hr with 80 kg gave 80000 units/hr.
    let mut s = play(
        "heparin",
        &[
            Set("calcDose", "1000"),
            Call("setHeparinMode", "unitsPerKgPerHr"),
            Set("calcWeight", "80"),
        ],
    );
    assert_eq!(s.field("calcDose"), Some(""));
    let l = lines(&s);
    assert!(!l.iter().any(|x| x.contains("80000")), "{l:?}");
    assert!(!has(&l, "Flow Rate"), "{l:?}");
    assert!(s.set_field("calcDose", "18"));
    let l = lines(&s);
    let i = l.iter().position(|x| x == "Flow Rate").unwrap();
    assert_eq!(l[i + 1], "36");

    // Back to units/hr: the units/kg/hr dose clears too.
    assert!(s.act("setHeparinMode", "unitsPerHr"));
    assert_eq!(s.field("calcDose"), Some(""));
}

#[test]
fn f6_the_same_heparin_mode_keeps_the_dose() {
    let s = play(
        "heparin",
        &[
            Set("calcDose", "1000"),
            Call("setHeparinMode", "unitsPerHr"),
        ],
    );
    assert_eq!(s.field("calcDose"), Some("1000"));
}

// ---------------------------------------------------------------------------------------
// F7: no brand name in the text that the app shows.
// ---------------------------------------------------------------------------------------

#[test]
fn f7_the_fentanyl_page_names_naloxone_without_a_brand() {
    for mode in ["doseToRate", "rateToDose"] {
        let l = lines(&play("fentanyl", &[Call("setCalcMode", mode)]));
        assert!(!l.iter().any(|x| x.contains("Narcan")), "{l:?}");
        assert!(l
            .iter()
            .any(|x| x.contains("Have Naloxone 0.4 mg immediately available.")));
    }
    let notes = icudrip_core::model::drug("fentanyl")
        .unwrap()
        .notes
        .unwrap();
    assert!(!notes.contains("Narcan"), "{notes}");
}
