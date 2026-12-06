//! Tables du R65C02 (GELÉES). Mnémoniques et modes : ref/mame/dr65c02.lst (MAME, BSD-3-Clause) ;
//! durées de base : minimum observé dans tests-data/r65c02 (SingleStepTests rockwell65c02, MIT).
//! Suppléments (page franchie, branchement pris, mode décimal) : docs/spec/10-r65c02.md §Durées.
//! CB (WAI) et DB (STP) : comportement MAME, 3 cycles, hors vecteurs (spec §WAI/STP).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Imp,
    Acc,
    Imm,
    Zpg,
    Zpx,
    Zpy,
    Abs,
    Abx,
    Aby,
    Idx,
    Idy,
    Zpi,
    Ind,
    Iax,
    Rel,
    Zpb,
}

/// (mnémonique MAME sans suffixe de mode, mode d'adressage) par code.
pub const OPS: [(&str, Mode); 256] = [
    ("brk", Mode::Imp), // 00 brk_c_imp
    ("ora", Mode::Idx), // 01 ora_idx
    ("nop", Mode::Imm), // 02 nop_imm
    ("nop", Mode::Imp), // 03 nop_c_imp
    ("tsb", Mode::Zpg), // 04 tsb_zpg
    ("ora", Mode::Zpg), // 05 ora_zpg
    ("asl", Mode::Zpg), // 06 asl_c_zpg
    ("rmb", Mode::Zpg), // 07 rmb_bzp
    ("php", Mode::Imp), // 08 php_imp
    ("ora", Mode::Imm), // 09 ora_imm
    ("asl", Mode::Acc), // 0A asl_acc
    ("nop", Mode::Imp), // 0B nop_c_imp
    ("tsb", Mode::Abs), // 0C tsb_aba
    ("ora", Mode::Abs), // 0D ora_aba
    ("asl", Mode::Abs), // 0E asl_c_aba
    ("bbr", Mode::Zpb), // 0F bbr_zpb
    ("bpl", Mode::Rel), // 10 bpl_rel
    ("ora", Mode::Idy), // 11 ora_idy
    ("ora", Mode::Zpi), // 12 ora_zpi
    ("nop", Mode::Imp), // 13 nop_c_imp
    ("trb", Mode::Zpg), // 14 trb_zpg
    ("ora", Mode::Zpx), // 15 ora_zpx
    ("asl", Mode::Zpx), // 16 asl_c_zpx
    ("rmb", Mode::Zpg), // 17 rmb_bzp
    ("clc", Mode::Imp), // 18 clc_imp
    ("ora", Mode::Aby), // 19 ora_aby
    ("inc", Mode::Acc), // 1A inc_acc
    ("nop", Mode::Imp), // 1B nop_c_imp
    ("trb", Mode::Abs), // 1C trb_aba
    ("ora", Mode::Abx), // 1D ora_abx
    ("asl", Mode::Abx), // 1E asl_c_abx
    ("bbr", Mode::Zpb), // 1F bbr_zpb
    ("jsr", Mode::Abs), // 20 jsr_adr
    ("and", Mode::Idx), // 21 and_idx
    ("nop", Mode::Imm), // 22 nop_imm
    ("nop", Mode::Imp), // 23 nop_c_imp
    ("bit", Mode::Zpg), // 24 bit_zpg
    ("and", Mode::Zpg), // 25 and_zpg
    ("rol", Mode::Zpg), // 26 rol_c_zpg
    ("rmb", Mode::Zpg), // 27 rmb_bzp
    ("plp", Mode::Imp), // 28 plp_imp
    ("and", Mode::Imm), // 29 and_imm
    ("rol", Mode::Acc), // 2A rol_acc
    ("nop", Mode::Imp), // 2B nop_c_imp
    ("bit", Mode::Abs), // 2C bit_aba
    ("and", Mode::Abs), // 2D and_aba
    ("rol", Mode::Abs), // 2E rol_c_aba
    ("bbr", Mode::Zpb), // 2F bbr_zpb
    ("bmi", Mode::Rel), // 30 bmi_rel
    ("and", Mode::Idy), // 31 and_idy
    ("and", Mode::Zpi), // 32 and_zpi
    ("nop", Mode::Imp), // 33 nop_c_imp
    ("bit", Mode::Zpx), // 34 bit_zpx
    ("and", Mode::Zpx), // 35 and_zpx
    ("rol", Mode::Zpx), // 36 rol_c_zpx
    ("rmb", Mode::Zpg), // 37 rmb_bzp
    ("sec", Mode::Imp), // 38 sec_imp
    ("and", Mode::Aby), // 39 and_aby
    ("dec", Mode::Acc), // 3A dec_acc
    ("nop", Mode::Imp), // 3B nop_c_imp
    ("bit", Mode::Abx), // 3C bit_abx
    ("and", Mode::Abx), // 3D and_abx
    ("rol", Mode::Abx), // 3E rol_c_abx
    ("bbr", Mode::Zpb), // 3F bbr_zpb
    ("rti", Mode::Imp), // 40 rti_imp
    ("eor", Mode::Idx), // 41 eor_idx
    ("nop", Mode::Imm), // 42 nop_imm
    ("nop", Mode::Imp), // 43 nop_c_imp
    ("nop", Mode::Zpg), // 44 nop_zpg
    ("eor", Mode::Zpg), // 45 eor_zpg
    ("lsr", Mode::Zpg), // 46 lsr_c_zpg
    ("rmb", Mode::Zpg), // 47 rmb_bzp
    ("pha", Mode::Imp), // 48 pha_imp
    ("eor", Mode::Imm), // 49 eor_imm
    ("lsr", Mode::Acc), // 4A lsr_acc
    ("nop", Mode::Imp), // 4B nop_c_imp
    ("jmp", Mode::Abs), // 4C jmp_adr
    ("eor", Mode::Abs), // 4D eor_aba
    ("lsr", Mode::Abs), // 4E lsr_c_aba
    ("bbr", Mode::Zpb), // 4F bbr_zpb
    ("bvc", Mode::Rel), // 50 bvc_rel
    ("eor", Mode::Idy), // 51 eor_idy
    ("eor", Mode::Zpi), // 52 eor_zpi
    ("nop", Mode::Imp), // 53 nop_c_imp
    ("nop", Mode::Zpx), // 54 nop_zpx
    ("eor", Mode::Zpx), // 55 eor_zpx
    ("lsr", Mode::Zpx), // 56 lsr_c_zpx
    ("rmb", Mode::Zpg), // 57 rmb_bzp
    ("cli", Mode::Imp), // 58 cli_imp
    ("eor", Mode::Aby), // 59 eor_aby
    ("phy", Mode::Imp), // 5A phy_imp
    ("nop", Mode::Imp), // 5B nop_c_imp
    ("nop", Mode::Abs), // 5C nop_c_aba
    ("eor", Mode::Abx), // 5D eor_abx
    ("lsr", Mode::Abx), // 5E lsr_c_abx
    ("bbr", Mode::Zpb), // 5F bbr_zpb
    ("rts", Mode::Imp), // 60 rts_imp
    ("adc", Mode::Idx), // 61 adc_c_idx
    ("nop", Mode::Imm), // 62 nop_imm
    ("nop", Mode::Imp), // 63 nop_c_imp
    ("stz", Mode::Zpg), // 64 stz_zpg
    ("adc", Mode::Zpg), // 65 adc_c_zpg
    ("ror", Mode::Zpg), // 66 ror_c_zpg
    ("rmb", Mode::Zpg), // 67 rmb_bzp
    ("pla", Mode::Imp), // 68 pla_imp
    ("adc", Mode::Imm), // 69 adc_c_imm
    ("ror", Mode::Acc), // 6A ror_acc
    ("nop", Mode::Imp), // 6B nop_c_imp
    ("jmp", Mode::Ind), // 6C jmp_c_ind
    ("adc", Mode::Abs), // 6D adc_c_aba
    ("ror", Mode::Abs), // 6E ror_c_aba
    ("bbr", Mode::Zpb), // 6F bbr_zpb
    ("bvs", Mode::Rel), // 70 bvs_rel
    ("adc", Mode::Idy), // 71 adc_c_idy
    ("adc", Mode::Zpi), // 72 adc_c_zpi
    ("nop", Mode::Imp), // 73 nop_c_imp
    ("stz", Mode::Zpx), // 74 stz_zpx
    ("adc", Mode::Zpx), // 75 adc_c_zpx
    ("ror", Mode::Zpx), // 76 ror_c_zpx
    ("rmb", Mode::Zpg), // 77 rmb_bzp
    ("sei", Mode::Imp), // 78 sei_imp
    ("adc", Mode::Aby), // 79 adc_c_aby
    ("ply", Mode::Imp), // 7A ply_imp
    ("nop", Mode::Imp), // 7B nop_c_imp
    ("jmp", Mode::Iax), // 7C jmp_iax
    ("adc", Mode::Abx), // 7D adc_c_abx
    ("ror", Mode::Abx), // 7E ror_c_abx
    ("bbr", Mode::Zpb), // 7F bbr_zpb
    ("bra", Mode::Rel), // 80 bra_rel
    ("sta", Mode::Idx), // 81 sta_idx
    ("nop", Mode::Imm), // 82 nop_imm
    ("nop", Mode::Imp), // 83 nop_c_imp
    ("sty", Mode::Zpg), // 84 sty_zpg
    ("sta", Mode::Zpg), // 85 sta_zpg
    ("stx", Mode::Zpg), // 86 stx_zpg
    ("smb", Mode::Zpg), // 87 smb_bzp
    ("dey", Mode::Imp), // 88 dey_imp
    ("bit", Mode::Imm), // 89 bit_imm
    ("txa", Mode::Imp), // 8A txa_imp
    ("nop", Mode::Imp), // 8B nop_c_imp
    ("sty", Mode::Abs), // 8C sty_aba
    ("sta", Mode::Abs), // 8D sta_aba
    ("stx", Mode::Abs), // 8E stx_aba
    ("bbs", Mode::Zpb), // 8F bbs_zpb
    ("bcc", Mode::Rel), // 90 bcc_rel
    ("sta", Mode::Idy), // 91 sta_idy
    ("sta", Mode::Zpi), // 92 sta_zpi
    ("nop", Mode::Imp), // 93 nop_c_imp
    ("sty", Mode::Zpx), // 94 sty_zpx
    ("sta", Mode::Zpx), // 95 sta_zpx
    ("stx", Mode::Zpy), // 96 stx_zpy
    ("smb", Mode::Zpg), // 97 smb_bzp
    ("tya", Mode::Imp), // 98 tya_imp
    ("sta", Mode::Aby), // 99 sta_aby
    ("txs", Mode::Imp), // 9A txs_imp
    ("nop", Mode::Imp), // 9B nop_c_imp
    ("stz", Mode::Abs), // 9C stz_aba
    ("sta", Mode::Abx), // 9D sta_abx
    ("stz", Mode::Abx), // 9E stz_abx
    ("bbs", Mode::Zpb), // 9F bbs_zpb
    ("ldy", Mode::Imm), // A0 ldy_imm
    ("lda", Mode::Idx), // A1 lda_idx
    ("ldx", Mode::Imm), // A2 ldx_imm
    ("nop", Mode::Imp), // A3 nop_c_imp
    ("ldy", Mode::Zpg), // A4 ldy_zpg
    ("lda", Mode::Zpg), // A5 lda_zpg
    ("ldx", Mode::Zpg), // A6 ldx_zpg
    ("smb", Mode::Zpg), // A7 smb_bzp
    ("tay", Mode::Imp), // A8 tay_imp
    ("lda", Mode::Imm), // A9 lda_imm
    ("tax", Mode::Imp), // AA tax_imp
    ("nop", Mode::Imp), // AB nop_c_imp
    ("ldy", Mode::Abs), // AC ldy_aba
    ("lda", Mode::Abs), // AD lda_aba
    ("ldx", Mode::Abs), // AE ldx_aba
    ("bbs", Mode::Zpb), // AF bbs_zpb
    ("bcs", Mode::Rel), // B0 bcs_rel
    ("lda", Mode::Idy), // B1 lda_idy
    ("lda", Mode::Zpi), // B2 lda_zpi
    ("nop", Mode::Imp), // B3 nop_c_imp
    ("ldy", Mode::Zpx), // B4 ldy_zpx
    ("lda", Mode::Zpx), // B5 lda_zpx
    ("ldx", Mode::Zpy), // B6 ldx_zpy
    ("smb", Mode::Zpg), // B7 smb_bzp
    ("clv", Mode::Imp), // B8 clv_imp
    ("lda", Mode::Aby), // B9 lda_aby
    ("tsx", Mode::Imp), // BA tsx_imp
    ("nop", Mode::Imp), // BB nop_c_imp
    ("ldy", Mode::Abx), // BC ldy_abx
    ("lda", Mode::Abx), // BD lda_abx
    ("ldx", Mode::Aby), // BE ldx_aby
    ("bbs", Mode::Zpb), // BF bbs_zpb
    ("cpy", Mode::Imm), // C0 cpy_imm
    ("cmp", Mode::Idx), // C1 cmp_idx
    ("nop", Mode::Imm), // C2 nop_imm
    ("nop", Mode::Imp), // C3 nop_c_imp
    ("cpy", Mode::Zpg), // C4 cpy_zpg
    ("cmp", Mode::Zpg), // C5 cmp_zpg
    ("dec", Mode::Zpg), // C6 dec_c_zpg
    ("smb", Mode::Zpg), // C7 smb_bzp
    ("iny", Mode::Imp), // C8 iny_imp
    ("cmp", Mode::Imm), // C9 cmp_imm
    ("dex", Mode::Imp), // CA dex_imp
    ("wai", Mode::Imp), // CB wai_imp
    ("cpy", Mode::Abs), // CC cpy_aba
    ("cmp", Mode::Abs), // CD cmp_aba
    ("dec", Mode::Abs), // CE dec_c_aba
    ("bbs", Mode::Zpb), // CF bbs_zpb
    ("bne", Mode::Rel), // D0 bne_rel
    ("cmp", Mode::Idy), // D1 cmp_idy
    ("cmp", Mode::Zpi), // D2 cmp_zpi
    ("nop", Mode::Imp), // D3 nop_c_imp
    ("nop", Mode::Zpx), // D4 nop_zpx
    ("cmp", Mode::Zpx), // D5 cmp_zpx
    ("dec", Mode::Zpx), // D6 dec_c_zpx
    ("smb", Mode::Zpg), // D7 smb_bzp
    ("cld", Mode::Imp), // D8 cld_imp
    ("cmp", Mode::Aby), // D9 cmp_aby
    ("phx", Mode::Imp), // DA phx_imp
    ("stp", Mode::Imp), // DB stp_imp
    ("nop", Mode::Abx), // DC nop_c_abx
    ("cmp", Mode::Abx), // DD cmp_abx
    ("dec", Mode::Abx), // DE dec_c_abx
    ("bbs", Mode::Zpb), // DF bbs_zpb
    ("cpx", Mode::Imm), // E0 cpx_imm
    ("sbc", Mode::Idx), // E1 sbc_c_idx
    ("nop", Mode::Imm), // E2 nop_imm
    ("nop", Mode::Imp), // E3 nop_c_imp
    ("cpx", Mode::Zpg), // E4 cpx_zpg
    ("sbc", Mode::Zpg), // E5 sbc_c_zpg
    ("inc", Mode::Zpg), // E6 inc_c_zpg
    ("smb", Mode::Zpg), // E7 smb_bzp
    ("inx", Mode::Imp), // E8 inx_imp
    ("sbc", Mode::Imm), // E9 sbc_c_imm
    ("nop", Mode::Imp), // EA nop_imp
    ("nop", Mode::Imp), // EB nop_c_imp
    ("cpx", Mode::Abs), // EC cpx_aba
    ("sbc", Mode::Abs), // ED sbc_c_aba
    ("inc", Mode::Abs), // EE inc_c_aba
    ("bbs", Mode::Zpb), // EF bbs_zpb
    ("beq", Mode::Rel), // F0 beq_rel
    ("sbc", Mode::Idy), // F1 sbc_c_idy
    ("sbc", Mode::Zpi), // F2 sbc_c_zpi
    ("nop", Mode::Imp), // F3 nop_c_imp
    ("nop", Mode::Zpx), // F4 nop_zpx
    ("sbc", Mode::Zpx), // F5 sbc_c_zpx
    ("inc", Mode::Zpx), // F6 inc_c_zpx
    ("smb", Mode::Zpg), // F7 smb_bzp
    ("sed", Mode::Imp), // F8 sed_imp
    ("sbc", Mode::Aby), // F9 sbc_c_aby
    ("plx", Mode::Imp), // FA plx_imp
    ("nop", Mode::Imp), // FB nop_c_imp
    ("nop", Mode::Abx), // FC nop_c_abx
    ("sbc", Mode::Abx), // FD sbc_c_abx
    ("inc", Mode::Abx), // FE inc_c_abx
    ("bbs", Mode::Zpb), // FF bbs_zpb
];

