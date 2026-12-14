//! The bedside dosing table: the website `openDosingTable`, `generateDosingTableData`, and
//! the content of `exportDosingTableCSV` (`app.js`), ported line by line.
//!
//! - [`table_data`]: the `generateDosingTableData` result for the open drug.
//! - [`dosing_table`]: the table that the modal shows, or None when the website opens no modal.
//! - [`DosingTable::subtitle`], [`DosingTable::lines`]: the modal text.
//! - [`export_rows`]: the CSV export, cell by cell, for the app's spreadsheet file.
//!
//! The text is the app text of the website text: mL for cc, and "-" for the en dash and
//! the em dash.
//!
//! Deliberate differences from the website (Android 0.1 review findings F2, F3, F4):
//! - A table never uses an example value for a blank input. The website uses 70 kg for a
//!   blank weight and example values for the formula tables (250 mg/tab, 125 mg / 5 mL,
//!   1000 mg / 10 mL, 1000 mL, 500 mL, 15 mg/kg, 50 mcg/mL). The app table shows a message
//!   that names the missing inputs, and no rows.
//! - A table whose calculator has no weight field has no weight line.
//! - The electrolyte calculators and Custom Drip have no table. No screen opens one, and
//!   the website electrolyte table lists up to 100 mEq/hr of potassium.
//!
//! Deliberate differences from the website (Android review 2 findings F16, F20):
//! - The Weight-Based Dosing table in the "Total Dose -> Dose/kg" mode uses the calculated
//!   dose per kg (total dose divided by weight). That mode has no dose per kg field, and
//!   the website uses the example 15 mg/kg.
//! - A table with a number that is not finite has no rows and shows a message. The website
//!   shows "Infinity mL/hr".

use crate::calc::{self, Conc, CustomMix};
use crate::js::{self, format_number};
use crate::model::{Drug, Formula};
use crate::panels::standard::needs_weight;
use crate::session::{CalcMode, ConcSelection, HeparinMode, Session, State};
use crate::view::normalize_line;

/// The modal title (index.html).
pub const TITLE: &str = "Bedside Dosing Table & Computation Guide";

/// The heading above the table in the modal.
pub const HEADING: &str = "Complete Bedside Dosing Column Table (Lowest → Highest Dose)";

/// The first line of the export.
pub const EXPORT_TITLE: &str = "Al ICU Calculator - Bedside Dosing Table";

/// One row of the table, with the field names of the website row object.
#[derive(Debug, Clone, PartialEq)]
pub struct TableRow {
    pub dose: f64,
    pub rate: f64,
    pub dose_text: String,
    pub rate_text: String,
    pub macro_text: String,
    pub micro_text: String,
    pub hourly_text: String,
    pub proof: String,
    /// `col1` to `col6`: only the tables with custom headers have them.
    pub cols: Option<[String; 6]>,
}

/// The website `generateDosingTableData` result.
#[derive(Debug, Clone)]
pub struct DosingTable {
    pub drug: &'static Drug,
    pub conc_label: String,
    /// The patient weight that the table shows, or None (the website `null`).
    pub weight: Option<f64>,
    /// `doseUnit`: only the drip tables have it.
    pub dose_unit: Option<String>,
    pub custom_headers: Option<[String; 6]>,
    /// The input that the calculator needs before the table can show rows.
    pub message: Option<String>,
    pub rows: Vec<TableRow>,
}

/// `formatNumber(n, decimals)` in app text.
fn num(n: f64, decimals: usize) -> String {
    format_number(n, decimals).replace('\u{2014}', "-")
}

fn n2(n: f64) -> String {
    num(n, 2)
}

/// `${x}` of a JS number.
fn s(x: f64) -> String {
    js::to_string(x)
}

/// `a || b || c` of JS numbers.
fn or(a: f64, b: Option<f64>, c: f64) -> f64 {
    if js::truthy(a) {
        a
    } else if calc::truthy(b) {
        calc::val(b)
    } else {
        c
    }
}

/// `basicUnitValue(selectId, key)`: the select on screen, else the last choice, else mg.
fn basic_unit(session: &Session, select_id: &str, saved: &str) -> String {
    match session.field(select_id) {
        Some(v) if !v.is_empty() => v.to_string(),
        _ if !saved.is_empty() => saved.to_string(),
        _ => "mg".to_string(),
    }
}

/// `normalizeToBaseMg(val, unit)`.
fn to_base_mg(val: f64, unit: &str) -> f64 {
    if val.is_nan() {
        return 0.0;
    }
    match unit.to_lowercase().as_str() {
        "mcg" => val / 1000.0,
        "g" => val * 1000.0,
        _ => val,
    }
}

/// `convertMassUnit(val, fromUnit, toUnit)`.
fn convert_mass(val: f64, from: &str, to: &str) -> f64 {
    to_base_mg(val, from) / to_base_mg(1.0, to)
}

fn headers(h: [&str; 6]) -> Option<[String; 6]> {
    Some(h.map(str::to_string))
}

