//! Drapeaux et opérations arithmétiques (T201 complète).
use crate::regs::{R65c02, P_N, P_Z};

pub(crate) fn set_nz(c: &mut R65c02, v: u8) {
    c.p &= !(P_N | P_Z);
    c.p |= v & P_N;
    if v == 0 {
        c.p |= P_Z;
    }
}
