//! The Quick Reference panel: the website `renderQuickRef` and `attachConverterListeners`.
//!
//! The panel holds the basic formula table, reference tables, four two-way unit
//! converters, a MAP calculator, and the pediatric normal systolic BP. Each input keeps
//! its value as a browser number input does: text that is not a finite number gives "".

use crate::js;
use crate::panels::number_field;
use crate::view::{Action, Block, Choice, Tone};

/// The ids of the inputs, as on the website.
pub const FIELD_IDS: [&str; 11] = [
    "convKg",
    "convLb",
    "convC",
    "convF",
    "convMgdl",
    "convMmol",
    "convMmhg",
    "convCmh2o",
    "mapSys",
    "mapDia",
    "pediaAge",
];

/// The text of a result before the inputs give a number (the website shows an em dash, U+2014, then " mmHg").
const NO_RESULT: &str = "- mmHg";

/// The inputs and results of the Quick Reference panel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuickRef {
    values: [String; 11],
    map_result: String,
    pedia_bp_result: String,
}

impl Default for QuickRef {
    fn default() -> Self {
        QuickRef::new()
    }
}

/// `true` when a browser number input keeps `text`: a valid number that is finite.
/// A browser empties "1e400", "Infinity", and "NaN".
fn keeps(text: &str) -> bool {
    js::is_filled(text) && js::parse_input(text).is_finite()
}

/// The value that a browser number input keeps when a listener sets `text`.
fn input_value(text: String) -> String {
    if keeps(&text) {
        text
    } else {
        String::new()
    }
}

/// `${formatNumber(n, 0)} mmHg`, with the app dash "-" for the website em dash (U+2014) of NaN.
fn mmhg(n: f64) -> String {
    format!("{} mmHg", js::format_number(n, 0).replace('\u{2014}', "-"))
}

/// The six basic formulas of the first table: name, equation, and calculator key.
const FORMULAS: [(&str, &str, &str); 6] = [
    (
        "1. Tablet Calculation",
        "Prescribed \u{00F7} Available",
        "tabletCalc",
    ),
    (
        "2. Liquid Calculation",
        "(Prescribed \u{00F7} Available) \u{00D7} Vol",
        "liquidCalc",
    ),
    (
        "3. Injection Calculation",
        "(Prescribed \u{00F7} Available) \u{00D7} Diluent Vol",
        "injectionCalc",
    ),
    (
        "4. IV Flow Rate",
        "Total Volume (mL) \u{00F7} Time (hours)",
        "ivFlowRate",
    ),
    (
        "5. Drops Per Minute",
        "(Volume \u{00D7} Drop Factor) \u{00F7} Time (min)",
        "dropRate",
    ),
    (
        "6. Weight-Based Dosing",
        "Dose/kg \u{00D7} Patient Weight (kg)",
        "weightDoseBasic",
    ),
];

fn rows(cells: &[&[&str]]) -> Vec<Vec<String>> {
    cells
        .iter()
        .map(|r| r.iter().map(|c| c.to_string()).collect())
        .collect()
}

fn table(title: &str, headers: &[&str], cells: &[&[&str]]) -> Vec<Block> {
    vec![
        Block::title(title),
        Block::Table {
            title: None,
            headers: headers.iter().map(|h| h.to_string()).collect(),
            rows: rows(cells),
        },
    ]
}

fn note(text: &str) -> Block {
    Block::Text {
        text: text.to_string(),
        tone: Tone::Neutral,
    }
}

impl QuickRef {
    pub fn new() -> QuickRef {
        QuickRef {
            values: Default::default(),
            map_result: NO_RESULT.to_string(),
            pedia_bp_result: NO_RESULT.to_string(),
        }
    }

    fn index(id: &str) -> Option<usize> {
        FIELD_IDS.iter().position(|f| *f == id)
    }

    /// The value of the input `id`, or None when the panel has no such input.
    pub fn value(&self, id: &str) -> Option<&str> {
        QuickRef::index(id).map(|i| self.values[i].as_str())
    }

