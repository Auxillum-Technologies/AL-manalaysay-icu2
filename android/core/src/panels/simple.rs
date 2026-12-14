//! The protocol panel (Streptokinase) and the electrolyte panels (K+, Na+, bicarbonate):
//! website `renderProtocolPanel`, `renderElectrolytePanel`, `renderBicarbPanel`, and their
//! part of `recalculate`.

use crate::calc::{self, js_str};
use crate::js::{self, fmt};
use crate::model::{Drug, Formula};
use crate::panels::{notes_block, number_field, PanelField};
use crate::session::{PatientType, Session, State};
use crate::view::{Action, Block, Choice, FieldKind, ResultCard, Tone};

pub fn protocol_page(drug: &Drug) -> Vec<Block> {
    let mut b = vec![Block::title("Protocols")];
    for p in drug.protocols {
        b.push(Block::Rows {
            title: Some(format!("📋 {}", p.name)),
            rows: vec![
                ("Dose".into(), p.dose.into()),
                ("Diluent".into(), p.diluent.into()),
                ("Duration".into(), p.duration.into()),
            ],
            tone: Tone::Neutral,
        });
    }
    b.extend(notes_block(drug));
    b
}

pub fn electrolyte_fields(drug: &Drug, state: &State) -> Vec<PanelField> {
    let mut f = vec![
        ("calcWeight", state.weight.clone(), FieldKind::Number),
        ("calcLabValue", state.lab_value.clone(), FieldKind::Number),
    ];
    // The website field starts at "250". The app field starts empty (Android 0.1 review finding F3)
    // and keeps the typed volume when the patient type changes (Android review 2 finding F17).
    if drug.formula == Formula::ElectrolyteDeficit {
        f.push(("calcIvfVol", state.ivf_volume.clone(), FieldKind::Number));
    }
    f
}

pub fn electrolyte_page(session: &Session, drug: &Drug) -> Vec<Block> {
    let state = &session.state;
    let field = |id: &str| session.field(id).unwrap_or_default().to_string();
    let is_k = drug.formula == Formula::ElectrolyteDeficit;
    let mut b = vec![
        Block::title("Patient Type"),
        Block::Choices(vec![
            Choice {
                lines: vec![
                    "Adult".into(),
                    format!("Factor: {}", js_str(drug.adult_factor)),
                ],
                active: state.patient_type == PatientType::Adult,
                action: Action::new("setPatientType", "adult"),
            },
            Choice {
                lines: vec![
                    "Pediatric".into(),
                    format!("Factor: {}", js_str(drug.peds_factor)),
                ],
                active: state.patient_type == PatientType::Pedia,
                action: Action::new("setPatientType", "pedia"),
            },
        ]),
        Block::title("Patient Weight"),
        number_field(
            "calcWeight",
            &field("calcWeight"),
            None,
            Some("kg"),
            "Enter weight",
            "Patient weight in kg",
        ),
    ];
    let lab_label = if is_k {
        "Patient's K⁺ Level"
    } else {
        "Patient's Na⁺ Level"
    };
    b.push(Block::title(lab_label));
    b.push(number_field(
        "calcLabValue",
        &field("calcLabValue"),
        None,
        Some("mEq/L"),
        "Enter value",
        &format!("{} in mEq/L", lab_label),
    ));
    if is_k {
        b.push(Block::title("IVF Volume (for mixing)"));
        b.push(number_field(
            "calcIvfVol",
            &field("calcIvfVol"),
            None,
            Some("mL"),
            "e.g. 250",
            "IVF volume for mixing in mL",
        ));
    }

    let pedia = state.patient_type == PatientType::Pedia;
    let ion = if is_k { "K⁺" } else { "Na⁺" };
    if let Some(text) = not_low_text(drug, &state.lab_value, ion) {
        b.push(Block::notice(Tone::Warning, text));
    } else if let Some(r) = calc::electrolyte_deficit(drug, &state.lab_value, &state.weight, pedia)
    {
        // The website uses parseFloat(calcIvfVol.value || 250), so a blank volume becomes
        // 250 mL. The app needs a volume above 0 for the mixing result (Android 0.1 review finding F3):
        // 0 mL of IVF would mean undiluted KCL.
        let ivf = js::parse_float(&field("calcIvfVol"));
        let has_ivf = ivf > 0.0;
        if is_k && !has_ivf {
            b.push(Block::Card {
                title: "Enter IVF Volume".into(),
                text:
                    "Enter the IVF volume in mL to calculate the K⁺ deficit and the mixing volumes."
                        .into(),
                tone: Tone::Neutral,
            });
        } else if is_k {
            let total = r.stock_ml + ivf;
            b.push(Block::Result(ResultCard {
                label: "K⁺ Deficit".into(),
                value: fmt(r.deficit),
                unit: "mEq".into(),
                details: vec![
                    ("KCL Volume".into(), format!("{} mL", fmt(r.stock_ml))),
                    ("Total Vol".into(), format!("{} mL", fmt(total))),
                ],
                tone: Tone::Neutral,
            }));
            b.push(Block::Rows {
                title: Some("🧪 Mixing".into()),
                rows: vec![
                    (
                        "KCL".into(),
                        format!(
                            "{} mL (from {} mEq/{} mL stock)",
                            fmt(r.stock_ml),
                            js_str(drug.stock_conc),
                            js_str(drug.stock_vol)
                        ),
                    ),
                    ("IVF".into(), format!("{} mL", js::to_string(ivf))),
                    ("Total".into(), format!("{} mL", fmt(total))),
                ],
                tone: Tone::Neutral,
            });
        } else {
            b.push(Block::Rows {
                title: None,
                rows: vec![
                    ("Na⁺ Deficit".into(), format!("{} mEq", fmt(r.deficit))),
                    (
                        "Maintenance (wt × 2)".into(),
                        format!("{} mEq", fmt(r.maintenance)),
                    ),
                    ("Total Replacement".into(), format!("{} mEq", fmt(r.total))),
                ],
                tone: Tone::Success,
            });
        }
    }
    b.extend(notes_block(drug));
    b
}

