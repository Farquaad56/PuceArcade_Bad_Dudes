//! Adresse effective (spec 10 §Modes d'adressage). Ind, Iax, Rel, Zpb : T204.
use crate::bus::Bus;
use crate::regs::R65c02;
use crate::tables::Mode;

fn zp_ptr<B: Bus>(bus: &mut B, zp: u8) -> u16 {
    let lo = u16::from(bus.read(u16::from(zp)));
    let hi = u16::from(bus.read(u16::from(zp.wrapping_add(1))));
    (hi << 8) | lo
}

fn indexed(base: u16, i: u8) -> (u16, u32) {
    let a = base.wrapping_add(u16::from(i));
    (a, u32::from((base & 0xFF00) != (a & 0xFF00)))
}

/// (adresse effective, 1 si une page est franchie en Abx/Aby/Idy).
pub(crate) fn ea<B: Bus>(c: &mut R65c02, bus: &mut B, mode: Mode) -> (u16, u32) {
    match mode {
        Mode::Imm => {
            let a = c.pc;
            c.pc = c.pc.wrapping_add(1);
            (a, 0)
        }
        Mode::Zpg => (u16::from(c.fetch8(bus)), 0),
        Mode::Zpx => (u16::from(c.fetch8(bus).wrapping_add(c.x)), 0),
        Mode::Zpy => (u16::from(c.fetch8(bus).wrapping_add(c.y)), 0),
        Mode::Abs => (c.fetch16(bus), 0),
        Mode::Abx => {
            let b = c.fetch16(bus);
            indexed(b, c.x)
        }
        Mode::Aby => {
            let b = c.fetch16(bus);
            indexed(b, c.y)
        }
        Mode::Idx => {
            let z = c.fetch8(bus).wrapping_add(c.x);
            (zp_ptr(bus, z), 0)
        }
        Mode::Zpi => {
            let z = c.fetch8(bus);
            (zp_ptr(bus, z), 0)
        }
        Mode::Idy => {
            let z = c.fetch8(bus);
            let b = zp_ptr(bus, z);
            indexed(b, c.y)
        }
        Mode::Imp | Mode::Acc | Mode::Ind | Mode::Iax | Mode::Rel | Mode::Zpb => (0, 0),
    }
}

#[cfg(test)]
mod tests {
    use super::ea;
    use crate::regs::R65c02;
    use crate::tables::Mode;
    use crate::testutil::Ram;

    fn run(op: &[u8], x: u8, y: u8, mode: Mode, ram: &mut Ram) -> ((u16, u32), u16) {
        ram.load(0x0201, op);
        let mut c = R65c02::new();
        (c.pc, c.x, c.y) = (0x0201, x, y);
        let r = ea(&mut c, ram, mode);
        (r, c.pc)
    }

    #[test]
    fn simple_modes() {
        let mut m = Ram::new();
        assert_eq!(run(&[0x00], 0, 0, Mode::Imm, &mut m), ((0x0201, 0), 0x0202));
        assert_eq!(run(&[0x10], 0, 0, Mode::Zpg, &mut m).0, (0x0010, 0));
        assert_eq!(
            run(&[0x34, 0x12], 0, 0, Mode::Abs, &mut m),
            ((0x1234, 0), 0x0203)
        );
        assert_eq!(run(&[0xF0], 0x20, 0, Mode::Zpx, &mut m).0, (0x0010, 0));
        assert_eq!(run(&[0x80], 0, 1, Mode::Zpy, &mut m).0, (0x0081, 0));
        assert_eq!(run(&[0xFF, 0x10], 1, 0, Mode::Abx, &mut m).0, (0x1100, 1));
        assert_eq!(run(&[0xFF, 0x10], 0, 0, Mode::Abx, &mut m).0, (0x10FF, 0));
        assert_eq!(run(&[0x00, 0x20], 0, 5, Mode::Aby, &mut m).0, (0x2005, 0));
        assert_eq!(run(&[0x00], 0, 0, Mode::Rel, &mut m), ((0, 0), 0x0201));
    }

    #[test]
    fn indirect_modes() {
        let mut m = Ram::new();
        m.0[0xFF] = 0x34;
        m.0[0x00] = 0x12;
        assert_eq!(run(&[0xFE], 1, 0, Mode::Idx, &mut m).0, (0x1234, 0));
        assert_eq!(run(&[0xFF], 0, 1, Mode::Idy, &mut m).0, (0x1235, 0));
        m.0[0xFF] = 0xFF;
        assert_eq!(run(&[0xFF], 0, 1, Mode::Idy, &mut m).0, (0x1300, 1));
        m.0[0x20] = 0x00;
        m.0[0x21] = 0x30;
        assert_eq!(run(&[0x20], 0, 0, Mode::Zpi, &mut m).0, (0x3000, 0));
    }
}
