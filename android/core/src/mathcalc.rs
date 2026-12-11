//! The math calculator: the website `mathCalcState`, `mathCalcInput`, and `evalMathOp`.
//!
//! The display and the history line show exactly the text of the website, with
//! JavaScript number and string semantics. For example `0.1 + 0.2` shows
//! "0.30000000000000004", division by zero shows "Error", and a later operation on
//! "Error" behaves as in JavaScript ("Error" + 2 gives "Error2").

use crate::js;

/// A JavaScript value that the calculator keeps as its previous value:
/// a number, or the string "Error" (and strings made from it).
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Number(f64),
    Text(String),
}

impl Value {
    /// `String(value)`, as a template literal or `toString()` writes it.
    pub fn to_js_string(&self) -> String {
        match self {
            Value::Number(n) => js::to_string(*n),
            Value::Text(s) => s.clone(),
        }
    }

    /// `Number(value)`, as the operators `-`, `*`, and `/` convert their operands.
    fn to_number(&self) -> f64 {
        match self {
            Value::Number(n) => *n,
            // The only text values are "Error" and text that starts with it
            // ("Error2"), and `Number()` of such text is NaN.
            Value::Text(_) => f64::NAN,
        }
    }
}

/// The state of the calculator. A new calculator shows "0" and an empty history.
#[derive(Debug, Clone, PartialEq)]
pub struct MathCalc {
    display: String,
    history: String,
    prev_val: Option<Value>,
    op: Option<String>,
    new_input: bool,
}

impl Default for MathCalc {
    fn default() -> Self {
        MathCalc::new()
    }
}

/// The keys that the calculator takes, as the website buttons pass them to `mathCalcInput`.
pub const KEYS: [&str; 20] = [
    "0", "1", "2", "3", "4", "5", "6", "7", "8", "9", ".", "C", "back", "pm", "%", "+", "-", "*",
    "/", "=",
];

/// The symbol that the history line shows for an operator.
fn symbol(op: &str) -> &'static str {
    match op {
        "+" => "+",
        "-" => "\u{2212}",
        "*" => "\u{00D7}",
        "/" => "\u{00F7}",
        // `symbolMap[op]` is undefined for any other operator.
        _ => "undefined",
    }
}

/// JavaScript string comparison `a >= b` (UTF-16 code unit order).
fn js_ge(a: &str, b: &str) -> bool {
    a.encode_utf16().ge(b.encode_utf16())
}

/// JavaScript string comparison `a <= b` (UTF-16 code unit order).
fn js_le(a: &str, b: &str) -> bool {
    a.encode_utf16().le(b.encode_utf16())
}

impl MathCalc {
    pub fn new() -> MathCalc {
        MathCalc {
            display: "0".to_string(),
            history: String::new(),
            prev_val: None,
            op: None,
            new_input: true,
        }
    }

    /// The text of the display (`#mathCalcOutput`).
    pub fn display(&self) -> &str {
        &self.display
    }

    /// The text of the history line (`#mathCalcHistory`).
    pub fn history(&self) -> &str {
        &self.history
    }

    /// `mathCalcInput(val)`: one key press. See [`KEYS`].
    pub fn input(&mut self, val: &str) {
        if js_ge(val, "0") && js_le(val, "9") {
            if self.new_input || self.display == "0" {
                self.display = val.to_string();
                self.new_input = false;
            } else {
                self.display.push_str(val);
            }
        } else if val == "." {
            if self.new_input {
                self.display = "0.".to_string();
                self.new_input = false;
            } else if !self.display.contains('.') {
                self.display.push('.');
            }
        } else if val == "C" {
            self.display = "0".to_string();
            self.history = String::new();
            self.prev_val = None;
            self.op = None;
            self.new_input = true;
        } else if val == "back" {
            if !self.new_input && !self.display.is_empty() {
                // `slice(0, -1)`: the display holds only ASCII text.
                self.display.pop();
                if self.display.is_empty() || self.display == "-" {
                    self.display = "0".to_string();
                    self.new_input = true;
                }
            }
        } else if val == "pm" {
            if self.display != "0" {
                if let Some(rest) = self.display.strip_prefix('-') {
                    self.display = rest.to_string();
                } else {
                    self.display = format!("-{}", self.display);
                }
            }
        } else if val == "%" {
            let cur = js::parse_float(&self.display);
            if !cur.is_nan() {
                self.display = js::to_string(cur / 100.0);
                self.new_input = true;
            }
        } else if ["+", "-", "*", "/"].contains(&val) {
            let cur = js::parse_float(&self.display);
            match (&self.prev_val, &self.op) {
                (Some(prev), Some(op)) if !self.new_input => {
                    let res = eval_math_op(prev, cur, op);
                    self.display = res.to_js_string();
                    self.prev_val = Some(res);
                }
                _ => self.prev_val = Some(Value::Number(cur)),
            }
            self.op = Some(val.to_string());
            let prev = self
                .prev_val
                .as_ref()
                .map(Value::to_js_string)
                .unwrap_or_default();
            self.history = format!("{} {}", prev, symbol(val));
            self.new_input = true;
        } else if val == "=" {
            if let (Some(prev), Some(op)) = (&self.prev_val, &self.op) {
                let cur = js::parse_float(&self.display);
                self.history = format!(
                    "{} {} {} =",
                    prev.to_js_string(),
                    symbol(op),
                    js::to_string(cur)
                );
                let res = eval_math_op(prev, cur, op);
                self.display = res.to_js_string();
                self.prev_val = None;
                self.op = None;
                self.new_input = true;
            }
        }
    }
}

/// `evalMathOp(a, b, op)`. Division by zero gives the string "Error".
pub fn eval_math_op(a: &Value, b: f64, op: &str) -> Value {
    match op {
        "+" => match a {
            Value::Number(n) => Value::Number(n + b),
            // `"Error" + b` joins the strings.
            Value::Text(s) => Value::Text(format!("{}{}", s, js::to_string(b))),
        },
        "-" => Value::Number(a.to_number() - b),
        "*" => Value::Number(a.to_number() * b),
        // `b !== 0` is false for 0 and -0, and true for NaN.
        "/" => {
            if b != 0.0 {
                Value::Number(a.to_number() / b)
            } else {
                Value::Text("Error".to_string())
            }
        }
        _ => Value::Number(b),
    }
}
