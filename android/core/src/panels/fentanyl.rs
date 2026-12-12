//! The Fentanyl mL to mcg calculator (website `renderFentanylPanel` and `recalculateFentanyl`).

use crate::js::{self, format_number};
use crate::model::Drug;
use crate::panels::{number_field, PanelField};
use crate::session::{CalcMode, Session, State};
use crate::view::{Action, Block, Choice, FieldKind, ResultCard, Step, Tone};

const CONC_PRESETS: [(f64, &str); 4] = [
    (50.0, "50 mcg/mL (Standard)"),
    (20.0, "20 mcg/mL"),
    (10.0, "10 mcg/mL (Infusion)"),
    (4.0, "4 mcg/mL (Pedia/Neo)"),
];

/// Volume presets: the value that `setBasicInput` writes, and the button text.
const VOL_PRESETS: [(&str, &str); 8] = [
    ("0.1", "0.1 mL"),
    ("0.2", "0.2 mL"),
    ("0.3", "0.3 mL"),
    ("0.5", "0.5 mL"),
    ("0.75", "0.75 mL"),
    ("1", "1.0 mL"),
    ("2", "2.0 mL"),
    ("5", "5.0 mL"),
];

const DOSE_PRESETS: [&str; 8] = ["5", "10", "15", "25", "37.5", "50", "100", "250"];

fn is_forward(state: &State) -> bool {
    state.calc_mode != CalcMode::RateToDose
}

pub fn panel_fields(_drug: &Drug, state: &State) -> Vec<PanelField> {
    let mut f = vec![(
        "fentanylConc",
        state.fentanyl_conc.clone(),
        FieldKind::Number,
    )];
    if is_forward(state) {
        f.push(("fentanylVol", String::new(), FieldKind::Number));
    } else {
        f.push(("fentanylDose", String::new(), FieldKind::Number));
    }
    f
}

pub fn page(session: &Session, _drug: &Drug) -> Vec<Block> {
    let state = &session.state;
    let forward = is_forward(state);
    let field = |id: &str| session.field(id).unwrap_or_default().to_string();
    let mut b = vec![Block::Choices(vec![
        Choice {
            lines: vec!["Volume (mL) → Dose (mcg)".into()],
            active: forward,
            action: Action::new("setCalcMode", "doseToRate"),
        },
        Choice {
            lines: vec!["Dose (mcg) → Volume (mL)".into()],
            active: !forward,
            action: Action::new("setCalcMode", "rateToDose"),
        },
    ])];

    // The website uses `parseFloat(fentanylConc.value) || state.fentanylConc || 50`. The app
    // uses only the typed concentration: a blank or "0" asks for it (Android 0.1 review finding F3).
    let typed = session.field_number("fentanylConc");
    let conc = (typed > 0.0).then_some(typed);

    b.push(Block::title("1. Fentanyl Solution Concentration"));
    b.push(number_field(
        "fentanylConc",
        &field("fentanylConc"),
        None,
        Some("mcg/mL"),
        "e.g. 50",
        "Fentanyl concentration in mcg/mL",
    ));
    b.push(Block::text("Standard Stocks:"));
    b.push(Block::Choices(
        CONC_PRESETS
            .iter()
            .map(|(v, label)| Choice {
                lines: vec![label.to_string()],
                active: conc == Some(*v),
                action: Action::new(
                    "setBasicInput",
                    format!("fentanylConc={}", js::to_string(*v)),
                ),
            })
            .collect(),
    ));

    if forward {
        b.push(Block::title("2. Administered / Measured Volume"));
        b.push(number_field(
            "fentanylVol",
            &field("fentanylVol"),
            None,
            Some("mL"),
            "e.g. 1.0",
            "Administered volume in mL",
        ));
        b.push(Block::text("Presets:"));
        b.push(Block::Choices(
            VOL_PRESETS
                .iter()
                .map(|(v, label)| Choice {
                    lines: vec![label.to_string()],
                    active: false,
                    action: Action::new("setBasicInput", format!("fentanylVol={}", v)),
                })
                .collect(),
        ));
    } else {
        b.push(Block::title("2. Desired / Ordered Dose"));
        b.push(number_field(
            "fentanylDose",
            &field("fentanylDose"),
            None,
            Some("mcg"),
            "e.g. 50",
            "Desired dose in mcg",
        ));
        b.push(Block::text("Presets:"));
        b.push(Block::Choices(
            DOSE_PRESETS
                .iter()
                .map(|v| Choice {
                    lines: vec![format!("{} mcg", v)],
                    active: false,
                    action: Action::new("setBasicInput", format!("fentanylDose={}", v)),
                })
                .collect(),
        ));
    }

    b.extend(result(session, forward, conc));

    b.push(Block::notice(
        Tone::Warning,
        "⚠️ HIGH ALERT MEDICATION: Fentanyl is ~50-100× more potent than Morphine. Verify vial concentration before administration. Continuous SpO2, ECG, and respiratory monitoring required. Have Naloxone 0.4 mg immediately available.",
    ));
    b.push(Block::notice(
        Tone::Info,
        "Formulations: Standard ampoules/vials: 100 mcg / 2 mL, 250 mcg / 5 mL, 500 mcg / 10 mL (all 50 mcg/mL). Diluted solutions: 4 mcg/mL, 10 mcg/mL, 20 mcg/mL.",
    ));
    b
}

