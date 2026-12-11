//! App-only safety limits. These are captain decisions, not website behaviour.
//!
//! Patient weight (captain decision 2026-12-11, "weight limit 300kg"): a weight above
//! 300 kg shows a warning. It does not block the calculation; the result stays visible,
//! like the website dose-range warnings. The website has no weight limit, so the parity
//! test removes this one line before it compares the app with the website.

use crate::js;
use crate::view::{Block, Tone};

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

/// Puts the weight warning after each patient weight field (a field in kg).
pub fn add_weight_warnings(blocks: Vec<Block>) -> Vec<Block> {
    let mut out = Vec::with_capacity(blocks.len() + 1);
    for b in blocks {
        let warning = match &b {
            Block::Field(f) if f.suffix.as_deref() == Some("kg") => weight_warning(&f.value),
            _ => None,
        };
        out.push(b);
        if let Some(text) = warning {
            out.push(Block::notice(Tone::Warning, text));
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

    #[test]
    fn limit_values() {
        assert_eq!(weight_warning("300"), None);
        assert_eq!(weight_warning("300,0"), None);
        assert_eq!(weight_warning("300.1"), Some(WEIGHT_WARNING_TEXT));
        assert_eq!(weight_warning("1e3"), Some(WEIGHT_WARNING_TEXT));
        assert_eq!(weight_warning(""), None);
    }
}
