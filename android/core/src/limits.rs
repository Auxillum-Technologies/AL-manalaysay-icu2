//! Safety limits on the input fields.
//!
//! Patient weight (captain decision 2026-12-11, "weight limit 300kg"): a weight above
//! 300 kg shows a warning. It does not block the calculation; the result stays visible,
//! like the dose-range warnings. The website shows the same warning (website PR 6).
//!
//! Weight and dose above 0 (review finding F12): the calculator reads a weight or a dose
//! of 0 or less as empty, so it shows no result, and the field shows a message. A partial
//! zero (only "0" and at most one ".", for example "0.", ".0" or "00") shows no message,
//! because the user may still be typing a value below 1. The website has the same rule and
//! the same messages (website PR 6).
//!
//! Any other number field below 0 (Android 0.1 review finding F1): the calculator reads a negative
//! value in any other number field as empty too, and shows a message after the field. "-0"
//! counts as negative, as for the dose. 0 itself is not negative, so the partial-zero rule
//! above does not change. This rule is app-only: the website computes negative results from
//! negative values, for example -125 mL/hr from a total volume of -1000 mL. The parity test
//! removes this message line before it compares the app with the website.
//!
//! A lab value of 0 (Android review 2 finding F19): the electrolyte calculators read a lab
//! value of 0 as empty, as a weight or a dose of 0. The partial-zero rule applies, so "0"
//! shows no message. The website computes a deficit from 0, for example 84 mEq of K+.
//!
//! Text that is not a number, and results that are not finite (Android review 2 finding F20):
//! a number field with text that is not a number (for example "5 mg", "1.2.3", or "1e400")
//! stores nothing, as a browser number input does, and shows a message after the field.
//! Text that can still become a number ("-", ".", "5e") shows no message. A page or a
//! dosing table whose numbers are not finite (a finite input such as "1e308" can overflow
//! in a formula) shows a message in place of the result. The website shows "Infinity".

use crate::js;
use crate::session::Session;
use crate::view::{Block, FieldKind, Tone};

/// The highest patient weight in kg that shows no warning.
pub const WEIGHT_WARNING_KG: f64 = 300.0;

/// The warning text for a weight above [`WEIGHT_WARNING_KG`].
pub const WEIGHT_WARNING_TEXT: &str =
    "Weight is above 300 kg. Check that the patient weight is correct.";

/// The warning for the weight text that the user typed, or None.
pub fn weight_warning(weight_text: &str) -> Option<&'static str> {
    let w = js::parse_input(weight_text);
    (w.is_finite() && w > WEIGHT_WARNING_KG).then_some(WEIGHT_WARNING_TEXT)
}

/// The message for a weight of 0 or less.
pub const WEIGHT_NOT_POSITIVE_TEXT: &str =
    "Weight must be more than 0 kg. Enter the patient weight.";

/// The message for a dose of 0 or less.
pub const DOSE_NOT_POSITIVE_TEXT: &str = "Dose must be more than 0. Enter the dose.";

/// The weight and dose fields, by website element id, with the message for a value of 0
/// or less.
const POSITIVE_FIELDS: [(&str, &str); 7] = [
    ("calcWeight", WEIGHT_NOT_POSITIVE_TEXT),
    ("basicWeight", WEIGHT_NOT_POSITIVE_TEXT),
    ("calcDose", DOSE_NOT_POSITIVE_TEXT),
    ("fentanylDose", DOSE_NOT_POSITIVE_TEXT),
    ("basicPrescribedDose", DOSE_NOT_POSITIVE_TEXT),
    ("basicDosePerKg", DOSE_NOT_POSITIVE_TEXT),
    ("basicTotalGivenDose", DOSE_NOT_POSITIVE_TEXT),
];

/// The message for a negative value in any other number field.
pub const NEGATIVE_TEXT: &str = "Value must not be negative. Check this field.";

/// The message for a lab value of 0.
pub const LAB_NOT_POSITIVE_TEXT: &str = "Lab value must be more than 0 mEq/L. Enter the lab value.";

/// The message after a number field whose text is not a number.
pub const NOT_A_NUMBER_TEXT: &str = "Enter a number.";

/// The message in place of a result whose numbers are not finite.
pub const NOT_FINITE_TEXT: &str = "The result is too large to show. Check the values.";

/// The message of a dosing table whose numbers are not finite.
pub const TABLE_NOT_FINITE_TEXT: &str =
    "The table values are too large to show. Check the values in the calculator.";

