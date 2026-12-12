//! The drip calculators with preset mixtures (website `renderStandardPanel`, the standard
//! part of `recalculate`, and `generateFormulaBreakdownHTML`).

use crate::calc::{self, js_str, truthy, val, Conc, CustomMix, DoseArg};
use crate::js::{self, fmt, format_number};
use crate::model::{Drug, Formula, Mixture};
use crate::panels::{iv, notes_block, number_field, PanelField};
use crate::session::{CalcMode, ConcSelection, HeparinMode, Session, State};
use crate::view::{Action, Block, Choice, FieldKind, ResultCard, Step, Tone};

/// `needsPatientWeight(drug)`.
pub fn needs_weight(drug: &Drug, state: &State) -> bool {
    drug.weight_based
        || (drug.formula == Formula::Heparin && state.heparin_mode == HeparinMode::UnitsPerKgPerHr)
}

/// The mixtures of the selected volume: `drug.concentrations[state.selectedVolume] || []`.
fn selected_mixtures<'a>(drug: &'a Drug, state: &State) -> &'a [Mixture] {
    drug.volume(&state.selected_volume)
        .map(|v| v.mixtures)
        .unwrap_or(&[])
}

fn custom_selected(state: &State) -> bool {
    state.selected_volume == "custom" || state.selected_conc == ConcSelection::Custom
}

/// The custom mix section shows when the concentration section shows and a custom option is selected.
fn shows_custom_mix(drug: &Drug, state: &State) -> bool {
    let concs = selected_mixtures(drug, state);
    (!concs.is_empty() || state.selected_volume == "custom") && custom_selected(state)
}

pub fn panel_fields(drug: &Drug, state: &State) -> Vec<PanelField> {
    let mut f = Vec::new();
    if needs_weight(drug, state) {
        f.push(("calcWeight", state.weight.clone(), FieldKind::Number));
    }
    if drug.volumes.len() > 1 && state.selected_volume == "custom" {
        f.push((
            "presetCustomVol",
            state.preset_custom_vol.clone(),
            FieldKind::Number,
        ));
    }
    if shows_custom_mix(drug, state) {
        f.push((
            "presetCustomAmt",
            state.preset_custom_amt.clone(),
            FieldKind::Number,
        ));
    }
    match state.calc_mode {
        CalcMode::DoseToRate => f.push(("calcDose", state.dose.clone(), FieldKind::Number)),
        CalcMode::RateToDose => f.push(("calcRate", state.rate.clone(), FieldKind::Number)),
    }
    f.extend(iv::fields(state, true));
    f
}

/// The concentration text of a mixture: mcg/mL, else mg/mL, else U/mL.
pub fn mixture_conc_text(c: &Conc) -> String {
    if truthy(c.mcg_per_ml) {
        format!("{} mcg/mL", fmt(val(c.mcg_per_ml)))
    } else if truthy(c.mg_per_ml) {
        format!("{} mg/mL", fmt(val(c.mg_per_ml)))
    } else if truthy(c.units_per_ml) {
        format!("{} U/mL", fmt(val(c.units_per_ml)))
    } else {
        String::new()
    }
}

/// The volume button description.
fn volume_desc(key: &str) -> &'static str {
    match key {
        "50cc" => "Syringe Pump",
        "100cc" => "Soluset",
        "80cc" => "Custom Mix",
        _ => "IVF Bag",
    }
}

/// The concentration that the calculation uses, and the custom mix summary text.
/// The website `recalculate` resolves it the same way.
pub fn resolve_conc(drug: &Drug, state: &State) -> (Option<Conc>, Option<String>) {
    if custom_selected(state) {
        match calc::resolve_custom_mix(
            drug,
            &state.selected_volume,
            &state.preset_custom_vol,
            &state.preset_custom_amt,
        ) {
            CustomMix::Conc(c) => {
                let summary = format!(
                    "Calculated Concentration: {}",
                    c.text.clone().unwrap_or_default()
                );
                (Some(c), Some(summary))
            }
            CustomMix::Missing(m) => (None, Some(calc::custom_mix_missing_text(&m, "above"))),
        }
    } else {
        let concs = drug
            .volume(&state.selected_volume)
            .or(drug.volumes.first())
            .map(|v| v.mixtures)
            .unwrap_or(&[]);
        let idx = match state.selected_conc {
            ConcSelection::Index(i) if i < concs.len() => i,
            _ => 0,
        };
        (concs.get(idx).map(Conc::from), None)
    }
}

