//! The website calculation engine (`app.js`, "Calculation Engine"), ported function by function.
//!
//! JavaScript details that change a result are kept on purpose:
//! - `!x` is false for 0 and NaN ([`js::truthy`]), and for an empty string.
//! - A missing object field is `undefined`, and arithmetic with it gives NaN.

use crate::js::{self, fmt, format_number};
use crate::model::{Drug, Formula, Mixture};
use crate::session::HeparinMode;
use crate::view::Tone;

/// A concentration that a calculation uses: a preset mixture or a custom mix.
/// `None` is a field that the website object does not have.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Conc {
    pub label: String,
    pub drug_mg: Option<f64>,
    pub drug_units: Option<f64>,
    pub drug_vol: Option<f64>,
    pub diluent: Option<f64>,
    pub total_vol: Option<f64>,
    pub mcg_per_ml: Option<f64>,
    pub mg_per_ml: Option<f64>,
    pub units_per_ml: Option<f64>,
    pub note: Option<String>,
    /// Only a custom mix has a concentration text.
    pub text: Option<String>,
}

impl From<&Mixture> for Conc {
    fn from(m: &Mixture) -> Conc {
        Conc {
            label: m.label.to_string(),
            drug_mg: m.drug_mg,
            drug_units: m.drug_units,
            drug_vol: m.drug_vol,
            diluent: m.diluent,
            total_vol: m.total_vol,
            mcg_per_ml: m.conc_mcg_per_ml,
            mg_per_ml: m.conc_mg_per_ml,
            units_per_ml: m.conc_units_per_ml,
            note: m.conc_note.map(str::to_string),
            text: None,
        }
    }
}

/// `undefined` reads as NaN in arithmetic.
pub fn val(x: Option<f64>) -> f64 {
    x.unwrap_or(f64::NAN)
}

/// JavaScript truthiness of an optional number.
pub fn truthy(x: Option<f64>) -> bool {
    x.is_some_and(js::truthy)
}

/// `${x}` of an optional number: "undefined" when the field is missing.
pub fn js_str(x: Option<f64>) -> String {
    match x {
        Some(v) => js::to_string(v),
        None => "undefined".to_string(),
    }
}

/// The concentration in mg/mL of the mg formulas:
/// `concMgPerCc || (concMcgPerCc ? concMcgPerCc / 1000 : null)`.
fn mg_conc(c: &Conc) -> Option<f64> {
    if truthy(c.mg_per_ml) {
        c.mg_per_ml
    } else if truthy(c.mcg_per_ml) {
        Some(val(c.mcg_per_ml) / 1000.0)
    } else {
        None
    }
}

/// A flow rate result of `calculateDoseToRate`.
#[derive(Debug, Clone, PartialEq)]
pub struct RateResult {
    pub rate: f64,
    pub conc: f64,
    pub conc_unit: &'static str,
}

/// `calculateDoseToRate(drug, dose, weight, concentration)`. `dose` and `weight` are the
/// numbers from `parseFloat`.
pub fn dose_to_rate(
    drug: &Drug,
    mode: HeparinMode,
    dose: f64,
    weight: f64,
    c: &Conc,
) -> Option<RateResult> {
    if !js::truthy(dose) {
        return None;
    }
    let r = |rate: f64, conc: f64, conc_unit| {
        Some(RateResult {
            rate,
            conc,
            conc_unit,
        })
    };
    match drug.formula {
        Formula::WeightPerMin => {
            if !js::truthy(weight) {
                return None;
            }
            let conc = val(c.mcg_per_ml);
            r((dose * weight * 60.0) / conc, conc, "mcg/mL")
        }
        Formula::WeightPerHour => {
            if !js::truthy(weight) {
                return None;
            }
            let conc = val(c.mcg_per_ml);
            r((dose * weight) / conc, conc, "mcg/mL")
        }
        Formula::DosePerHour => {
            let conc = mg_conc(c)?;
            r(dose / conc, conc, "mg/mL")
        }
        Formula::DosePerMin => {
            let conc = mg_conc(c)?;
            r((dose * 60.0) / conc, conc, "mg/mL")
        }
        Formula::Heparin => {
            let conc = val(c.units_per_ml);
            let rate = if mode == HeparinMode::UnitsPerKgPerHr {
                if !js::truthy(weight) {
                    return None;
                }
                (dose * weight) / conc
            } else {
                dose / conc
            };
            r(rate, conc, "units/mL")
        }
        Formula::UnitsPerMin => {
            if !truthy(c.units_per_ml) {
                return None;
            }
            let conc = val(c.units_per_ml);
            r((dose * 60.0) / conc, conc, "units/mL")
        }
        _ => None,
    }
}

