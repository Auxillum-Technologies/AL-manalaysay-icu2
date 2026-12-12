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
    if drug.formula == Formula::ElectrolyteDeficit {
        f.push(("calcIvfVol", "250".into(), FieldKind::Number));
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
    if let Some(r) = calc::electrolyte_deficit(drug, &state.lab_value, &state.weight, pedia) {
        if is_k {
            // parseFloat(document.getElementById('calcIvfVol')?.value || 250)
            let ivf_text = field("calcIvfVol");
            let ivf = if ivf_text.is_empty() {
                250.0
            } else {
                js::parse_float(&ivf_text)
            };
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
    if let Some((full, half)) = calc::bicarb_deficit(&state.base_deficit, &state.weight) {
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
