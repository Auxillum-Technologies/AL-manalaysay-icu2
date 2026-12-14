//! The six basic formula calculators ("Drug Calculations Made Easy"): tablets, liquids,
//! injections, IV flow rate, drops per minute, and weight-based dosing (website
//! `renderBasicFormulaPanel` and `recalculateBasicFormula`).

use crate::js::{self, format_number};
use crate::model::{Drug, Formula};
use crate::panels::{iv, notes_block, number_field, PanelField};
use crate::session::{CalcMode, Session, State};
use crate::view::{Action, Block, Choice, FieldKind, ResultCard, Step, Tone};

/// The mass unit options of a select: (value, text).
const MASS: [(&str, &str); 3] = [("mg", "mg"), ("mcg", "mcg"), ("g", "g")];
const MASS_PER_TAB: [(&str, &str); 3] = [("mg", "mg/tab"), ("mcg", "mcg/tab"), ("g", "g/tab")];
const MASS_PER_KG: [(&str, &str); 3] = [("mg", "mg/kg"), ("mcg", "mcg/kg"), ("g", "g/kg")];

const DROP_FACTORS: [(&str, &str); 4] = [
    ("10", "10 gtt/mL (Macro drip)"),
    ("15", "15 gtt/mL (Macro drip)"),
    ("20", "20 gtt/mL (Standard macro drip)"),
    ("60", "60 gtt/mL (Micro drip / Pediatric)"),
];
const TIME_UNITS: [(&str, &str); 2] = [("hours", "Hours"), ("minutes", "Minutes")];

fn forward(state: &State) -> bool {
    state.calc_mode != CalcMode::RateToDose
}

/// The start value of a unit select: the selected option, else the first option.
fn unit_select(id: &'static str, unit: &str) -> PanelField {
    let v = if MASS.iter().any(|(m, _)| *m == unit) {
        unit
    } else {
        "mg"
    };
    (id, v.to_string(), FieldKind::Select)
}

/// The number field of a basic formula unit select, or None for another field.
pub(crate) fn unit_number_field(select_id: &str) -> Option<&'static str> {
    match select_id {
        "basicPrescribedUnit" => Some("basicPrescribedDose"),
        "basicAvailableUnit" => Some("basicAvailableDose"),
        "basicDosePerKgUnit" => Some("basicDosePerKg"),
        "basicTotalGivenUnit" => Some("basicTotalGivenDose"),
        "basicTimeUnit" => Some("basicTimeVal"),
        _ => None,
    }
}

fn number(id: &'static str) -> PanelField {
    (id, String::new(), FieldKind::Number)
}

pub fn panel_fields(drug: &Drug, state: &State) -> Vec<PanelField> {
    let fwd = forward(state);
    let u = &state.basic_units;
    match drug.formula {
        Formula::TabletCalc if fwd => vec![
            number("basicPrescribedDose"),
            unit_select("basicPrescribedUnit", &u.prescribed),
            number("basicAvailableDose"),
            unit_select("basicAvailableUnit", &u.available),
        ],
        Formula::TabletCalc => vec![
            number("basicGivenTabs"),
            number("basicAvailableDose"),
            unit_select("basicAvailableUnit", &u.available),
        ],
        Formula::LiquidCalc | Formula::InjectionCalc if fwd => vec![
            number("basicPrescribedDose"),
            unit_select("basicPrescribedUnit", &u.prescribed),
            number("basicAvailableDose"),
            unit_select("basicAvailableUnit", &u.available),
            number("basicAvailVol"),
        ],
        Formula::LiquidCalc | Formula::InjectionCalc => vec![
            number("basicAdminVol"),
            number("basicAvailableDose"),
            unit_select("basicAvailableUnit", &u.available),
            number("basicAvailVol"),
        ],
        Formula::IvFlowRateCalc => {
            let mut f = vec![
                number("basicTotalVol"),
                number(if fwd {
                    "basicTimeHours"
                } else {
                    "basicPumpRate"
                }),
            ];
            f.extend(iv::fields(state, false));
            f
        }
        Formula::DropRateCalc if fwd => vec![
            number("basicTotalVol"),
            ("basicDropFactor", "20".into(), FieldKind::Select),
            number("basicTimeVal"),
            ("basicTimeUnit", "hours".into(), FieldKind::Select),
        ],
        Formula::DropRateCalc => vec![
            number("basicTotalVol"),
            ("basicDropFactor", "20".into(), FieldKind::Select),
            number("basicTargetGtt"),
        ],
        Formula::WeightDoseCalc if fwd => vec![
            number("basicDosePerKg"),
            unit_select("basicDosePerKgUnit", &u.dose_per_kg),
            ("basicWeight", state.weight.clone(), FieldKind::Number),
        ],
        Formula::WeightDoseCalc => vec![
            number("basicTotalGivenDose"),
            unit_select("basicTotalGivenUnit", &u.total_given),
            ("basicWeight", state.weight.clone(), FieldKind::Number),
        ],
        _ => Vec::new(),
    }
}

// ---------------------------------------------------------------------------
// The input part of the panel (renderBasicFormulaPanel)
// ---------------------------------------------------------------------------

/// The mode switcher: forward ("doseToRate") and reverse ("rateToDose").
fn mode_switch(fwd: bool, forward_text: &str, reverse_text: &str) -> Block {
    Block::Choices(vec![
        Choice {
            lines: vec![forward_text.into()],
            active: fwd,
            action: Action::new("setCalcMode", "doseToRate"),
        },
        Choice {
            lines: vec![reverse_text.into()],
            active: !fwd,
            action: Action::new("setCalcMode", "rateToDose"),
        },
    ])
}

/// A `<select>` shown as a choice row. Each option sets the field, as a selection does.
fn select(session: &Session, id: &str, options: &[(&str, &str)]) -> Block {
    let selected = session.field(id).unwrap_or_default();
    Block::Choices(
        options
            .iter()
            .map(|(v, text)| Choice {
                lines: vec![text.to_string()],
                active: *v == selected,
                action: Action::new("setBasicInput", format!("{}={}", id, v)),
            })
            .collect(),
    )
}

fn input(
    session: &Session,
    id: &str,
    suffix: Option<&str>,
    placeholder: &str,
    accessible: &str,
) -> Block {
    number_field(
        id,
        session.field(id).unwrap_or_default(),
        None,
        suffix,
        placeholder,
        accessible,
    )
}