/// Standard syringe sizes in mL, smallest first.
const SYRINGE_SIZES_ML: [u32; 8] = [1, 3, 5, 10, 20, 30, 50, 60];

/// The smallest standard syringe that holds `vol` mL. The website stops at "5 mL Syringe",
/// also for a larger volume; the app names a syringe that holds the volume.
fn syringe_for(vol: f64) -> String {
    match SYRINGE_SIZES_ML
        .iter()
        .find(|&&size| vol <= f64::from(size))
    {
        Some(1) => "1 mL Tuberculin Syringe".into(),
        Some(size) => format!("{size} mL Syringe"),
        None => "More than 60 mL: use more than one syringe".into(),
    }
}

fn step(title: &str, description: String, math: String) -> Step {
    Step {
        title: title.into(),
        description,
        math,
    }
}

/// `recalculateFentanyl(drug, resultEl)`. Without a concentration (`conc` None) the card
/// asks for it.
fn result(session: &Session, forward: bool, conc: Option<f64>) -> Vec<Block> {
    let state = &session.state;
    let s = js::to_string;
    let card_for = |what: &str, msg: &str| {
        vec![Block::Card {
            title: format!("Enter {what} or Tap a Preset"),
            text: msg.into(),
            tone: Tone::Neutral,
        }]
    };
    let empty = |msg: &str| card_for(if forward { "Volume" } else { "Dose" }, msg);
    let Some(conc) = conc else {
        return card_for(
            "Concentration",
            "Enter the fentanyl solution concentration in mcg/mL to calculate.",
        );
    };
    let card: ResultCard;
    let equation: String;
    let steps: Vec<Step>;
    let final_value: String;

    if forward {
        let vol = session.field_number("fentanylVol");
        if vol.is_nan() || vol <= 0.0 {
            return empty(
                "Enter administered volume in mL to calculate the fentanyl microgram dose.",
            );
        }
        let dose_mcg = vol * conc;
        let dose_mg = dose_mcg / 1000.0;
        card = ResultCard {
            label: "Delivered Fentanyl Dose".into(),
            value: format_number(dose_mcg, 2),
            unit: "mcg (micrograms)".into(),
            details: vec![
                ("Administered Volume".into(), format!("{} mL", s(vol))),
                (
                    "Solution Concentration".into(),
                    format!("{} mcg/mL", s(conc)),
                ),
                (
                    "Milligram Equivalent".into(),
                    format!("{} mg", format_number(dose_mg, 4)),
                ),
                (
                    "Formula Proof".into(),
                    format!("{} mL × {} mcg/mL", s(vol), s(conc)),
                ),
            ],
            tone: Tone::Neutral,
        };
        equation = "Dose (mcg) = Volume (mL) × Concentration (mcg/mL)".into();
        steps = vec![
            step(
                "Step 1: Clinical Values",
                format!(
                    "Administered Volume = {} mL, Fentanyl Concentration = {} mcg/mL",
                    s(vol),
                    s(conc)
                ),
                "Equation: Dose (mcg) = Volume (mL) × Concentration (mcg/mL)".into(),
            ),
            step(
                "Step 2: Solve Microgram Dose",
                "Multiply volume by solution concentration".into(),
                format!(
                    "{} mL × {} mcg/mL = {} mcg",
                    s(vol),
                    s(conc),
                    format_number(dose_mcg, 2)
                ),
            ),
            step(
                "Step 3: Milligram Equivalent & Safety Verification",
                "Divide micrograms by 1,000 for standard hospital unit verification".into(),
                format!(
                    "{} mcg ÷ 1,000 = {} mg",
                    format_number(dose_mcg, 2),
                    format_number(dose_mg, 4)
                ),
            ),
        ];
        final_value = format!(
            "{} mcg ({} mg)",
            format_number(dose_mcg, 2),
            format_number(dose_mg, 4)
        );
    } else {
        let dose = session.field_number("fentanylDose");
        if dose.is_nan() || dose <= 0.0 {
            return empty("Enter desired dose in mcg to calculate volume to measure in mL.");
        }
        let vol = dose / conc;
        let dose_mg = dose / 1000.0;
        let syringe = syringe_for(vol);
        card = ResultCard {
            label: "Required Volume to Draw".into(),
            value: format_number(vol, 2),
            unit: "mL (milliliters)".into(),
            details: vec![
                (
                    "Target Dose".into(),
                    format!("{} mcg ({} mg)", s(dose), format_number(dose_mg, 4)),
                ),
                (
                    "Solution Concentration".into(),
                    format!("{} mcg/mL", s(conc)),
                ),
                ("Syringe Recommendation".into(), syringe.clone()),
                (
                    "Formula Proof".into(),
                    format!("{} mcg ÷ {} mcg/mL", s(dose), s(conc)),
                ),
            ],
            tone: Tone::Neutral,
        };
        equation = "Volume (mL) = Desired Dose (mcg) ÷ Concentration (mcg/mL)".into();
        steps = vec![
            step(
                "Step 1: Clinical Values",
                format!(
                    "Target Ordered Dose = {} mcg, Solution Concentration = {} mcg/mL",
                    s(dose),
                    s(conc)
                ),
                "Equation: Volume (mL) = Dose (mcg) ÷ Concentration (mcg/mL)".into(),
            ),
            step(
                "Step 2: Solve Volume to Draw",
                "Divide desired microgram dose by concentration".into(),
                format!(
                    "{} mcg ÷ {} mcg/mL = {} mL",
                    s(dose),
                    s(conc),
                    format_number(vol, 2)
                ),
            ),
            step(
                "Step 3: Administration Equipment",
                format!(
                    "Select appropriate precision syringe to measure {} mL accurately",
                    format_number(vol, 2)
                ),
                syringe.clone(),
            ),
        ];
        final_value = format!("{} mL ({})", format_number(vol, 2), syringe);
    }

    let mut b = vec![
        Block::Result(card),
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
            equation,
            steps,
            final_label: "Calculated Result:".into(),
            final_value,
        });
    }
    b
}