/// A row whose six columns are its formatted fields.
fn column_row(dose: f64, rate: f64, cols: [String; 6]) -> TableRow {
    TableRow {
        dose,
        rate,
        dose_text: cols[0].clone(),
        rate_text: cols[1].clone(),
        macro_text: cols[2].clone(),
        micro_text: cols[3].clone(),
        hourly_text: cols[4].clone(),
        proof: cols[5].clone(),
        cols: Some(cols),
    }
}

impl DosingTable {
    fn new(drug: &'static Drug, conc_label: impl Into<String>, weight: Option<f64>) -> DosingTable {
        DosingTable {
            drug,
            conc_label: conc_label.into(),
            weight,
            dose_unit: None,
            custom_headers: None,
            message: None,
            rows: Vec::new(),
        }
    }

    fn with_message(drug: &'static Drug, conc_label: &str, message: String) -> DosingTable {
        DosingTable {
            message: Some(message),
            ..DosingTable::new(drug, conc_label, None)
        }
    }

    /// `data.weight ? data.weight + ' kg' : otherwise`.
    fn weight_text(&self, otherwise: &str) -> String {
        match self.weight {
            Some(w) if js::truthy(w) => format!("{} kg", s(w)),
            _ => otherwise.to_string(),
        }
    }

    fn medication(&self) -> String {
        format!("{} ({})", self.drug.name, self.drug.generic)
    }

    /// `data.doseUnit || drug.doseUnit`.
    fn table_dose_unit(&self) -> &str {
        match &self.dose_unit {
            Some(u) if !u.is_empty() => u,
            _ => self.drug.dose_unit,
        }
    }

    /// The modal subtitle. A table without a weight has no weight part.
    pub fn subtitle(&self) -> String {
        if self.message.is_some() {
            return self.medication();
        }
        match self.weight {
            Some(_) => format!(
                "{} - {} | Weight: {}",
                self.medication(),
                self.conc_label,
                self.weight_text("Standard")
            ),
            None => format!("{} - {}", self.medication(), self.conc_label),
        }
    }

    /// The information boxes above the table: label and value.
    pub fn info(&self) -> Vec<(&'static str, String)> {
        let range = match self.drug.dose_range {
            Some(r) => format!("{} - {} {}", s(r.min), s(r.max), self.drug.dose_unit),
            None => "Full Range".to_string(),
        };
        let mut info = vec![
            ("Medication", self.medication()),
            ("Concentration", self.conc_label.clone()),
        ];
        if self.weight.is_some() {
            info.push(("Patient Weight", self.weight_text("N/A")));
        }
        info.push(("Dose Range", range));
        info
    }

    /// The column headers of the modal table.
    pub fn headers(&self) -> Vec<String> {
        match &self.custom_headers {
            Some(h) => h.to_vec(),
            None => vec![
                format!("Column 1: Dose ({})", self.table_dose_unit()),
                "Column 2: Flow Rate (mL/hr)".to_string(),
                "Column 3: Macro Drip (15 gtts/min)".to_string(),
                "Column 4: Micro Drip (60 gtts/min)".to_string(),
                "Column 5: Hourly Infused Drug".to_string(),
                "Column 6: Computation Formula Proof".to_string(),
            ],
        }
    }

    /// The cells of the modal table, row by row.
    pub fn cells(&self) -> Vec<[String; 6]> {
        self.rows
            .iter()
            .map(|r| {
                let drip = |t: &str| {
                    if t.contains(' ') || t == "N/A" {
                        t.to_string()
                    } else {
                        format!("{} gtts/min", t)
                    }
                };
                let rate = if r.rate_text.contains(' ') {
                    r.rate_text.clone()
                } else {
                    format!("{} mL/hr", r.rate_text)
                };
                [
                    col(r, 0, || r.dose_text.clone()),
                    col(r, 1, || rate.clone()),
                    col(r, 2, || drip(&r.macro_text)),
                    col(r, 3, || drip(&r.micro_text)),
                    col(r, 4, || r.hourly_text.clone()),
                    col(r, 5, || r.proof.clone()),
                ]
            })
            .collect()
    }

    /// The text lines of the modal body, in reading order, normalized as the parity tests
    /// compare them: symbols removed, white space collapsed, lines without a letter or a
    /// digit left out.
    pub fn lines(&self) -> Vec<String> {
        let mut out = Vec::new();
        if let Some(m) = &self.message {
            out.push(m.clone());
        } else {
            for (label, value) in self.info() {
                out.push(label.to_string());
                out.push(value);
            }
            out.push(HEADING.to_string());
            out.extend(self.headers());
            for row in self.cells() {
                out.extend(row);
            }
        }
        out.iter()
            .map(|l| normalize_line(l))
            .filter(|l| l.chars().any(char::is_alphanumeric))
            .collect()
    }
}

/// `r.colN || fallback`.
fn col(r: &TableRow, i: usize, fallback: impl Fn() -> String) -> String {
    match &r.cols {
        Some(c) if !c[i].is_empty() => c[i].clone(),
        _ => fallback(),
    }
}

