//! Turns icudrip-core screen blocks into the Slint `UiBlock` rows, and updates a Slint model
//! with as few row changes as possible, so a text field that has focus is not rebuilt.

use std::collections::HashMap;

use icudrip_core::ivtime;
use icudrip_core::view::{Block, Choice, FieldKind, Tone};
use slint::{Model, ModelRc, SharedString, VecModel};

use crate::{UiBlock, UiCells, UiChoice, UiChoiceRow, UiPair, UiStep};

/// Text for the screen: the icons (emoji) are left out, because the app shows tone colours,
/// and the arrows are written in ASCII.
pub fn display(s: &str) -> String {
    // Roboto has no arrow glyphs, and Android 8 finds no fallback font for them: write the
    // arrows in ASCII. An arrow keeps its meaning: in the drug notes it means "then", so a word
    // such as "to" would change a dilution or a dosing sequence.
    let s = s.replace('\u{2192}', "->").replace('\u{2194}', "<->");
    let out: String = s
        .chars()
        .filter(|&c| {
            let u = c as u32;
            !((0x1F000..=0x1FAFF).contains(&u)
                || (0x2600..=0x27BF).contains(&u)
                || (0x2B00..=0x2BFF).contains(&u)
                || u == 0xFE0F
                || u == 0x200D
                || u == 0x2139)
        })
        .collect();
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn ss(s: &str) -> SharedString {
    SharedString::from(display(s))
}

fn model<T: Clone + 'static>(v: Vec<T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from(v))
}

fn tone(t: Tone) -> i32 {
    match t {
        Tone::Neutral => 0,
        Tone::Info => 1,
        Tone::Success => 2,
        Tone::Warning => 3,
        Tone::Danger => 4,
    }
}

/// The value that a number field shows. While the user types, the field keeps the typed
/// text (for example "0." or "25,000", which stores nothing) as long as `stores` (the rule
/// of the page that stores the text) gives the same stored value.
pub fn field_text(
    id: &str,
    stored: &str,
    typed: &HashMap<String, String>,
    stores: fn(&str) -> String,
) -> String {
    match typed.get(id) {
        Some(t) if stores(t) == stored => t.clone(),
        _ => stored.to_string(),
    }
}

/// The same rule as `Session::set_field` for a number field.
pub fn sanitize(text: &str) -> String {
    if icudrip_core::js::is_filled(text) {
        text.trim().to_string()
    } else {
        String::new()
    }
}

fn choice_rows(choices: &[Choice]) -> Vec<UiChoiceRow> {
    let longest = choices
        .iter()
        .flat_map(|c| c.lines.iter())
        .map(|l| display(l).chars().count())
        .max()
        .unwrap_or(0);
    let per_row = if choices.len() <= 3 && longest <= 12 {
        choices.len().max(1)
    } else if longest <= 22 {
        2
    } else {
        1
    };
    choices
        .chunks(per_row)
        .map(|chunk| UiChoiceRow {
            items: model(
                chunk
                    .iter()
                    .map(|c| UiChoice {
                        lines: model(c.lines.iter().map(|l| ss(l)).collect()),
                        active: c.active,
                        action: c.action.name.as_str().into(),
                        arg: c.action.arg.as_str().into(),
                    })
                    .collect(),
            ),
        })
        .collect()
}

fn empty(kind: &str) -> UiBlock {
    UiBlock {
        kind: kind.into(),
        ..Default::default()
    }
}

