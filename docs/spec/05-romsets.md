# 05 — Romsets
Source : ref/mame/dec0.cpp lignes 2489-2580 (`ROM_START( baddudes )`, `ROM_START( drgninja )`) et 4362-4363, 4394, 4400 (GAME).
Données GÉNÉRÉES : `crates/bd-cart/src/romsets_data.rs` (tools/gen_romsets.py ; la gate vérifie qu'il est à jour).

## Sets
| Set | Parent | Pris en charge | Remarque |
|---|---|---|---|
| baddudes | — | oui | cible principale, toutes les cartes |
| drgninja | baddudes | oui | MCU `eg31.9a`, graphismes et son différents ; DIP vies différents (T903) |
| drgninjab, drgninjab2 | baddudes | non (listés) | bootlegs sans i8751 (simulation HLE ou 68705) : hors périmètre |

## Régions (noms MAME)
`maincpu` 0x60000 (ROM_LOAD16_BYTE : octet pair = fichier `...3c`/`...6c`, impair = `...3a`/`...6a` ; 0x20000-0x3FFFF vides),
`audiocpu` 0x10000 (ROM à 0x8000), `mcu` 0x1000, `char` 0x10000, `tiles1` 0x40000, `tiles2` 0x20000 (ROM_CONTINUE : les deux
moitiés de chaque fichier sont inversées), `sprites` 0x80000 (fichiers de 0x8000 suivis de trous), `oki` 0x40000 (0x10000 chargés).
`proms` n'est pas utilisée.

## Construction d'une région (`build_region`)
Région remplie de 0. Pour chaque `Rom` : lire le fichier, vérifier la taille (`file_len`) puis le CRC du fichier entier
(sauf `allow_bad_crc`), puis pour chaque `Chunk` : copier `len` octets à partir de `file_offset` ; si `interleaved`, l'octet i va à
`region_offset + 2 * i`, sinon à `region_offset + i`.

## Recherche des fichiers
Comme Double Dragon (ref/dd/dd-cart/src/source.rs) : dossier `roms_dir/<set>/`, puis `roms_dir/<set>.zip`, puis le parent
(`roms_dir/baddudes/`, `baddudes.zip`). Dans un zip, recherche par nom puis par CRC.

## Jeu chargé
```rust
pub struct Game {
    pub set: &'static RomSet,
    pub maincpu: Vec<u8>,  // 0x60000, octets dans l'ordre du bus (big-endian)
    pub audiocpu: Vec<u8>, // 0x10000
    pub mcu: Vec<u8>,      // 0x1000
    pub chars: Vec<u8>,    // 0x10000
    pub tiles1: Vec<u8>,   // 0x40000
    pub tiles2: Vec<u8>,   // 0x20000
    pub sprites: Vec<u8>,  // 0x80000
    pub oki: Vec<u8>,      // 0x40000
    pub dips: Dips,
}
```
`bd.toml` : comme `dd.toml` (ref/dd/dd-cart/src/config.rs), section `[dips]` : `baddudes = { dsw = 0x7FFF }` (un mot 16 bits).
