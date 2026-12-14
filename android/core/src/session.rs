//! The calculator session: the website `state` object, plus the values of the input
//! fields of the open calculator panel.
//!
//! The website keeps some inputs in `state` and reads others from the page fields. A
//! panel render puts the field values back to their HTML `value` attributes. This module
//! keeps the same split, so each calculator gives the same result as the website for the
//! same steps. Action names follow the website functions, for example `setVolume`.

use std::collections::BTreeMap;

use crate::js;
use crate::model::{Drug, Formula};
use crate::view::{Block, FieldKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CalcMode {
    DoseToRate,
    RateToDose,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeparinMode {
    UnitsPerHr,
    UnitsPerKgPerHr,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PatientType {
    Adult,
    Pedia,
}

/// The selected mixture: a preset index, or the custom mix.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConcSelection {
    Index(usize),
    Custom,
}

/// The mass units of the basic formula calculators: "mg", "mcg", or "g".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BasicUnits {
    pub prescribed: String,
    pub available: String,
    pub dose_per_kg: String,
    pub total_given: String,
}

impl Default for BasicUnits {
    fn default() -> Self {
        BasicUnits {
            prescribed: "mg".into(),
            available: "mg".into(),
            dose_per_kg: "mg".into(),
            total_given: "mg".into(),
        }
    }
}

/// The website `state` object. Text fields keep the text of the input, as the website does.
#[derive(Debug, Clone, PartialEq)]
pub struct State {
    pub calc_mode: CalcMode,
    pub iv_start: String,
    pub iv_custom_volume: String,
    pub iv_drip_set: String,
    /// A volume key, for example "250cc", or "custom".
    pub selected_volume: String,
    pub selected_conc: ConcSelection,
    pub weight: String,
    pub dose: String,
    pub rate: String,
    pub heparin_mode: HeparinMode,
    pub patient_type: PatientType,
    pub lab_value: String,
    /// The potassium IVF volume text. A patient type change renders the panel again, so the
    /// volume is kept here, as the weight and the lab value are (Android review 2 finding F17).
    pub ivf_volume: String,
    pub base_deficit: String,
    /// The Fentanyl concentration text. It starts at "50" (the standard stock) and keeps
    /// a blank, so a panel render after a mode change does not fill it again.
    pub fentanyl_conc: String,
    pub basic_units: BasicUnits,
    pub preset_custom_vol: String,
    pub preset_custom_amt: String,
    pub custom_drug_amount: String,
    pub custom_drug_unit: String,
    pub custom_total_vol: String,
    pub custom_dose_unit: String,
    pub show_formula_breakdown: bool,
}

impl Default for State {
    fn default() -> Self {
        State {
            calc_mode: CalcMode::DoseToRate,
            iv_start: String::new(),
            iv_custom_volume: String::new(),
            iv_drip_set: "15".into(),
            selected_volume: "250cc".into(),
            selected_conc: ConcSelection::Index(0),
            weight: String::new(),
            dose: String::new(),
            rate: String::new(),
            heparin_mode: HeparinMode::UnitsPerHr,
            patient_type: PatientType::Adult,
            lab_value: String::new(),
            ivf_volume: String::new(),
            base_deficit: String::new(),
            fentanyl_conc: "50".into(),
            basic_units: BasicUnits::default(),
            preset_custom_vol: String::new(),
            preset_custom_amt: String::new(),
            custom_drug_amount: String::new(),
            custom_drug_unit: String::new(),
            custom_total_vol: String::new(),
            custom_dose_unit: String::new(),
            show_formula_breakdown: false,
        }
    }
}

/// An input field of the open panel.
#[derive(Debug, Clone, PartialEq)]
pub struct FieldValue {
    /// The stored value: for a number field, the text of a valid number or "".
    pub value: String,
    pub kind: FieldKind,
    /// The text that the user typed last. A number field with text that is not a number
    /// stores "" in `value` and keeps the text here, so the field can show a message
    /// (Android review 2 finding F20).
    pub text: String,
}

/// The open calculator and its inputs.
#[derive(Debug, Clone, Default)]
pub struct Session {
    pub drug: Option<&'static Drug>,
    pub state: State,
    /// The input fields of the open panel, by website element id.
    pub fields: BTreeMap<String, FieldValue>,
    /// Increases each time the panel renders again. A changed panel puts every field
    /// back to its start value, so the user interface makes its fields again.
    pub render_count: u64,
}

impl Session {
    pub fn new() -> Session {
        Session::default()
    }

    /// The website `openCalculator(key)`: every input resets, including the Custom Drip
    /// amount, drug unit, total volume and dose unit, the heparin mode, and the fentanyl
    /// concentration (captain decision O2, 2026-12-11: no typed value carries over, because a
    /// kept mg/mcg unit can give a 1000x error). Only the formula steps toggle, which is not
    /// an input, stays.
    /// Returns false when there is no drug with this key.
    pub fn open(&mut self, key: &str) -> bool {
        let Some(drug) = crate::model::drug(key) else {
            return false;
        };
        self.state = State {
            selected_volume: drug
                .volumes
                .first()
                .map(|v| v.key)
                .unwrap_or("250cc")
                .to_string(),
            show_formula_breakdown: self.state.show_formula_breakdown,
            ..State::default()
        };
        self.drug = Some(drug);
        self.render_panel();
        true
    }

    /// The website `closeCalculator()`.
    pub fn close(&mut self) {
        self.drug = None;
        self.fields.clear();
    }

    /// The website `renderCalculatorPanel(drug)`: sets each field of the panel to its
    /// start value (the HTML `value` attribute).
    pub fn render_panel(&mut self) {
        self.fields.clear();
        self.render_count += 1;
        let Some(drug) = self.drug else { return };
        for (id, value, kind) in crate::panels::panel_fields(drug, &self.state) {
            self.fields.insert(
                id.to_string(),
                FieldValue {
                    text: value.clone(),
                    value,
                    kind,
                },
            );
        }
    }

    /// The value of a field of the panel, or None when the panel has no such field.
    pub fn field(&self, id: &str) -> Option<&str> {
        self.fields.get(id).map(|f| f.value.as_str())
    }

    /// `parseFloat(document.getElementById(id)?.value)`: NaN when the field is blank or absent.
    pub fn field_number(&self, id: &str) -> f64 {
        self.field(id).map(js::parse_float).unwrap_or(f64::NAN)
    }

    /// The text that the user typed last into the field `id`, or None when the panel has no
    /// such field. For a number field it can be text that is not a number.
    pub fn field_text(&self, id: &str) -> Option<&str> {
        self.fields.get(id).map(|f| f.text.as_str())
    }

    /// The user types `text` into the field `id`. A number field keeps only a valid
    /// number, as a browser number input does. Returns false when the panel has no such field.
    pub fn set_field(&mut self, id: &str, text: &str) -> bool {
        let Some(field) = self.fields.get_mut(id) else {
            return false;
        };
        let value = match field.kind {
            FieldKind::Number if !js::is_filled(text) => String::new(),
            FieldKind::Number => text.trim().to_string(),
            FieldKind::DateTime | FieldKind::Select => text.to_string(),
        };
        let old = std::mem::replace(&mut field.value, value.clone());
        field.text = text.to_string();
        // A deliberate difference (Android review 2 finding F18): a Custom Drip unit change
        // clears the number in that unit, as a heparin mode change clears the dose (F6). The
        // website keeps the number, so 5 mcg/kg/min becomes 5 mg/kg/min (1000 times more).
        // The same rule holds for the basic formula unit selects (Android review 2 defect
        // X1): 500 mg becomes 500 g, so 2 tablets become 2000.
        let cleared = match id {
            "customDrugUnit" if value != crate::panels::custom_drip::drug_unit(&self.state) => {
                self.state.custom_drug_amount.clear();
                Some("customDrugAmount")
            }
            "customDoseUnit" if value != crate::panels::custom_drip::dose_unit(&self.state) => {
                self.state.dose.clear();
                Some("calcDose")
            }
            // The basic numbers live only in the fields, and the select shows the unit in
            // use (the picked unit, else mg), so the old select value is the old unit.
            _ if value != old => crate::panels::basic::unit_number_field(id),
            _ => None,
        };
        if let Some(f) = cleared.and_then(|c| self.fields.get_mut(c)) {
            f.value.clear();
            f.text.clear();
        }
        // The 'input' and 'change' listeners of attachCalcListeners.
        let s = &mut self.state;
        match id {
            "calcWeight" => s.weight = value,
            "calcDose" => s.dose = value,
            "calcRate" => s.rate = value,
            "calcLabValue" => s.lab_value = value,
            "calcIvfVol" => s.ivf_volume = value,
            "calcBaseDeficit" => s.base_deficit = value,
            "customDrugAmount" => s.custom_drug_amount = value,
            "customDrugUnit" => s.custom_drug_unit = value,
            "customTotalVol" => s.custom_total_vol = value,
            "customDoseUnit" => s.custom_dose_unit = value,
            "presetCustomVol" => s.preset_custom_vol = value,
            "presetCustomAmt" => s.preset_custom_amt = value,
            // A deliberate difference (Android 0.1 review finding F3): a blank or "0" concentration
            // stays as typed, so the calculator asks for it. The website keeps 50 mcg/mL.
            "fentanylConc" => s.fentanyl_conc = value,
            "ivCustomVolume" => s.iv_custom_volume = value,
            "ivDripSet" => s.iv_drip_set = value,
            "ivStart" => s.iv_start = value,
            // In the browser, the inline onchange="setBasicUnit(...)" of each unit select also
            // stores the unit, so it survives a mode change and a panel render (app.js 1439).
            "basicPrescribedUnit" => s.basic_units.prescribed = value,
            "basicAvailableUnit" => s.basic_units.available = value,
            "basicDosePerKgUnit" => s.basic_units.dose_per_kg = value,
            "basicTotalGivenUnit" => s.basic_units.total_given = value,
            _ => {}
        }
        true
    }

    /// Runs a website action, for example `("setVolume", "100cc")`. Returns false for an
    /// unknown action.
    pub fn act(&mut self, name: &str, arg: &str) -> bool {
        // The app shows the stored value of each field after an action, other than the
        // formula toggle (app/src/lib.rs), so the typed text of each field is that value
        // again. A message for text that is not a number then goes too.
        if name != "toggleFormulaBreakdown" {
            for f in self.fields.values_mut() {
                f.text = f.value.clone();
            }
        }
        match name {
            "openCalculator" => return self.open(arg),
            "setCalcMode" => {
                self.state.calc_mode = if arg == "rateToDose" {
                    CalcMode::RateToDose
                } else {
                    CalcMode::DoseToRate
                };
                self.state.dose.clear();
                self.state.rate.clear();
                self.render_panel();
            }
            "setVolume" => {
                self.state.selected_volume = arg.to_string();
                self.state.selected_conc = ConcSelection::Index(0);
                self.render_panel();
            }
            "setConc" => {
                self.state.selected_conc = match arg {
                    "custom" => ConcSelection::Custom,
                    n => ConcSelection::Index(n.parse().unwrap_or(0)),
                };
                self.render_panel();
            }
            // A deliberate difference (Android 0.1 review finding F6): a mode change clears the dose,
            // because the number would mean another unit (units/hr or units/kg/hr). The
            // website keeps state.dose, so 1000 units/hr becomes 1000 units/kg/hr.
            "setHeparinMode" => {
                let mode = if arg == "unitsPerKgPerHr" {
                    HeparinMode::UnitsPerKgPerHr
                } else {
                    HeparinMode::UnitsPerHr
                };
                if mode != self.state.heparin_mode {
                    self.state.dose.clear();
                }
                self.state.heparin_mode = mode;
                self.render_panel();
            }
            "setPatientType" => {
                self.state.patient_type = if arg == "pedia" {
                    PatientType::Pedia
                } else {
                    PatientType::Adult
                };
                self.render_panel();
            }
            "toggleFormulaBreakdown" => {
                self.state.show_formula_breakdown = !self.state.show_formula_breakdown;
            }
            // setBasicInput(id, value): "id=value". Sets a field as typing does.
            "setBasicInput" => {
                let Some((id, value)) = arg.split_once('=') else {
                    return false;
                };
                return self.set_field(id, value);
            }
            // setBasicMultiInputs({id: value, ...}): "id=value;id=value".
            "setBasicMultiInputs" => {
                let (units, numbers): (Vec<_>, Vec<_>) = arg
                    .split(';')
                    .filter_map(|pair| pair.split_once('='))
                    .partition(|(id, _)| {
                        self.fields
                            .get(*id)
                            .is_some_and(|f| f.kind == FieldKind::Select)
                    });
                for (id, value) in units.into_iter().chain(numbers) {
                    self.set_field(id, value);
                }
            }
            // setBasicUnit(key, value): "key=value".
            "setBasicUnit" => {
                let Some((key, value)) = arg.split_once('=') else {
                    return false;
                };
                let u = &mut self.state.basic_units;
                match key {
                    "prescribed" => u.prescribed = value.into(),
                    "available" => u.available = value.into(),
                    "dosePerKg" => u.dose_per_kg = value.into(),
                    "totalGiven" => u.total_given = value.into(),
                    _ => return false,
                }
            }
            _ => return crate::panels::act(self, name, arg),
        }
        true
    }

    /// The calculator screen: the header lines, then the panel with its results. A result
    /// that is not finite shows a message in its place (see [`crate::limits::refuse_non_finite`]).
    pub fn page(&self) -> Vec<Block> {
        match self.drug {
            Some(drug) => crate::limits::refuse_non_finite(crate::limits::add_field_messages(
                crate::panels::page(&self.accepted(), drug),
                self,
            )),
            None => Vec::new(),
        }
    }

    /// The inputs that the calculators read: a weight or a dose of 0 or less, and a
    /// negative value in any other number field, is empty (see [`crate::limits::refused`]).
    pub fn accepted(&self) -> Session {
        let mut s = self.clone();
        for (id, f) in &self.fields {
            if f.kind == FieldKind::Number && crate::limits::refused(id, &f.value).is_some() {
                s.set_field(id, "");
            }
        }
        s
    }

    /// The header: name, generic name, and formulation.
    pub fn header(&self) -> Option<[&'static str; 3]> {
        self.drug.map(|d| [d.name, d.generic, d.formulation])
    }

    pub fn formula(&self) -> Option<Formula> {
        self.drug.map(|d| d.formula)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Website: each unit select has onchange="setBasicUnit('prescribed', this.value)"
    // (app.js 1439), so the unit that the user picks survives a mode change.
    #[test]
    fn a_picked_unit_survives_a_mode_change() {
        let mut s = Session::new();
        assert!(s.open("tabletCalc"));
        assert!(s.act("setBasicInput", "basicPrescribedUnit=g"));
        assert_eq!(s.state.basic_units.prescribed, "g");
        assert!(s.act("setCalcMode", "rateToDose"));
        assert!(s.act("setCalcMode", "doseToRate"));
        assert_eq!(s.field("basicPrescribedUnit"), Some("g"));
    }

    // Website: the inputs are <input type="number">. A browser number input gives an
    // empty value for "25,000" or "70,5", so no result shows. Reading the comma as a
    // decimal point would turn "25,000" units into 25 (1000 times too small).
    #[test]
    fn a_number_with_a_comma_stays_empty_as_in_the_browser() {
        let mut s = Session::new();
        assert!(s.open("dopamine"));
        for text in ["25,000", "70,5", "1,5"] {
            assert!(s.set_field("calcWeight", text));
            assert_eq!(s.field("calcWeight"), Some(""), "{text}");
        }
    }
}
