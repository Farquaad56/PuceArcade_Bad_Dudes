//! État du CPU (GELÉ ; sérialisable tel quel pour les sauvegardes d'état).

use serde::{Deserialize, Serialize};

pub const P_C: u8 = 0x01;
pub const P_Z: u8 = 0x02;
pub const P_I: u8 = 0x04;
pub const P_D: u8 = 0x08;
pub const P_B: u8 = 0x10;
pub const P_U: u8 = 0x20;
pub const P_V: u8 = 0x40;
pub const P_N: u8 = 0x80;

pub const VEC_NMI: u16 = 0xFFFA;
pub const VEC_RESET: u16 = 0xFFFC;
pub const VEC_IRQ: u16 = 0xFFFE;

/// Attente en cours (WAI : jusqu'à une interruption ; STP : jusqu'au reset).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Wait {
    #[default]
    None,
    Wai,
    Stp,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct R65c02 {
    pub a: u8,
    pub x: u8,
    pub y: u8,
    /// Pointeur de pile (page 1).
    pub s: u8,
    /// Registre d'état ; les bits B et U ne sont significatifs que dans la copie empilée.
    pub p: u8,
    pub pc: u16,
    /// Niveaux des broches (true = active). NMI est sensible au front, IRQ au niveau.
    pub nmi_line: bool,
    pub irq_line: bool,
    /// Front NMI mémorisé, pas encore servi.
    pub nmi_pending: bool,
    pub wait: Wait,
}

impl R65c02 {
    pub fn new() -> Self {
        Self::default()
    }
}
