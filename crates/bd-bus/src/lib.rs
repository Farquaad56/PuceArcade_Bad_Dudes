//! bd-bus : état partagé `Hw` (GELÉ) et les trois bus. spec: docs/spec/01, 02, 03. Cartes T500-T505.
#![forbid(unsafe_code)]

pub mod hw;

pub use hw::{Bac06, Hw};
