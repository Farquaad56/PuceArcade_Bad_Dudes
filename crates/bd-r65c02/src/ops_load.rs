//! LDA/LDX/LDY, STA/STX/STY/STZ.
use crate::addressing::ea;
use crate::alu::set_nz;
use crate::bus::Bus;
use crate::regs::R65c02;
use crate::tables::OPS;

pub(crate) fn try_op<B: Bus>(c: &mut R65c02, bus: &mut B, op: u8) -> Option<u32> {
    let (name, mode) = OPS[usize::from(op)];
    match name {
        "lda" | "ldx" | "ldy" => {
            let (a, cross) = ea(c, bus, mode);
            let v = bus.read(a);
            match name {
                "lda" => c.a = v,
                "ldx" => c.x = v,
                _ => c.y = v,
            }
            set_nz(c, v);
            Some(cross)
        }
        "sta" | "stx" | "sty" | "stz" => {
            let (a, _) = ea(c, bus, mode);
            let v = match name {
                "sta" => c.a,
                "stx" => c.x,
                "sty" => c.y,
                _ => 0,
            };
            bus.write(a, v);
            Some(0)
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use crate::regs::{R65c02, P_N, P_Z};
    use crate::testutil::Ram;

    fn run(prog: &[u8], setup: impl Fn(&mut R65c02, &mut Ram)) -> (R65c02, Ram, u32) {
        let mut m = Ram::new();
        m.load(0x0200, prog);
        let mut c = R65c02::new();
        c.pc = 0x0200;
        setup(&mut c, &mut m);
        let n = c.step(&mut m);
        (c, m, n)
    }

    #[test]
    fn loads() {
        let (c, _, n) = run(&[0xA9, 0x80], |_, _| {});
        assert_eq!(
            (c.a, c.p & P_N, c.p & P_Z, n, c.pc),
            (0x80, P_N, 0, 2, 0x0202)
        );
        let (c, _, _) = run(&[0xA2, 0x00], |_, _| {});
        assert_eq!((c.x, c.p & P_Z), (0, P_Z));
        let (c, _, n) = run(&[0xBD, 0xFF, 0x10], |c, m| {
            (c.x, m.0[0x11FE]) = (0xFF, 0x5A)
        });
        assert_eq!((c.a, n), (0x5A, 5));
        let (c, _, n) = run(&[0xBD, 0xFF, 0x10], |c, m| {
            (c.x, m.0[0x1100]) = (0x01, 0x33)
        });
        assert_eq!((c.a, n), (0x33, 5));
        let (_, _, n) = run(&[0xBD, 0xFF, 0x10], |c, _| c.x = 0);
        assert_eq!(n, 4);
        let (c, _, n) = run(&[0xB2, 0x20], |_, m| {
            (m.0[0x20], m.0[0x21], m.0[0x3000]) = (0, 0x30, 0x42)
        });
        assert_eq!((c.a, n), (0x42, 5));
        let (c, _, _) = run(&[0xB1, 0xFF], |c, m| {
            (m.0[0xFF], m.0[0], c.y, m.0[0x1235]) = (0x34, 0x12, 1, 0x77)
        });
        assert_eq!(c.a, 0x77);
    }

    #[test]
    fn stores() {
        let (_, m, n) = run(&[0x9D, 0xFF, 0x10], |c, _| (c.x, c.a) = (1, 0x77));
        assert_eq!((m.0[0x1100], n), (0x77, 5));
        let (_, m, n) = run(&[0x64, 0x10], |_, m| m.0[0x10] = 0x99);
        assert_eq!((m.0[0x10], n), (0, 3));
    }
}
