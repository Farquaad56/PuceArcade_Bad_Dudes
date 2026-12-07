//! Reset, lecture des opérandes, pile et boucle `step` (spec 10 §API, §Reset).
use crate::bus::Bus;
use crate::regs::{R65c02, Wait, P_D, P_I, VEC_RESET};
use crate::tables::BASE_CYCLES;

impl R65c02 {
    /// spec 10 §Reset : rend 7 cycles.
    pub fn reset<B: Bus>(&mut self, bus: &mut B) -> u32 {
        self.s = self.s.wrapping_sub(3);
        self.p = (self.p | P_I) & !P_D;
        self.pc = Self::read16(bus, VEC_RESET);
        self.wait = Wait::None;
        self.nmi_pending = false;
        7
    }

    /// NMI sensible au front montant.
    pub fn set_nmi(&mut self, level: bool) {
        if level && !self.nmi_line {
            self.nmi_pending = true;
        }
        self.nmi_line = level;
    }

    pub fn set_irq(&mut self, level: bool) {
        self.irq_line = level;
    }

    pub(crate) fn fetch8<B: Bus>(&mut self, bus: &mut B) -> u8 {
        let v = bus.read(self.pc);
        self.pc = self.pc.wrapping_add(1);
        v
    }

    pub(crate) fn fetch16<B: Bus>(&mut self, bus: &mut B) -> u16 {
        let lo = u16::from(self.fetch8(bus));
        let hi = u16::from(self.fetch8(bus));
        (hi << 8) | lo
    }

    /// Mot petit-boutiste ; l'octet haut est lu à `addr + 1` (bouclage 16 bits).
    pub(crate) fn read16<B: Bus>(bus: &mut B, addr: u16) -> u16 {
        let lo = u16::from(bus.read(addr));
        let hi = u16::from(bus.read(addr.wrapping_add(1)));
        (hi << 8) | lo
    }

    #[allow(dead_code)] // utilisé à partir de T203
    pub(crate) fn push8<B: Bus>(&mut self, bus: &mut B, v: u8) {
        bus.write(0x0100 | u16::from(self.s), v);
        self.s = self.s.wrapping_sub(1);
    }

    #[allow(dead_code)] // utilisé à partir de T203
    pub(crate) fn pull8<B: Bus>(&mut self, bus: &mut B) -> u8 {
        self.s = self.s.wrapping_add(1);
        bus.read(0x0100 | u16::from(self.s))
    }

    /// Une instruction ; rend les cycles (interruptions : T205).
    pub fn step<B: Bus>(&mut self, bus: &mut B) -> u32 {
        if self.wait != Wait::None {
            return 1;
        }
        let op = self.fetch8(bus);
        let base = u32::from(BASE_CYCLES[usize::from(op)]);
        if let Some(extra) = crate::ops_load::try_op(self, bus, op) {
            return base + extra;
        }
        base
    }
}

#[cfg(test)]
mod tests {
    use crate::regs::{R65c02, Wait};
    use crate::testutil::Ram;

    #[test]
    fn reset_reads_vector() {
        let mut ram = Ram::new();
        ram.load(0xFFFC, &[0x00, 0x80]);
        let mut c = R65c02::new();
        c.s = 0x00;
        c.p = 0x08;
        assert_eq!(c.reset(&mut ram), 7);
        assert_eq!((c.pc, c.s, c.p), (0x8000, 0xFD, 0x04));
    }

    #[test]
    fn nmi_edge() {
        let mut c = R65c02::new();
        c.set_nmi(true);
        assert!(c.nmi_pending);
        c.nmi_pending = false;
        c.set_nmi(true);
        assert!(!c.nmi_pending);
        c.set_nmi(false);
        c.set_nmi(true);
        assert!(c.nmi_pending);
    }

    #[test]
    fn stack_and_read16() {
        let mut ram = Ram::new();
        let mut c = R65c02::new();
        c.s = 0xFD;
        c.push8(&mut ram, 0x12);
        assert_eq!((ram.0[0x01FD], c.s), (0x12, 0xFC));
        assert_eq!((c.pull8(&mut ram), c.s), (0x12, 0xFD));
        c.s = 0x00;
        c.push8(&mut ram, 0x34);
        assert_eq!((ram.0[0x0100], c.s), (0x34, 0xFF));
        ram.0[0xFFFF] = 0x78;
        ram.0[0x0000] = 0x56;
        assert_eq!(R65c02::read16(&mut ram, 0xFFFF), 0x5678);
    }

    #[test]
    fn step_nop_and_stp() {
        let mut ram = Ram::new();
        ram.load(0x0200, &[0xEA]);
        let mut c = R65c02::new();
        c.pc = 0x0200;
        assert_eq!(c.step(&mut ram), 2);
        assert_eq!(c.pc, 0x0201);
        c.wait = Wait::Stp;
        assert_eq!(c.step(&mut ram), 1);
        assert_eq!(c.pc, 0x0201);
    }
}
