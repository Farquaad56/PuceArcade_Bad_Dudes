//! Ports d'entrée au format matériel (actifs à l'état BAS), mots 16 bits du 68000.
//! spec: docs/spec/06-inputs-dips.md

use serde::{Deserialize, Serialize};

/// INPUTS (0x30C000) : b0 haut, b1 bas, b2 gauche, b3 droite, b4 attaque, b5 saut (J1) ; bits 8-13 idem J2.
/// Bits 6, 7, 14, 15 inutilisés (lus à 1).
/// SYSTEM (0x30C002, octet bas) : b2 start 1, b3 start 2, b4 pièce 1, b5 pièce 2, b6 service.
/// Bits 0, 1 inutilisés (1). Le bit 7 (VBLANK, actif HAUT) est calculé par le bus ; octet haut lu à 0x00.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct InputPorts {
    pub inputs: u16,
    pub system: u8,
}

impl Default for InputPorts {
    fn default() -> Self {
        Self {
            inputs: 0xFFFF,
            system: 0x7F,
        }
    }
}

/// DSW (0x30C004) : octet bas = SW1, octet haut = SW2.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Dips {
    pub dsw: u16,
}

impl Default for Dips {
    fn default() -> Self {
        Self { dsw: 0xFFFF }
    }
}