pub fn act(_session: &mut Session, _name: &str, _arg: &str) -> bool {
    false
}

#[cfg(test)]
pub(crate) mod tests {
    use std::collections::BTreeSet;

    use serde_json::Value;

    use crate::session::Session;
    use crate::view::Block;

    fn replay(steps: &[Value]) -> Session {
        let mut s = Session::new();
        for step in steps {
            let a: Vec<&str> = step
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_str().unwrap())
                .collect();
            let ok = match a[0] {
                "set" => s.set_field(a[1], a[2]),
                _ => s.act(a[1], a.get(2).copied().unwrap_or("")),
            };
            assert!(ok, "step {:?} failed", a);
        }
        s
    }

    fn page_actions(s: &Session) -> BTreeSet<(String, String)> {
        let mut out = BTreeSet::new();
        for b in s.page() {
            match b {
                Block::Choices(options) => {
                    for o in options {
                        out.insert((o.action.name, o.action.arg));
                    }
                }
                Block::Button { action, .. } => {
                    out.insert((action.name, action.arg));
                }
                _ => {}
            }
        }
        out
    }

    /// Each fixture scenario with an "actions" list: the app page has the same actions
    /// as the website page, and each app action the session runs is accepted.
    pub(crate) fn check_actions(fixture: &str) {
        let mut checked = 0;
        for line in fixture.lines().filter(|l| !l.trim().is_empty()) {
            let sc: Value = serde_json::from_str(line).unwrap();
            let Some(expected) = sc.get("actions") else {
                continue;
            };
            let expected: BTreeSet<(String, String)> = expected
                .as_array()
                .unwrap()
                .iter()
                .map(|p| {
                    (
                        p[0].as_str().unwrap().to_string(),
                        p[1].as_str().unwrap().to_string(),
                    )
                })
                .collect();
            let steps = sc["steps"].as_array().unwrap();
            let actual = page_actions(&replay(steps));
            assert_eq!(expected, actual, "actions of scenario {}", sc["name"]);
            for (name, arg) in &actual {
                // openDosingTable belongs to the dosing table screen, not to the session.
                if name == "openDosingTable" {
                    continue;
                }
                let mut s = replay(steps);
                assert!(
                    s.act(name, arg),
                    "scenario {}: action {}({}) refused",
                    sc["name"],
                    name,
                    arg
                );
            }
            checked += 1;
        }
        assert!(checked > 0, "no scenario with actions");
    }

    #[test]
    fn page_actions_match_the_website() {
        check_actions(include_str!("../../tests/fixtures/fentanyl.jsonl"));
    }
}
