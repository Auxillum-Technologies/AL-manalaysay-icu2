//! Calculator panels. Each module ports one website `render...Panel` function together
//! with the part of `recalculate` that writes its results.
//!
//! - [`panel_fields`]: the input fields of a panel and their start values.
//! - [`page`]: the blocks of the panel with its results, in website text order.
//! - [`act`]: panel actions that the session does not handle.

pub mod basic;
pub mod custom_drip;
pub mod fentanyl;
pub mod iv;
pub mod simple;
pub mod standard;

use crate::model::{Drug, Formula};
use crate::session::{Session, State};
use crate::view::{Block, FieldKind};

/// A field of a panel: the website element id, the start value, and the kind.
pub type PanelField = (&'static str, String, FieldKind);

pub fn panel_fields(drug: &Drug, state: &State) -> Vec<PanelField> {
    match drug.formula {
        Formula::CustomDrip => custom_drip::panel_fields(drug, state),
        Formula::Protocol => Vec::new(),
        Formula::ElectrolyteDeficit | Formula::ElectrolyteDeficitNa => {
            simple::electrolyte_fields(drug, state)
        }
        Formula::BicarbDeficit => simple::bicarb_fields(state),
        Formula::FentanylCalc => fentanyl::panel_fields(drug, state),
        f if f.is_basic() => basic::panel_fields(drug, state),
        _ => standard::panel_fields(drug, state),
    }
}

pub fn page(session: &Session, drug: &Drug) -> Vec<Block> {
    match drug.formula {
        Formula::CustomDrip => custom_drip::page(session, drug),
        Formula::Protocol => simple::protocol_page(drug),
        Formula::ElectrolyteDeficit | Formula::ElectrolyteDeficitNa => {
            simple::electrolyte_page(session, drug)
        }
        Formula::BicarbDeficit => simple::bicarb_page(session, drug),
        Formula::FentanylCalc => fentanyl::page(session, drug),
        f if f.is_basic() => basic::page(session, drug),
        _ => standard::page(session, drug),
    }
}

pub fn act(session: &mut Session, name: &str, arg: &str) -> bool {
    let Some(drug) = session.drug else {
        return false;
    };
    match drug.formula {
        Formula::CustomDrip => custom_drip::act(session, name, arg),
        Formula::FentanylCalc => fentanyl::act(session, name, arg),
        f if f.is_basic() => basic::act(session, name, arg),
        _ => false,
    }
}

/// The information note at the end of a panel: `<div class="dose-warning info">`.
pub fn notes_block(drug: &Drug) -> Option<Block> {
    drug.notes
        .map(|n| Block::notice(crate::view::Tone::Info, n))
}

/// A number field.
pub fn number_field(
    id: &str,
    value: &str,
    label: Option<&str>,
    suffix: Option<&str>,
    placeholder: &str,
    accessible: &str,
) -> Block {
    Block::Field(crate::view::Field {
        id: id.to_string(),
        label: label.map(str::to_string),
        suffix: suffix.map(str::to_string),
        placeholder: placeholder.to_string(),
        value: value.to_string(),
        kind: FieldKind::Number,
        accessible_label: accessible.to_string(),
    })
}