    fn number(&self, id: &str) -> f64 {
        js::parse_float(self.value(id).unwrap_or(""))
    }

    fn put(&mut self, id: &str, text: String) {
        if let Some(i) = QuickRef::index(id) {
            self.values[i] = input_value(text);
        }
    }

    /// The MAP result text, for example "93 mmHg".
    pub fn map_result(&self) -> &str {
        &self.map_result
    }

    /// The pediatric normal systolic BP result text, for example "90 mmHg".
    pub fn pedia_bp_result(&self) -> &str {
        &self.pedia_bp_result
    }

    /// The user types `text` into the input `id`. The number input keeps only a valid
    /// number. Then the 'input' listener of that input runs. Returns false when the
    /// panel has no such input.
    pub fn set_field(&mut self, id: &str, text: &str) -> bool {
        let Some(i) = QuickRef::index(id) else {
            return false;
        };
        self.values[i] = if keeps(text) {
            text.trim().to_string()
        } else {
            String::new()
        };
        let v = self.number(id);
        // `isNaN(v) ? '' : formatNumber(...)`
        let conv = |f: f64, decimals: usize| {
            if v.is_nan() {
                String::new()
            } else {
                js::format_number(f, decimals)
            }
        };
        match id {
            "convKg" => self.put("convLb", conv(v * 2.2, 2)),
            "convLb" => self.put("convKg", conv(v / 2.2, 2)),
            "convC" => self.put("convF", conv(v * 9.0 / 5.0 + 32.0, 1)),
            "convF" => self.put("convC", conv((v - 32.0) * 5.0 / 9.0, 1)),
            "convMgdl" => self.put("convMmol", conv(v * 0.0555, 2)),
            "convMmol" => self.put("convMgdl", conv(v / 0.0555, 2)),
            "convMmhg" => self.put("convCmh2o", conv(v * 1.36, 2)),
            "convCmh2o" => self.put("convMmhg", conv(v / 1.36, 2)),
            "mapSys" | "mapDia" => {
                let s = self.number("mapSys");
                let d = self.number("mapDia");
                self.map_result = if s.is_nan() || d.is_nan() {
                    NO_RESULT.to_string()
                } else {
                    mmhg((2.0 * d + s) / 3.0)
                };
            }
            "pediaAge" => {
                self.pedia_bp_result = if v.is_nan() {
                    NO_RESULT.to_string()
                } else {
                    mmhg(v * 2.0 + 70.0)
                };
            }
            _ => {}
        }
        true
    }

    fn field(&self, id: &str, suffix: &str, placeholder: &str, accessible: &str) -> Block {
        number_field(
            id,
            self.value(id).unwrap_or(""),
            None,
            Some(suffix),
            placeholder,
            accessible,
        )
    }