/// A dose result of `calculateRateToDose`.
#[derive(Debug, Clone, PartialEq)]
pub struct DoseResult {
    pub dose: f64,
    pub unit: &'static str,
    pub conc: f64,
    pub conc_unit: &'static str,
}

/// `calculateRateToDose(drug, rate, weight, concentration)`.
pub fn rate_to_dose(
    drug: &Drug,
    mode: HeparinMode,
    rate: f64,
    weight: f64,
    c: &Conc,
) -> Option<DoseResult> {
    if !js::truthy(rate) {
        return None;
    }
    let unit = drug.dose_unit;
    let r = |dose: f64, unit, conc: f64, conc_unit| {
        Some(DoseResult {
            dose,
            unit,
            conc,
            conc_unit,
        })
    };
    match drug.formula {
        Formula::WeightPerMin => {
            if !js::truthy(weight) {
                return None;
            }
            let conc = val(c.mcg_per_ml);
            r((rate * conc) / (weight * 60.0), unit, conc, "mcg/mL")
        }
        Formula::WeightPerHour => {
            if !js::truthy(weight) {
                return None;
            }
            let conc = val(c.mcg_per_ml);
            r((rate * conc) / weight, unit, conc, "mcg/mL")
        }
        Formula::DosePerHour => {
            let conc = mg_conc(c)?;
            r(rate * conc, unit, conc, "mg/mL")
        }
        Formula::DosePerMin => {
            let conc = mg_conc(c)?;
            r((rate * conc) / 60.0, unit, conc, "mg/mL")
        }
        Formula::Heparin => {
            let conc = val(c.units_per_ml);
            if mode == HeparinMode::UnitsPerKgPerHr {
                if !js::truthy(weight) {
                    return None;
                }
                r((rate * conc) / weight, "units/kg/hr", conc, "units/mL")
            } else {
                r(rate * conc, "units/hr", conc, "units/mL")
            }
        }
        Formula::UnitsPerMin => {
            if !truthy(c.units_per_ml) {
                return None;
            }
            let conc = val(c.units_per_ml);
            r((rate * conc) / 60.0, unit, conc, "units/mL")
        }
        _ => None,
    }
}

/// `isUnitsFormula(drug)`.
pub fn is_units_formula(drug: &Drug) -> bool {
    matches!(drug.formula, Formula::Heparin | Formula::UnitsPerMin)
}

/// The result of `resolveCustomMix`: a concentration, or the names of the missing inputs.
#[derive(Debug, Clone, PartialEq)]
pub enum CustomMix {
    Conc(Conc),
    Missing(Vec<&'static str>),
}

/// `resolveCustomMix(drug)`. `custom_volume` is true when the "Custom" volume is selected;
/// `vol_text` is then the custom volume text, else the bag volume is used.
pub fn resolve_custom_mix(
    drug: &Drug,
    selected_volume: &str,
    custom_vol_text: &str,
    amount_text: &str,
) -> CustomMix {
    let vol = if selected_volume == "custom" {
        js::parse_float(custom_vol_text)
    } else {
        let bag = drug.volume(selected_volume).or(drug.volumes.first());
        bag.and_then(|v| v.mixtures.first())
            .map(|m| val(m.total_vol))
            .unwrap_or(f64::NAN)
    };
    let amt = js::parse_float(amount_text);
    let mut missing = Vec::new();
    if amt.is_nan() || amt <= 0.0 {
        missing.push("amount");
    }
    if vol.is_nan() || vol <= 0.0 {
        missing.push("volume");
    }
    if !missing.is_empty() {
        return CustomMix::Missing(missing);
    }
    if is_units_formula(drug) {
        let conc_units = amt / vol;
        let text = format!("{} U/mL", format_number(conc_units, 3));
        return CustomMix::Conc(Conc {
            label: "Custom".into(),
            units_per_ml: Some(conc_units),
            total_vol: Some(vol),
            drug_units: Some(amt),
            note: Some(format!(
                "Custom Mix: {} units in {} mL = {}",
                fmt(amt),
                fmt(vol),
                text
            )),
            text: Some(text),
            ..Conc::default()
        });
    }
    let conc_mg = amt / vol;
    let conc_mcg = (amt * 1000.0) / vol;
    let text = if matches!(drug.formula, Formula::WeightPerMin | Formula::WeightPerHour) {
        format!(
            "{} mcg/mL ({} mg/mL)",
            fmt(conc_mcg),
            format_number(conc_mg, 3)
        )
    } else {
        format!("{} mg/mL", format_number(conc_mg, 3))
    };
    CustomMix::Conc(Conc {
        label: "Custom".into(),
        mcg_per_ml: Some(conc_mcg),
        mg_per_ml: Some(conc_mg),
        total_vol: Some(vol),
        drug_mg: Some(amt),
        note: Some(format!(
            "Custom Mix: {} mg in {} mL = {}",
            fmt(amt),
            fmt(vol),
            text
        )),
        text: Some(text),
        ..Conc::default()
    })
}

/// `customMixMissingText(missing, where)`.
pub fn custom_mix_missing_text(missing: &[&str], place: &str) -> String {
    let names: Vec<&str> = missing
        .iter()
        .map(|m| match *m {
            "amount" => "the drug amount",
            _ => "the solution volume",
        })
        .collect();
    format!("Enter {} {}.", names.join(" and "), place)
}

/// The input of `getDoseWarning` and `getDoseRangePercent`: the website passes the dose
/// as a string (from an input) or as a number (from a result).
#[derive(Debug, Clone, Copy)]
pub struct DoseArg {
    /// `!!dose`: a non-empty string, or a number that is not 0 or NaN.
    pub present: bool,
    /// `parseFloat(dose)`.
    pub value: f64,
}

impl DoseArg {
    pub fn text(s: &str) -> DoseArg {
        DoseArg {
            present: !s.is_empty(),
            value: js::parse_float(s),
        }
    }