/// The message for the stored value of field `id` when it is a weight or a dose of 0 or
/// less, or None.
pub fn not_positive(id: &str, value: &str) -> Option<&'static str> {
    let (_, text) = POSITIVE_FIELDS.iter().find(|(f, _)| *f == id)?;
    let v = js::parse_float(value);
    (v <= 0.0).then_some(*text)
}

/// The message for the stored value of the number field `id` when the calculator reads it
/// as empty: a weight or a dose of 0 or less, or a negative value ("-0" included) in any
/// other number field. None for a value that the calculator uses.
pub fn refused(id: &str, value: &str) -> Option<&'static str> {
    if let Some(text) = not_positive(id, value) {
        return Some(text);
    }
    let v = js::parse_float(value);
    if v < 0.0 || (v == 0.0 && v.is_sign_negative()) {
        return Some(NEGATIVE_TEXT);
    }
    (id == "calcLabValue" && v == 0.0).then_some(LAB_NOT_POSITIVE_TEXT)
}

/// `true` when the typed `text` of a number field is not a number and cannot become one by
/// more typing: the field stores nothing and shows [`NOT_A_NUMBER_TEXT`]. Text that a digit
/// makes a number ("-", ".", "-.", "5e") is still being typed.
fn is_not_a_number(text: &str) -> bool {
    !text.trim().is_empty() && !js::is_filled(text) && !js::is_filled(&format!("{}0", text.trim()))
}

/// `true` when `line` shows a number that is not finite. Every number on a page goes through
/// the JavaScript number formatting, which writes such a number as "Infinity" or "NaN".
/// `formatNumber` writes NaN as "—" ([`js::format_number`]); no other text has that dash.
pub fn shows_non_finite(line: &str) -> bool {
    line.contains('—')
        || line
            .split(|c: char| !c.is_alphanumeric())
            .any(|word| word == "Infinity" || word == "NaN")
}

/// `true` for a partial zero: text of only "0" and at most one ".", with at least one
/// character ("0", "0.", ".0", "00"). The user may still be typing a value below 1, so the
/// field shows no message yet. The calculator still shows no result.
pub(crate) fn is_partial_zero(value: &str) -> bool {
    !value.is_empty()
        && value.bytes().all(|c| c == b'0' || c == b'.')
        && value.bytes().filter(|&c| c == b'.').count() <= 1
}

/// `true` for a line that only the app shows: the message for a negative value in a
/// number field other than a weight or a dose, the message for a lab value of 0, and the
/// message for text that is not a number. The website shows the weight warning and the
/// messages for a weight or a dose of 0 or less too.
pub fn is_app_only_line(line: &str) -> bool {
    [NEGATIVE_TEXT, LAB_NOT_POSITIVE_TEXT, NOT_A_NUMBER_TEXT].contains(&line)
}

/// The dose fields that share one input wrapper with their unit select on the website
/// (app.js renderBasicCalcPanel): (field id, unit select id). The website puts the field
/// message after the wrapper, so after the unit select.
const UNIT_SELECTS: [(&str, &str); 3] = [
    ("basicPrescribedDose", "basicPrescribedUnit"),
    ("basicDosePerKg", "basicDosePerKgUnit"),
    ("basicTotalGivenDose", "basicTotalGivenUnit"),
];

/// `true` when `block` is the unit select `unit_id`: choices that set that field.
fn is_unit_select(block: &Block, unit_id: &str) -> bool {
    let Block::Choices(options) = block else {
        return false;
    };
    let prefix = format!("{unit_id}=");
    !options.is_empty()
        && options
            .iter()
            .all(|o| o.action.name == "setBasicInput" && o.action.arg.starts_with(&prefix))
}