/// The table of the open drug (Dopamine when no drug is open, as the website does), or
/// None when the website opens no modal: a drip table without rows and without a message.
pub fn dosing_table(session: &Session) -> Option<DosingTable> {
    let table = table_data(session);
    if table.message.is_some() || !table.rows.is_empty() {
        Some(table)
    } else {
        None
    }
}

/// The export rows, cell by cell, as `exportDosingTableCSV` writes them: the title, the
/// medication, the concentration, the weight (only for a table with a weight), an empty
/// row, the headers, then one row per dose. The proof column uses "*" and "/" for "×" and
/// "÷". A table without rows has no export.
pub fn export_rows(table: &DosingTable) -> Vec<Vec<String>> {
    if table.rows.is_empty() {
        return Vec::new();
    }
    let mut out = vec![
        vec![EXPORT_TITLE.to_string()],
        vec![format!("Medication: {}", table.medication())],
        vec![format!("Concentration: {}", table.conc_label)],
    ];
    if table.weight.is_some() {
        out.push(vec![format!(
            "Patient Weight: {}",
            table.weight_text("Standard")
        )]);
    }
    out.push(Vec::new());
    out.push(match &table.custom_headers {
        Some(h) => h.to_vec(),
        None => vec![
            format!("Dose ({})", table.table_dose_unit()),
            "Flow Rate (mL/hr)".to_string(),
            "Macro Drip (15 gtts/min)".to_string(),
            "Micro Drip (60 gtts/min)".to_string(),
            "Hourly Infused Drug".to_string(),
            "Computation Formula Proof".to_string(),
        ],
    });
    for r in &table.rows {
        out.push(vec![
            col(r, 0, || r.dose_text.clone()),
            col(r, 1, || r.rate_text.clone()),
            col(r, 2, || r.macro_text.clone()),
            col(r, 3, || r.micro_text.clone()),
            col(r, 4, || r.hourly_text.clone()),
            col(r, 5, || r.proof.clone())
                .replace('×', "*")
                .replace('÷', "/"),
        ]);
    }
    out
}

/// `generateDosingTableData(drug)` for the open drug.
pub fn table_data(session: &Session) -> DosingTable {
    let accepted = session.accepted();
    let session = &accepted;
    let drug = session
        .drug
        .or_else(|| crate::model::drug("dopamine"))
        .expect("the drug data has Dopamine");
    let result = match drug.formula {
        Formula::FentanylCalc => fentanyl(session, drug),
        Formula::TabletCalc => tablet(session, drug),
        Formula::LiquidCalc | Formula::InjectionCalc => liquid(session, drug),
        Formula::IvFlowRateCalc => iv_flow_rate(session, drug),
        Formula::DropRateCalc => drop_rate(session, drug),
        Formula::WeightDoseCalc => weight_dose(session, drug),
        Formula::Protocol => Ok(protocol(drug)),
        // No table (Android 0.1 review finding F4): no rows and no message, so no screen opens.
        Formula::ElectrolyteDeficit
        | Formula::ElectrolyteDeficitNa
        | Formula::BicarbDeficit
        | Formula::CustomDrip => Ok(DosingTable::new(drug, "", None)),
        _ => drip(&session.state, drug),
    };
    match result {
        Ok(t) if shows_non_finite(&t) => {
            DosingTable::with_message(drug, "", crate::limits::TABLE_NOT_FINITE_TEXT.to_string())
        }
        Ok(t) => t,
        Err(message) => DosingTable::with_message(drug, "", message),
    }
}

/// `true` when the table text or its export shows a number that is not finite.
fn shows_non_finite(t: &DosingTable) -> bool {
    std::iter::once(t.subtitle())
        .chain(t.lines())
        .chain(export_rows(t).into_iter().flatten())
        .any(|l| crate::limits::shows_non_finite(&l))
}

/// The text of a table message for the missing inputs, for example "Enter the total volume
/// in the calculator first.".
fn missing_text(names: &[&str]) -> String {
    format!("Enter {} in the calculator first.", names.join(" and "))
}

/// The values of the number fields `inputs` (field id and name), each above 0, or the
/// message that names the missing ones. The app never uses an example value for a blank
/// input (Android 0.1 review finding F3).
fn needed<const N: usize>(
    session: &Session,
    inputs: [(&str, &str); N],
) -> Result<[f64; N], String> {
    let values = inputs.map(|(id, _)| session.field_number(id));
    let missing: Vec<&str> = inputs
        .iter()
        .zip(values)
        .filter(|(_, v)| v.is_nan() || *v <= 0.0)
        .map(|((_, name), _)| *name)
        .collect();
    if missing.is_empty() {
        Ok(values)
    } else {
        Err(missing_text(&missing))
    }
}