/// A deliberate difference (Android review 2 finding F19): a lab value at or above the normal
/// value gives no result, only this message. There is no deficit to replace, and the website
/// result card (deficit 0, and for sodium a maintenance and total replacement) looks like a
/// replacement order. `ion` is "K⁺" or "Na⁺".
fn not_low_text(drug: &Drug, lab_value: &str, ion: &str) -> Option<String> {
    let lab = js::parse_float(lab_value);
    let normal = drug.normal_value?;
    (lab >= normal).then(|| {
        format!(
            "The {} level is at or above the normal value of {} mEq/L. There is no deficit to replace.",
            ion,
            js::to_string(normal)
        )
    })
}

/// A deliberate difference (Android review 2 defect X2, by the F19 rule): a base deficit of 0
/// gives no result, also without a weight. There is no deficit to replace, and the website
/// result card (a full and a half correction of 0 mEq) looks like a replacement order. As for
/// a lab value of 0, a partial zero ("0", "0.", ".0", "00", "0.0") shows no message, because
/// the user may still be typing a value below 1. Another 0 (for example "0e0") shows this
/// message. A negative base deficit is empty before this (review finding F1).
/// `Some(None)`: no result and no message. `Some(Some(text))`: no result, only `text`.
fn no_base_deficit_text(base_deficit: &str) -> Option<Option<&'static str>> {
    (js::is_filled(base_deficit) && js::parse_float(base_deficit) == 0.0).then(|| {
        (!crate::limits::is_partial_zero(base_deficit))
            .then_some("The base deficit is 0 mEq/L. There is no deficit to replace.")
    })
}

pub fn bicarb_fields(state: &State) -> Vec<PanelField> {
    vec![
        ("calcWeight", state.weight.clone(), FieldKind::Number),
        (
            "calcBaseDeficit",
            state.base_deficit.clone(),
            FieldKind::Number,
        ),
    ]
}

pub fn bicarb_page(session: &Session, drug: &Drug) -> Vec<Block> {
    let state = &session.state;
    let field = |id: &str| session.field(id).unwrap_or_default().to_string();
    let mut b = vec![
        Block::title("Patient Weight"),
        number_field(
            "calcWeight",
            &field("calcWeight"),
            None,
            Some("kg"),
            "Enter weight",
            "Patient weight in kg",
        ),
        Block::title("Base Deficit"),
        number_field(
            "calcBaseDeficit",
            &field("calcBaseDeficit"),
            None,
            Some("mEq/L"),
            "Enter base deficit",
            "Base deficit in mEq/L",
        ),
    ];
    if let Some(message) = no_base_deficit_text(&state.base_deficit) {
        b.extend(message.map(|text| Block::notice(Tone::Warning, text)));
    } else if let Some((full, half)) = calc::bicarb_deficit(&state.base_deficit, &state.weight) {
        b.push(Block::Rows {
            title: None,
            rows: vec![
                ("Full Correction".into(), format!("{} mEq", fmt(full))),
                ("Half Correction".into(), format!("{} mEq", fmt(half))),
            ],
            tone: Tone::Success,
        });
    }
    b.extend(notes_block(drug));
    b
}