/// Puts the field messages after the fields of `session`: the weight warning after each
/// patient weight field (a field in kg), and the message for a value that [`refused`]
/// names. A field in [`UNIT_SELECTS`] has its message after its unit select when that
/// select is the next block, as on the website. `blocks` is the page of
/// [`Session::accepted`], so each field shows the text of `session` again.
pub fn add_field_messages(blocks: Vec<Block>, session: &Session) -> Vec<Block> {
    let mut out = Vec::with_capacity(blocks.len() + 1);
    // A message that waits for the unit select of its field: (unit select id, notice).
    let mut pending: Option<(&str, Block)> = None;
    for mut b in blocks {
        if let Some((unit_id, notice)) = pending.take() {
            if is_unit_select(&b, unit_id) {
                out.push(b);
                out.push(notice);
                continue;
            }
            out.push(notice);
        }
        let mut message = None;
        if let Block::Field(f) = &mut b {
            if let Some(value) = session.field(&f.id) {
                f.value = value.to_string();
            }
            let refusal = match f.kind {
                FieldKind::Number => refused(&f.id, &f.value),
                FieldKind::DateTime | FieldKind::Select => None,
            };
            let typed = session.field_text(&f.id).unwrap_or_default();
            message = match refusal {
                Some(_) if is_partial_zero(&f.value) => None,
                Some(text) => Some((Tone::Danger, text)),
                None if f.kind == FieldKind::Number && is_not_a_number(typed) => {
                    Some((Tone::Danger, NOT_A_NUMBER_TEXT))
                }
                None if f.suffix.as_deref() == Some("kg") => {
                    weight_warning(&f.value).map(|text| (Tone::Warning, text))
                }
                None => None,
            };
        }
        let unit_select = match &b {
            Block::Field(f) => UNIT_SELECTS
                .iter()
                .find(|(field, _)| *field == f.id)
                .map(|(_, unit)| *unit),
            _ => None,
        };
        out.push(b);
        if let Some((tone, text)) = message {
            let notice = Block::notice(tone, text);
            match unit_select {
                Some(unit_id) => pending = Some((unit_id, notice)),
                None => out.push(notice),
            }
        }
    }
    if let Some((_, notice)) = pending {
        out.push(notice);
    }
    out
}