fn fentanyl(session: &Session, drug: &'static Drug) -> Result<DosingTable, String> {
    let [conc] = needed(session, [("fentanylConc", "the fentanyl concentration")])?;
    let volumes = [
        0.1, 0.2, 0.25, 0.3, 0.5, 0.75, 1.0, 1.5, 2.0, 3.0, 4.0, 5.0, 10.0,
    ];
    let mut t = DosingTable::new(drug, format!("Fentanyl Solution: {} mcg/mL", s(conc)), None);
    t.custom_headers = Some([
        "Column 1: Volume (mL)".to_string(),
        format!("Column 2: Dose @ {} mcg/mL (mcg)", s(conc)),
        "Column 3: Milligram Equivalent (mg)".to_string(),
        "Column 4: Standard 50 mcg/mL (mcg)".to_string(),
        "Column 5: Diluted 4 mcg/mL (mcg)".to_string(),
        "Column 6: Computation Formula Proof".to_string(),
    ]);
    t.rows = volumes
        .iter()
        .map(|&v| {
            let dose_selected = v * conc;
            let dose_mg = dose_selected / 1000.0;
            let dose_std50 = v * 50.0;
            let dose_pedia4 = v * 4.0;
            let proof = format!(
                "{} mL × {} mcg/mL = {} mcg",
                s(v),
                s(conc),
                n2(dose_selected)
            );
            TableRow {
                dose: v,
                rate: dose_selected,
                dose_text: format!("{} mL", s(v)),
                rate_text: format!("{} mcg", n2(dose_selected)),
                macro_text: format!("{} mg", num(dose_mg, 4)),
                micro_text: format!("{} mcg (50 mcg/mL)", n2(dose_std50)),
                hourly_text: format!("{} mcg (4 mcg/mL)", n2(dose_pedia4)),
                proof: proof.clone(),
                cols: Some([
                    format!("{} mL", s(v)),
                    format!("{} mcg", n2(dose_selected)),
                    format!("{} mg", num(dose_mg, 4)),
                    format!("{} mcg", n2(dose_std50)),
                    format!("{} mcg", n2(dose_pedia4)),
                    proof,
                ]),
            }
        })
        .collect();
    Ok(t)
}

/// app.js generateDosingTableData, tabletCalc: the tablet strength unit comes from the unit
/// selector, and the dose is divided by the strength in mg, as the tablet calculator does.
fn tablet(session: &Session, drug: &'static Drug) -> Result<DosingTable, String> {
    let [avail] = needed(
        session,
        [("basicAvailableDose", "the available dose per tablet")],
    )?;
    let avail_unit = basic_unit(
        session,
        "basicAvailableUnit",
        &session.state.basic_units.available,
    );
    let avail_mg = convert_mass(avail, &avail_unit, "mg");
    let doses = [
        62.5, 125.0, 250.0, 375.0, 500.0, 625.0, 750.0, 875.0, 1000.0, 1250.0, 1500.0, 2000.0,
    ];
    let mut t = DosingTable::new(
        drug,
        format!("Tablet Strength: {} {}/tab", s(avail), avail_unit),
        None,
    );
    t.custom_headers = headers([
        "Column 1: Prescribed Dose (mg)",
        "Column 2: Required Tablets",
        "Column 3: Half-Tab Units",
        "Column 4: Tablet Strength",
        "Column 5: Order Note",
        "Column 6: Computation Formula Proof",
    ]);
    // app.js: String(parseFloat(availMg.toPrecision(12))) removes the float noise of the
    // unit conversion from the strength text.
    let avail_mg_text = js::to_string_12_significant(avail_mg);
    t.rows = doses
        .iter()
        .map(|&d| {
            let tabs = d / avail_mg;
            let whole = tabs.floor();
            let frac = tabs % 1.0;
            let frac_text = if frac == 0.0 {
                format!("{} tab(s)", s(whole))
            } else {
                let lead = if whole > 0.0 {
                    format!("{} tab + ", s(whole))
                } else {
                    String::new()
                };
                format!("{}{} tab", lead, n2(frac))
            };
            column_row(
                d,
                tabs,
                [
                    format!("{} mg", s(d)),
                    format!("{} Tabs", n2(tabs)),
                    format!("{} half-tabs", num(tabs * 2.0, 0)),
                    format!("{} mg/tab", avail_mg_text),
                    frac_text,
                    format!("{} mg ÷ {} mg/tab = {} Tabs", s(d), avail_mg_text, n2(tabs)),
                ],
            )
        })
        .collect();
    Ok(t)
}

