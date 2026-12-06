//! FICHIER GÉNÉRÉ par tools/gen_romsets.py — ne pas modifier.
// license:BSD-3-Clause (données issues de MAME, src/mame/dataeast/dec0.cpp)

use crate::romset::{Chunk, Region, Rom, RomSet};

pub const SETS: &[RomSet] = &[
    RomSet {
        name: "baddudes",
        parent: None,
        title: "Bad Dudes vs. Dragonninja (US, revision 1)",
        maker: "Data East USA",
        regions: &[
            Region { name: "maincpu", size: 0x60000, roms: &[
                Rom { file: "ei04-1.3c", file_len: 0x10000, crc: 0x4BF158A7, interleaved: true, chunks: &[Chunk { region_offset: 0x00000, file_offset: 0x00000, len: 0x10000 }] },
                Rom { file: "ei01-1.3a", file_len: 0x10000, crc: 0x74F5110C, interleaved: true, chunks: &[Chunk { region_offset: 0x00001, file_offset: 0x00000, len: 0x10000 }] },
                Rom { file: "ei06.6c", file_len: 0x10000, crc: 0x3FF8DA57, interleaved: true, chunks: &[Chunk { region_offset: 0x40000, file_offset: 0x00000, len: 0x10000 }] },
                Rom { file: "ei03.6a", file_len: 0x10000, crc: 0xF8F2BD94, interleaved: true, chunks: &[Chunk { region_offset: 0x40001, file_offset: 0x00000, len: 0x10000 }] },
            ] },
            Region { name: "audiocpu", size: 0x10000, roms: &[
                Rom { file: "ei07.8a", file_len: 0x08000, crc: 0x9FB1EF4B, interleaved: false, chunks: &[Chunk { region_offset: 0x08000, file_offset: 0x00000, len: 0x08000 }] },
            ] },
            Region { name: "mcu", size: 0x01000, roms: &[
                Rom { file: "ei31.9a", file_len: 0x01000, crc: 0x2A8745D2, interleaved: false, chunks: &[Chunk { region_offset: 0x00000, file_offset: 0x00000, len: 0x01000 }] },
            ] },
            Region { name: "char", size: 0x10000, roms: &[
                Rom { file: "ei25.15h", file_len: 0x08000, crc: 0xBCF59A69, interleaved: false, chunks: &[Chunk { region_offset: 0x00000, file_offset: 0x00000, len: 0x08000 }] },
                Rom { file: "ei26.16h", file_len: 0x08000, crc: 0x9AFF67B8, interleaved: false, chunks: &[Chunk { region_offset: 0x08000, file_offset: 0x00000, len: 0x08000 }] },
            ] },
            Region { name: "tiles1", size: 0x40000, roms: &[
                Rom { file: "ei18.14d", file_len: 0x10000, crc: 0x05CFC3E5, interleaved: false, chunks: &[Chunk { region_offset: 0x00000, file_offset: 0x00000, len: 0x10000 }] },
                Rom { file: "ei20.17d", file_len: 0x10000, crc: 0xE11E988F, interleaved: false, chunks: &[Chunk { region_offset: 0x10000, file_offset: 0x00000, len: 0x10000 }] },
                Rom { file: "ei22.14f", file_len: 0x10000, crc: 0xB893D880, interleaved: false, chunks: &[Chunk { region_offset: 0x20000, file_offset: 0x00000, len: 0x10000 }] },
                Rom { file: "ei24.17f", file_len: 0x10000, crc: 0x6F226DDA, interleaved: false, chunks: &[Chunk { region_offset: 0x30000, file_offset: 0x00000, len: 0x10000 }] },
            ] },
            Region { name: "tiles2", size: 0x20000, roms: &[
                Rom { file: "ei30.9h", file_len: 0x10000, crc: 0x982DA0D1, interleaved: false, chunks: &[Chunk { region_offset: 0x08000, file_offset: 0x00000, len: 0x08000 }, Chunk { region_offset: 0x00000, file_offset: 0x08000, len: 0x08000 }] },
                Rom { file: "ei28.9f", file_len: 0x10000, crc: 0xF01EBB3B, interleaved: false, chunks: &[Chunk { region_offset: 0x18000, file_offset: 0x00000, len: 0x08000 }, Chunk { region_offset: 0x10000, file_offset: 0x08000, len: 0x08000 }] },
            ] },
            Region { name: "sprites", size: 0x80000, roms: &[
                Rom { file: "ei15.16c", file_len: 0x10000, crc: 0xA38A7D30, interleaved: false, chunks: &[Chunk { region_offset: 0x00000, file_offset: 0x00000, len: 0x10000 }] },
                Rom { file: "ei16.17c", file_len: 0x08000, crc: 0x17E42633, interleaved: false, chunks: &[Chunk { region_offset: 0x10000, file_offset: 0x00000, len: 0x08000 }] },
                Rom { file: "ei11.16a", file_len: 0x10000, crc: 0x3A77326C, interleaved: false, chunks: &[Chunk { region_offset: 0x20000, file_offset: 0x00000, len: 0x10000 }] },
                Rom { file: "ei12.17a", file_len: 0x08000, crc: 0xFEA2A134, interleaved: false, chunks: &[Chunk { region_offset: 0x30000, file_offset: 0x00000, len: 0x08000 }] },
                Rom { file: "ei13.13c", file_len: 0x10000, crc: 0xE5AE2751, interleaved: false, chunks: &[Chunk { region_offset: 0x40000, file_offset: 0x00000, len: 0x10000 }] },
                Rom { file: "ei14.14c", file_len: 0x08000, crc: 0xE83C760A, interleaved: false, chunks: &[Chunk { region_offset: 0x50000, file_offset: 0x00000, len: 0x08000 }] },
                Rom { file: "ei09.13a", file_len: 0x10000, crc: 0x6901E628, interleaved: false, chunks: &[Chunk { region_offset: 0x60000, file_offset: 0x00000, len: 0x10000 }] },
                Rom { file: "ei10.14a", file_len: 0x08000, crc: 0xEEEE8A1A, interleaved: false, chunks: &[Chunk { region_offset: 0x70000, file_offset: 0x00000, len: 0x08000 }] },
            ] },
            Region { name: "oki", size: 0x40000, roms: &[
                Rom { file: "ei08.2c", file_len: 0x10000, crc: 0x3C87463E, interleaved: false, chunks: &[Chunk { region_offset: 0x00000, file_offset: 0x00000, len: 0x10000 }] },
            ] },
        ],
    },
    RomSet {
        name: "drgninja",
        parent: Some("baddudes"),
        title: "Dragonninja (Japan, revision 1)",
        maker: "Data East Corporation",
        regions: &[
            Region { name: "maincpu", size: 0x60000, roms: &[
                Rom { file: "eg04-1.3c", file_len: 0x10000, crc: 0x41B8B3F8, interleaved: true, chunks: &[Chunk { region_offset: 0x00000, file_offset: 0x00000, len: 0x10000 }] },
                Rom { file: "eg01-1.3a", file_len: 0x10000, crc: 0xE08E6885, interleaved: true, chunks: &[Chunk { region_offset: 0x00001, file_offset: 0x00000, len: 0x10000 }] },
                Rom { file: "eg06.6c", file_len: 0x10000, crc: 0x2B81FAF7, interleaved: true, chunks: &[Chunk { region_offset: 0x40000, file_offset: 0x00000, len: 0x10000 }] },
                Rom { file: "eg03.6a", file_len: 0x10000, crc: 0xC52C2E9D, interleaved: true, chunks: &[Chunk { region_offset: 0x40001, file_offset: 0x00000, len: 0x10000 }] },
            ] },
            Region { name: "audiocpu", size: 0x10000, roms: &[
                Rom { file: "eg07.8a", file_len: 0x08000, crc: 0x001D2F51, interleaved: false, chunks: &[Chunk { region_offset: 0x08000, file_offset: 0x00000, len: 0x08000 }] },
            ] },
            Region { name: "mcu", size: 0x01000, roms: &[
                Rom { file: "eg31.9a", file_len: 0x01000, crc: 0x657AAB2D, interleaved: false, chunks: &[Chunk { region_offset: 0x00000, file_offset: 0x00000, len: 0x01000 }] },
            ] },
            Region { name: "char", size: 0x10000, roms: &[
                Rom { file: "eg25.15h", file_len: 0x08000, crc: 0x6791BC20, interleaved: false, chunks: &[Chunk { region_offset: 0x00000, file_offset: 0x00000, len: 0x08000 }] },
                Rom { file: "eg26.16h", file_len: 0x08000, crc: 0x5D75FC8F, interleaved: false, chunks: &[Chunk { region_offset: 0x08000, file_offset: 0x00000, len: 0x08000 }] },
            ] },
            Region { name: "tiles1", size: 0x40000, roms: &[
                Rom { file: "eg18.14d", file_len: 0x10000, crc: 0x05CFC3E5, interleaved: false, chunks: &[Chunk { region_offset: 0x00000, file_offset: 0x00000, len: 0x10000 }] },
                Rom { file: "eg20.17d", file_len: 0x10000, crc: 0xE11E988F, interleaved: false, chunks: &[Chunk { region_offset: 0x10000, file_offset: 0x00000, len: 0x10000 }] },
                Rom { file: "eg22.14f", file_len: 0x10000, crc: 0xB893D880, interleaved: false, chunks: &[Chunk { region_offset: 0x20000, file_offset: 0x00000, len: 0x10000 }] },
                Rom { file: "eg24.17f", file_len: 0x10000, crc: 0x6F226DDA, interleaved: false, chunks: &[Chunk { region_offset: 0x30000, file_offset: 0x00000, len: 0x10000 }] },
            ] },
            Region { name: "tiles2", size: 0x20000, roms: &[
                Rom { file: "eg30.9h", file_len: 0x10000, crc: 0x2438E67E, interleaved: false, chunks: &[Chunk { region_offset: 0x08000, file_offset: 0x00000, len: 0x08000 }, Chunk { region_offset: 0x00000, file_offset: 0x08000, len: 0x08000 }] },
                Rom { file: "eg28.9f", file_len: 0x10000, crc: 0x5C692AB3, interleaved: false, chunks: &[Chunk { region_offset: 0x18000, file_offset: 0x00000, len: 0x08000 }, Chunk { region_offset: 0x10000, file_offset: 0x08000, len: 0x08000 }] },
            ] },
            Region { name: "sprites", size: 0x80000, roms: &[
                Rom { file: "eg15.16c", file_len: 0x10000, crc: 0x5617D67F, interleaved: false, chunks: &[Chunk { region_offset: 0x00000, file_offset: 0x00000, len: 0x10000 }] },
                Rom { file: "eg16.17c", file_len: 0x08000, crc: 0x17E42633, interleaved: false, chunks: &[Chunk { region_offset: 0x10000, file_offset: 0x00000, len: 0x08000 }] },
                Rom { file: "eg11.16a", file_len: 0x10000, crc: 0xBA83E8D8, interleaved: false, chunks: &[Chunk { region_offset: 0x20000, file_offset: 0x00000, len: 0x10000 }] },
                Rom { file: "eg12.17a", file_len: 0x08000, crc: 0xFEA2A134, interleaved: false, chunks: &[Chunk { region_offset: 0x30000, file_offset: 0x00000, len: 0x08000 }] },
                Rom { file: "eg13.13c", file_len: 0x10000, crc: 0xFD91E08E, interleaved: false, chunks: &[Chunk { region_offset: 0x40000, file_offset: 0x00000, len: 0x10000 }] },
                Rom { file: "eg14.14c", file_len: 0x08000, crc: 0xE83C760A, interleaved: false, chunks: &[Chunk { region_offset: 0x50000, file_offset: 0x00000, len: 0x08000 }] },
                Rom { file: "eg09.13a", file_len: 0x10000, crc: 0x601B7B23, interleaved: false, chunks: &[Chunk { region_offset: 0x60000, file_offset: 0x00000, len: 0x10000 }] },
                Rom { file: "eg10.14a", file_len: 0x08000, crc: 0xEEEE8A1A, interleaved: false, chunks: &[Chunk { region_offset: 0x70000, file_offset: 0x00000, len: 0x08000 }] },
            ] },
            Region { name: "oki", size: 0x40000, roms: &[
                Rom { file: "eg08.2c", file_len: 0x10000, crc: 0x92F2C916, interleaved: false, chunks: &[Chunk { region_offset: 0x00000, file_offset: 0x00000, len: 0x10000 }] },
            ] },
        ],
    },
    RomSet {
        name: "drgninjab",
        parent: Some("baddudes"),
        title: "Dragonninja (bootleg)",
        maker: "bootleg",
        regions: &[],
    },
    RomSet {
        name: "drgninjab2",
        parent: Some("baddudes"),
        title: "Dragonninja (bootleg with 68705)",
        maker: "bootleg",
        regions: &[],
    },
];
