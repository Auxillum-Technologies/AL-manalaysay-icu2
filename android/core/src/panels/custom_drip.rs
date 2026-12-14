//! The Custom Drip calculator (website `renderCustomDripPanel` and `recalculateCustomDrip`).

use crate::calc::{custom_drip_conc_per_ml, custom_drip_hourly_amount, custom_drip_units_match};
use crate::js::{self, fmt, format_number};
use crate::model::Drug;
use crate::panels::{number_field, PanelField};
use crate::session::{CalcMode, Session, State};
use crate::view::{Action, Block, Choice, FieldKind, ResultCard, Tone};

/// The drug amount units: the option value and its text.
const DRUG_UNITS: [(&str, &str); 4] = [
    ("mg", "mg"),
    ("mcg", "mcg"),
    ("g", "grams"),
    ("units", "units"),
];

/// The dose units: the option value and its text.
const DOSE_UNITS: [(&str, &str); 10] = [
    ("mcg/kg/min", "mcg / kg / min"),
    ("mcg/kg/hr", "mcg / kg / hr"),
    ("mg/kg/min", "mg / kg / min"),
    ("mg/kg/hr", "mg / kg / hr"),
    ("mcg/min", "mcg / min"),
    ("mcg/hr", "mcg / hr"),
    ("mg/min", "mg / min"),
    ("mg/hr", "mg / hr"),
    ("units/hr", "units / hr"),
    ("units/kg/hr", "units / kg / hr"),
];

/// `state.customDrugUnit || 'mg'`.
pub(crate) fn drug_unit(state: &State) -> &str {
    if state.custom_drug_unit.is_empty() {
        "mg"
    } else {
        &state.custom_drug_unit
    }
}

/// `state.customDoseUnit || 'mcg/kg/min'`.
pub(crate) fn dose_unit(state: &State) -> &str {
    if state.custom_dose_unit.is_empty() {
        "mcg/kg/min"
    } else {
        &state.custom_dose_unit
    }
}

pub fn panel_fields(_drug: &Drug, state: &State) -> Vec<PanelField> {
    let mut f = vec![
        (
            "customDrugAmount",
            state.custom_drug_amount.clone(),
            FieldKind::Number,
        ),
        (
            "customDrugUnit",
            drug_unit(state).to_string(),
            FieldKind::Select,
        ),
        (
            "customTotalVol",
            state.custom_total_vol.clone(),
            FieldKind::Number,
        ),
        (
            "customDoseUnit",
            dose_unit(state).to_string(),
            FieldKind::Select,
        ),
        // The weight input is always on the page; the website only hides its group.
        ("calcWeight", state.weight.clone(), FieldKind::Number),
    ];
    if state.calc_mode == CalcMode::DoseToRate {
        f.push(("calcDose", state.dose.clone(), FieldKind::Number));
    } else {
        f.push(("calcRate", state.rate.clone(), FieldKind::Number));
    }
    f
}

fn select_choices(id: &str, options: &[(&str, &str)], current: &str) -> Block {
    Block::Choices(
        options
            .iter()
            .map(|(value, text)| Choice {
                lines: vec![text.to_string()],
                active: *value == current,
                action: Action::new("setBasicInput", format!("{}={}", id, value)),
            })
            .collect(),
    )
}

pub fn page(session: &Session, _drug: &Drug) -> Vec<Block> {
    let state = &session.state;
    let field = |id: &str| session.field(id).unwrap_or_default().to_string();
    let forward = state.calc_mode == CalcMode::DoseToRate;
    let unit = drug_unit(state);
    let dose_u = dose_unit(state);
    let weight_based = dose_u.contains("/kg/");

    let mut b = vec![Block::Choices(vec![
        Choice {
            lines: vec!["Dose → Rate".into()],
            active: forward,
            action: Action::new("setCalcMode", "doseToRate"),
        },
        Choice {
            lines: vec!["Rate → Dose".into()],
            active: !forward,
            action: Action::new("setCalcMode", "rateToDose"),
        },
    ])];

    b.push(Block::title("1. Solution Concentration"));
    b.push(number_field(
        "customDrugAmount",
        &field("customDrugAmount"),
        Some("Drug Amount & Unit"),
        None,
        "e.g. 200",
        "Drug amount",
    ));
    b.push(select_choices("customDrugUnit", &DRUG_UNITS, unit));
    b.push(number_field(
        "customTotalVol",
        &field("customTotalVol"),
        Some("Total Diluent / Solution Volume"),
        Some("mL"),
        "e.g. 250",
        "Total diluent or solution volume in mL",
    ));

    let result = result(session, unit, dose_u, weight_based);
    if let Some(conc) = &result.conc_text {
        b.push(Block::Text {
            text: conc.clone(),
            tone: Tone::Info,
        });
    }

    b.push(Block::title("2. Dose Unit & Patient Weight"));
    b.push(Block::text("Dose Unit"));
    b.push(select_choices("customDoseUnit", &DOSE_UNITS, dose_u));
    if weight_based {
        b.push(number_field(
            "calcWeight",
            &field("calcWeight"),
            Some("Patient Weight"),
            Some("kg"),
            "Enter weight",
            "Patient weight in kg",
        ));
    }

    b.push(Block::title("3. Computation"));
    if forward {
        b.push(number_field(
            "calcDose",
            &field("calcDose"),
            Some("Desired Dose"),
            Some(dose_u),
            "Enter dose",
            "Desired dose",
        ));
    } else {
        b.push(number_field(
            "calcRate",
            &field("calcRate"),
            Some("Current Flow Rate"),
            Some("mL/hr"),
            "Enter rate",
            "Current flow rate in mL/hr",
        ));
    }
    b.extend(result.blocks);
    b
}

