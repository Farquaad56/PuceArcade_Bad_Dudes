//! État matériel partagé entre les bus (GELÉ). spec: docs/spec/01, 02, 03, 04.
//! Les mémoires 16 bits du 68000 sont des `Vec<u16>` (un mot par adresse paire).

use bd_common::{Dips, InputPorts};
use serde::{Deserialize, Serialize};

/// Tailles en mots.
pub const RAM_WORDS: usize = 0x2000;
pub const ROBO_RAM_WORDS: usize = 0x0C00;
pub const SPRITE_WORDS: usize = 0x400;
pub const PALETTE_WORDS: usize = 0x400;
pub const ROWSCROLL_WORDS: usize = 0x200;
pub const COLSCROLL_WORDS: usize = 0x40;
/// VRAM des BAC06 : puce 0 (texte) 0x1000 mots, puces 1 et 2 : 0x400 mots.
pub const VRAM_WORDS: [usize; 3] = [0x1000, 0x400, 0x400];

/// Une puce BAC06 (spec 04).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bac06 {
    pub ctrl: [u16; 4],
    pub scroll: [u16; 4],
    pub vram: Vec<u16>,
    pub rowscroll: Vec<u16>,
    pub colscroll: Vec<u16>,
}

impl Bac06 {
    pub fn new(chip: usize) -> Self {
        Self {
            ctrl: [0; 4],
            scroll: [0; 4],
            vram: vec![0; VRAM_WORDS[chip]],
            rowscroll: vec![0; ROWSCROLL_WORDS],
            colscroll: vec![0; COLSCROLL_WORDS],
        }
    }
    /// Écran retourné (bit 7 de ctrl[0], significatif sur la puce 0 seulement).
    pub fn flip(&self) -> bool {
        self.ctrl[0] & 0x80 != 0
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hw {
    pub ram: Vec<u16>,
    pub robo_ram: Vec<u16>,
    /// spriteram vue par le 68000.
    pub spriteram: Vec<u16>,
    /// Copie faite par l'écriture 0x30C012 (lue par le rendu).
    pub sprite_buf: Vec<u16>,
    pub palette: Vec<u16>,
    pub palette_ext: Vec<u16>,
    pub pf: [Bac06; 3],
    /// Registre de priorité (0x30C010).
    pub pri: u16,

    pub inputs: InputPorts,
    pub dips: Dips,
    pub vblank: bool,

    /// Lignes d'interruption du 68000.
    pub main_irq6: bool,
    pub main_irq5: bool,

    /// Latch son (spec 03).
    pub sound_latch: u8,
    pub sound_pending: bool,

    /// MCU (spec 02).
    pub i8751_command: u16,
    pub i8751_return: u16,
    pub mcu_ports: [u8; 4],
    pub mcu_int1: bool,
}

impl Hw {
    pub fn new() -> Self {
        Self {
            ram: vec![0; RAM_WORDS],
            robo_ram: vec![0; ROBO_RAM_WORDS],
            spriteram: vec![0; SPRITE_WORDS],
            sprite_buf: vec![0; SPRITE_WORDS],
            palette: vec![0; PALETTE_WORDS],
            palette_ext: vec![0; PALETTE_WORDS],
            pf: [Bac06::new(0), Bac06::new(1), Bac06::new(2)],
            pri: 0,
            inputs: InputPorts::default(),
            dips: Dips::default(),
            vblank: false,
            main_irq6: false,
            main_irq5: false,
            sound_latch: 0,
            sound_pending: false,
            i8751_command: 0,
            i8751_return: 0,
            mcu_ports: [0xFF; 4],
            mcu_int1: false,
        }
    }

    /// Reset de la machine (comme MAME) : mémoires, registres vidéo, entrées et DIP conservés ;
    /// lignes d'interruption, latch son, état MCU, priorité et VBLANK remis à leur valeur initiale.
    pub fn reset(&mut self) {
        self.pri = 0;
        self.vblank = false;
        self.main_irq6 = false;
        self.main_irq5 = false;
        self.sound_latch = 0;
        self.sound_pending = false;
        self.i8751_command = 0;
        self.i8751_return = 0;
        self.mcu_ports = [0xFF; 4];
        self.mcu_int1 = false;
    }
}

impl Default for Hw {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_and_reset() {
        let mut hw = Hw::new();
        assert_eq!(hw.pf[0].vram.len(), 0x1000);
        assert_eq!(hw.pf[2].vram.len(), 0x400);
        hw.ram[5] = 0x1234;
        hw.pf[1].ctrl[0] = 3;
        hw.mcu_ports[2] = 0;
        hw.main_irq6 = true;
        hw.dips.dsw = 0x7FFF;
        hw.reset();
        assert_eq!(hw.ram[5], 0x1234);
        assert_eq!(hw.pf[1].ctrl[0], 3);
        assert_eq!(hw.mcu_ports, [0xFF; 4]);
        assert!(!hw.main_irq6);
        assert_eq!(hw.dips.dsw, 0x7FFF);
    }
}
