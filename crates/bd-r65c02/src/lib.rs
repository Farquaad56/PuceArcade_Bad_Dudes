//! bd-r65c02 : Rockwell R65C02, CPU son de Bad Dudes. spec: docs/spec/10-r65c02.md
//! GELÉS : `bus`, `regs`, `tables`. Les cartes T2xx ajoutent leurs modules ci-dessous.
#![forbid(unsafe_code)]

pub mod bus;
pub mod regs;
#[rustfmt::skip]
pub mod tables;

pub(crate) mod addressing;
pub(crate) mod alu;
pub mod exec;
pub(crate) mod ops_load;
#[cfg(test)]
mod testutil;

pub use bus::Bus;
pub use regs::{R65c02, Wait};