fn liquid(session: &Session, drug: &'static Drug) -> Result<DosingTable, String> {
    let is_liquid = drug.formula == Formula::LiquidCalc;
    let [avail, avail_vol] = needed(
        session,
        [
            ("basicAvailableDose", "the available dose"),
            ("basicAvailVol", "the available volume"),
        ],
    )?;
    let units = &session.state.basic_units;
    let pres_unit = basic_unit(session, "basicPrescribedUnit", &units.prescribed);
    let avail_unit = basic_unit(session, "basicAvailableUnit", &units.available);
    let avail_in_pres = convert_mass(avail, &avail_unit, &pres_unit);
    let conc = avail_in_pres / avail_vol;
    let stock_text = if pres_unit == avail_unit {
        format!("{} {}", s(avail), avail_unit)
    } else {
        format!(
            "{} {} ({} {})",
            s(avail),
            avail_unit,
            num(avail_in_pres, 4),
            pres_unit
        )
    };
    let base: &[f64] = if is_liquid {
        &[
            50.0, 100.0, 125.0, 150.0, 200.0, 250.0, 300.0, 375.0, 500.0, 750.0, 1000.0,
        ]
    } else {
        &[
            100.0, 200.0, 250.0, 400.0, 500.0, 750.0, 1000.0, 1250.0, 1500.0, 2000.0,
        ]
    };
    let doses: Vec<f64> = if pres_unit == "g" {
        base.iter().map(|d| d / 1000.0).collect()
    } else {
        base.to_vec()
    };
    let conc_label = if is_liquid {
        format!(
            "Stock: {} / {} mL ({} {}/mL)",
            stock_text,
            s(avail_vol),
            num(conc, 4),
            pres_unit
        )
    } else {
        format!(
            "Vial: {} in {} mL ({} {}/mL)",
            stock_text,
            s(avail_vol),
            num(conc, 4),
            pres_unit
        )
    };
    let mut t = DosingTable::new(drug, conc_label, None);
    t.custom_headers = Some(if is_liquid {
        [
            format!("Column 1: Prescribed Dose ({})", pres_unit),
            "Column 2: Required Volume (mL)".to_string(),
            "Column 3: Teaspoons (5 mL)".to_string(),
            "Column 4: Tablespoons (15 mL)".to_string(),
            "Column 5: Stock Concentration".to_string(),
            "Column 6: Computation Formula Proof".to_string(),
        ]
    } else {
        [
            format!("Column 1: Prescribed Dose ({})", pres_unit),
            "Column 2: Injectable Volume (mL)".to_string(),
            format!("Column 3: Solution Conc ({}/mL)", pres_unit),
            "Column 4: Reconstituted Vial".to_string(),
            "Column 5: Target Dose".to_string(),
            "Column 6: Computation Formula Proof".to_string(),
        ]
    });
    t.rows = doses
        .iter()
        .map(|&d| {
            let vol_req = (d / avail_in_pres) * avail_vol;
            let proof = format!(
                "({} {} ÷ {} {}) × {} mL = {} mL",
                s(d),
                pres_unit,
                num(avail_in_pres, 4),
                pres_unit,
                s(avail_vol),
                n2(vol_req)
            );
            let cols = if is_liquid {
                [
                    format!("{} {}", s(d), pres_unit),
                    format!("{} mL", n2(vol_req)),
                    format!("{} tsp", num(vol_req / 5.0, 1)),
                    format!("{} tbsp", num(vol_req / 15.0, 1)),
                    format!("{} {}/mL", num(conc, 4), pres_unit),
                    proof,
                ]
            } else {
                [
                    format!("{} {}", s(d), pres_unit),
                    format!("{} mL", n2(vol_req)),
                    format!("{} {}/mL", num(conc, 4), pres_unit),
                    format!("Vial {} {}/{} mL", s(avail), avail_unit, s(avail_vol)),
                    format!("{} {} Dose", s(d), pres_unit),
                    proof,
                ]
            };
            column_row(d, vol_req, cols)
        })
        .collect();
    Ok(t)
}

const HOURS: [f64; 13] = [
    0.5, 1.0, 1.5, 2.0, 3.0, 4.0, 5.0, 6.0, 8.0, 10.0, 12.0, 16.0, 24.0,
];

fn iv_flow_rate(session: &Session, drug: &'static Drug) -> Result<DosingTable, String> {
    let [vol] = needed(session, [("basicTotalVol", "the total volume")])?;
    let mut t = DosingTable::new(drug, format!("Total Infusion: {} mL", s(vol)), None);
    t.custom_headers = headers([
        "Column 1: Infusion Duration",
        "Column 2: Pump Flow Rate (mL/hr)",
        "Column 3: Macro Drip (15 gtt/min)",
        "Column 4: Micro Drip (60 gtt/min)",
        "Column 5: Total Infusion Volume",
        "Column 6: Computation Formula Proof",
    ]);
    t.rows = HOURS
        .iter()
        .map(|&h| {
            let rate = vol / h;
            let macro15 = (rate * 15.0) / 60.0;
            let micro60 = rate;
            column_row(
                h,
                rate,
                [
                    format!("{} {}", s(h), if h == 1.0 { "hour" } else { "hours" }),
                    format!("{} mL/hr", n2(rate)),
                    format!("{} gtts/min", num(macro15, 1)),
                    format!("{} gtts/min", num(micro60, 1)),
                    format!("{} mL Total", s(vol)),
                    format!("{} mL ÷ {} hrs = {} mL/hr", s(vol), s(h), n2(rate)),
                ],
            )
        })
        .collect();
    Ok(t)
}

