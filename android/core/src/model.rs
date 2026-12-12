//! Types of the drug catalogue. The values are in `data.rs`, generated from the website `app.js`.
//!
//! Field names follow the glossary: a *mixture* is a preset drug amount in a total volume,
//! and a *concentration* is the drug amount in each mL of a mixture.

/// A drug category of the drug list, for example "Vasopressors".
#[derive(Debug)]
pub struct Category {
    pub key: &'static str,
    pub label: &'static str,
    pub icon: &'static str,
}

/// How a calculator computes its result. One value for each website `formulaType`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Formula {
    /// Flow rate = dose (mcg/kg/min) x weight x 60 / concentration (mcg/mL).
    WeightPerMin,
    /// Flow rate = dose (mcg/kg/hr) x weight / concentration (mcg/mL).
    WeightPerHour,
    /// Flow rate = dose (mg/hr) / concentration (mg/mL).
    DosePerHour,
    /// Flow rate = dose (mg/min) x 60 / concentration (mg/mL).
    DosePerMin,
    /// Flow rate = dose (units/hr, or units/kg/hr x weight) / concentration (units/mL).
    Heparin,
    /// Flow rate = dose (units/min) x 60 / concentration (units/mL).
    UnitsPerMin,
    FentanylCalc,
    Protocol,
    ElectrolyteDeficit,
    ElectrolyteDeficitNa,
    BicarbDeficit,
    CustomDrip,
    TabletCalc,
    LiquidCalc,
    InjectionCalc,
    IvFlowRateCalc,
    DropRateCalc,
    WeightDoseCalc,
}

impl Formula {
    /// The six formulas of the drip calculators with preset mixtures.
    pub fn is_standard(self) -> bool {
        matches!(
            self,
            Formula::WeightPerMin
                | Formula::WeightPerHour
                | Formula::DosePerHour
                | Formula::DosePerMin
                | Formula::Heparin
                | Formula::UnitsPerMin
        )
    }

    /// The six basic formula calculators ("Drug Calculations Made Easy").
    pub fn is_basic(self) -> bool {
        matches!(
            self,
            Formula::TabletCalc
                | Formula::LiquidCalc
                | Formula::InjectionCalc
                | Formula::IvFlowRateCalc
                | Formula::DropRateCalc
                | Formula::WeightDoseCalc
        )
    }
}

#[derive(Debug, Clone, Copy)]
pub struct DoseRange {
    pub min: f64,
    pub max: f64,
}

#[derive(Debug)]
pub struct DoseRangeLabels {
    pub low: &'static str,
    pub mid: &'static str,
    pub high: &'static str,
}

/// A bag or syringe volume with its preset mixtures. The key is the website key, for example "250cc".
#[derive(Debug)]
pub struct Volume {
    pub key: &'static str,
    /// The text to show, for example "250 mL".
    pub label: &'static str,
    pub mixtures: &'static [Mixture],
}

/// A preset of a drug amount in a total volume, for example "Single, 200 mg in 250 mL".
#[derive(Debug)]
pub struct Mixture {
    pub label: &'static str,
    pub drug_mg: Option<f64>,
    pub drug_units: Option<f64>,
    pub drug_vol: Option<f64>,
    pub diluent: Option<f64>,
    pub total_vol: Option<f64>,
    pub conc_mcg_per_ml: Option<f64>,
    pub conc_mg_per_ml: Option<f64>,
    pub conc_units_per_ml: Option<f64>,
    pub conc_note: Option<&'static str>,
}

/// A thrombolytic protocol (Streptokinase).
#[derive(Debug)]
pub struct Protocol {
    pub name: &'static str,
    pub dose: &'static str,
    pub diluent: &'static str,
    pub duration: &'static str,
}

/// Worked example values of a basic formula calculator.
#[derive(Debug, Default)]
pub struct Example {
    pub prescribed: Option<f64>,
    pub available: Option<f64>,
    pub avail_vol: Option<f64>,
    pub conc: Option<f64>,
    pub dose: Option<f64>,
    pub dose_per_kg: Option<f64>,
    pub drop_factor: Option<f64>,
    pub hours: Option<f64>,
    pub vol: Option<f64>,
    pub volume: Option<f64>,
    pub weight: Option<f64>,
}

/// One calculator of the catalogue: a drug, Custom Drip, or a basic formula.
#[derive(Debug)]
pub struct Drug {
    pub key: &'static str,
    pub name: &'static str,
    pub generic: &'static str,
    pub category: &'static str,
    pub category_label: &'static str,
    pub icon: &'static str,
    pub formulation: &'static str,
    pub dose_unit: &'static str,
    pub weight_based: bool,
    pub formula: Formula,
    pub dose_range: Option<DoseRange>,
    pub dose_range_labels: Option<DoseRangeLabels>,
    pub volumes: &'static [Volume],
    pub notes: Option<&'static str>,
    pub bolus: Option<&'static str>,
    pub protocols: &'static [Protocol],
    pub normal_value: Option<f64>,
    pub adult_factor: Option<f64>,
    pub peds_factor: Option<f64>,
    pub stock_conc: Option<f64>,
    pub stock_vol: Option<f64>,
    pub weight_based_option: bool,
    pub example: Example,
}

impl Drug {
    pub fn volume(&self, key: &str) -> Option<&'static Volume> {
        self.volumes.iter().find(|v| v.key == key)
    }
}

/// The drug with the website key `key`.
pub fn drug(key: &str) -> Option<&'static Drug> {
    crate::data::DRUGS.iter().find(|d| d.key == key)
}