/// When a block shows a number that is not finite, removes that block, every result block
/// (result cards, range bars, rows, formula steps, tables, and cards), and the result
/// buttons (the formula steps and the dosing table), and puts [`NOT_FINITE_TEXT`] in place
/// of the first block that shows such a number. A result that looks finite can come from a
/// value that is not: 5 mcg/kg/min at an infinite concentration gives 0 mL/hr. The input
/// blocks and the notices stay. A page without such a number does not change.
pub fn refuse_non_finite(blocks: Vec<Block>) -> Vec<Block> {
    let is_input = |b: &Block| {
        matches!(
            b,
            Block::Title(_) | Block::Choices(_) | Block::Field(_) | Block::Button { .. }
        )
    };
    let bad = |b: &Block| !is_input(b) && b.lines().iter().any(|l| shows_non_finite(l));
    if !blocks.iter().any(bad) {
        return blocks;
    }
    let is_result = |b: &Block| match b {
        Block::Button { action, .. } => {
            action.name == "toggleFormulaBreakdown" || action.name == "openDosingTable"
        }
        Block::Result(_)
        | Block::RangeBar { .. }
        | Block::Rows { .. }
        | Block::Formula { .. }
        | Block::Table { .. }
        | Block::Card { .. } => true,
        _ => false,
    };
    let mut out = Vec::with_capacity(blocks.len());
    let mut noted = false;
    for b in blocks {
        if bad(&b) {
            if !noted {
                out.push(Block::notice(Tone::Danger, NOT_FINITE_TEXT));
                noted = true;
            }
        } else if !is_result(&b) {
            out.push(b);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session::Session;
    use crate::view::page_lines;

    fn lines(drug: &str, steps: &[(&str, &str)]) -> Vec<String> {
        let mut s = Session::new();
        assert!(s.open(drug));
        for (id, text) in steps {
            assert!(s.set_field(id, text), "no field {id}");
        }
        page_lines(&s.page())
    }

    fn warned(lines: &[String]) -> bool {
        lines.iter().any(|l| l == WEIGHT_WARNING_TEXT)
    }

    #[test]
    fn weight_300_kg_shows_no_warning() {
        let l = lines("dopamine", &[("calcWeight", "300"), ("calcDose", "5")]);
        assert!(!warned(&l));
    }

    #[test]
    fn weight_300_1_kg_shows_the_warning_and_keeps_the_result() {
        let l = lines("dopamine", &[("calcWeight", "300.1"), ("calcDose", "5")]);
        assert!(warned(&l));
        // Standard formula: 5 mcg/kg/min x 300.1 kg x 60 min/hr / 800 mcg/mL = 112.5375 mL/hr.
        let i = l
            .iter()
            .position(|x| x == "Flow Rate")
            .expect("flow rate result shows");
        assert_eq!(l[i + 1], "112.54");
        // The warning comes right after the weight field.
        let w = l.iter().position(|x| x == WEIGHT_WARNING_TEXT).unwrap();
        assert_eq!(l[w - 1], "kg");
    }

    #[test]
    fn warning_on_other_weight_fields() {
        assert!(warned(&lines("potassium", &[("calcWeight", "300.1")])));
        assert!(warned(&lines("bicarb", &[("calcWeight", "301")])));
        assert!(!warned(&lines("bicarb", &[("calcWeight", "")])));
        assert!(!warned(&lines("bicarb", &[("calcWeight", "abc")])));
    }

    fn field_value(s: &Session, id: &str) -> Option<String> {
        s.page().into_iter().find_map(|b| match b {
            Block::Field(f) if f.id == id => Some(f.value),
            _ => None,
        })
    }

    #[test]
    fn negative_weight_and_dose_show_messages_and_no_result() {
        // The website shows 26.25 mL/hr here (5 x 70 x 60 / 800, signs cancel).
        let l = lines("dopamine", &[("calcWeight", "-70"), ("calcDose", "-5")]);
        assert!(!l.iter().any(|x| x == "Flow Rate"), "{l:?}");
        assert!(!l.iter().any(|x| x == "26.25"));
        let w = l
            .iter()
            .position(|x| x == WEIGHT_NOT_POSITIVE_TEXT)
            .unwrap();
        assert_eq!(l[w - 1], "kg");
        assert!(l.iter().any(|x| x == DOSE_NOT_POSITIVE_TEXT));
    }

    fn danger(s: &Session) -> bool {
        s.page().iter().any(|b| {
            matches!(
                b,
                Block::Notice {
                    tone: Tone::Danger,
                    ..
                }
            )
        })
    }

    #[test]
    fn typing_a_dose_below_1_shows_no_message_until_the_result() {
        // Norepinephrine 0.05 mcg/kg/min, 40 kg, 80 mcg/mL (4 mg in 50 mL):
        // 0.05 x 40 x 60 / 80 = 1.5 mL/hr.
        let mut s = Session::new();
        assert!(s.open("levophed"));
        assert!(s.set_field("calcWeight", "40"));
        for typed in ["0", "0.", "0.0"] {
            assert!(s.set_field("calcDose", typed));
            let l = page_lines(&s.page());
            assert!(!danger(&s), "{typed:?}");
            assert!(!l.iter().any(|x| x == "Flow Rate"), "{typed:?}");
        }
        assert!(s.set_field("calcDose", "0.05"));
        let l = page_lines(&s.page());
        assert!(!danger(&s));
        let i = l.iter().position(|x| x == "Flow Rate").expect("result");
        assert_eq!(l[i + 1].parse::<f64>(), Ok(1.5));
    }

    #[test]
    fn partial_zero_rule_for_each_typed_dose() {
        // Firstmate decision O2 (review gate 4): a partial zero shows no result and no
        // message; ".05" gives a result; "-0" and "-1" give the message and no result.
        // "0.0.1" is not a number, so the field is empty (see the test below for its
        // message). Norepinephrine, 40 kg, 80 mcg/mL: 0.05 x 40 x 60 / 80 = 1.5 mL/hr.
        for (typed, message, result) in [
            ("0", false, false),
            ("0.", false, false),
            ("0.0", false, false),
            (".", false, false),
            (".0", false, false),
            (".00", false, false),
            ("00", false, false),
            (".05", false, true),
            ("-0", true, false),
            ("-1", true, false),
        ] {
            let mut s = Session::new();
            assert!(s.open("levophed"));
            assert!(s.set_field("calcWeight", "40"));
            assert!(s.set_field("calcDose", typed));
            let l = page_lines(&s.page());
            assert_eq!(
                l.iter().any(|x| x == DOSE_NOT_POSITIVE_TEXT),
                message,
                "{typed:?} message"
            );
            assert_eq!(danger(&s), message, "{typed:?} danger");
            let rate = l.iter().position(|x| x == "Flow Rate");
            assert_eq!(rate.is_some(), result, "{typed:?} result");
            if let Some(i) = rate {
                assert_eq!(l[i + 1].parse::<f64>(), Ok(1.5), "{typed:?}");
            }
        }
    }

    #[test]
    fn text_that_is_not_a_number_shows_its_own_message() {
        // "0.0.1" is not a partial zero (two "." and a "1"), and it is not a number. The
        // field stays empty, and the field shows "Enter a number." (Android review 2 finding
        // F20), not the message for a dose of 0 or less.
        let mut s = Session::new();
        assert!(s.open("levophed"));
        assert!(s.set_field("calcWeight", "40"));
        assert!(s.set_field("calcDose", "0.0.1"));
        assert_eq!(s.field("calcDose"), Some(""));
        let l = page_lines(&s.page());
        assert!(l.iter().any(|x| x == NOT_A_NUMBER_TEXT), "{l:?}");
        assert!(!l.iter().any(|x| x == DOSE_NOT_POSITIVE_TEXT), "{l:?}");
        assert!(!l.iter().any(|x| x == "Flow Rate"), "{l:?}");
    }

    #[test]
    fn a_zero_weight_shows_no_result_and_no_message() {
        for typed in ["0", "0.", "0.0", ".0", "00"] {
            let mut s = Session::new();
            assert!(s.open("dopamine"));
            assert!(s.set_field("calcWeight", typed));
            assert!(s.set_field("calcDose", "5"));
            let l = page_lines(&s.page());
            assert!(!danger(&s), "{typed:?}");
            assert!(
                !l.iter().any(|x| x == WEIGHT_NOT_POSITIVE_TEXT),
                "{typed:?}"
            );
            assert!(!l.iter().any(|x| x == "Flow Rate"), "{typed:?}");
        }
    }

    #[test]
    fn a_negative_weight_shows_the_message_and_no_result() {
        let l = lines("dopamine", &[("calcWeight", "-1"), ("calcDose", "5")]);
        assert!(l.iter().any(|x| x == WEIGHT_NOT_POSITIVE_TEXT));
        assert!(!l.iter().any(|x| x == "Flow Rate"));
    }

    #[test]
    fn a_negative_dose_still_shows_the_refusal() {
        for typed in ["-1", "-0.5", "-0"] {
            let l = lines("dopamine", &[("calcWeight", "70"), ("calcDose", typed)]);
            assert!(l.iter().any(|x| x == DOSE_NOT_POSITIVE_TEXT), "{typed:?}");
            assert!(!l.iter().any(|x| x == "Flow Rate"), "{typed:?}");
        }
    }

    #[test]
    fn the_field_keeps_the_typed_value() {
        let mut s = Session::new();
        assert!(s.open("dopamine"));
        assert!(s.set_field("calcWeight", "-70"));
        assert_eq!(field_value(&s, "calcWeight").as_deref(), Some("-70"));
    }

    #[test]
    fn other_calculators_reject_a_weight_or_dose_of_0_or_less() {
        for (drug, steps, text) in [
            (
                "fentanyl",
                vec![("fentanylDose", "-50")],
                DOSE_NOT_POSITIVE_TEXT,
            ),
            (
                "customDrip",
                vec![("calcWeight", "-1")],
                WEIGHT_NOT_POSITIVE_TEXT,
            ),
            (
                "potassium",
                vec![("calcWeight", "-1")],
                WEIGHT_NOT_POSITIVE_TEXT,
            ),
        ] {
            let mut s = Session::new();
            assert!(s.open(drug), "{drug}");
            if drug == "fentanyl" {
                assert!(s.act("setCalcMode", "rateToDose"));
            }
            for (id, v) in steps {
                assert!(s.set_field(id, v), "{drug} {id}");
            }
            assert!(page_lines(&s.page()).iter().any(|x| x == text), "{drug}");
        }
    }

    #[test]
    fn the_dosing_table_reads_a_negative_weight_as_empty() {
        // The website table uses 70 kg for an empty weight and for 0. The app table asks
        // for the weight instead (Android 0.1 review finding F2).
        let mut s = Session::new();
        assert!(s.open("dopamine"));
        assert!(s.set_field("calcWeight", "-50"));
        let t = crate::table::table_data(&s);
        assert_eq!(t.weight, None);
        assert!(t.rows.is_empty());
        assert!(t.message.is_some());
    }

    #[test]
    fn refused_values() {
        assert_eq!(refused("calcLabValue", "-3"), Some(NEGATIVE_TEXT));
        assert_eq!(refused("calcLabValue", "-0"), Some(NEGATIVE_TEXT));
        // A lab value of 0 is empty (Android review 2 finding F19).
        assert_eq!(refused("calcLabValue", "0"), Some(LAB_NOT_POSITIVE_TEXT));
        assert_eq!(refused("calcBaseDeficit", "0"), None);
        assert_eq!(refused("calcLabValue", ""), None);
        assert_eq!(refused("calcLabValue", "3"), None);
        // The weight and dose fields keep their own message, also for 0.
        assert_eq!(refused("calcWeight", "-1"), Some(WEIGHT_NOT_POSITIVE_TEXT));
        assert_eq!(refused("calcDose", "0"), Some(DOSE_NOT_POSITIVE_TEXT));
    }

    #[test]
    fn limit_values() {
        assert_eq!(weight_warning("300"), None);
        assert_eq!(weight_warning("300,0"), None);
        assert_eq!(weight_warning("300.1"), Some(WEIGHT_WARNING_TEXT));
        assert_eq!(weight_warning("1e3"), Some(WEIGHT_WARNING_TEXT));
        assert_eq!(weight_warning(""), None);
    }
}
