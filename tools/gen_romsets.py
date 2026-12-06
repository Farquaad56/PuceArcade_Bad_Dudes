#!/usr/bin/env python3
"""Génère crates/bd-cart/src/romsets_data.rs depuis ref/mame/dec0.cpp (lu comme du texte).
Usage : python tools/gen_romsets.py          (écrit le fichier)
        python tools/gen_romsets.py --check  (échoue si le fichier diffère)
Gère ROM_LOAD, ROM_LOAD16_BYTE (octets entrelacés) et ROM_CONTINUE (suite du fichier précédent)."""
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
SRC = ROOT / "ref" / "mame" / "dec0.cpp"
OUT = ROOT / "crates" / "bd-cart" / "src" / "romsets_data.rs"
SUPPORTED = ["baddudes", "drgninja"]
UNSUPPORTED = ["drgninjab", "drgninjab2"]
CRC = r"\s*(?:BAD_DUMP\s+)?CRC\(([0-9a-f]+)\)"


def rom_blocks(text):
    return {m.group(1): m.group(2) for m in
            re.finditer(r"ROM_START\(\s*(\w+)\s*\)(.*?)ROM_END", text, re.S)}


def games(text):
    pat = re.compile(r'^GAME\(\s*\d+,\s*(\w+),\s*(\w+),.*?ROT0,\s*"([^"]*)",\s*"([^"]*)"', re.M)
    return {m.group(1): (m.group(2), m.group(3), m.group(4)) for m in pat.finditer(text)}


def regions(block, name):
    """[(région, taille, [(fichier, crc, entrelacé, [(off_région, off_fichier, longueur)])])]"""
    out = []
    for line in block.splitlines():
        line = line.split("//")[0].split("/*")[0].strip()
        if not line:
            continue
        if m := re.match(r'ROM_REGION\(\s*(0x[0-9a-fA-F]+),\s*"(\w+)"', line):
            out.append((m.group(2), int(m.group(1), 16), []))
        elif m := re.match(r'ROM_LOAD(16_BYTE)?\(\s*"([^"]+)",\s*(0x[0-9a-fA-F]+),\s*(0x[0-9a-fA-F]+),' + CRC, line):
            ln = int(m.group(4), 16)
            out[-1][2].append([m.group(2), int(m.group(5), 16), m.group(1) is not None,
                               [(int(m.group(3), 16), 0, ln)]])
        elif m := re.match(r'ROM_CONTINUE\(\s*(0x[0-9a-fA-F]+),\s*(0x[0-9a-fA-F]+)\s*\)', line):
            rom = out[-1][2][-1]
            done = sum(c[2] for c in rom[3])
            rom[3].append((int(m.group(1), 16), done, int(m.group(2), 16)))
        else:
            sys.exit(f"{name} : instruction non gérée : {line}")
    return [r for r in out if r[0] != "proms"]


def render(text):
    blocks, info = rom_blocks(text), games(text)
    lines = ["//! FICHIER GÉNÉRÉ par tools/gen_romsets.py — ne pas modifier.",
             "// license:BSD-3-Clause (données issues de MAME, src/mame/dataeast/dec0.cpp)",
             "", "use crate::romset::{Chunk, Region, Rom, RomSet};", "",
             "pub const SETS: &[RomSet] = &["]
    for name in SUPPORTED + UNSUPPORTED:
        parent, maker, title = info[name]
        parent = "None" if parent == "0" else f'Some("{parent}")'
        lines += ["    RomSet {", f'        name: "{name}",', f"        parent: {parent},",
                  f'        title: "{title}",', f'        maker: "{maker}",']
        if name in UNSUPPORTED:
            lines += ["        regions: &[],", "    },"]
            continue
        lines.append("        regions: &[")
        for rname, size, roms in regions(blocks[name], name):
            lines.append(f'            Region {{ name: "{rname}", size: 0x{size:05X}, roms: &[')
            for f, crc, inter, chunks in roms:
                cs = ", ".join(f"Chunk {{ region_offset: 0x{a:05X}, file_offset: 0x{b:05X}, len: 0x{c:05X} }}"
                               for a, b, c in chunks)
                total = sum(c[2] for c in chunks)
                lines.append(f'                Rom {{ file: "{f}", file_len: 0x{total:05X}, crc: 0x{crc:08X}, '
                             f"interleaved: {'true' if inter else 'false'}, chunks: &[{cs}] }},")
            lines.append("            ] },")
        lines += ["        ],", "    },"]
    lines.append("];")
    return "\n".join(lines) + "\n"


def main():
    new = render(SRC.read_text(encoding="utf-8"))
    if "--check" in sys.argv:
        old = OUT.read_text(encoding="utf-8").replace("\r\n", "\n") if OUT.exists() else ""
        if old != new:
            sys.exit("romsets_data.rs n'est pas à jour (python tools/gen_romsets.py)")
        return
    OUT.write_text(new, encoding="utf-8", newline="\n")


if __name__ == "__main__":
    main()
