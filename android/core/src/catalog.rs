//! The drug list: the website `CATEGORIES`, `renderCategoryPills`, `renderDrugGrid`,
//! `selectCategory`, `handleSearch`, and `clearSearch`.
//!
//! The list shows a row of category pills and one card for each drug, in website order.
//! A card shows when its category matches the selected category and its search text
//! (name, generic name, and category label, in lower case) contains the search query.

use crate::data;
use crate::js;
use crate::model::Drug;
use crate::view::{Action, Block, Choice, Tone};

/// The filter state of the drug list (`state.selectedCategory` and `state.searchQuery`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Catalog {
    selected_category: String,
    search_query: String,
}

impl Default for Catalog {
    fn default() -> Self {
        Catalog::new()
    }
}

/// `String.prototype.trim()`: removes JavaScript white space and line terminators.
fn js_trim(s: &str) -> &str {
    s.trim_matches(|c: char| (c.is_whitespace() && c != '\u{85}') || c == '\u{FEFF}')
}

/// The text that the search looks in: `(name + ' ' + generic + ' ' + categoryLabel).toLowerCase()`.
pub fn search_text(drug: &Drug) -> String {
    format!("{} {} {}", drug.name, drug.generic, drug.category_label).to_lowercase()
}

/// The text lines of a drug card: badge, name, generic name, and the tags.
pub fn card_lines(drug: &Drug) -> Vec<String> {
    let mut lines = vec![
        drug.category_label.to_string(),
        drug.name.to_string(),
        drug.generic.to_string(),
        format!("\u{1F4D0} {}", drug.dose_unit),
    ];
    if drug.weight_based {
        lines.push("\u{2696}\u{FE0F} Weight-based".to_string());
    }
    if let Some(r) = &drug.dose_range {
        lines.push(format!(
            "\u{1F4CA} {}-{}",
            js::to_string(r.min),
            js::to_string(r.max)
        ));
    }
    lines
}

impl Catalog {
    /// All drugs and no search text, as the website starts.
    pub fn new() -> Catalog {
        Catalog {
            selected_category: "all".to_string(),
            search_query: String::new(),
        }
    }

    /// The key of the selected category.
    pub fn selected_category(&self) -> &str {
        &self.selected_category
    }

    /// The search text as the user typed it.
    pub fn search_query(&self) -> &str {
        &self.search_query
    }

    /// `selectCategory(key)`.
    pub fn select_category(&mut self, key: &str) {
        self.selected_category = key.to_string();
    }

    /// `handleSearch`: the user types `text` into the search field. The field is a
    /// one-line text input, so the browser removes line breaks from its value.
    pub fn set_search(&mut self, text: &str) {
        self.search_query = text.chars().filter(|&c| c != '\r' && c != '\n').collect();
    }

    /// `clearSearch()`.
    pub fn clear_search(&mut self) {
        self.search_query.clear();
    }

    /// `true` when the clear button of the search field shows.
    pub fn search_clear_visible(&self) -> bool {
        !self.search_query.is_empty()
    }

    /// The drugs that the grid shows, in website order.
    pub fn visible(&self) -> Vec<&'static Drug> {
        let q = js_trim(&self.search_query.to_lowercase()).to_string();
        // `state.selectedCategory || 'all'`
        let cat = if self.selected_category.is_empty() {
            "all"
        } else {
            self.selected_category.as_str()
        };
        data::DRUGS
            .iter()
            .filter(|d| cat == "all" || d.category == cat)
            .filter(|d| q.is_empty() || search_text(d).contains(&q))
            .collect()
    }

    /// The screen: the category pills, the visible drug cards, and the empty state
    /// when no drug matches.
    pub fn page(&self) -> Vec<Block> {
        let pills = data::CATEGORIES
            .iter()
            .map(|c| Choice {
                lines: vec![c.icon.to_string(), c.label.to_string()],
                active: self.selected_category == c.key,
                action: Action::new("selectCategory", c.key),
            })
            .collect();
        let mut blocks = vec![Block::Choices(pills)];
        let visible = self.visible();
        if visible.is_empty() {
            blocks.push(Block::Card {
                title: "No drugs found".to_string(),
                text: "Try adjusting your search or category filter".to_string(),
                tone: Tone::Neutral,
            });
        } else {
            blocks.push(Block::Choices(
                visible
                    .into_iter()
                    .map(|d| Choice {
                        lines: card_lines(d),
                        active: false,
                        action: Action::new("openCalculator", d.key),
                    })
                    .collect(),
            ));
        }
        blocks
    }
}