/// What `recalculateCustomDrip` writes: the concentration line and the result area.
struct Outcome {
    conc_text: Option<String>,
    blocks: Vec<Block>,
}

fn result(session: &Session, unit: &str, dose_u: &str, weight_based: bool) -> Outcome {
    let state = &session.state;
    let amount = js::parse_float(&state.custom_drug_amount);
    let vol = js::parse_float(&state.custom_total_vol);
    let weight = js::parse_float(&state.weight);
    let dose = js::parse_float(&state.dose);
    let rate = js::parse_float(&state.rate);

    if amount.is_nan() || vol.is_nan() || amount <= 0.0 || vol <= 0.0 {
        return Outcome {
            conc_text: None,
            blocks: Vec::new(),
        };
    }

    let conc = custom_drip_conc_per_ml(amount, unit, vol);
    let conc_text = Some(if unit == "units" {
        format!("Concentration: {} units/mL", fmt(conc))
    } else {
        format!(
            "Concentration: {} mcg/mL ({} mg/mL)",
            fmt(conc),
            format_number(conc / 1000.0, 3)
        )
    });
    let none = |conc_text| Outcome {
        conc_text,
        blocks: Vec::new(),
    };

    if !custom_drip_units_match(unit, dose_u) {
        let need = if unit == "units" {
            "a units dose unit (units/hr or units/kg/hr)"
        } else {
            "a mcg, mg or g dose unit"
        };
        return Outcome {
            conc_text,
            blocks: vec![Block::notice(
                Tone::Danger,
                format!(
                    "The drug amount ({}) and the dose unit ({}) do not match. Select {}.",
                    unit, dose_u, need
                ),
            )],
        };
    }

    let no_weight = weight_based && (weight.is_nan() || weight <= 0.0);
    let card = if state.calc_mode == CalcMode::DoseToRate {
        if dose.is_nan() || dose <= 0.0 || no_weight {
            return none(conc_text);
        }
        let calc_rate = custom_drip_hourly_amount(dose_u, dose, weight) / conc;
        let gtts15 = (calc_rate * 15.0) / 60.0;
        let gtts20 = (calc_rate * 20.0) / 60.0;
        ResultCard {
            label: "Calculated Flow Rate".into(),
            value: fmt(calc_rate),
            unit: "mL/hr".into(),
            details: vec![
                ("Macro (15gtt)".into(), format!("{} gtts/min", fmt(gtts15))),
                ("Macro (20gtt)".into(), format!("{} gtts/min", fmt(gtts20))),
                (
                    "Micro (60gtt)".into(),
                    format!("{} ugtts/min", fmt(calc_rate)),
                ),
            ],
            tone: Tone::Neutral,
        }
    } else {
        if rate.is_nan() || rate <= 0.0 || no_weight {
            return none(conc_text);
        }
        let delivered = (rate * conc) / custom_drip_hourly_amount(dose_u, 1.0, weight);
        ResultCard {
            label: "Delivered Dose".into(),
            value: format_number(delivered, 4),
            unit: dose_u.to_string(),
            details: vec![
                ("Flow Rate".into(), format!("{} mL/hr", fmt(rate))),
                (
                    "Concentration".into(),
                    format!(
                        "{} {}/mL",
                        fmt(conc),
                        if unit == "units" { "U" } else { "mcg" }
                    ),
                ),
            ],
            tone: Tone::Neutral,
        }
    };
    Outcome {
        conc_text,
        blocks: vec![Block::Result(card)],
    }
}

pub fn act(_session: &mut Session, _name: &str, _arg: &str) -> bool {
    false
}

#[cfg(test)]
mod tests {
    #[test]
    fn page_actions_match_the_website() {
        crate::panels::fentanyl::tests::check_actions(include_str!(
            "../../tests/fixtures/custom_drip.jsonl"
        ));
    }
}