pub fn page(session: &Session, drug: &Drug) -> Vec<Block> {
    let state = &session.state;
    let field = |id: &str| session.field(id).unwrap_or_default().to_string();
    let concs = selected_mixtures(drug, state);
    let (conc, summary) = resolve_conc(drug, state);
    let mut b = Vec::new();

    // Mode switcher and the dosing table button.
    b.push(Block::Choices(vec![
        Choice {
            lines: vec!["Dose → Rate".into()],
            active: state.calc_mode == CalcMode::DoseToRate,
            action: Action::new("setCalcMode", "doseToRate"),
        },
        Choice {
            lines: vec!["Rate → Dose".into()],
            active: state.calc_mode == CalcMode::RateToDose,
            action: Action::new("setCalcMode", "rateToDose"),
        },
    ]));
    b.push(Block::Button {
        label: "📊 View Full Bedside Dosing Table (Min → Max Dose)".into(),
        action: Action::new("openDosingTable", ""),
        primary: true,
    });

    if let Some(bolus) = drug.bolus {
        b.push(Block::Card {
            title: "💉 Bolus / Loading Dose".into(),
            text: bolus.into(),
            tone: Tone::Warning,
        });
    }

    if needs_weight(drug, state) {
        b.push(Block::title("Patient Weight"));
        b.push(number_field(
            "calcWeight",
            &field("calcWeight"),
            None,
            Some("kg"),
            "Enter weight",
            "Patient weight in kg",
        ));
    }

    if drug.formula == Formula::Heparin {
        b.push(Block::title("Dosing Mode"));
        b.push(Block::Choices(vec![
            Choice {
                lines: vec!["units/hr".into(), "Fixed rate".into()],
                active: state.heparin_mode == HeparinMode::UnitsPerHr,
                action: Action::new("setHeparinMode", "unitsPerHr"),
            },
            Choice {
                lines: vec!["units/kg/hr".into(), "Weight-based".into()],
                active: state.heparin_mode == HeparinMode::UnitsPerKgPerHr,
                action: Action::new("setHeparinMode", "unitsPerKgPerHr"),
            },
        ]));
    }

    if drug.volumes.len() > 1 {
        b.push(Block::title("IVF / Solution Volume"));
        let mut options: Vec<Choice> = drug
            .volumes
            .iter()
            .map(|v| Choice {
                lines: vec![v.label.into(), volume_desc(v.key).into()],
                active: state.selected_volume == v.key,
                action: Action::new("setVolume", v.key),
            })
            .collect();
        options.push(Choice {
            lines: vec!["Custom".into(), "Custom Vol".into()],
            active: state.selected_volume == "custom",
            action: Action::new("setVolume", "custom"),
        });
        b.push(Block::Choices(options));
        if state.selected_volume == "custom" {
            b.push(number_field(
                "presetCustomVol",
                &field("presetCustomVol"),
                Some("Custom Container Solution Volume"),
                Some("mL"),
                "e.g. 150",
                "Custom container solution volume in mL",
            ));
        }
    }

    if !concs.is_empty() || state.selected_volume == "custom" {
        b.push(Block::title("Concentration"));
        let mut options: Vec<Choice> = concs
            .iter()
            .enumerate()
            .map(|(i, m)| {
                let c = Conc::from(m);
                let mix_info = if truthy(c.drug_units) {
                    format!(
                        "{} IU in {} mL",
                        js::to_locale(val(c.drug_units)),
                        js_str(c.total_vol)
                    )
                } else {
                    format!("{} mL + {} mL IVF", js_str(c.drug_vol), js_str(c.diluent))
                };
                Choice {
                    lines: vec![c.label.clone(), mixture_conc_text(&c), mix_info],
                    active: state.selected_conc == ConcSelection::Index(i),
                    action: Action::new("setConc", i.to_string()),
                }
            })
            .collect();
        options.push(Choice {
            lines: vec![
                "Custom".into(),
                "Custom Mix".into(),
                "Enter Drug Amount".into(),
            ],
            active: state.selected_conc == ConcSelection::Custom,
            action: Action::new("setConc", "custom"),
        });
        b.push(Block::Choices(options));
        if custom_selected(state) {
            // The website says "mg" for Vasopressin too, but the custom mix reads the amount
            // in units (is_units_formula) and shows U/mL: the app says "units".
            let unit = match drug.formula {
                Formula::Heparin => "IU",
                Formula::UnitsPerMin => "units",
                _ => "mg",
            };
            b.push(Block::title("🧪 Custom Drug Incorporation"));
            b.push(number_field(
                "presetCustomAmt",
                &field("presetCustomAmt"),
                Some("Total Drug Amount Added"),
                Some(unit),
                "e.g. 200",
                &format!("Total drug amount added in {}", unit),
            ));
            if let Some(s) = &summary {
                b.push(Block::Text {
                    text: s.clone(),
                    tone: Tone::Info,
                });
            }
        }
    }

    let weight = js::parse_float(&state.weight);
    let mode = state.heparin_mode;
    match state.calc_mode {
        CalcMode::DoseToRate => {
            let dose_unit = match (drug.formula, mode) {
                (Formula::Heparin, HeparinMode::UnitsPerKgPerHr) => "units/kg/hr",
                (Formula::Heparin, HeparinMode::UnitsPerHr) => "units/hr",
                _ => drug.dose_unit,
            };
            b.push(Block::title("Desired Dose"));
            b.push(number_field(
                "calcDose",
                &field("calcDose"),
                None,
                Some(dose_unit),
                "Enter dose",
                &format!("Desired dose in {}", dose_unit),
            ));
            // The website updates the warning and the range marker only when a concentration exists.
            let dose_arg = DoseArg::text(&state.dose);
            if conc.is_some() {
                if let Some((tone, text)) =
                    calc::dose_warning(drug, mode, dose_arg, js::parse_float(&state.weight))
                {
                    b.push(Block::Notice { tone, text });
                }
            }
            if let Some(r) = drug.dose_range {
                let percent = if conc.is_some() {
                    calc::dose_range_percent(drug, mode, dose_arg, weight)
                } else {
                    0.0
                };
                b.push(Block::RangeBar {
                    percent,
                    min_label: format!("{} {}", js::to_string(r.min), drug.dose_unit),
                    max_label: format!("{} {}", js::to_string(r.max), drug.dose_unit),
                });
            }
        }
        CalcMode::RateToDose => {
            b.push(Block::title("Current Flow Rate"));
            b.push(number_field(
                "calcRate",
                &field("calcRate"),
                None,
                Some("mL/hr"),
                "Enter rate",
                "Current flow rate in mL/hr",
            ));
        }
    }

    // Result area, then the start time and custom volume sections, then the hours-to-run table.
    let mut table_rate = None;
    if let Some(c) = &conc {
        match state.calc_mode {
            CalcMode::DoseToRate => {
                let dose = js::parse_float(&state.dose);
                if let Some(r) = calc::dose_to_rate(drug, mode, dose, weight, c) {
                    let gtts = (r.rate * 15.0) / 60.0;
                    b.push(Block::Result(ResultCard {
                        label: "Flow Rate".into(),
                        value: fmt(r.rate),
                        unit: "mL/hr".into(),
                        details: vec![
                            ("Macro Drip".into(), format!("{} gtts/min", fmt(gtts))),
                            (
                                "Concentration".into(),
                                format!("{} {}", fmt(r.conc), r.conc_unit),
                            ),
                        ],
                        tone: Tone::Neutral,
                    }));
                    b.extend(result_buttons(state));
                    if state.show_formula_breakdown {
                        b.push(formula_breakdown(drug, state, c, weight, dose, f64::NAN));
                    }
                    table_rate = Some(r.rate);
                }
            }
            CalcMode::RateToDose => {
                let rate = js::parse_float(&state.rate);
                if let Some(r) = calc::rate_to_dose(drug, mode, rate, weight, c) {
                    b.push(Block::Result(ResultCard {
                        label: "Current Dose".into(),
                        value: format_number(r.dose, 4),
                        unit: r.unit.into(),
                        details: vec![
                            ("Flow Rate".into(), format!("{} mL/hr", fmt(rate))),
                            (
                                "Concentration".into(),
                                format!("{} {}", fmt(r.conc), r.conc_unit),
                            ),
                        ],
                        tone: Tone::Neutral,
                    }));
                    b.extend(result_buttons(state));
                    if let Some((tone, text)) =
                        calc::dose_warning(drug, mode, DoseArg::number(r.dose), weight)
                    {
                        b.push(Block::Notice { tone, text });
                    }
                    if state.show_formula_breakdown {
                        b.push(formula_breakdown(drug, state, c, weight, f64::NAN, rate));
                    }
                    table_rate = Some(rate);
                }
            }
        }
    }

    b.extend(iv::start_time_section(session));
    b.extend(iv::custom_volume_section(session));
    if let Some(rate) = table_rate {
        b.extend(iv::volume_table(state, rate));
    }

    // Mixing instructions of the selected preset mixture.
    if let ConcSelection::Index(i) = state.selected_conc {
        if let Some(m) = concs.get(i) {
            let c = Conc::from(m);
            let mut rows = Vec::new();
            if let Some(n) = &c.note {
                rows.push(("Note".into(), n.clone()));
            }
            if c.drug_mg.is_some() {
                rows.push((
                    "Drug".into(),
                    format!("{} mg ({} mL)", js_str(c.drug_mg), js_str(c.drug_vol)),
                ));
            }
            if let Some(u) = c.drug_units {
                rows.push(("Drug".into(), format!("{} IU", js::to_locale(u))));
            }
            let diluent = match c.diluent {
                Some(d) => format!("{} mL IVF", js::to_string(d)),
                None => format!("{} mL total", js_str(c.total_vol)),
            };
            rows.push(("Diluent".into(), diluent));
            rows.push(("Total Volume".into(), format!("{} mL", js_str(c.total_vol))));
            rows.push(("Concentration".into(), mixture_conc_text(&c)));
            b.push(Block::Rows {
                title: Some(format!("🧪 Mixing Instructions - {}", c.label)),
                rows,
                tone: Tone::Neutral,
            });
        }
    }

    b.extend(notes_block(drug));
    b
}

