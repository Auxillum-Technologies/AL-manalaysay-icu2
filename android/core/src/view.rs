//! The presentation model: a calculator screen is a list of blocks.
//!
//! The Slint user interface draws each block kind with one generic component, so all
//! calculator logic and text stay in this crate, where host tests can check them.
//! [`Block::lines`] gives the text of a block in reading order. The parity tests
//! compare these lines with the text of the website page for the same inputs.

/// The colour role of a notice, a result, or a card.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Neutral,
    Info,
    Success,
    Warning,
    Danger,
}

impl Tone {
    /// The website class name of a dose warning type ("info", "success", ...).
    pub fn from_type(t: &str) -> Tone {
        match t {
            "info" => Tone::Info,
            "success" => Tone::Success,
            "warning" => Tone::Warning,
            "danger" => Tone::Danger,
            _ => Tone::Neutral,
        }
    }
}

/// A user action. The name and the argument follow the website function that does
/// the same, for example `setVolume("100cc")`, so that tests can replay website actions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Action {
    pub name: String,
    pub arg: String,
}

impl Action {
    pub fn new(name: &str, arg: impl Into<String>) -> Action {
        Action {
            name: name.to_string(),
            arg: arg.into(),
        }
    }
}

/// One option of a choice row: a mode button, a volume button, a mixture, or a select option.
#[derive(Debug, Clone, PartialEq)]
pub struct Choice {
    /// The text lines of the option, for example ["Single", "800 mcg/mL", "5 mL + 245 mL IVF"].
    pub lines: Vec<String>,
    pub active: bool,
    pub action: Action,
}

/// The kind of keyboard and value that a field takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldKind {
    /// A decimal number. Text that is not a number gives an empty value, as in a browser.
    Number,
    /// A start date and time, "YYYY-MM-DDTHH:MM", set with a date picker and a time picker.
    DateTime,
    /// One value of a fixed list. The user interface shows the list as a choice row.
    Select,
}

/// A number or date-time input.
#[derive(Debug, Clone, PartialEq)]
pub struct Field {
    /// The website element id, for example "calcDose".
    pub id: String,
    pub label: Option<String>,
    pub suffix: Option<String>,
    pub placeholder: String,
    pub value: String,
    pub kind: FieldKind,
    /// The text that a screen reader says for the field.
    pub accessible_label: String,
}

/// A result card: a label, a large value, a unit, and detail rows.
#[derive(Debug, Clone, PartialEq)]
pub struct ResultCard {
    pub label: String,
    pub value: String,
    pub unit: String,
    pub details: Vec<(String, String)>,
    pub tone: Tone,
}

/// One step of the computation formula breakdown.
#[derive(Debug, Clone, PartialEq)]
pub struct Step {
    pub title: String,
    pub description: String,
    pub math: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Block {
    /// A section title.
    Title(String),
    /// A row or grid of options. One option is active.
    Choices(Vec<Choice>),
    Field(Field),
    Button {
        label: String,
        action: Action,
        primary: bool,
    },
    /// A dose warning or an information note.
    Notice {
        tone: Tone,
        text: String,
    },
    /// A card with a title and text, for example the bolus card. "\n" starts a new line.
    Card {
        title: String,
        text: String,
        tone: Tone,
    },
    /// The dose range bar. The marker is at `percent` (0 to 100).
    RangeBar {
        percent: f64,
        min_label: String,
        max_label: String,
    },
    Result(ResultCard),
    /// Label and value rows, for example the mixing instructions.
    Rows {
        title: Option<String>,
        rows: Vec<(String, String)>,
        tone: Tone,
    },
    /// The step-by-step computation formula.
    Formula {
        title: String,
        equation: String,
        steps: Vec<Step>,
        final_label: String,
        final_value: String,
    },
    Table {
        title: Option<String>,
        headers: Vec<String>,
        rows: Vec<Vec<String>>,
    },
    /// A line of text.
    Text {
        text: String,
        tone: Tone,
    },
}

impl Block {
    pub fn title(s: impl Into<String>) -> Block {
        Block::Title(s.into())
    }

    pub fn notice(tone: Tone, s: impl Into<String>) -> Block {
        Block::Notice {
            tone,
            text: s.into(),
        }
    }

    pub fn text(s: impl Into<String>) -> Block {
        Block::Text {
            text: s.into(),
            tone: Tone::Neutral,
        }
    }

    /// The text of the block in reading order, one entry for each line on the website page.
    pub fn lines(&self) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        let mut push = |s: &str| {
            for l in s.split('\n') {
                out.push(l.to_string());
            }
        };
        match self {
            Block::Title(t) => push(t),
            Block::Choices(options) => {
                for o in options {
                    for l in &o.lines {
                        push(l);
                    }
                }
            }
            Block::Field(f) => {
                if let Some(l) = &f.label {
                    push(l);
                }
                if let Some(s) = &f.suffix {
                    push(s);
                }
            }
            Block::Button { label, .. } => push(label),
            Block::Notice { text, .. } => push(text),
            Block::Card { title, text, .. } => {
                push(title);
                push(text);
            }
            Block::RangeBar {
                min_label,
                max_label,
                ..
            } => {
                push(min_label);
                push(max_label);
            }
            Block::Result(r) => {
                push(&r.label);
                push(&r.value);
                push(&r.unit);
                for (l, v) in &r.details {
                    push(l);
                    push(v);
                }
            }
            Block::Rows { title, rows, .. } => {
                if let Some(t) = title {
                    push(t);
                }
                for (l, v) in rows {
                    push(l);
                    push(v);
                }
            }
            Block::Formula {
                title,
                equation,
                steps,
                final_label,
                final_value,
            } => {
                push(title);
                push(equation);
                for s in steps {
                    push(&s.title);
                    push(&s.description);
                    push(&s.math);
                }
                push(final_label);
                push(final_value);
            }
            Block::Table {
                title,
                headers,
                rows,
            } => {
                if let Some(t) = title {
                    push(t);
                }
                for h in headers {
                    push(h);
                }
                for r in rows {
                    for c in r {
                        push(c);
                    }
                }
            }
            Block::Text { text, .. } => push(text),
        }
        out
    }
}

/// The text lines of a list of blocks, normalised as the parity tests compare them.
pub fn page_lines(blocks: &[Block]) -> Vec<String> {
    blocks
        .iter()
        .flat_map(|b| b.lines())
        .map(|l| normalize_line(&l))
        .filter(|l| has_alnum(l))
        .collect()
}

/// Removes icons (emoji and dingbats) and collapses white space, as the website
/// oracle does with website text.
pub fn normalize_line(s: &str) -> String {
    let kept: String = s
        .chars()
        .filter(|&c| {
            let u = c as u32;
            !((0x1F000..=0x1FAFF).contains(&u)
                || (0x2600..=0x27BF).contains(&u)
                || (0x2B00..=0x2BFF).contains(&u)
                || u == 0x2139
                || u == 0xFE0F
                || u == 0x200D)
        })
        .collect();
    kept.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn has_alnum(s: &str) -> bool {
    s.chars().any(|c| c.is_alphanumeric())
}
