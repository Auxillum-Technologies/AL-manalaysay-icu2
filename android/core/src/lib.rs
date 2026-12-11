//! ICU Drip calculation core.
//!
//! This crate holds the drug data, the formulas, the number formatting, and the screen
//! content of every calculator. It has no dependencies, so it builds for Android and for
//! WebAssembly. Every formula and data value comes from the website `app.js`; the tests
//! take their expected values from the website functions run in node.

pub mod calc;
pub mod catalog;
pub mod data;
pub mod ivtime;
pub mod js;
pub mod limits;
pub mod mathcalc;
pub mod model;
pub mod panels;
pub mod quickref;
pub mod session;
pub mod table;
pub mod view;