fn drop_rate(session: &Session, drug: &'static Drug) -> Result<DosingTable, String> {
    let [vol, drop_factor] = needed(
        session,
        [
            ("basicTotalVol", "the total volume"),
            ("basicDropFactor", "the drop factor"),
        ],
    )?;
    let label = format!(
        "Volume: {} mL | Drop Factor: {} gtt/mL",
        s(vol),
        s(drop_factor)
    );
    let mut t = DosingTable::new(drug, label, None);
    t.custom_headers = headers([
        "Column 1: Infusion Duration",
        "Column 2: Pump Rate (mL/hr)",
        "Column 3: Drop Rate (gtt/min)",
        "Column 4: Tubing Drop Factor",
        "Column 5: Total Infusion Volume",
        "Column 6: Computation Formula Proof",
    ]);
    t.rows = HOURS
        .iter()
        .map(|&h| {
            let mins = h * 60.0;
            let gtt_min = (vol * drop_factor) / mins;
            let rate = vol / h;
            column_row(
                h,
                rate,
                [
                    format!("{} hrs ({} min)", s(h), s(mins)),
                    format!("{} mL/hr", n2(rate)),
                    format!("{} gtts/min", num(gtt_min, 1)),
                    format!("{} gtt/mL", s(drop_factor)),
                    format!("{} mL Total", s(vol)),
                    format!(
                        "({} mL × {}) ÷ {} min = {} gtt/min",
                        s(vol),
                        s(drop_factor),
                        s(mins),
                        num(gtt_min, 1)
                    ),
                ],
            )
        })
        .collect();
    Ok(t)
}

fn weight_dose(session: &Session, drug: &'static Drug) -> Result<DosingTable, String> {
    let units = &session.state.basic_units;
    // "Dose/kg -> Total Dose" has the dose per kg field. "Total Dose -> Dose/kg" has the total
    // given dose and the weight, so the table uses the calculated dose per kg, total / weight
    // (Android review 2 finding F16). The rows use the exact value, and the text shows it
    // with up to 4 decimals, so that the proof line agrees with the row total. The page
    // shows the same value with 2 decimals.
    let (dose_per_kg, dose_text, unit) = if session.state.calc_mode == CalcMode::DoseToRate {
        let [dose_per_kg] = needed(session, [("basicDosePerKg", "the dose per kilogram")])?;
        let unit = basic_unit(session, "basicDosePerKgUnit", &units.dose_per_kg);
        (dose_per_kg, s(dose_per_kg), unit)
    } else {
        let [total, weight] = needed(
            session,
            [
                ("basicTotalGivenDose", "the total given dose"),
                ("basicWeight", "the patient weight"),
            ],
        )?;
        let unit = basic_unit(session, "basicTotalGivenUnit", &units.total_given);
        let dose_per_kg = total / weight;
        (dose_per_kg, num(dose_per_kg, 4), unit)
    };
    let alt_unit = if unit == "mg" { "g" } else { "mg" };
    let weights = [
        5.0, 10.0, 15.0, 20.0, 25.0, 30.0, 40.0, 50.0, 60.0, 70.0, 80.0, 90.0, 100.0, 110.0, 120.0,
    ];
    let mut t = DosingTable::new(drug, format!("Prescribed: {} {}/kg", dose_text, unit), None);
    t.custom_headers = Some([
        "Column 1: Patient Weight (kg)".to_string(),
        format!("Column 2: Total Required Dose ({})", unit),
        format!(
            "Column 3: {} Equivalent ({})",
            if alt_unit == "g" { "Gram" } else { "Milligram" },
            alt_unit
        ),
        "Column 4: Dose/kg Specification".to_string(),
        "Column 5: Regimen Note".to_string(),
        "Column 6: Computation Formula Proof".to_string(),
    ]);
    t.rows = weights
        .iter()
        .map(|&w| {
            let tot = dose_per_kg * w;
            let tot_alt = convert_mass(tot, &unit, alt_unit);
            column_row(
                w,
                tot,
                [
                    format!("{} kg", s(w)),
                    format!("{} {}", n2(tot), unit),
                    format!("{} {}", num(tot_alt, 3), alt_unit),
                    format!("{} {}/kg", dose_text, unit),
                    format!("Single: {} {}", n2(tot), unit),
                    format!(
                        "{} {}/kg × {} kg = {} {}",
                        dose_text,
                        unit,
                        s(w),
                        n2(tot),
                        unit
                    ),
                ],
            )
        })
        .collect();
    Ok(t)
}

fn protocol(drug: &'static Drug) -> DosingTable {
    let mut t = DosingTable::new(drug, "Protocol Guidelines", None);
    t.rows = drug
        .protocols
        .iter()
        .enumerate()
        .map(|(i, p)| TableRow {
            dose: (i + 1) as f64,
            rate: or(js::parse_float(p.dose), None, 100.0),
            dose_text: p.name.to_string(),
            rate_text: p.dose.to_string(),
            macro_text: "N/A".to_string(),
            micro_text: "N/A".to_string(),
            hourly_text: format!("Diluent: {}", p.diluent),
            proof: format!("Duration: {}", p.duration),
            cols: None,
        })
        .collect();
    t
}