    pub fn number(n: f64) -> DoseArg {
        DoseArg {
            present: js::truthy(n),
            value: n,
        }
    }
}

/// `doseInRangeUnit(drug, dose, weight)`: heparin in units/kg/hr converts to units/hr.
fn dose_in_range_unit(drug: &Drug, mode: HeparinMode, dose: f64, weight: f64) -> f64 {
    if !(drug.formula == Formula::Heparin && mode == HeparinMode::UnitsPerKgPerHr) {
        return dose;
    }
    if weight > 0.0 {
        dose * weight
    } else {
        f64::NAN
    }
}

/// `getDoseWarning(drug, dose, weight)`: the tone and the message, or None.
/// `weight` is `parseFloat(weight)`.
pub fn dose_warning(
    drug: &Drug,
    mode: HeparinMode,
    dose: DoseArg,
    weight: f64,
) -> Option<(Tone, String)> {
    let range = drug.dose_range?;
    if !dose.present || dose.value.is_nan() {
        return None;
    }
    let d = dose_in_range_unit(drug, mode, dose.value, weight);
    let (min, max) = (js::to_string(range.min), js::to_string(range.max));
    let range_text = format!("{}-{} {}", min, max, drug.dose_unit);
    if d.is_nan() {
        return Some((
            Tone::Info,
            format!(
                "Enter the patient weight to check the dose against the range ({})",
                range_text
            ),
        ));
    }
    let heparin_weight_mode =
        drug.formula == Formula::Heparin && mode == HeparinMode::UnitsPerKgPerHr;
    let with_hourly = |msg: String| {
        if heparin_weight_mode {
            let stop = if msg.ends_with('!') || msg.ends_with('.') {
                ""
            } else {
                "."
            };
            format!(
                "{}{} Hourly dose: {} {} for {} kg.",
                msg,
                stop,
                fmt(d),
                drug.dose_unit,
                fmt(weight)
            )
        } else {
            msg
        }
    };
    if d < range.min {
        return Some((
            Tone::Info,
            with_hourly(format!("Below typical range ({})", range_text)),
        ));
    }
    if d > range.max * 1.5 {
        return Some((
            Tone::Danger,
            with_hourly(format!(
                "⚠ Significantly exceeds max dose ({} {})!",
                max, drug.dose_unit
            )),
        ));
    }
    if d > range.max {
        return Some((
            Tone::Warning,
            with_hourly(format!("Exceeds typical max ({} {})", max, drug.dose_unit)),
        ));
    }
    Some((
        Tone::Success,
        with_hourly(format!("Within range ({})", range_text)),
    ))
}

/// `getDoseRangePercent(drug, dose, weight)`: the marker position, 0 to 100.
pub fn dose_range_percent(drug: &Drug, mode: HeparinMode, dose: DoseArg, weight: f64) -> f64 {
    let Some(range) = drug.dose_range else {
        return 0.0;
    };
    if !dose.present {
        return 0.0;
    }
    let d = dose_in_range_unit(drug, mode, dose.value, weight);
    if d.is_nan() {
        return 0.0;
    }
    let pct = ((d - range.min) / (range.max - range.min)) * 100.0;
    // Math.min(100, Math.max(0, pct)): NaN stays NaN.
    if pct.is_nan() {
        return f64::NAN;
    }
    pct.clamp(0.0, 100.0)
}

/// An electrolyte deficit result.
#[derive(Debug, Clone, PartialEq)]
pub struct Deficit {
    pub deficit: f64,
    /// K+: the KCl stock volume in mL.
    pub stock_ml: f64,
    /// Na+: the maintenance (weight x 2).
    pub maintenance: f64,
    /// Na+: deficit plus maintenance.
    pub total: f64,
}

/// `calculateElectrolyteDeficit(drug, labValue, weight, patientType)` with input text.
pub fn electrolyte_deficit(
    drug: &Drug,
    lab_value: &str,
    weight: &str,
    pedia: bool,
) -> Option<Deficit> {
    if lab_value.is_empty() || weight.is_empty() {
        return None;
    }
    let factor = if pedia {
        val(drug.peds_factor)
    } else {
        val(drug.adult_factor)
    };
    let wt = js::parse_float(weight);
    let deficit = (val(drug.normal_value) - js::parse_float(lab_value)) * wt * factor;
    // Math.max(0, x) is NaN for NaN.
    let max0 = |x: f64| if x.is_nan() { f64::NAN } else { x.max(0.0) };
    match drug.formula {
        Formula::ElectrolyteDeficit => {
            let stock = (deficit / val(drug.stock_conc)) * val(drug.stock_vol);
            Some(Deficit {
                deficit: max0(deficit),
                stock_ml: max0(stock),
                maintenance: f64::NAN,
                total: f64::NAN,
            })
        }
        Formula::ElectrolyteDeficitNa => {
            let maintenance = wt * 2.0;
            Some(Deficit {
                deficit: max0(deficit),
                stock_ml: f64::NAN,
                maintenance,
                total: max0(deficit) + maintenance,
            })
        }
        _ => None,
    }
}

/// `calculateBicarbDeficit(baseDeficit, weight)` with input text: (full, half) in mEq.
pub fn bicarb_deficit(base_deficit: &str, weight: &str) -> Option<(f64, f64)> {
    if base_deficit.is_empty() || weight.is_empty() {
        return None;
    }
    let full = js::parse_float(base_deficit) * js::parse_float(weight) * 0.3;
    Some((full, full / 2.0))
}

/// `customDripUnitsMatch(drugUnit, doseUnit)`.
pub fn custom_drip_units_match(drug_unit: &str, dose_unit: &str) -> bool {
    (drug_unit == "units") == dose_unit.starts_with("units")
}

/// `customDripConcPerCc(amount, drugUnit, vol)`: mcg/mL, or units/mL.
pub fn custom_drip_conc_per_ml(amount: f64, drug_unit: &str, vol: f64) -> f64 {
    let to_base = match drug_unit {
        "g" => 1_000_000.0,
        "mg" => 1000.0,
        "mcg" | "units" => 1.0,
        _ => f64::NAN,
    };
    (amount * to_base) / vol
}

/// `customDripHourlyAmount(doseUnit, dose, weight)`: mcg/hr, or units/hr.
pub fn custom_drip_hourly_amount(dose_unit: &str, dose: f64, weight: f64) -> f64 {
    let to_base = if dose_unit.starts_with("mg/") {
        1000.0
    } else {
        1.0
    };
    let per_kg = if dose_unit.contains("/kg/") {
        weight
    } else {
        1.0
    };
    let per_min = if dose_unit.ends_with("/min") {
        60.0
    } else {
        1.0
    };
    dose * to_base * per_kg * per_min
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::drug;

    fn mixture(key: &str, vol: &str, idx: usize) -> Conc {
        Conc::from(&drug(key).unwrap().volume(vol).unwrap().mixtures[idx])
    }

    // Reference cases from the spike review, checked by hand against the standard formula
    // rate = dose x weight x 60 / concentration.
    #[test]
    fn dopamine_reference_cases() {
        let d = drug("dopamine").unwrap();
        let m = HeparinMode::UnitsPerHr;
        // 5 x 70 x 60 / 800 = 26.25
        assert_eq!(
            fmt(
                dose_to_rate(d, m, 5.0, 70.0, &mixture("dopamine", "250cc", 0))
                    .unwrap()
                    .rate
            ),
            "26.25"
        );
        // 5 x 70 x 60 / 1600 = 13.125, shown as 13.13
        assert_eq!(
            fmt(
                dose_to_rate(d, m, 5.0, 70.0, &mixture("dopamine", "250cc", 1))
                    .unwrap()
                    .rate
            ),
            "13.13"
        );
        // 5 x 70 x 60 / 2400 = 8.75
        assert_eq!(
            fmt(
                dose_to_rate(d, m, 5.0, 70.0, &mixture("dopamine", "100cc", 2))
                    .unwrap()
                    .rate
            ),
            "8.75"
        );
    }

    #[test]
    fn no_result_without_a_dose_or_a_weight() {
        let d = drug("dopamine").unwrap();
        let c = mixture("dopamine", "250cc", 0);
        assert!(dose_to_rate(d, HeparinMode::UnitsPerHr, 0.0, 70.0, &c).is_none());
        assert!(dose_to_rate(d, HeparinMode::UnitsPerHr, 5.0, f64::NAN, &c).is_none());
    }
}
