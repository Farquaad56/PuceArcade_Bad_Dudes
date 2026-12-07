//! Comparaison avec les vecteurs SingleStepTests rockwell65c02 : registres, octets écrits, durée. GELÉ.
//! Format : tests-data/r65c02/README.md. Les lectures du bus ne sont pas comparées. CB et DB sont exclus.
#![allow(dead_code)]

use std::collections::BTreeMap;

use bd_r65c02::{Bus, R65c02};

struct Ram {
    mem: Vec<u8>,
    written: BTreeMap<u16, u8>,
}

impl Bus for Ram {
    fn read(&mut self, a: u16) -> u8 {
        self.mem[usize::from(a)]
    }
    fn write(&mut self, a: u16, v: u8) {
        self.written.insert(a, v);
        self.mem[usize::from(a)] = v;
    }
}

fn hex(s: &str) -> u16 {
    u16::from_str_radix(s, 16).expect("hexadécimal")
}

fn cpu_from(regs: &str) -> R65c02 {
    let v: Vec<u16> = regs.split_whitespace().map(hex).collect();
    let mut c = R65c02::new();
    (c.a, c.x, c.y, c.s, c.p) = (v[0] as u8, v[1] as u8, v[2] as u8, v[3] as u8, v[4] as u8);
    c.pc = v[5];
    c
}

fn regs_of(c: &R65c02) -> String {
    format!(
        "{:02x} {:02x} {:02x} {:02x} {:02x} {:04x}",
        c.a, c.x, c.y, c.s, c.p, c.pc
    )
}

fn check_case(line: &str) -> Result<(), String> {
    let f: Vec<&str> = line.split('|').map(str::trim).collect();
    let mut c = cpu_from(f[1]);
    let mut ram = Ram {
        mem: vec![0; 0x1_0000],
        written: BTreeMap::new(),
    };
    for p in f[2].split_whitespace() {
        let (a, v) = p.split_once(':').expect("adresse:valeur");
        ram.mem[usize::from(hex(a))] = hex(v) as u8;
    }
    let want_cycles: u32 = f[5].parse().expect("durée");
    let cycles = c.step(&mut ram);
    let report = |what: &str, want: String, got: String| {
        Err(format!(
            "{what}\n  code {} registres de départ {}\n  mémoire {}\n  attendu {want}\n  obtenu  {got}",
            f[0], f[1], f[2]
        ))
    };
    if regs_of(&c) != f[3] {
        return report("registres", f[3].to_string(), regs_of(&c));
    }
    let got: Vec<String> = ram
        .written
        .iter()
        .map(|(a, v)| format!("{a:04x}:{v:02x}"))
        .collect();
    if got.join(" ") != f[4] {
        return report("octets écrits", f[4].to_string(), got.join(" "));
    }
    if cycles != want_cycles {
        return report("durée", want_cycles.to_string(), cycles.to_string());
    }
    Ok(())
}

fn cases() -> String {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests-data/r65c02/instr.txt"
    );
    std::fs::read_to_string(path).expect("tests-data/r65c02/instr.txt")
}

/// Rejoue tous les cas des codes donnés (deux chiffres hexadécimaux minuscules). S'arrête au premier cas faux.
pub fn run_opcodes(codes: &[&str]) {
    let text = cases();
    let mut n = 0;
    for code in codes {
        assert!(
            *code != "cb" && *code != "db",
            "CB et DB sont hors vecteurs (spec 10)"
        );
        for line in text.lines().filter(|l| l.starts_with(&format!("{code} "))) {
            if let Err(e) = check_case(line) {
                panic!("{e}");
            }
            n += 1;
        }
    }
    assert_eq!(n, codes.len() * 25, "nombre de cas");
}

/// Rejoue les 254 codes (tous sauf CB et DB) et rend (réussis, échoués, premier échec).
pub fn run_all() -> (u32, u32, Option<String>) {
    let text = cases();
    let (mut pass, mut fail, mut first) = (0, 0, None);
    for line in text.lines() {
        if line.starts_with("cb ") || line.starts_with("db ") {
            continue;
        }
        match check_case(line) {
            Ok(()) => pass += 1,
            Err(e) => {
                fail += 1;
                first.get_or_insert(e);
            }
        }
    }
    (pass, fail, first)
}