    /// The screen of the Quick Reference panel.
    pub fn page(&self) -> Vec<Block> {
        let mut b = vec![
            Block::title("Drug Calculations Made Easy"),
            note("Core clinical bedside formulas with instant interactive calculators:"),
            Block::Table {
                title: None,
                headers: vec![
                    "Formula".to_string(),
                    "Core Equation".to_string(),
                    "Launch".to_string(),
                ],
                rows: Vec::new(),
            },
            Block::Choices(
                FORMULAS
                    .iter()
                    .map(|(name, eq, key)| Choice {
                        lines: vec![name.to_string(), eq.to_string(), "Open".to_string()],
                        active: false,
                        action: Action::new("openCalculator", *key),
                    })
                    .collect(),
            ),
        ];
        b.extend(table(
            "Volume Conversions",
            &["From", "To"],
            &[
                &["1 gtt", "0.06 mL"],
                &["15 gtts", "1 mL"],
                &["1 tsp", "5 mL"],
                &["1 tbsp", "15 mL"],
                &["1 oz", "30 mL"],
                &["1 cup", "240 mL"],
                &["1 pint", "500 mL"],
                &["1 dr", "0.125 oz"],
                &["1000 mL", "1 quart"],
            ],
        ));
        let converters = [
            (
                "Weight Conversion",
                ("convKg", "kg", "Weight in kg"),
                ("convLb", "lb", "Weight in lb"),
                "1 kg = 2.2 lb",
            ),
            (
                "Temperature Conversion",
                ("convC", "\u{00B0}C", "Temperature in degrees Celsius"),
                ("convF", "\u{00B0}F", "Temperature in degrees Fahrenheit"),
                "\u{00B0}C = (\u{00B0}F \u{2212} 32) \u{00D7} 5/9",
            ),
            (
                "Blood Glucose Conversion",
                ("convMgdl", "mg/dL", "Blood glucose in mg/dL"),
                ("convMmol", "mmol/L", "Blood glucose in mmol/L"),
                "mmol/L = mg/dL \u{00D7} 0.0555",
            ),
            (
                "CVP Conversion",
                ("convMmhg", "mmHg", "CVP in mmHg"),
                ("convCmh2o", "cmH\u{2082}O", "CVP in cmH2O"),
                "Normal CVP: 6-12 cmH\u{2082}O. cmH\u{2082}O = mmHg \u{00D7} 1.36",
            ),
        ];
        for (title, (a, a_unit, a_label), (c, c_unit, c_label), formula) in converters {
            b.push(Block::title(title));
            b.push(self.field(a, a_unit, "0", a_label));
            b.push(self.field(c, c_unit, "0", c_label));
            b.push(note(formula));
        }
        b.push(Block::title("MAP Calculator"));
        b.push(self.field("mapSys", "sys", "Systolic", "Systolic BP in mmHg"));
        b.push(self.field("mapDia", "dia", "Diastolic", "Diastolic BP in mmHg"));
        b.push(Block::Rows {
            title: None,
            rows: vec![(self.map_result.clone(), "MAP".to_string())],
            tone: Tone::Neutral,
        });
        b.push(note(
            "MAP = (2 \u{00D7} Diastolic + Systolic) \u{00F7} 3. Normal: 70-100 mmHg",
        ));
        b.push(Block::title("Pediatric Normal Systolic BP"));
        b.push(self.field("pediaAge", "years", "Age", "Age in years"));
        b.push(Block::Rows {
            title: None,
            rows: vec![(self.pedia_bp_result.clone(), "SBP".to_string())],
            tone: Tone::Neutral,
        });
        b.push(note("Normal SBP = Age \u{00D7} 2 + 70"));
        b.extend(table(
            "Metric System",
            &[],
            &[
                &["1 gram", "1,000 mg"],
                &["1,000 g", "1 kg"],
                &["1 mg", "1,000 mcg"],
                &["0.001 mg", "1 mcg"],
                &["1 Liter", "1,000 mL"],
                &["1 meter", "100 cm = 1,000 mm"],
                &["2.5 cm", "1 inch"],
            ],
        ));
        b.extend(table(
            "Weight / Grain Conversion",
            &["Grams", "mg", "Grains"],
            &[
                &["1 g", "1000 mg", "15 gr"],
                &["0.6 g", "600 mg", "10 gr"],
                &["0.5 g", "500 mg", "7.5 gr"],
                &["0.3 g", "300 mg", "5 gr"],
                &["0.06 g", "60 mg", "1 gr"],
            ],
        ));
        // The PCWP row has one cell that spans two columns, then the diastolic value.
        b.extend(table(
            "Swan-Ganz Normal Values",
            &["Chamber", "Systolic", "Diastolic"],
            &[
                &["RA", "2-6", "2-8"],
                &["RV", "20-30", "0-8"],
                &["PA", "20-30", "8-15"],
                &["PCWP", "6-12"],
            ],
        ));
        // The pupil scale: one dot of 4 px per mm for each size from 1 to 8 mm.
        b.push(Block::title("Pupil Scale (mm)"));
        b.push(Block::Table {
            title: None,
            headers: Vec::new(),
            rows: vec![(1..=8).map(|s: u32| s.to_string()).collect()],
        });
        b
    }
}
