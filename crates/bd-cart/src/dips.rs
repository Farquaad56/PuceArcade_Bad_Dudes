//! DIP switches. Données de dec0.cpp, INPUT_PORTS(baddudes) et INPUT_PORTS(drgninja) (seules les vies diffèrent).
//! Mot DSW : octet bas = SW1 (banque 0), octet haut = SW2 (banque 1). Masques et valeurs ci-dessous sur 8 bits.

#[derive(Debug, Clone, Copy)]
pub struct DipSwitchDef {
    /// 0 = SW1 (monnayeurs, écran), 1 = SW2 (jeu).
    pub bank: usize,
    pub mask: u8,
    pub name: &'static str,
    /// (valeur des bits sous le masque, libellé).
    pub options: &'static [(u8, &'static str)],
}

pub const BANK_NAMES: [&str; 2] = ["SW1", "SW2"];

const COINS: &[(u8, &str)] = &[
    (0x00, "3 pièces / 1 crédit"),
    (0x01, "2 pièces / 1 crédit"),
    (0x03, "1 pièce / 1 crédit"),
    (0x02, "1 pièce / 2 crédits"),
];
const COINS_B: &[(u8, &str)] = &[
    (0x00, "3 pièces / 1 crédit"),
    (0x04, "2 pièces / 1 crédit"),
    (0x0C, "1 pièce / 1 crédit"),
    (0x08, "1 pièce / 2 crédits"),
];
const DIFFICULTY: &[(u8, &str)] = &[
    (0x08, "Facile"),
    (0x0C, "Normal"),
    (0x04, "Difficile"),
    (0x00, "Très difficile"),
];

/// Commun aux deux sets ; les vies sont dans `lives_switch`.
pub const DIP_SWITCHES: &[DipSwitchDef] = &[
    DipSwitchDef {
        bank: 0,
        mask: 0x03,
        name: "Coin A",
        options: COINS,
    },
    DipSwitchDef {
        bank: 0,
        mask: 0x0C,
        name: "Coin B",
        options: COINS_B,
    },
    DipSwitchDef {
        bank: 0,
        mask: 0x10,
        name: "Service Mode",
        options: &[(0x10, "Off"), (0x00, "On")],
    },
    DipSwitchDef {
        bank: 0,
        mask: 0x20,
        name: "Demo Sounds",
        options: &[(0x00, "Off"), (0x20, "On")],
    },
    DipSwitchDef {
        bank: 0,
        mask: 0x40,
        name: "Flip Screen",
        options: &[(0x40, "Off"), (0x00, "On")],
    },
    DipSwitchDef {
        bank: 1,
        mask: 0x0C,
        name: "Difficulty",
        options: DIFFICULTY,
    },
    DipSwitchDef {
        bank: 1,
        mask: 0x10,
        name: "Allow Continue",
        options: &[(0x10, "Oui"), (0x00, "Non")],
    },
];

const LIVES_BADDUDES: DipSwitchDef = DipSwitchDef {
    bank: 1,
    mask: 0x03,
    name: "Lives",
    options: &[
        (0x01, "1"),
        (0x03, "3"),
        (0x02, "5"),
        (0x00, "Infinies (triche)"),
    ],
};
const LIVES_DRGNINJA: DipSwitchDef = DipSwitchDef {
    bank: 1,
    mask: 0x03,
    name: "Lives",
    options: &[
        (0x01, "2"),
        (0x03, "3"),
        (0x02, "4"),
        (0x00, "Infinies (triche)"),
    ],
};

/// Réglage des vies du set (drgninja a ses propres valeurs).
pub fn lives_switch(set: &str) -> &'static DipSwitchDef {
    if set == "drgninja" {
        &LIVES_DRGNINJA
    } else {
        &LIVES_BADDUDES
    }
}

/// Valeur par défaut des deux banques (tous les réglages par défaut de MAME ; bits inutilisés à 1).
pub const DEFAULT_DSW: u16 = 0xFFFF;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_option_fits_its_mask() {
        for d in DIP_SWITCHES
            .iter()
            .chain([&LIVES_BADDUDES, &LIVES_DRGNINJA])
        {
            for (v, _) in d.options {
                assert_eq!(v & !d.mask, 0, "{}", d.name);
            }
        }
    }

    #[test]
    fn lives_per_set() {
        assert_eq!(lives_switch("baddudes").options[2].1, "5");
        assert_eq!(lives_switch("drgninja").options[2].1, "4");
    }
}