/// The drip table of the standard calculators.
// `!(x > 0.0)` is true for NaN, as `!(x > 0)` in app.js: an empty field is NaN.
#[allow(clippy::neg_cmp_op_on_partial_ord)]
fn drip(state: &State, drug: &'static Drug) -> Result<DosingTable, String> {
    let mut conc: Option<Conc> = None;
    if state.selected_volume == "custom" || state.selected_conc == ConcSelection::Custom {
        match calc::resolve_custom_mix(
            drug,
            &state.selected_volume,
            &state.preset_custom_vol,
            &state.preset_custom_amt,
        ) {
            CustomMix::Conc(c) => conc = Some(c),
            CustomMix::Missing(m) => {
                let message = calc::custom_mix_missing_text(&m, "in the calculator first");
                return Ok(DosingTable::with_message(drug, "Custom Mix", message));
            }
        }
    }

    // The rates of a weight-based drug depend on the weight, so the table uses only a typed
    // weight. The website asks for it only in heparin units/kg/hr and uses 70 kg for the
    // other drugs (Android 0.1 review finding F2). A drug without a weight field has no table weight.
    let heparin_weight_mode =
        drug.formula == Formula::Heparin && state.heparin_mode == HeparinMode::UnitsPerKgPerHr;
    let table_weight = if needs_weight(drug, state) {
        let typed_weight = js::parse_float(&state.weight);
        if !(typed_weight > 0.0) {
            return Err(missing_text(&["the patient weight"]));
        }
        Some(typed_weight)
    } else {
        None
    };
    // The formulas of a drug without a weight field do not read the weight.
    let weight = table_weight.unwrap_or(f64::NAN);

    if conc.is_none() && !drug.volumes.is_empty() {
        let concs = drug
            .volume(&state.selected_volume)
            .or(drug.volumes.first())
            .map(|v| v.mixtures)
            .unwrap_or(&[]);
        let idx = match state.selected_conc {
            ConcSelection::Index(i) if i < concs.len() => i,
            _ => 0,
        };
        conc = concs.get(idx).map(Conc::from);
    }
    let conc = conc.unwrap_or_else(|| Conc {
        label: "Standard Mix".into(),
        mcg_per_ml: Some(1000.0),
        mg_per_ml: Some(1.0),
        total_vol: Some(250.0),
        note: Some("Standard Concentration".into()),
        ..Conc::default()
    });

    // The divisor of the rate formula: units/mL for the units drugs, mcg/mL for the others.
    let units = calc::is_units_formula(drug);
    let conc_val = if units {
        calc::val(conc.units_per_ml)
    } else if calc::truthy(conc.mcg_per_ml) {
        calc::val(conc.mcg_per_ml)
    } else if calc::truthy(conc.mg_per_ml) {
        calc::val(conc.mg_per_ml) * 1000.0
    } else {
        1000.0
    };
    let conc_label = match conc.note.as_deref() {
        Some(n) if !n.is_empty() => n.to_string(),
        _ => {
            let label = if conc.label.is_empty() {
                "Standard"
            } else {
                conc.label.as_str()
            };
            format!(
                "{} ({} {})",
                label,
                n2(conc_val),
                if units { "U/mL" } else { "mcg/mL" }
            )
        }
    };
    let table_dose_unit = if heparin_weight_mode {
        "units/kg/hr"
    } else {
        drug.dose_unit
    };

    let range_min = drug.dose_range.map(|r| r.min);
    let range_max = drug.dose_range.map(|r| r.max);
    let (min_dose, max_dose) = match drug.formula {
        Formula::DosePerHour => (
            or(calc::val(range_min), None, 1.0),
            or(calc::val(range_max), None, 50.0),
        ),
        Formula::Heparin => (
            or(calc::val(range_min), None, 10.0),
            or(calc::val(range_max), None, 25.0),
        ),
        _ => (
            or(calc::val(range_min), None, 0.01),
            or(calc::val(range_max), None, 3.0),
        ),
    };
    let doses = dose_list(drug, heparin_weight_mode, min_dose, max_dose, weight);

    let mut t = DosingTable::new(drug, conc_label, table_weight);
    t.dose_unit = Some(table_dose_unit.to_string());
    for d in doses {
        let Some(result) = calc::dose_to_rate(drug, state.heparin_mode, d, weight, &conc) else {
            continue;
        };
        let rate = result.rate;
        let macro_gtts = (rate * 15.0) / 60.0;
        let micro_gtts = rate;
        let (hourly, proof) = match drug.formula {
            Formula::WeightPerMin => {
                let n = d * weight * 60.0;
                (
                    format!("{} mcg/hr ({} mg/hr)", n2(n), n2(n / 1000.0)),
                    format!(
                        "({} × {} × 60) ÷ {} = {} mL/hr",
                        s(d),
                        s(weight),
                        n2(conc_val),
                        n2(rate)
                    ),
                )
            }
            Formula::WeightPerHour => {
                let n = d * weight;
                (
                    format!("{} mcg/hr", n2(n)),
                    format!(
                        "({} × {}) ÷ {} = {} mL/hr",
                        s(d),
                        s(weight),
                        n2(conc_val),
                        n2(rate)
                    ),
                )
            }
            Formula::DosePerHour | Formula::DosePerMin => {
                let mg_per_ml = if calc::truthy(conc.mg_per_ml) {
                    calc::val(conc.mg_per_ml)
                } else {
                    conc_val / 1000.0
                };
                let is_min = drug.formula == Formula::DosePerMin;
                let hourly_mg = if is_min { d * 60.0 } else { d };
                let proof = if is_min {
                    format!(
                        "({} × 60) ÷ {} = {} mL/hr",
                        s(d),
                        num(mg_per_ml, 3),
                        n2(rate)
                    )
                } else {
                    format!("{} ÷ {} = {} mL/hr", s(d), num(mg_per_ml, 3), n2(rate))
                };
                (format!("{} mg/hr", n2(hourly_mg)), proof)
            }
            Formula::Heparin => {
                let hourly_units = if heparin_weight_mode { d * weight } else { d };
                let proof = if heparin_weight_mode {
                    format!(
                        "({} × {}) ÷ {} = {} mL/hr",
                        s(d),
                        s(weight),
                        n2(conc_val),
                        n2(rate)
                    )
                } else {
                    format!("{} ÷ {} = {} mL/hr", s(d), n2(conc_val), n2(rate))
                };
                (format!("{} Units/hr", n2(hourly_units)), proof)
            }
            Formula::UnitsPerMin => (
                format!("{} units/hr", n2(d * 60.0)),
                format!(
                    "({} × 60) ÷ {} = {} mL/hr",
                    s(d),
                    num(conc_val, 3),
                    n2(rate)
                ),
            ),
            _ => (String::new(), String::new()),
        };
        t.rows.push(TableRow {
            dose: d,
            rate,
            dose_text: format!("{} {}", s(d), table_dose_unit),
            rate_text: n2(rate),
            macro_text: n2(macro_gtts),
            micro_text: n2(micro_gtts),
            hourly_text: hourly,
            proof,
            cols: None,
        });
    }
    Ok(t)
}