/// The formula toggle button and the dosing table button below a result.
fn result_buttons(state: &State) -> Vec<Block> {
    vec![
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
    ]
}

fn step(title: &str, description: String, math: String) -> Step {
    Step {
        title: title.into(),
        description,
        math,
    }
}

/// `generateFormulaBreakdownHTML(drug, calcMode, conc, weight, dose, rate, result)`.
/// `dose` and `rate` are the numbers from `parseFloat`.
fn formula_breakdown(
    drug: &Drug,
    state: &State,
    conc: &Conc,
    weight: f64,
    dose: f64,
    rate: f64,
) -> Block {
    let dose_to_rate = state.calc_mode == CalcMode::DoseToRate;
    let s = js::to_string;
    let mut steps = Vec::new();
    let equation: String;
    let final_value: String;
    let note = |fallback: String| conc.note.clone().unwrap_or(fallback);

    match drug.formula {
        Formula::WeightPerMin | Formula::WeightPerHour => {
            let is_min = drug.formula == Formula::WeightPerMin;
            let time_factor = if is_min { 60.0 } else { 1.0 };
            let conc_val = if truthy(conc.mcg_per_ml) {
                val(conc.mcg_per_ml)
            } else {
                val(conc.mg_per_ml) * 1000.0
            };
            let drug_mcg = if truthy(conc.drug_mg) {
                Some(val(conc.drug_mg) * 1000.0)
            } else {
                None
            };
            if dose_to_rate {
                equation = if is_min {
                    "Rate (mL/hr) = (Dose × Weight × 60) ÷ Concentration (mcg/mL)".into()
                } else {
                    "Rate (mL/hr) = (Dose × Weight) ÷ Concentration (mcg/mL)".into()
                };
                let drug_text = if truthy(conc.drug_mg) {
                    s(val(conc.drug_mg))
                } else {
                    "Custom".into()
                };
                steps.push(step(
                    "Step 1: Concentration Resolution",
                    note(format!(
                        "Solution Mixture: {} mg in {} mL",
                        drug_text,
                        js_str(conc.total_vol)
                    )),
                    match drug_mcg {
                        Some(mcg) if truthy(conc.total_vol) => format!(
                            "Conc = {} mcg ÷ {} mL = {} mcg/mL",
                            fmt(mcg),
                            js_str(conc.total_vol),
                            fmt(conc_val)
                        ),
                        _ => format!("Conc = {} mcg/mL", fmt(conc_val)),
                    },
                ));
                let num_val = dose * weight * time_factor;
                steps.push(step(
                    "Step 2: Substitute Clinical Values",
                    format!(
                        "Dose = {} {}, Weight = {} kg{}",
                        s(dose),
                        drug.dose_unit,
                        s(weight),
                        if is_min { ", Time Factor = 60" } else { "" }
                    ),
                    if is_min {
                        format!(
                            "Numerator = {} × {} × 60 = {} mcg/hr",
                            s(dose),
                            s(weight),
                            fmt(num_val)
                        )
                    } else {
                        format!(
                            "Numerator = {} × {} = {} mcg/hr",
                            s(dose),
                            s(weight),
                            fmt(num_val)
                        )
                    },
                ));
                let rate_val = num_val / conc_val;
                steps.push(step(
                    "Step 3: Solve Flow Rate",
                    "Divide hourly dose by concentration".into(),
                    format!(
                        "{} ÷ {} = {} mL/hr",
                        fmt(num_val),
                        fmt(conc_val),
                        format_number(rate_val, 2)
                    ),
                ));
                let gtts = (rate_val * 15.0) / 60.0;
                steps.push(step(
                    "Step 4: Macro Drip Conversion (15 gtts/mL)",
                    "gtts/min = (mL/hr × 15) ÷ 60".into(),
                    format!(
                        "({} × 15) ÷ 60 = {} gtts/min",
                        format_number(rate_val, 2),
                        format_number(gtts, 2)
                    ),
                ));
                final_value = format!(
                    "{} mL/hr ({} gtts/min)",
                    format_number(rate_val, 2),
                    format_number(gtts, 2)
                );
            } else {
                equation = if is_min {
                    "Dose (mcg/kg/min) = (Rate × Concentration) ÷ (Weight × 60)".into()
                } else {
                    "Dose (mcg/kg/hr) = (Rate × Concentration) ÷ Weight".into()
                };
                steps.push(step(
                    "Step 1: Concentration Resolution",
                    note(format!("Concentration = {} mcg/mL", fmt(conc_val))),
                    format!("Conc = {} mcg/mL", fmt(conc_val)),
                ));
                let total = rate * conc_val;
                steps.push(step(
                    "Step 2: Hourly Infused Drug",
                    format!("Rate = {} mL/hr × {} mcg/mL", s(rate), fmt(conc_val)),
                    format!("{} × {} = {} mcg/hr", s(rate), fmt(conc_val), fmt(total)),
                ));
                let den = weight * time_factor;
                let dose_val = total / den;
                steps.push(step(
                    "Step 3: Divide by Body Weight & Time",
                    if is_min {
                        format!("Denominator = {} kg × 60 min = {}", s(weight), s(den))
                    } else {
                        format!("Denominator = {} kg", s(weight))
                    },
                    format!(
                        "{} ÷ {} = {} {}",
                        fmt(total),
                        s(den),
                        format_number(dose_val, 4),
                        drug.dose_unit
                    ),
                ));
                final_value = format!("{} {}", format_number(dose_val, 4), drug.dose_unit);
            }
        }
        Formula::DosePerHour | Formula::DosePerMin => {
            let is_min = drug.formula == Formula::DosePerMin;
            let conc_val = if truthy(conc.mg_per_ml) {
                val(conc.mg_per_ml)
            } else {
                val(conc.mcg_per_ml) / 1000.0
            };
            if dose_to_rate {
                equation = if is_min {
                    "Rate (mL/hr) = (Dose (mg/min) × 60) ÷ Concentration (mg/mL)".into()
                } else {
                    "Rate (mL/hr) = Dose (mg/hr) ÷ Concentration (mg/mL)".into()
                };
                steps.push(step(
                    "Step 1: Concentration Resolution",
                    note("Concentration in mg/mL".into()),
                    format!("Conc = {} mg/mL", format_number(conc_val, 3)),
                ));
                let mg_per_hr = if is_min { dose * 60.0 } else { dose };
                steps.push(step(
                    "Step 2: Calculate Hourly Dose",
                    if is_min {
                        format!(
                            "Dose = {} mg/min × 60 min = {} mg/hr",
                            s(dose),
                            s(mg_per_hr)
                        )
                    } else {
                        format!("Hourly Dose = {} mg/hr", s(dose))
                    },
                    format!("{} mg/hr", s(mg_per_hr)),
                ));
                let rate_val = mg_per_hr / conc_val;
                steps.push(step(
                    "Step 3: Solve Flow Rate",
                    "Rate = Hourly Dose ÷ Concentration".into(),
                    format!(
                        "{} ÷ {} = {} mL/hr",
                        s(mg_per_hr),
                        format_number(conc_val, 3),
                        format_number(rate_val, 2)
                    ),
                ));
                final_value = format!("{} mL/hr", format_number(rate_val, 2));
            } else {
                equation = if is_min {
                    "Dose (mg/min) = (Rate (mL/hr) × Concentration (mg/mL)) ÷ 60".into()
                } else {
                    "Dose (mg/hr) = Rate (mL/hr) × Concentration (mg/mL)".into()
                };
                let c3 = format_number(conc_val, 3);
                steps.push(step(
                    "Step 1: Concentration Resolution",
                    format!("Concentration = {} mg/mL", c3),
                    format!("Conc = {} mg/mL", c3),
                ));
                let total = rate * conc_val;
                let dose_val = if is_min { total / 60.0 } else { total };
                steps.push(step(
                    "Step 2: Solve Delivered Dose",
                    if is_min {
                        format!("({} × {}) ÷ 60", s(rate), c3)
                    } else {
                        format!("{} × {}", s(rate), c3)
                    },
                    format!("{} {}", format_number(dose_val, 3), drug.dose_unit),
                ));
                final_value = format!("{} {}", format_number(dose_val, 3), drug.dose_unit);
            }
        }
        Formula::Heparin => {
            let weight_based = state.heparin_mode == HeparinMode::UnitsPerKgPerHr;
            let conc_val = if truthy(conc.units_per_ml) {
                val(conc.units_per_ml)
            } else if truthy(conc.drug_mg) {
                (val(conc.drug_mg) * 1000.0) / val(conc.total_vol)
            } else {
                100.0
            };
            if dose_to_rate {
                equation = if weight_based {
                    "Rate (mL/hr) = (Dose (U/kg/hr) × Weight (kg)) ÷ Concentration (U/mL)".into()
                } else {
                    "Rate (mL/hr) = Dose (U/hr) ÷ Concentration (U/mL)".into()
                };
                steps.push(step(
                    "Step 1: Concentration Resolution",
                    note("Heparin Concentration".into()),
                    format!("Conc = {} Units/mL", fmt(conc_val)),
                ));
                let total = if weight_based { dose * weight } else { dose };
                steps.push(step(
                    "Step 2: Total Hourly Units",
                    if weight_based {
                        format!("{} U/kg/hr × {} kg = {} U/hr", s(dose), s(weight), s(total))
                    } else {
                        format!("Hourly Units = {} U/hr", s(dose))
                    },
                    format!("{} Units/hr", s(total)),
                ));
                let rate_val = total / conc_val;
                steps.push(step(
                    "Step 3: Solve Flow Rate",
                    "Rate = Hourly Units ÷ Concentration".into(),
                    format!(
                        "{} ÷ {} = {} mL/hr",
                        s(total),
                        fmt(conc_val),
                        format_number(rate_val, 2)
                    ),
                ));
                final_value = format!("{} mL/hr", format_number(rate_val, 2));
            } else {
                equation = if weight_based {
                    "Dose (U/kg/hr) = (Rate (mL/hr) × Conc (U/mL)) ÷ Weight (kg)".into()
                } else {
                    "Dose (U/hr) = Rate (mL/hr) × Conc (U/mL)".into()
                };
                let total = rate * conc_val;
                let dose_val = if weight_based { total / weight } else { total };
                steps.push(step(
                    "Step 1: Hourly Infused Units",
                    format!("{} mL/hr × {} U/mL", s(rate), fmt(conc_val)),
                    format!("{} Units/hr", s(total)),
                ));
                let unit = if weight_based {
                    "Units/kg/hr"
                } else {
                    "Units/hr"
                };
                steps.push(step(
                    "Step 2: Solve Delivered Dose",
                    if weight_based {
                        format!("{} ÷ {} kg", s(total), s(weight))
                    } else {
                        "Total Units".into()
                    },
                    format!("{} {}", fmt(dose_val), unit),
                ));
                final_value = format!("{} {}", fmt(dose_val), unit);
            }
        }
        Formula::UnitsPerMin => {
            let conc_val = if truthy(conc.units_per_ml) {
                val(conc.units_per_ml)
            } else {
                0.2
            };
            let c3 = format_number(conc_val, 3);
            if dose_to_rate {
                equation =
                    "Rate (mL/hr) = (Dose (units/min) × 60) ÷ Concentration (units/mL)".into();
                steps.push(step(
                    "Step 1: Concentration Resolution",
                    note("Concentration in units/mL".into()),
                    format!("Conc = {} units/mL", c3),
                ));
                let units_per_hr = fmt(dose * 60.0);
                steps.push(step(
                    "Step 2: Calculate Hourly Dose",
                    format!(
                        "Dose = {} units/min × 60 min = {} units/hr",
                        s(dose),
                        units_per_hr
                    ),
                    format!("{} units/hr", units_per_hr),
                ));
                let rate_val = (dose * 60.0) / conc_val;
                steps.push(step(
                    "Step 3: Solve Flow Rate",
                    "Rate = Hourly Dose ÷ Concentration".into(),
                    format!(
                        "{} ÷ {} = {} mL/hr",
                        units_per_hr,
                        c3,
                        format_number(rate_val, 2)
                    ),
                ));
                final_value = format!("{} mL/hr", format_number(rate_val, 2));
            } else {
                equation =
                    "Dose (units/min) = (Rate (mL/hr) × Concentration (units/mL)) ÷ 60".into();
                steps.push(step(
                    "Step 1: Concentration Resolution",
                    format!("Concentration = {} units/mL", c3),
                    format!("Conc = {} units/mL", c3),
                ));
                let dose_val = (rate * conc_val) / 60.0;
                steps.push(step(
                    "Step 2: Solve Delivered Dose",
                    format!("({} × {}) ÷ 60", s(rate), c3),
                    format!("{} {}", format_number(dose_val, 3), drug.dose_unit),
                ));
                final_value = format!("{} {}", format_number(dose_val, 3), drug.dose_unit);
            }
        }
        _ => {
            equation = String::new();
            final_value = String::new();
        }
    }
    Block::Formula {
        title: "📐 Step-by-Step Computation Formula".into(),
        equation,
        steps,
        final_label: "Calculated Result:".into(),
        final_value,
    }
}