/// Durée de base en cycles (horloge 1,5 MHz).
pub const BASE_CYCLES: [u8; 256] = [
    7, 6, 2, 1, 5, 3, 5, 5, 3, 2, 2, 1, 6, 4, 6, 5,
    2, 5, 5, 1, 5, 4, 6, 5, 2, 4, 2, 1, 6, 4, 6, 5,
    6, 6, 2, 1, 3, 3, 5, 5, 4, 2, 2, 1, 4, 4, 6, 5,
    2, 5, 5, 1, 4, 4, 6, 5, 2, 4, 2, 1, 4, 4, 6, 5,
    6, 6, 2, 1, 3, 3, 5, 5, 3, 2, 2, 1, 3, 4, 6, 5,
    2, 5, 5, 1, 4, 4, 6, 5, 2, 4, 3, 1, 4, 4, 6, 5,
    6, 6, 2, 1, 3, 3, 5, 5, 4, 2, 2, 1, 6, 4, 6, 5,
    2, 5, 5, 1, 4, 4, 6, 5, 2, 4, 4, 1, 6, 4, 6, 5,
    3, 6, 2, 1, 3, 3, 3, 5, 2, 2, 2, 1, 4, 4, 4, 5,
    2, 6, 5, 1, 4, 4, 4, 5, 2, 5, 2, 1, 4, 5, 5, 5,
    2, 6, 2, 1, 3, 3, 3, 5, 2, 2, 2, 1, 4, 4, 4, 5,
    2, 5, 5, 1, 4, 4, 4, 5, 2, 4, 2, 1, 4, 4, 4, 5,
    2, 6, 2, 1, 3, 3, 5, 5, 2, 2, 2, 3, 4, 4, 6, 5,
    2, 5, 5, 1, 4, 4, 6, 5, 2, 4, 3, 3, 4, 4, 7, 5,
    2, 6, 2, 1, 3, 3, 5, 5, 2, 2, 2, 1, 4, 4, 6, 5,
    2, 5, 5, 1, 4, 4, 6, 5, 2, 4, 4, 1, 4, 4, 7, 5,
];

/// Codes dont la durée varie dans les vecteurs (au moins un cas > BASE_CYCLES).
pub const VARIABLE: [bool; 256] = [
    false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, true,
    true, true, false, false, false, false, false, false, false, true, false, false, false, true, true, true,
    false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, true,
    true, true, false, false, false, false, false, false, false, true, false, false, true, true, true, true,
    false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, true,
    true, true, false, false, false, false, false, false, false, true, false, false, false, true, true, true,
    false, true, false, false, false, true, false, false, false, true, false, false, false, true, false, true,
    true, true, true, false, false, true, false, false, false, true, false, false, false, true, true, true,
    true, false, false, false, false, false, false, false, false, false, false, false, false, false, false, true,
    true, false, false, false, false, false, false, false, false, false, false, false, false, false, false, true,
    false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, true,
    true, true, false, false, false, false, false, false, false, true, false, false, true, true, true, true,
    false, false, false, false, false, false, false, false, false, false, false, true, false, false, false, true,
    true, true, false, false, false, false, false, false, false, true, false, true, false, true, false, true,
    false, true, false, false, false, true, false, false, false, true, false, false, false, true, false, true,
    true, true, true, false, false, true, false, false, false, true, false, false, false, true, false, true,
];
