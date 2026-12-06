#!/usr/bin/env python3
"""Produit tests-data/r65c02/instr.txt depuis SingleStepTests/65x02 (rockwell65c02/v1, licence MIT).
Outil amont : réseau nécessaire, le codeur ne le lance jamais.
Usage : python tools/oracle/sst_r65c02.py [cas_par_code=25]
Lit seulement le début de chaque fichier (requête HTTP Range) et garde les N premiers cas complets."""
import json, pathlib, sys, urllib.request

ROOT = pathlib.Path(__file__).resolve().parents[2]
URL = "https://raw.githubusercontent.com/SingleStepTests/65x02/main/rockwell65c02/v1/{:02x}.json"
N = int(sys.argv[1]) if len(sys.argv) > 1 else 25


def first_cases(op, n):
    req = urllib.request.Request(URL.format(op), headers={"Range": "bytes=0-120000"})
    text = urllib.request.urlopen(req, timeout=60).read().decode()
    dec, i, out = json.JSONDecoder(), text.index("[") + 1, []
    while len(out) < n:
        while text[i] in " ,\r\n\t":
            i += 1
        obj, i = dec.raw_decode(text, i)
        out.append(obj)
    return out


def regs(s):
    return f"{s['a']:02x} {s['x']:02x} {s['y']:02x} {s['s']:02x} {s['p']:02x} {s['pc']:04x}"


def line(op, t):
    ini, fin = t["initial"], t["final"]
    before = dict((a, v) for a, v in ini["ram"])
    mem = " ".join(f"{a:04x}:{v:02x}" for a, v in sorted(ini["ram"]) if v)
    writes = {}
    for a, v, kind in t["cycles"]:
        if kind == "write":
            writes[a] = v
    wr = " ".join(f"{a:04x}:{v:02x}" for a, v in sorted(writes.items()))
    return f"{op:02x} | {regs(ini)} | {mem} | {regs(fin)} | {wr} | {len(t['cycles'])}"


def main():
    out = ROOT / "tests-data" / "r65c02" / "instr.txt"
    lines = []
    for op in range(256):
        for t in first_cases(op, N):
            lines.append(line(op, t))
        print(f"{op:02x}", end=" ", flush=True)
    out.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"\n{len(lines)} cas -> {out}")


if __name__ == "__main__":
    main()
