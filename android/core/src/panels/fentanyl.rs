//! Not ported yet.

use crate::model::Drug;
use crate::panels::PanelField;
use crate::session::{Session, State};
use crate::view::Block;

pub fn panel_fields(_drug: &Drug, _state: &State) -> Vec<PanelField> {
    Vec::new()
}

pub fn page(_session: &Session, _drug: &Drug) -> Vec<Block> {
    Vec::new()
}

pub fn act(_session: &mut Session, _name: &str, _arg: &str) -> bool {
    false
}
