//! Bus plat 64 Ko pour les tests unitaires du CPU.
use crate::bus::Bus;

pub struct Ram(pub Vec<u8>);

impl Ram {
    pub fn new() -> Self {
        Ram(vec![0; 0x1_0000])
    }

    /// Copie `bytes` à partir de `org` (bouclage sur 64 Ko).
    pub fn load(&mut self, org: u16, bytes: &[u8]) {
        for (i, b) in bytes.iter().enumerate() {
            let a = org.wrapping_add(i as u16);
            self.0[usize::from(a)] = *b;
        }
    }
}

impl Bus for Ram {
    fn read(&mut self, addr: u16) -> u8 {
        self.0[usize::from(addr)]
    }
    fn write(&mut self, addr: u16, data: u8) {
        self.0[usize::from(addr)] = data;
    }
}