/// A preset row: `setBasicInput(id, value)` for each (value, text).
fn presets(label: &str, id: &str, values: &[(&str, &str)]) -> Vec<Block> {
    vec![
        Block::text(label),
        Block::Choices(
            values
                .iter()
                .map(|(v, text)| Choice {
                    lines: vec![text.to_string()],
                    active: false,
                    action: Action::new("setBasicInput", format!("{}={}", id, v)),
                })
                .collect(),
        ),
    ]
}

/// A preset row of `setBasicMultiInputs({...})`: (arg "id=value;id=value", text).
fn multi_presets(label: &str, values: &[(&str, &str)]) -> Vec<Block> {
    vec![
        Block::text(label),
        Block::Choices(
            values
                .iter()
                .map(|(arg, text)| Choice {
                    lines: vec![text.to_string()],
                    active: false,
                    action: Action::new("setBasicMultiInputs", *arg),
                })
                .collect(),
        ),
    ]
}

/// The same number for value and text, for example ("125", "125").
fn same(values: &[&'static str]) -> Vec<(&'static str, &'static str)> {
    values.iter().map(|v| (*v, *v)).collect()
}

const STOCK_PRESETS: [(&str, &str); 5] = [
    ("basicAvailableDose=125;basicAvailVol=5", "125 / 5mL"),
    ("basicAvailableDose=250;basicAvailVol=5", "250 / 5mL"),
    ("basicAvailableDose=200;basicAvailVol=5", "200 / 5mL"),
    ("basicAvailableDose=400;basicAvailVol=5", "400 / 5mL"),
    ("basicAvailableDose=100;basicAvailVol=1", "100 / 1mL"),
];

const VIAL_PRESETS: [(&str, &str); 5] = [
    ("basicAvailableDose=500;basicAvailVol=5", "500 / 5mL"),
    ("basicAvailableDose=500;basicAvailVol=10", "500 / 10mL"),
    ("basicAvailableDose=1000;basicAvailVol=10", "1,000 / 10mL"),
    ("basicAvailableDose=1000;basicAvailVol=20", "1,000 / 20mL"),
    ("basicAvailableDose=2000;basicAvailVol=20", "2,000 / 20mL"),
];

const WEIGHT_PRESETS: [(&str, &str); 7] = [
    ("10", "10 kg"),
    ("20", "20 kg"),
    ("40", "40 kg"),
    ("50", "50 kg"),
    ("60", "60 kg"),
    ("70", "70 kg"),
    ("80", "80 kg"),
];

fn tablet_strength(session: &Session) -> Vec<Block> {
    let mut b = vec![
        Block::title("2. Available Dose per Tablet"),
        input(
            session,
            "basicAvailableDose",
            None,
            "e.g. 250",
            "Available dose per tablet",
        ),
        select(session, "basicAvailableUnit", &MASS_PER_TAB),
    ];
    b.extend(presets(
        "Strength:",
        "basicAvailableDose",
        &[
            ("100", "100"),
            ("250", "250"),
            ("500", "500"),
            ("1000", "1,000"),
        ],
    ));
    b
}

/// The stock section of the liquid and injection calculators.
fn stock_section(session: &Session, injection: bool) -> Vec<Block> {
    let (title, dose_ph, vol_ph, label, list) = if injection {
        (
            "2. Available Vial & Diluent Volume",
            "Vial (e.g. 1000)",
            "Diluent (e.g. 10)",
            "Vial Stock:",
            &VIAL_PRESETS,
        )
    } else {
        (
            "2. Stock Suspension Strength",
            "Dose (e.g. 125)",
            "Vol (e.g. 5)",
            "Standard Stock:",
            &STOCK_PRESETS,
        )
    };
    let mut b = vec![
        Block::title(title),
        input(
            session,
            "basicAvailableDose",
            None,
            dose_ph,
            "Available dose",
        ),
        select(session, "basicAvailableUnit", &MASS),
        input(
            session,
            "basicAvailVol",
            Some("mL"),
            vol_ph,
            "Available volume in mL",
        ),
    ];
    b.extend(multi_presets(label, list));
    b
}

fn prescribed_section(session: &Session, placeholder: &str, values: &[(&str, &str)]) -> Vec<Block> {
    let mut b = vec![
        Block::title("1. Prescribed Dose"),
        input(
            session,
            "basicPrescribedDose",
            None,
            placeholder,
            "Prescribed dose",
        ),
        select(session, "basicPrescribedUnit", &MASS),
    ];
    b.extend(presets("Presets:", "basicPrescribedDose", values));
    b
}

fn weight_section(session: &Session) -> Vec<Block> {
    let mut b = vec![
        Block::title("2. Patient Body Weight"),
        input(
            session,
            "basicWeight",
            Some("kg"),
            "e.g. 70",
            "Patient weight in kg",
        ),
    ];
    b.extend(presets("Weight:", "basicWeight", &WEIGHT_PRESETS));
    b
}

fn total_volume_section(
    session: &Session,
    title: &str,
    placeholder: &str,
    values: &[(&str, &str)],
) -> Vec<Block> {
    let mut b = vec![
        Block::title(title),
        input(
            session,
            "basicTotalVol",
            Some("mL"),
            placeholder,
            "Total volume in mL",
        ),
    ];
    b.extend(presets("Volume:", "basicTotalVol", values));
    b
}

const VOLUMES_4: [(&str, &str); 4] = [
    ("100", "100 mL"),
    ("250", "250 mL"),
    ("500", "500 mL"),
    ("1000", "1,000 mL"),
];

fn inputs(session: &Session, drug: &Drug) -> Vec<Block> {
    let fwd = forward(&session.state);
    let mut b = Vec::new();
    match drug.formula {
        Formula::TabletCalc => {
            b.push(mode_switch(
                fwd,
                "Dose → Tablets (Forward)",
                "Tablets → Dose (Reverse)",
            ));
            if fwd {
                b.extend(prescribed_section(
                    session,
                    "e.g. 500",
                    &[
                        ("125", "125"),
                        ("250", "250"),
                        ("500", "500"),
                        ("650", "650"),
                        ("1000", "1,000"),
                    ],
                ));
            } else {
                b.push(Block::title("1. Number of Tablets Administered"));
                b.push(input(
                    session,
                    "basicGivenTabs",
                    Some("tablets"),
                    "e.g. 2",
                    "Number of tablets administered",
                ));
                b.extend(presets(
                    "Presets:",
                    "basicGivenTabs",
                    &[
                        ("0.5", "0.5 tab"),
                        ("1", "1 tab"),
                        ("1.5", "1.5 tabs"),
                        ("2", "2 tabs"),
                        ("3", "3 tabs"),
                        ("4", "4 tabs"),
                    ],
                ));
            }
            b.extend(tablet_strength(session));
        }
        Formula::LiquidCalc => {
            b.push(mode_switch(
                fwd,
                "Dose → Volume (Forward)",
                "Volume → Dose (Reverse)",
            ));
            if fwd {
                b.extend(prescribed_section(
                    session,
                    "e.g. 250",
                    &same(&["125", "250", "375", "500", "750"]),
                ));
            } else {
                b.push(Block::title("1. Volume Administered"));
                b.push(input(
                    session,
                    "basicAdminVol",
                    Some("mL"),
                    "e.g. 10",
                    "Volume administered in mL",
                ));
                b.extend(presets(
                    "Presets:",
                    "basicAdminVol",
                    &[
                        ("2.5", "2.5 mL"),
                        ("5", "5 mL (1 tsp)"),
                        ("7.5", "7.5 mL"),
                        ("10", "10 mL"),
                        ("15", "15 mL (1 tbsp)"),
                        ("20", "20 mL"),
                    ],
                ));
            }
            b.extend(stock_section(session, false));
        }
        Formula::InjectionCalc => {
            b.push(mode_switch(
                fwd,
                "Dose → Diluent Vol (Forward)",
                "Injected Vol → Dose (Reverse)",
            ));
            if fwd {
                b.extend(prescribed_section(
                    session,
                    "e.g. 500",
                    &[
                        ("250", "250"),
                        ("500", "500"),
                        ("750", "750"),
                        ("1000", "1,000"),
                        ("2000", "2,000"),
                    ],
                ));
            } else {
                b.push(Block::title("1. Volume Injected / Administered"));
                b.push(input(
                    session,
                    "basicAdminVol",
                    Some("mL"),
                    "e.g. 5",
                    "Volume injected in mL",
                ));
                b.extend(presets(
                    "Presets:",
                    "basicAdminVol",
                    &[
                        ("2", "2 mL"),
                        ("5", "5 mL"),
                        ("10", "10 mL"),
                        ("15", "15 mL"),
                        ("20", "20 mL"),
                    ],
                ));
            }
            b.extend(stock_section(session, true));
        }
        Formula::IvFlowRateCalc => {
            b.push(mode_switch(
                fwd,
                "Time → Flow Rate (Forward)",
                "Rate → Infusion Time (Reverse)",
            ));
            if fwd {
                b.extend(total_volume_section(
                    session,
                    "1. Total Volume to Infuse",
                    "e.g. 1000",
                    &[
                        ("100", "100 mL"),
                        ("250", "250 mL"),
                        ("500", "500 mL"),
                        ("1000", "1,000 mL"),
                        ("2000", "2,000 mL"),
                    ],
                ));
                b.push(Block::title("2. Infusion Time Duration"));
                b.push(input(
                    session,
                    "basicTimeHours",
                    Some("hours"),
                    "e.g. 8",
                    "Infusion time in hours",
                ));
                b.extend(presets(
                    "Duration:",
                    "basicTimeHours",
                    &[
                        ("1", "1 hr"),
                        ("2", "2 hrs"),
                        ("4", "4 hrs"),
                        ("6", "6 hrs"),
                        ("8", "8 hrs"),
                        ("12", "12 hrs"),
                        ("24", "24 hrs"),
                    ],
                ));
            } else {
                b.extend(total_volume_section(
                    session,
                    "1. Total Volume to Infuse",
                    "e.g. 1000",
                    &VOLUMES_4,
                ));
                b.push(Block::title("2. Pump Flow Rate"));
                b.push(input(
                    session,
                    "basicPumpRate",
                    Some("mL/hr"),
                    "e.g. 125",
                    "Pump flow rate in mL per hour",
                ));
                b.extend(presets(
                    "Flow Rate:",
                    "basicPumpRate",
                    &[
                        ("42", "42 mL/hr"),
                        ("63", "63 mL/hr"),
                        ("75", "75 mL/hr"),
                        ("83", "83 mL/hr"),
                        ("100", "100 mL/hr"),
                        ("125", "125 mL/hr"),
                        ("150", "150 mL/hr"),
                        ("200", "200 mL/hr"),
                    ],
                ));
            }
            b.extend(iv::start_time_section(session));
        }
        Formula::DropRateCalc => {
            b.push(mode_switch(
                fwd,
                "Time → Drop Rate (Forward)",
                "Drop Rate → Time (Reverse)",
            ));
            b.extend(total_volume_section(
                session,
                "1. Total Volume",
                "e.g. 500",
                &VOLUMES_4,
            ));
            b.push(Block::title("2. Tubing Drop Factor"));
            b.push(select(session, "basicDropFactor", &DROP_FACTORS));
            if fwd {
                b.extend(presets(
                    "Drop Sets:",
                    "basicDropFactor",
                    &[
                        ("10", "10 gtt/mL"),
                        ("15", "15 gtt/mL"),
                        ("20", "20 gtt/mL"),
                        ("60", "60 gtt/mL"),
                    ],
                ));
                b.push(Block::title("3. Infusion Time Duration"));
                b.push(input(
                    session,
                    "basicTimeVal",
                    None,
                    "e.g. 4",
                    "Infusion time",
                ));
                b.push(select(session, "basicTimeUnit", &TIME_UNITS));
                b.extend(multi_presets(
                    "Time:",
                    &[
                        ("basicTimeVal=1;basicTimeUnit=hours", "1 hr"),
                        ("basicTimeVal=2;basicTimeUnit=hours", "2 hrs"),
                        ("basicTimeVal=4;basicTimeUnit=hours", "4 hrs"),
                        ("basicTimeVal=6;basicTimeUnit=hours", "6 hrs"),
                        ("basicTimeVal=8;basicTimeUnit=hours", "8 hrs"),
                        ("basicTimeVal=12;basicTimeUnit=hours", "12 hrs"),
                    ],
                ));
            } else {
                b.push(Block::title("3. Observed / Ordered Drop Rate"));
                b.push(input(
                    session,
                    "basicTargetGtt",
                    Some("gtt/min"),
                    "e.g. 42",
                    "Drop rate in drops per minute",
                ));
                b.extend(presets(
                    "Drop Rate:",
                    "basicTargetGtt",
                    &[
                        ("15", "15 gtt/min"),
                        ("21", "21 gtt/min"),
                        ("31", "31 gtt/min"),
                        ("42", "42 gtt/min"),
                        ("63", "63 gtt/min"),
                        ("83", "83 gtt/min"),
                    ],
                ));
            }
        }
        Formula::WeightDoseCalc => {
            b.push(mode_switch(
                fwd,
                "Dose/kg → Total Dose (Forward)",
                "Total Dose → Dose/kg (Reverse)",
            ));
            if fwd {
                b.push(Block::title("1. Dose Per Kilogram"));
                b.push(input(
                    session,
                    "basicDosePerKg",
                    None,
                    "e.g. 15",
                    "Dose per kilogram",
                ));
                b.push(select(session, "basicDosePerKgUnit", &MASS_PER_KG));
                b.extend(presets(
                    "Dose/kg:",
                    "basicDosePerKg",
                    &same(&["5", "10", "15", "20", "25", "50"]),
                ));
            } else {
                b.push(Block::title("1. Total Administered Dose"));
                b.push(input(
                    session,
                    "basicTotalGivenDose",
                    None,
                    "e.g. 300",
                    "Total administered dose",
                ));
                b.push(select(session, "basicTotalGivenUnit", &MASS));
                b.extend(presets(
                    "Total Dose:",
                    "basicTotalGivenDose",
                    &[
                        ("100", "100"),
                        ("250", "250"),
                        ("300", "300"),
                        ("500", "500"),
                        ("750", "750"),
                        ("1000", "1,000"),
                    ],
                ));
            }
            b.extend(weight_section(session));
        }
        _ => {}
    }
    b
}

// ---------------------------------------------------------------------------
// The result part of the panel (recalculateBasicFormula)
// ---------------------------------------------------------------------------

/// `normalizeToBaseMg(val, unit)` for a number: mcg and g to mg; NaN gives 0.
fn to_mg(v: f64, unit: &str) -> f64 {
    if v.is_nan() {
        return 0.0;
    }
    match unit.to_lowercase().as_str() {
        "mcg" => v / 1000.0,
        "g" => v * 1000.0,
        _ => v,
    }
}

/// `convertMassUnit(val, fromUnit, toUnit)`.
fn convert_mass(v: f64, from: &str, to: &str) -> f64 {
    to_mg(v, from) / to_mg(1.0, to)
}

/// `${n}`: a number in a template string.
fn s(n: f64) -> String {
    js::to_string(n)
}

fn f(n: f64, decimals: usize) -> String {
    format_number(n, decimals)
}

fn step(title: &str, description: impl Into<String>, math: impl Into<String>) -> Step {
    Step {
        title: title.into(),
        description: description.into(),
        math: math.into(),
    }
}

fn detail(label: &str, value: impl Into<String>) -> (String, String) {
    (label.into(), value.into())
}

/// One computed result: the result card and the formula breakdown.
struct Outcome {
    card: ResultCard,
    equation: String,
    steps: Vec<Step>,
    final_value: String,
}

fn card(
    label: &str,
    value: String,
    unit: impl Into<String>,
    details: Vec<(String, String)>,
) -> ResultCard {
    ResultCard {
        label: label.into(),
        value,
        unit: unit.into(),
        details,
        tone: Tone::Neutral,
    }
}

/// A unit select value: `document.getElementById(id)?.value || state.basicUnits?.[key] || 'mg'`.
fn unit_of<'a>(session: &'a Session, id: &str, state_unit: &'a str) -> &'a str {
    match session.field(id) {
        Some(v) if !v.is_empty() => v,
        _ if !state_unit.is_empty() => state_unit,
        _ => "mg",
    }
}

fn cross_mg(cross: bool, mg: f64, suffix: &str) -> String {
    if cross {
        format!(" ({} {})", f(mg, 4), suffix)
    } else {
        String::new()
    }
}

fn tablet(session: &Session, fwd: bool) -> Option<Outcome> {
    let units = &session.state.basic_units;
    let pres_unit = unit_of(session, "basicPrescribedUnit", &units.prescribed);
    let avail_unit = unit_of(session, "basicAvailableUnit", &units.available);
    let num = |id: &str| session.field_number(id);
    if fwd {
        let pres = num("basicPrescribedDose");
        let avail = num("basicAvailableDose");
        if pres.is_nan() || avail.is_nan() || avail <= 0.0 {
            return None;
        }
        let pres_mg = to_mg(pres, pres_unit);
        let avail_mg = to_mg(avail, avail_unit);
        let qty = pres_mg / avail_mg;
        let whole = qty.floor();
        let frac = qty % 1.0;
        let frac_text = if frac == 0.0 {
            format!("{} Whole Tablets", s(qty))
        } else {
            let w = if whole > 0.0 {
                format!("{} Whole + ", s(whole))
            } else {
                String::new()
            };
            format!("{}{} Tablet", w, f(frac, 2))
        };
        let cross = pres_unit != avail_unit;
        let card = card(
            "Required Tablet Quantity",
            f(qty, 2),
            "Tablets / Capsules",
            vec![
                detail(
                    "Prescribed Dose",
                    format!(
                        "{} {}{}",
                        s(pres),
                        pres_unit,
                        cross_mg(cross, pres_mg, "mg")
                    ),
                ),
                detail(
                    "Available Strength",
                    format!(
                        "{} {}/tab{}",
                        s(avail),
                        avail_unit,
                        cross_mg(cross, avail_mg, "mg/tab")
                    ),
                ),
                detail("Tablet Breakdown", frac_text.clone()),
                detail("Formula", "Prescribed ÷ Available"),
            ],
        );
        let conv = |mg: f64, u: &str| {
            if cross {
                format!(" (converted to {} {})", f(mg, 4), u)
            } else {
                String::new()
            }
        };
        let steps = vec![
            step(
                "Step 1: Clinical Values",
                format!(
                    "Prescribed = {} {}{}, Available Tablet Strength = {} {}/tab{}",
                    s(pres),
                    pres_unit,
                    conv(pres_mg, "mg"),
                    s(avail),
                    avail_unit,
                    conv(avail_mg, "mg/tab")
                ),
                "Equation: Quantity = Prescribed ÷ Available",
            ),
            step(
                "Step 2: Solve Quantity",
                "Divide prescribed dose by tablet strength",
                if cross {
                    format!(
                        "{} mg ÷ {} mg/tab = {} Tablets",
                        f(pres_mg, 4),
                        f(avail_mg, 4),
                        f(qty, 2)
                    )
                } else {
                    format!(
                        "{} {} ÷ {} {}/tab = {} Tablets",
                        s(pres),
                        pres_unit,
                        s(avail),
                        avail_unit,
                        f(qty, 2)
                    )
                },
            ),
            step(
                "Step 3: Clinical Administration",
                if frac == 0.0 {
                    "Administer exact whole tablets"
                } else {
                    "Split score line or adjust with liquid formulation if available"
                },
                frac_text.clone(),
            ),
        ];
        Some(Outcome {
            card,
            equation: format!(
                "Required Quantity (Tabs) = Prescribed Dose ({}) ÷ Available Dose per Tablet ({}/tab)",
                pres_unit, avail_unit
            ),
            steps,
            final_value: format!("{} Tablets ({})", f(qty, 2), frac_text),
        })
    } else {
        let tabs = num("basicGivenTabs");
        let avail = num("basicAvailableDose");
        if tabs.is_nan() || avail.is_nan() || avail <= 0.0 {
            return None;
        }
        let total = tabs * avail;
        let au = avail_unit;
        let card = card(
            "Delivered Total Dose",
            f(total, 2),
            au,
            vec![
                detail("Tablets Given", format!("{} tabs", s(tabs))),
                detail("Available Strength", format!("{} {}/tab", s(avail), au)),
                detail("Formula", "Tablets × Available Strength"),
                detail("Proof", format!("{} tabs × {} {}", s(tabs), s(avail), au)),
            ],
        );
        let steps = vec![
            step(
                "Step 1: Identify Given Units",
                format!(
                    "Administered Tablets = {} tabs, Tablet Strength = {} {}/tab",
                    s(tabs),
                    s(avail),
                    au
                ),
                "Equation: Delivered Dose = Tablets × Strength",
            ),
            step(
                "Step 2: Multiply Dosage",
                "Multiply administered tablets by strength per tablet",
                format!(
                    "{} tabs × {} {}/tab = {} {}",
                    s(tabs),
                    s(avail),
                    au,
                    f(total, 2),
                    au
                ),
            ),
        ];
        Some(Outcome {
            card,
            equation: format!(
                "Delivered Dose ({}) = Number of Tablets × Available Dose per Tablet ({}/tab)",
                au, au
            ),
            steps,
            final_value: format!("{} {}", f(total, 2), au),
        })
    }
}

/// The liquid and the injection calculators share their inputs and formulas.
fn liquid_or_injection(session: &Session, fwd: bool, injection: bool) -> Option<Outcome> {
    let units = &session.state.basic_units;
    let pu = unit_of(session, "basicPrescribedUnit", &units.prescribed);
    let au = unit_of(session, "basicAvailableUnit", &units.available);
    let num = |id: &str| session.field_number(id);
    if fwd {
        let pres = num("basicPrescribedDose");
        let avail = num("basicAvailableDose");
        let vol = num("basicAvailVol");
        if pres.is_nan() || avail.is_nan() || vol.is_nan() || avail <= 0.0 || vol <= 0.0 {
            return None;
        }
        let pres_mg = to_mg(pres, pu);
        let avail_mg = to_mg(avail, au);
        let qty = (pres_mg / avail_mg) * vol;
        let conc = avail / vol;
        let cross = pu != au;
        let prescribed = detail(
            "Prescribed Dose",
            format!("{} {}{}", s(pres), pu, cross_mg(cross, pres_mg, "mg")),
        );
        if injection {
            let proof_unit = if to_mg(1.0, pu) <= to_mg(1.0, au) {
                pu
            } else {
                au
            };
            let proof = |v: f64, from: &str| {
                js::to_locale_12_significant(convert_mass(v, from, proof_unit))
            };
            let card = card(
                "Required Injectable Volume",
                f(qty, 2),
                "mL (IV / IM Vial)",
                vec![
                    detail("Vial Concentration", format!("{} {}/mL", f(conc, 2), au)),
                    prescribed,
                    detail(
                        "Vial Total Strength",
                        format!("{} {} in {} mL", s(avail), au, s(vol)),
                    ),
                    detail(
                        "Formula Proof",
                        format!(
                            "({} {} ÷ {} {}) × {} mL = {} mL",
                            proof(pres, pu),
                            proof_unit,
                            proof(avail, au),
                            proof_unit,
                            s(vol),
                            f(qty, 2)
                        ),
                    ),
                ],
            );
            let steps = vec![
                step(
                    "Step 1: Reconstitution Concentration",
                    format!(
                        "Reconstituted vial contains {} {} in {} mL diluent",
                        s(avail),
                        au,
                        s(vol)
                    ),
                    format!(
                        "Vial Conc = {} {} ÷ {} mL = {} {}/mL",
                        s(avail),
                        au,
                        s(vol),
                        f(conc, 2),
                        au
                    ),
                ),
                step(
                    "Step 2: Solve Injectable Volume",
                    if cross {
                        "Prescribed dose divided by concentration (with unit normalization)"
                    } else {
                        "Prescribed dose divided by concentration"
                    },
                    format!("Volume = {} mL", f(qty, 2)),
                ),
            ];
            Some(Outcome {
                card,
                equation: format!(
                    "Required Volume (mL) = [Prescribed Dose ({}) ÷ Available Dose ({})] × Diluent Volume (mL)",
                    pu, au
                ),
                steps,
                final_value: format!("{} mL", f(qty, 2)),
            })
        } else {
            let card = card(
                "Required Liquid Volume",
                f(qty, 2),
                "mL (Liquid / Suspension)",
                vec![
                    detail("Stock Concentration", format!("{} {}/mL", f(conc, 2), au)),
                    detail(
                        "Household Teaspoon",
                        format!("{} tsp ({} tbsp)", f(qty / 5.0, 1), f(qty / 15.0, 1)),
                    ),
                    prescribed,
                    detail(
                        "Stock Formulation",
                        format!("{} {} in {} mL", s(avail), au, s(vol)),
                    ),
                ],
            );
            let ratio = f(pres_mg / avail_mg, 4);
            let steps = vec![
                step(
                    "Step 1: Concentration Determination",
                    format!("Stock bottle contains {} {} in {} mL", s(avail), au, s(vol)),
                    format!(
                        "Stock Conc = {} {} ÷ {} mL = {} {}/mL",
                        s(avail),
                        au,
                        s(vol),
                        f(conc, 2),
                        au
                    ),
                ),
                step(
                    "Step 2: Calculate Dose Ratio",
                    if cross {
                        format!(
                            "Convert and divide: {} mg ÷ {} mg",
                            f(pres_mg, 4),
                            f(avail_mg, 4)
                        )
                    } else {
                        "Prescribed dose divided by available dose".to_string()
                    },
                    format!("Ratio = {}", ratio),
                ),
                step(
                    "Step 3: Solve Volume to Measure",
                    "Multiply dose ratio by available volume",
                    format!("({}) × {} mL = {} mL", ratio, s(vol), f(qty, 2)),
                ),
                step(
                    "Step 4: Household Measure Equivalent",
                    "1 teaspoon (tsp) = 5 mL, 1 tablespoon (tbsp) = 15 mL",
                    format!("{} mL ÷ 5 = {} tsp", f(qty, 2), f(qty / 5.0, 1)),
                ),
            ];
            Some(Outcome {
                card,
                equation: format!(
                    "Required Volume (mL) = [Prescribed Dose ({}) ÷ Available Dose ({})] × Available Volume (mL)",
                    pu, au
                ),
                steps,
                final_value: format!("{} mL ({} tsp)", f(qty, 2), f(qty / 5.0, 1)),
            })
        }
    } else {
        let admin = num("basicAdminVol");
        let avail = num("basicAvailableDose");
        let vol = num("basicAvailVol");
        if admin.is_nan() || avail.is_nan() || vol.is_nan() || vol <= 0.0 {
            return None;
        }
        let dose = (admin / vol) * avail;
        let conc = avail / vol;
        let conc_text = format!("{} {}/mL", f(conc, 2), au);
        let strength = format!("{} {} in {} mL", s(avail), au, s(vol));
        let proof = format!("({} ÷ {}) × {} {}", s(admin), s(vol), s(avail), au);
        let math1 = format!("{} {} ÷ {} mL = {}", s(avail), au, s(vol), conc_text);
        let math2 = format!("{} mL × {} = {} {}", s(admin), conc_text, f(dose, 2), au);
        let (card, equation, steps) = if injection {
            (
                card(
                    "Delivered Injected Dose",
                    f(dose, 2),
                    au,
                    vec![
                        detail("Volume Injected", format!("{} mL", s(admin))),
                        detail("Reconstituted Conc", conc_text.clone()),
                        detail("Vial Preparation", strength),
                        detail("Proof", proof),
                    ],
                ),
                format!("Delivered Dose ({}) = [Injected Volume (mL) ÷ Diluent Volume (mL)] × Vial Dose ({})", au, au),
                vec![
                    step("Step 1: Vial Concentration", format!("{} {} reconstituted in {} mL", s(avail), au, s(vol)), math1),
                    step("Step 2: Calculate Administered Dose", "Multiply injected volume by concentration", math2),
                ],
            )
        } else {
            (
                card(
                    "Delivered Liquid Dose",
                    f(dose, 2),
                    au,
                    vec![
                        detail("Administered Volume", format!("{} mL", s(admin))),
                        detail("Stock Concentration", conc_text.clone()),
                        detail("Stock Formulation", strength),
                        detail("Formula Proof", proof),
                    ],
                ),
                format!(
                    "Delivered Dose ({}) = [Administered Volume (mL) ÷ Available Volume (mL)] × Available Dose ({})",
                    au, au
                ),
                vec![
                    step("Step 1: Stock Concentration", format!("{} {} in {} mL", s(avail), au, s(vol)), math1),
                    step("Step 2: Solve Delivered Dose", "Multiply administered volume by stock concentration", math2),
                ],
            )
        };
        Some(Outcome {
            card,
            equation,
            steps,
            final_value: format!("{} {}", f(dose, 2), au),
        })
    }
}

fn iv_flow_rate(session: &Session, fwd: bool) -> Option<Outcome> {
    let state = &session.state;
    let vol = session.field_number("basicTotalVol");
    if fwd {
        let hours = session.field_number("basicTimeHours");
        if vol.is_nan() || hours.is_nan() || hours <= 0.0 {
            return None;
        }
        let rate = vol / hours;
        let macro15 = (rate * 15.0) / 60.0;
        let macro20 = (rate * 20.0) / 60.0;
        let micro60 = rate;
        let mut details: Vec<(String, String)> = iv::end_line(state, hours).into_iter().collect();
        details.extend([
            detail("Macro Drip (15 gtt)", format!("{} gtt/min", f(macro15, 1))),
            detail("Macro Drip (20 gtt)", format!("{} gtt/min", f(macro20, 1))),
            detail("Micro Drip (60 gtt)", format!("{} gtt/min", f(micro60, 1))),
            detail(
                "Total Volume",
                format!("{} mL over {} hrs", s(vol), s(hours)),
            ),
        ]);
        // Website unit "mL/hr (cc/hr)": in mL it says the same unit twice, so the app shows it once.
        let card = card("IV Infusion Flow Rate", f(rate, 2), "mL/hr", details);
        let steps = vec![
            step(
                "Step 1: Clinical Values",
                format!(
                    "Total Volume = {} mL, Duration = {} hours",
                    s(vol),
                    s(hours)
                ),
                "Rate (mL/hr) = Volume ÷ Time",
            ),
            step(
                "Step 2: Solve Volumetric Pump Rate",
                "Divide total volume by total duration",
                format!("{} mL ÷ {} hrs = {} mL/hr", s(vol), s(hours), f(rate, 2)),
            ),
            step(
                "Step 3: Macro Drip Conversion (15 gtt/mL)",
                "gtt/min = (Rate × 15) ÷ 60",
                format!("({} × 15) ÷ 60 = {} gtt/min", f(rate, 2), f(macro15, 1)),
            ),
            step(
                "Step 4: Standard Drip Conversion (20 gtt/mL)",
                "gtt/min = (Rate × 20) ÷ 60",
                format!("({} × 20) ÷ 60 = {} gtt/min", f(rate, 2), f(macro20, 1)),
            ),
        ];
        Some(Outcome {
            card,
            equation: "Flow Rate (mL/hr) = Total Infusion Volume (mL) ÷ Infusion Duration (hours)"
                .into(),
            steps,
            final_value: format!("{} mL/hr ({} gtt/min)", f(rate, 2), f(macro15, 1)),
        })
    } else {
        let rate = session.field_number("basicPumpRate");
        if vol.is_nan() || rate.is_nan() || rate <= 0.0 {
            return None;
        }
        let hours = vol / rate;
        let hrs_int = hours.floor();
        let mins_int = js::round((hours % 1.0) * 60.0);
        let hm = format!("{}h {}m", s(hrs_int), s(mins_int));
        let mut details: Vec<(String, String)> = iv::end_line(state, hours).into_iter().collect();
        details.extend([
            detail("Total Minutes", format!("{} min", f(hours * 60.0, 0))),
            detail("Pump Flow Rate", format!("{} mL/hr", s(rate))),
            detail("Total Volume", format!("{} mL", s(vol))),
            detail("Proof", format!("{} mL ÷ {} mL/hr", s(vol), s(rate))),
        ]);
        let card = card(
            "Total Infusion Duration",
            format!("{} hrs", f(hours, 2)),
            format!("({})", hm),
            details,
        );
        let steps = vec![
            step(
                "Step 1: Parameters",
                format!("Volume = {} mL, Pump Flow Rate = {} mL/hr", s(vol), s(rate)),
                "Time = Volume ÷ Flow Rate",
            ),
            step(
                "Step 2: Solve Time in Hours",
                "Divide volume by rate",
                format!("{} mL ÷ {} mL/hr = {} hours", s(vol), s(rate), f(hours, 2)),
            ),
            step(
                "Step 3: Convert to Hours & Minutes",
                format!("{} hrs × 60 min", f(hours % 1.0, 2)),
                format!("{} hours and {} minutes", s(hrs_int), s(mins_int)),
            ),
        ];
        Some(Outcome {
            card,
            equation:
                "Infusion Duration (hours) = Total Infusion Volume (mL) ÷ Pump Flow Rate (mL/hr)"
                    .into(),
            steps,
            final_value: format!("{} hours ({})", f(hours, 2), hm),
        })
    }
}

fn drop_rate(session: &Session, fwd: bool) -> Option<Outcome> {
    let vol = session.field_number("basicTotalVol");
    // parseFloat(document.getElementById('basicDropFactor')?.value || 20)
    let df = match session.field("basicDropFactor") {
        Some(v) if !v.is_empty() => js::parse_float(v),
        _ => 20.0,
    };
    let drops = vol * df;
    if fwd {
        let time_val = session.field_number("basicTimeVal");
        let time_unit = match session.field("basicTimeUnit") {
            Some(v) if !v.is_empty() => v,
            _ => "hours",
        };
        if vol.is_nan() || time_val.is_nan() || time_val <= 0.0 {
            return None;
        }
        let time_min = if time_unit == "hours" {
            time_val * 60.0
        } else {
            time_val
        };
        let gtt = drops / time_min;
        let equiv = vol / (time_min / 60.0);
        let card = card(
            "Gravity Infusion Drop Rate",
            f(gtt, 1),
            "gtt/min (drops/minute)",
            vec![
                detail("Pump Equivalent", format!("{} mL/hr", f(equiv, 1))),
                detail("Tubing Drop Factor", format!("{} gtt/mL", s(df))),
                detail(
                    "Total Duration",
                    format!("{} min ({} hrs)", s(time_min), f(time_min / 60.0, 2)),
                ),
                detail("Total Infusion Drops", format!("{} drops", f(drops, 2))),
            ],
        );
        let steps = vec![
            step(
                "Step 1: Calculate Total Drops",
                "Multiply container volume by tubing calibration factor",
                format!(
                    "{} mL × {} gtt/mL = {} total drops",
                    s(vol),
                    s(df),
                    f(drops, 2)
                ),
            ),
            step(
                "Step 2: Convert Duration to Minutes",
                format!("{} {}", s(time_val), time_unit),
                format!("Time = {} minutes", s(time_min)),
            ),
            step(
                "Step 3: Solve Gravity Drop Rate",
                "Total drops divided by total minutes",
                format!(
                    "{} drops ÷ {} min = {} gtt/min",
                    f(drops, 2),
                    s(time_min),
                    f(gtt, 1)
                ),
            ),
        ];
        Some(Outcome {
            card,
            equation: "Drop Rate (gtt/min) = [Total Volume (mL) × Drop Factor (gtt/mL)] ÷ Infusion Time (min)".into(),
            steps,
            final_value: format!("{} gtt/min (≈ {} drops/min)", f(gtt, 1), s(js::round(gtt))),
        })
    } else {
        let target = session.field_number("basicTargetGtt");
        if vol.is_nan() || target.is_nan() || target <= 0.0 {
            return None;
        }
        let time_min = drops / target;
        let hours = time_min / 60.0;
        let hm = format!("{}h {}m", s(hours.floor()), s(js::round(time_min % 60.0)));
        let card = card(
            "Total Infusion Time",
            format!("{} hrs", f(hours, 2)),
            format!("({})", hm),
            vec![
                detail("Total Minutes", format!("{} min", f(time_min, 1))),
                detail("Set Drop Rate", format!("{} gtt/min", s(target))),
                detail("Drop Factor", format!("{} gtt/mL", s(df))),
                detail("Total Drops", format!("{} drops", f(drops, 2))),
            ],
        );
        let steps = vec![
            step(
                "Step 1: Total Drops",
                "Volume × Drop Factor",
                format!("{} mL × {} gtt/mL = {} drops", s(vol), s(df), f(drops, 2)),
            ),
            step(
                "Step 2: Solve Time in Minutes",
                "Total drops divided by drop rate",
                format!(
                    "{} drops ÷ {} gtt/min = {} min",
                    f(drops, 2),
                    s(target),
                    f(time_min, 1)
                ),
            ),
            step(
                "Step 3: Convert to Hours & Minutes",
                format!("{} min ÷ 60", f(time_min, 1)),
                format!(
                    "{} hours and {} minutes",
                    s(hours.floor()),
                    s(js::round(time_min % 60.0))
                ),
            ),
        ];
        Some(Outcome {
            card,
            equation: "Infusion Time (min) = [Total Volume (mL) × Drop Factor (gtt/mL)] ÷ Drop Rate (gtt/min)".into(),
            steps,
            final_value: format!("{} hours ({})", f(hours, 2), hm),
        })
    }
}

fn weight_dose(session: &Session, fwd: bool) -> Option<Outcome> {
    let units = &session.state.basic_units;
    let wt = session.field_number("basicWeight");
    if fwd {
        let per_kg = session.field_number("basicDosePerKg");
        let unit = unit_of(session, "basicDosePerKgUnit", &units.dose_per_kg);
        if per_kg.is_nan() || wt.is_nan() || wt <= 0.0 {
            return None;
        }
        let req = per_kg * wt;
        let alt = match unit {
            "mg" => Some(("Gram Equivalent", format!("{} g", f(req / 1000.0, 3)))),
            "mcg" => Some(("Milligram Equivalent", format!("{} mg", f(req / 1000.0, 3)))),
            "g" => Some(("Milligram Equivalent", format!("{} mg", f(req * 1000.0, 1)))),
            _ => None,
        };
        let mut details = Vec::new();
        if let Some((label, value)) = &alt {
            details.push(detail(label, value.clone()));
        }
        details.extend([
            detail("Dose per kg", format!("{} {}/kg", s(per_kg), unit)),
            detail("Patient Weight", format!("{} kg", s(wt))),
            detail(
                "Daily BID (q12h)",
                format!("{} {}/day", f(req * 2.0, 2), unit),
            ),
        ]);
        let card = card("Required Total Dose", f(req, 2), unit, details);
        let mut steps = vec![
            step(
                "Step 1: Clinical Values",
                format!(
                    "Dose Specification = {} {}/kg, Patient Weight = {} kg",
                    s(per_kg),
                    unit,
                    s(wt)
                ),
                "Total Dose = Dose/kg × Weight",
            ),
            step(
                "Step 2: Solve Total Dose",
                "Multiply dose per kg by patient weight",
                format!(
                    "{} {}/kg × {} kg = {} {}",
                    s(per_kg),
                    unit,
                    s(wt),
                    f(req, 2),
                    unit
                ),
            ),
        ];
        if let Some((label, value)) = &alt {
            steps.push(step("Step 3: Unit Equivalent", *label, value.clone()));
        }
        let alt_text = alt.map(|(_, v)| format!(" ({})", v)).unwrap_or_default();
        Some(Outcome {
            card,
            equation: format!(
                "Required Total Dose ({}) = Dose per Kilogram ({}/kg) × Patient Weight (kg)",
                unit, unit
            ),
            steps,
            final_value: format!("{} {}{}", f(req, 2), unit, alt_text),
        })
    } else {
        let total = session.field_number("basicTotalGivenDose");
        let unit = unit_of(session, "basicTotalGivenUnit", &units.total_given);
        if total.is_nan() || wt.is_nan() || wt <= 0.0 {
            return None;
        }
        let per_kg = total / wt;
        let card = card(
            "Delivered Dose per kg",
            f(per_kg, 2),
            format!("{}/kg", unit),
            vec![
                detail("Total Given Dose", format!("{} {}", s(total), unit)),
                detail("Patient Weight", format!("{} kg", s(wt))),
                detail("Formula", "Total Dose ÷ Weight"),
                detail("Proof", format!("{} {} ÷ {} kg", s(total), unit, s(wt))),
            ],
        );
        let steps = vec![
            step(
                "Step 1: Clinical Values",
                format!(
                    "Total Given Dose = {} {}, Patient Weight = {} kg",
                    s(total),
                    unit,
                    s(wt)
                ),
                "Dose/kg = Total Dose ÷ Weight",
            ),
            step(
                "Step 2: Solve Delivered Dose/kg",
                "Divide total administered dose by patient weight",
                format!(
                    "{} {} ÷ {} kg = {} {}/kg",
                    s(total),
                    unit,
                    s(wt),
                    f(per_kg, 2),
                    unit
                ),
            ),
        ];
        Some(Outcome {
            card,
            equation: format!(
                "Delivered Dose per kg ({}/kg) = Total Administered Dose ({}) ÷ Patient Weight (kg)",
                unit, unit
            ),
            steps,
            final_value: format!("{} {}/kg", f(per_kg, 2), unit),
        })
    }
}

fn outcome(session: &Session, drug: &Drug) -> Option<Outcome> {
    let fwd = forward(&session.state);
    match drug.formula {
        Formula::TabletCalc => tablet(session, fwd),
        Formula::LiquidCalc => liquid_or_injection(session, fwd, false),
        Formula::InjectionCalc => liquid_or_injection(session, fwd, true),
        Formula::IvFlowRateCalc => iv_flow_rate(session, fwd),
        Formula::DropRateCalc => drop_rate(session, fwd),
        Formula::WeightDoseCalc => weight_dose(session, fwd),
        _ => None,
    }
}

/// The `calcResult` content: the empty card, or the result with its buttons and formula.
fn result_blocks(session: &Session, drug: &Drug) -> Vec<Block> {
    let state = &session.state;
    let Some(o) = outcome(session, drug) else {
        return vec![Block::Card {
            title: "Enter Values or Tap a Preset".into(),
            text:
                "The answer and complete step-by-step math will generate automatically as you type."
                    .into(),
            tone: Tone::Neutral,
        }];
    };
    let mut b = vec![
        Block::Result(o.card),
        Block::Button {
            label: if state.show_formula_breakdown {
                "📐 Hide Computation Formula".into()
            } else {
                "📐 Show Computation Formula & Steps".into()
            },
            action: Action::new("toggleFormulaBreakdown", ""),
            primary: false,
        },
        Block::Button {
            label: "📊 Generate Dosing Table & Export to Excel / Google Sheets".into(),
            action: Action::new("openDosingTable", ""),
            primary: false,
        },
    ];
    if state.show_formula_breakdown {
        b.push(Block::Formula {
            title: "📐 Step-by-Step Computation Formula".into(),
            equation: o.equation,
            steps: o.steps,
            final_label: "Calculated Result:".into(),
            final_value: o.final_value,
        });
    }
    b
}

pub fn page(session: &Session, drug: &Drug) -> Vec<Block> {
    let mut b = inputs(session, drug);
    b.extend(result_blocks(session, drug));
    b.extend(notes_block(drug));
    b
}

/// The session handles every basic formula action (`setCalcMode`, `setBasicInput`,
/// `setBasicMultiInputs`, `setBasicUnit`, `toggleFormulaBreakdown`).
pub fn act(_session: &mut Session, _name: &str, _arg: &str) -> bool {
    false
}
