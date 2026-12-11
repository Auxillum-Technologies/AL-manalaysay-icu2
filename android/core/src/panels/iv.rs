//! The start time, the custom bag volume, and the hours-to-run table of the drip and
//! IV Flow Rate calculators (website `renderIvStartTimeSection`, `renderIvCustomVolumeInput`,
//! `renderIvEndLine`, `renderIvVolumeTable`, `renderIvCustomResult`).

use crate::ivtime;
use crate::js::{self, format_number};
use crate::panels::{number_field, PanelField};
use crate::session::{Session, State};
use crate::view::{Action, Block, Choice, Field, FieldKind, ResultCard, Tone};

pub const DRIP_SETS: [(&str, &str); 3] = [
    ("15", "Macro drip (15 gtt/mL)"),
    ("20", "Macro drip (20 gtt/mL)"),
    ("60", "Micro drip (60 gtt/mL)"),
];

/// The fields of the start time section and of the custom volume section.
pub fn fields(state: &State, with_custom_volume: bool) -> Vec<PanelField> {
    let mut f = vec![("ivStart", state.iv_start.clone(), FieldKind::DateTime)];
    if with_custom_volume {
        f.push((
            "ivCustomVolume",
            state.iv_custom_volume.clone(),
            FieldKind::Number,
        ));
        // A select keeps the selected option, else the first option.
        let set = if DRIP_SETS.iter().any(|(v, _)| *v == state.iv_drip_set) {
            state.iv_drip_set.clone()
        } else {
            "15".into()
        };
        f.push(("ivDripSet", set, FieldKind::Select));
    }
    f
}

/// `renderIvStartTimeSection()`.
pub fn start_time_section(session: &Session) -> Vec<Block> {
    vec![
        Block::title("3. Start Date and Time"),
        Block::Field(Field {
            id: "ivStart".into(),
            label: None,
            suffix: None,
            placeholder: String::new(),
            value: session.field("ivStart").unwrap_or_default().to_string(),
            kind: FieldKind::DateTime,
            accessible_label: "Start date and time".into(),
        }),
    ]
}

/// `renderIvCustomVolumeInput()`.
pub fn custom_volume_section(session: &Session) -> Vec<Block> {
    let selected = session.field("ivDripSet").unwrap_or("15");
    vec![
        Block::title("4. Custom Bag Volume"),
        number_field(
            "ivCustomVolume",
            session.field("ivCustomVolume").unwrap_or_default(),
            Some("Bag volume (mL)"),
            Some("mL"),
            "e.g. 150",
            "Bag volume in mL",
        ),
        Block::text("Drip set"),
        Block::Choices(
            DRIP_SETS
                .iter()
                .map(|(v, label)| Choice {
                    lines: vec![label.to_string()],
                    active: *v == selected,
                    action: Action::new("setBasicInput", format!("ivDripSet={}", v)),
                })
                .collect(),
        ),
    ]
}

/// `renderIvEndLine(runHours)`: the "Ends" detail row, or None.
pub fn end_line(state: &State, run_hours: f64) -> Option<(String, String)> {
    ivtime::end_text(&state.iv_start, run_hours).map(|t| ("Ends".to_string(), t))
}

fn hours_text(hours: f64) -> (String, String) {
    let hrs_int = hours.floor();
    let mins_int = js::round((hours % 1.0) * 60.0);
    (
        format!("{} hrs", format_number(hours, 2)),
        format!("{}h {}m", js::to_string(hrs_int), js::to_string(mins_int)),
    )
}

/// `renderIvVolumeTable(flowRate)`: the hours-to-run table and the custom bag result.
/// Empty until the flow rate is a number above 0.
pub fn volume_table(state: &State, rate: f64) -> Vec<Block> {
    if !rate.is_finite() || rate <= 0.0 {
        return Vec::new();
    }
    let rows = [50.0, 100.0, 250.0, 500.0, 1000.0]
        .iter()
        .map(|&vol| {
            let hours = vol / rate;
            let (hrs, hm) = hours_text(hours);
            let end = ivtime::end_text(&state.iv_start, hours).unwrap_or_else(|| "-".to_string());
            vec![
                format!("{} mL", js::to_string(vol)),
                format!("{} ({})", hrs, hm),
                end,
            ]
        })
        .collect();
    let mut blocks = vec![Block::Table {
        title: Some(format!("Hours to Run at {} mL/hr", format_number(rate, 2))),
        headers: vec!["Bag Volume".into(), "Hours to Run".into(), "Ends".into()],
        rows,
    }];
    blocks.extend(custom_result(state, rate));
    blocks
}

/// `renderIvCustomResult(rate)`.
fn custom_result(state: &State, rate: f64) -> Option<Block> {
    let vol = js::parse_float(&state.iv_custom_volume);
    if !vol.is_finite() || vol <= 0.0 {
        return None;
    }
    let hours = vol / rate;
    let (hrs, hm) = hours_text(hours);
    let end = ivtime::end_text(&state.iv_start, hours).unwrap_or_else(|| "-".to_string());
    let df = js::parse_float(&state.iv_drip_set);
    let drop_factor = if js::truthy(df) { df } else { 15.0 };
    let drip_type = if drop_factor == 60.0 {
        "Micro drip"
    } else {
        "Macro drip"
    };
    let gtt_per_min = (rate * drop_factor) / 60.0;
    Some(Block::Result(ResultCard {
        label: format!(
            "Custom Bag Result: {} ({} gtt/mL)",
            drip_type,
            js::to_string(drop_factor)
        ),
        value: hrs,
        unit: format!(
            "{} mL at {} mL/hr",
            js::to_string(vol),
            format_number(rate, 2)
        ),
        details: vec![
            ("Hours to Run".into(), hm),
            ("Ends".into(), end),
            (
                "Drops per Minute".into(),
                format!("{} gtt/min", format_number(gtt_per_min, 1)),
            ),
        ],
        tone: Tone::Neutral,
    }))
}
