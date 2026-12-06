//! Types des romsets (GELÉS, utilisés par le fichier généré `romsets_data.rs`).
//! spec: docs/spec/05-romsets.md

/// Morceau d'un fichier copié dans la région. ROM_LOAD = un morceau ; ROM_CONTINUE ajoute un morceau
/// (suite du fichier, `file_offset` = octets déjà copiés).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Chunk {
    pub region_offset: u32,
    pub file_offset: u32,
    pub len: u32,
}

/// Un fichier de ROM. `file_len` = taille attendue du fichier (somme des morceaux) ; `crc` porte sur le fichier entier.
/// `interleaved` (ROM_LOAD16_BYTE) : l'octet i du morceau va à `region_offset + 2 * i`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rom {
    pub file: &'static str,
    pub file_len: u32,
    pub crc: u32,
    pub interleaved: bool,
    pub chunks: &'static [Chunk],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Region {
    /// Noms MAME : "maincpu", "audiocpu", "mcu", "char", "tiles1", "tiles2", "sprites", "oki".
    /// La région "proms" de MAME n'est pas utilisée : elle n'est pas listée.
    pub name: &'static str,
    /// Taille de la région ; les octets non chargés valent 0.
    pub size: u32,
    pub roms: &'static [Rom],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RomSet {
    pub name: &'static str,
    /// None pour le jeu parent.
    pub parent: Option<&'static str>,
    pub title: &'static str,
    pub maker: &'static str,
    /// Vide pour les jeux listés mais non pris en charge.
    pub regions: &'static [Region],
}

impl RomSet {
    pub fn supported(&self) -> bool {
        !self.regions.is_empty()
    }
    pub fn region(&self, name: &str) -> Option<&'static Region> {
        self.regions.iter().find(|r| r.name == name)
    }
}

/// Jeu connu, pris en charge ou non. Ordre de `SETS` : ordre d'affichage.
pub fn find_set(name: &str) -> Option<&'static RomSet> {
    crate::romsets_data::SETS.iter().find(|s| s.name == name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parent_set_regions() {
        let s = find_set("baddudes").unwrap();
        assert!(s.supported() && s.parent.is_none());
        let main = s.region("maincpu").unwrap();
        assert_eq!((main.size, main.roms.len()), (0x60000, 4));
        assert!(main.roms[1].interleaved);
        assert_eq!(main.roms[1].chunks[0].region_offset, 0x00001);
        assert_eq!(s.region("mcu").unwrap().roms[0].crc, 0x2A87_45D2);
        let t2 = s.region("tiles2").unwrap();
        assert_eq!(t2.roms[0].chunks.len(), 2);
        assert_eq!(t2.roms[0].chunks[1].region_offset, 0x00000);
        assert_eq!(t2.roms[0].chunks[1].file_offset, 0x08000);
        assert_eq!(s.region("sprites").unwrap().roms.len(), 8);
        assert!(s.region("proms").is_none());
    }

    #[test]
    fn every_chunk_fits_in_its_region() {
        for s in crate::romsets_data::SETS {
            for r in s.regions {
                for rom in r.roms {
                    let mut total = 0;
                    for c in rom.chunks {
                        let span = if rom.interleaved {
                            2 * c.len - 1
                        } else {
                            c.len
                        };
                        assert!(c.region_offset + span <= r.size, "{} {}", s.name, rom.file);
                        total += c.len;
                    }
                    assert_eq!(total, rom.file_len, "{} {}", s.name, rom.file);
                }
            }
        }
    }

    #[test]
    fn supported_and_unsupported_counts() {
        let all = crate::romsets_data::SETS;
        assert_eq!(all.len(), 4);
        assert_eq!(all.iter().filter(|s| s.supported()).count(), 2);
        assert_eq!(find_set("drgninja").unwrap().parent, Some("baddudes"));
        assert!(!find_set("drgninjab").unwrap().supported());
        assert!(find_set("hbarrel").is_none());
    }
}