/// One `UiBlock` for each core block. `typed` holds the text that the user typed per field,
/// and `stores` is the rule that gives the stored value of a typed text.
pub fn blocks(
    page: &[Block],
    typed: &HashMap<String, String>,
    stores: fn(&str) -> String,
) -> Vec<UiBlock> {
    let mut seen: HashMap<String, usize> = HashMap::new();
    let mut out = Vec::with_capacity(page.len());
    for b in page {
        // A table with a header and no rows (the Quick Reference formula list) only labels the
        // cards below it; on a phone the cards are full width, so the header is left out.
        if let Block::Table { rows, .. } = b {
            if rows.is_empty() {
                continue;
            }
        }
        let mut u = match b {
            Block::Title(t) => UiBlock {
                title: ss(t),
                ..empty("title")
            },
            Block::Text { text, tone: t } => UiBlock {
                text: ss(text),
                tone: tone(*t),
                ..empty("text")
            },
            Block::Choices(c) => UiBlock {
                choice_rows: model(choice_rows(c)),
                ..empty("choices")
            },
            Block::Field(f) => match f.kind {
                FieldKind::DateTime => {
                    let text = match ivtime::parse_start(&f.value) {
                        Some(t) => ivtime::format_start(&t),
                        None => "Not set - tap to choose".to_string(),
                    };
                    UiBlock {
                        id: f.id.as_str().into(),
                        label: ss(f.label.as_deref().unwrap_or("Start date and time")),
                        value: f.value.as_str().into(),
                        text: text.into(),
                        a11y: ss(&f.accessible_label),
                        ..empty("datetime")
                    }
                }
                _ => UiBlock {
                    id: f.id.as_str().into(),
                    label: ss(f.label.as_deref().unwrap_or("")),
                    suffix: ss(f.suffix.as_deref().unwrap_or("")),
                    placeholder: ss(&f.placeholder),
                    value: field_text(&f.id, &f.value, typed, stores).into(),
                    a11y: ss(&f.accessible_label),
                    ..empty("field")
                },
            },
            Block::Button {
                label,
                action,
                primary,
            } => UiBlock {
                title: ss(label),
                action: action.name.as_str().into(),
                arg: action.arg.as_str().into(),
                primary: *primary,
                ..empty("button")
            },
            Block::Notice { tone: t, text } => UiBlock {
                text: ss(text),
                tone: tone(*t),
                ..empty("notice")
            },
            Block::Card {
                title,
                text,
                tone: t,
            } => UiBlock {
                title: ss(title),
                text: ss(&text.lines().map(display).collect::<Vec<_>>().join("\n")),
                tone: tone(*t),
                ..empty("card")
            },
            Block::RangeBar {
                percent,
                min_label,
                max_label,
            } => UiBlock {
                percent: *percent as f32,
                min_label: ss(min_label),
                max_label: ss(max_label),
                ..empty("range")
            },
            Block::Result(r) => UiBlock {
                title: ss(&r.label),
                value: ss(&r.value),
                unit: ss(&r.unit),
                tone: tone(r.tone),
                pairs: model(
                    r.details
                        .iter()
                        .map(|(l, v)| UiPair {
                            label: ss(l),
                            value: ss(v),
                        })
                        .collect(),
                ),
                ..empty("result")
            },
            Block::Rows {
                title,
                rows,
                tone: t,
            } => UiBlock {
                title: ss(title.as_deref().unwrap_or("")),
                tone: tone(*t),
                pairs: model(
                    rows.iter()
                        .map(|(l, v)| UiPair {
                            label: ss(l),
                            value: ss(v),
                        })
                        .collect(),
                ),
                ..empty("rows")
            },
            Block::Formula {
                title,
                equation,
                steps,
                final_label,
                final_value,
            } => UiBlock {
                title: ss(title),
                text: ss(equation),
                steps: model(
                    steps
                        .iter()
                        .map(|s| UiStep {
                            title: ss(&s.title),
                            description: ss(&s.description),
                            math: ss(&s.math),
                        })
                        .collect(),
                ),
                label: ss(final_label),
                value: ss(final_value),
                ..empty("formula")
            },
            Block::Table {
                title,
                headers,
                rows,
            } => UiBlock {
                title: ss(title.as_deref().unwrap_or("")),
                // No header row when every header is empty (the pupil scale).
                headers: model(if headers.iter().all(|h| h.trim().is_empty()) {
                    Vec::new()
                } else {
                    headers.iter().map(|h| ss(h)).collect()
                }),
                cells: model(
                    rows.iter()
                        .map(|r| UiCells {
                            cells: model(r.iter().map(|c| ss(c)).collect()),
                        })
                        .collect(),
                ),
                column_width: 110.0,
                ..empty("table")
            },
        };
        // A stable key: kind plus the field id or the first text, with a counter for repeats.
        let base = format!(
            "{}:{}",
            u.kind,
            if !u.id.is_empty() {
                u.id.to_string()
            } else {
                u.title.to_string()
            }
        );
        let n = seen.entry(base.clone()).or_insert(0);
        u.key = format!("{base}#{n}").into();
        *n += 1;
        out.push(u);
    }
    out
}