/// The most rows of a heparin units/kg/hr table.
const HEPARIN_MAX_ROWS: usize = 30;

/// The doses of a drip table, lowest to highest.
fn dose_list(
    drug: &Drug,
    heparin_weight_mode: bool,
    min_dose: f64,
    max_dose: f64,
    weight: f64,
) -> Vec<f64> {
    let mut doses = Vec::new();
    let is_integer = |x: f64| x.is_finite() && x.fract() == 0.0;
    if heparin_weight_mode {
        // units/kg/hr doses whose hourly dose (dose x weight) stays inside the units/hr range.
        // The step is the smallest round step that keeps the table at 30 rows or fewer. A very
        // low weight needs more rows than the largest step gives: the table stops at 30 rows.
        let lo = min_dose / weight;
        let hi = max_dose / weight;
        let steps = [
            0.01, 0.02, 0.05, 0.1, 0.2, 0.5, 1.0, 2.0, 5.0, 10.0, 20.0, 50.0, 100.0, 200.0, 500.0,
        ];
        let count = |s: f64| (hi / s + 1e-9).floor() - (lo / s - 1e-9).ceil() + 1.0;
        let step = steps
            .iter()
            .copied()
            .find(|&s| count(s) <= 30.0)
            .unwrap_or(steps[steps.len() - 1]);
        let mut k = (lo / step - 1e-9).ceil();
        while k <= (hi / step + 1e-9).floor() && doses.len() < HEPARIN_MAX_ROWS {
            doses.push(js::round(k * step * 100.0) / 100.0);
            k += 1.0;
        }
    } else if min_dose >= 1.0 && max_dose <= 50.0 && is_integer(min_dose) && is_integer(max_dose) {
        let mut d = min_dose;
        while d <= max_dose {
            doses.push(d);
            d += 1.0;
        }
    } else if drug.formula == Formula::UnitsPerMin {
        for p in [0.01, 0.02, 0.03, 0.04, 0.06] {
            if p >= min_dose && p <= max_dose {
                doses.push(p);
            }
        }
    } else if max_dose <= 3.0 {
        let presets = [
            0.01, 0.05, 0.1, 0.15, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 1.0, 1.25, 1.5, 1.75,
            2.0, 2.25, 2.5, 2.75, 3.0,
        ];
        for p in presets {
            if p >= min_dose && p <= max_dose {
                doses.push(p);
            }
        }
    } else {
        // 15 linear steps, rounded to 0.1.
        let step_size = (max_dose - min_dose) / 14.0;
        for i in 0..15 {
            let d = min_dose + (i as f64 * step_size);
            doses.push(js::round(d * 10.0) / 10.0);
        }
    }
    doses
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heparin_units_per_kg_table_has_30_rows_or_fewer() {
        // The website rule: "the smallest round step that keeps the table at 30 rows or
        // fewer". At 0.01 kg no step keeps it there, and the website table has 401 rows.
        for weight in ["0.01", "1e-7", "70"] {
            let mut s = Session::new();
            assert!(s.open("heparin"));
            assert!(s.act("setHeparinMode", "unitsPerKgPerHr"));
            assert!(s.set_field("calcWeight", weight));
            let rows = table_data(&s).rows.len();
            assert!(
                (1..=HEPARIN_MAX_ROWS).contains(&rows),
                "{weight} kg: {rows} rows"
            );
        }
    }
}