/// Makes `target` equal to `new` with row edits only where rows differ (by key, then by
/// content). Rows that keep their key keep their Slint component, so a focused field keeps
/// its focus and cursor while the result below it changes.
pub fn reconcile(target: &VecModel<UiBlock>, new: Vec<UiBlock>) {
    let old: Vec<SharedString> = target.iter().map(|b| b.key).collect();
    let keys: Vec<SharedString> = new.iter().map(|b| b.key.clone()).collect();
    // Longest common subsequence of the keys.
    let (n, m) = (old.len(), keys.len());
    let mut lcs = vec![vec![0u16; m + 1]; n + 1];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            lcs[i][j] = if old[i] == keys[j] {
                lcs[i + 1][j + 1] + 1
            } else {
                lcs[i + 1][j].max(lcs[i][j + 1])
            };
        }
    }
    let (mut i, mut j, mut row) = (0, 0, 0);
    while i < n || j < m {
        if i < n && j < m && old[i] == keys[j] {
            if target.row_data(row).as_ref() != Some(&new[j]) {
                target.set_row_data(row, new[j].clone());
            }
            i += 1;
            j += 1;
            row += 1;
        } else if j < m && (i == n || lcs[i][j + 1] >= lcs[i + 1][j]) {
            target.insert(row, new[j].clone());
            j += 1;
            row += 1;
        } else {
            target.remove(row);
            i += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn b(key: &str, text: &str) -> UiBlock {
        UiBlock {
            key: key.into(),
            text: text.into(),
            ..Default::default()
        }
    }

    #[test]
    fn reconcile_keeps_rows_and_matches_the_new_list() {
        let m = VecModel::from(vec![b("a", "1"), b("field", "x"), b("c", "3")]);
        reconcile(
            &m,
            vec![b("field", "x"), b("warn", "!"), b("c", "4"), b("d", "5")],
        );
        let got: Vec<(String, String)> = m
            .iter()
            .map(|r| (r.key.to_string(), r.text.to_string()))
            .collect();
        assert_eq!(
            got,
            [("field", "x"), ("warn", "!"), ("c", "4"), ("d", "5")]
                .map(|(a, b)| (a.to_string(), b.to_string()))
        );
    }

    #[test]
    fn typed_text_stays_while_it_gives_the_same_value() {
        let mut typed = HashMap::new();
        // A comma number stores nothing (as in the browser), and the field keeps the text.
        typed.insert("calcDose".to_string(), "25,000".to_string());
        assert_eq!(field_text("calcDose", "", &typed, sanitize), "25,000");
        typed.insert("calcDose".to_string(), "0.".to_string());
        assert_eq!(field_text("calcDose", "0.", &typed, sanitize), "0.");
        // A preset button changed the stored value: the field shows the new value.
        assert_eq!(field_text("calcDose", "10", &typed, sanitize), "10");
    }

    #[test]
    fn quick_reference_keeps_typed_text_that_stores_nothing() {
        // A browser number input stores "" for "5." (review finding F6), and the field keeps
        // showing "5." while the user types "5.5".
        let mut typed = HashMap::new();
        typed.insert("convKg".to_string(), "5.".to_string());
        assert_eq!(
            field_text("convKg", "", &typed, icudrip_core::quickref::input_value),
            "5."
        );
        // A listener set the paired value: the field shows it.
        assert_eq!(
            field_text(
                "convKg",
                "2.27",
                &typed,
                icudrip_core::quickref::input_value
            ),
            "2.27"
        );
    }

    #[test]
    fn display_removes_icons_and_keeps_text() {
        assert_eq!(
            display("📊 View Full Bedside Dosing Table"),
            "View Full Bedside Dosing Table"
        );
        assert_eq!(display("⚠️ Exceeds typical max"), "Exceeds typical max");
        assert_eq!(display("K⁺ Deficit"), "K⁺ Deficit");
    }

    #[test]
    fn quick_reference_tables_drop_empty_headers_and_header_only_tables() {
        let page = icudrip_core::quickref::QuickRef::new().page();
        let tables: Vec<UiBlock> = blocks(&page, &HashMap::new(), sanitize)
            .into_iter()
            .filter(|u| u.kind == "table")
            .collect();
        // Every table on screen has rows.
        assert!(tables.iter().all(|t| t.cells.row_count() > 0));
        // The formula list header (Formula, Core Equation, Launch) is not on screen.
        assert!(!tables
            .iter()
            .any(|t| t.headers.iter().any(|h| h == "Core Equation")));
        // The pupil scale has no header row; the Swan-Ganz table keeps its header.
        let pupil = tables
            .iter()
            .find(|t| t.cells.iter().any(|r| r.cells.iter().any(|c| c == "8")))
            .unwrap();
        assert_eq!(pupil.headers.row_count(), 0);
        assert!(tables
            .iter()
            .any(|t| t.headers.iter().any(|h| h == "Chamber")));
    }

    /// Every text of a converted block, nested rows included.
    fn texts(u: &UiBlock) -> Vec<String> {
        let mut v: Vec<String> = [
            &u.title,
            &u.text,
            &u.label,
            &u.suffix,
            &u.placeholder,
            &u.value,
            &u.a11y,
        ]
        .iter()
        .map(|x| x.to_string())
        .collect();
        v.extend([
            u.min_label.to_string(),
            u.max_label.to_string(),
            u.unit.to_string(),
        ]);
        for row in u.choice_rows.iter() {
            for c in row.items.iter() {
                v.extend(c.lines.iter().map(|l| l.to_string()));
            }
        }
        for p in u.pairs.iter() {
            v.extend([p.label.to_string(), p.value.to_string()]);
        }
        for st in u.steps.iter() {
            v.extend([
                st.title.to_string(),
                st.description.to_string(),
                st.math.to_string(),
            ]);
        }
        v.extend(u.headers.iter().map(|h| h.to_string()));
        for r in u.cells.iter() {
            v.extend(r.cells.iter().map(|c| c.to_string()));
        }
        v
    }

    // Roboto, the Android system font, has no glyph for these. Android 8 finds no fallback
    // font for them, so the screen showed an empty box ("Dose \u{25A1} Rate").
    const NO_GLYPH: [char; 2] = ['\u{2192}', '\u{2194}'];

    #[test]
    fn no_screen_text_needs_a_glyph_that_roboto_lacks() {
        use icudrip_core::data::DRUGS;
        use icudrip_core::session::Session;
        let mut shown: Vec<String> = Vec::new();
        for d in DRUGS {
            shown.extend(
                icudrip_core::catalog::card_lines(d)
                    .iter()
                    .map(|l| display(l)),
            );
            for mode in ["doseToRate", "rateToDose"] {
                let mut s = Session::new();
                assert!(s.open(d.key));
                assert!(s.act("setCalcMode", mode));
                shown.extend(s.header().unwrap().iter().map(|h| display(h)));
                for u in blocks(&s.page(), &HashMap::new(), sanitize) {
                    shown.extend(texts(&u));
                }
                // The dosing table screen and the result rows, with a weight typed.
                s.set_field("calcWeight", "70");
                if let Some(t) = icudrip_core::table::dosing_table(&s) {
                    shown.push(display(&t.subtitle()));
                    for row in icudrip_core::table::export_rows(&t) {
                        shown.extend(row.iter().map(|c| display(c)));
                    }
                }
            }
        }
        shown.push(display(icudrip_core::table::TITLE));
        shown.push(display(icudrip_core::table::HEADING));
        for u in blocks(
            &icudrip_core::quickref::QuickRef::new().page(),
            &HashMap::new(),
            icudrip_core::quickref::input_value,
        ) {
            shown.extend(texts(&u));
        }
        let bad: Vec<&String> = shown.iter().filter(|t| t.contains(NO_GLYPH)).collect();
        assert!(
            bad.is_empty(),
            "text with no Roboto glyph: {:?}",
            &bad[..bad.len().min(5)]
        );
        // An arrow keeps its meaning. The Amiodarone note (website text) is a sequence of steps.
        assert_eq!(display("Dose \u{2192} Rate"), "Dose -> Rate");
        assert_eq!(
            display("Fentanyl Citrate (mL \u{2194} mcg)"),
            "Fentanyl Citrate (mL <-> mcg)"
        );
        assert_eq!(
            display("Standard protocol: 150 mg bolus \u{2192} 1 mg/min \u{d7} 6 hrs \u{2192} 0.5 mg/min \u{d7} 18 hrs."),
            "Standard protocol: 150 mg bolus -> 1 mg/min \u{d7} 6 hrs -> 0.5 mg/min \u{d7} 18 hrs."
        );
    }
}
