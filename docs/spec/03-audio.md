# 03 — Son : R65C02, latch, YM2203, YM3812, OKI M6295
Source : ref/mame/dec0.cpp lignes 749-757 (`dec0_s_map`) et 1830-1866 (`dec0`) ; ref/mame/gen_latch.cpp lignes 60-130.

## Carte mémoire du R65C02
| Adresses | Accès | Contenu |
|---|---|---|
| 0x0000-0x07FF | L/E | RAM 2 Ko (`SoundHw.ram`) |
| 0x0800-0x0801 | L/E | YM2203 : `read(adr & 1)` / `write(adr & 1, v)` |
| 0x1000-0x1001 | L/E | YM3812 : `read(adr & 1)` / `write(adr & 1, v)` |
| 0x3000 | L | latch son : rend `sound_latch` et met `sound_pending` à faux |
| 0x3800 | L/E | OKI M6295 : `read()` (statut) / `write(v)` (commande) |
| 0x8000-0xFFFF | L | ROM (région `audiocpu`, octets 0x8000-0xFFFF) |
Autres adresses : lecture 0xFF, écriture ignorée. Pas de miroir.

## Lignes du R65C02
- NMI = `sound_pending` (front montant : NMI servie une fois). Le 68000 écrit le latch (spec 01) : `sound_pending` = vrai ;
  une écriture alors que `sound_pending` est déjà vrai change la valeur sans nouveau front.
- IRQ (niveau) = IRQ du YM2203 OU IRQ du YM3812.

## Puces
- YM2203 (OPN) : port de ymfm `ym2203` (ref/ymfm/src/ymfm_opn.cpp lignes 693-990), fidélité MED : un échantillon toutes les
  12 horloges (960 ticks). Sortie ymfm : 4 voies [FM, SSG A, SSG B, SSG C]. Oracle : tests-data/ym2203 (tools/ymfm_golden.cpp).
  Base : FM et SSG de Puce16_NeoGeo (ref/ng-ym/, voir spec 12).
- YM3812 (OPL2) : port de ymfm `ym3812` (ymfm_opl.cpp lignes 1114-1260 et `opl_registers_base<2>` lignes 65-400 ; moteur
  ymfm_fm.ipp, voir spec 12). Un échantillon toutes les 72 horloges (2880 ticks). 1 voie. Oracle : tests-data/ym3812.
- OKI M6295 : copie de `cps-oki` (PuceArcade_CPS1, ref/cps1/cps-oki/), broche 7 haute (diviseur 132), un échantillon toutes
  les 15 840 ticks. ROM = région `oki` (0x40000 ; 0x10000 chargés). Oracle existant : tests-data/oki.

## Mixage (MAME : routes vers "mono")
Gains : SSG A, B, C = 0,81 chacun (sorties MAME 0, 1, 2) ; FM du YM2203 = 0,32 (sortie MAME 3) ; YM3812 = 0,32 ; OKI = 0,66.
Sortie machine mono à `AUDIO_HZ` = 41 666,67 Hz (cadence du YM3812, 2880 ticks).
Pour chaque échantillon de sortie (instant `k * AUDIO_SAMPLE`) :
`s = 0,81 * (A + B + C) + 0,32 * FM2203 + 0,32 * OPL + 0,66 * OKI`, chaque source prise à sa DERNIÈRE valeur produite à cet
instant (bloqueur d'ordre zéro, pas d'interpolation), puis `s / 32768.0` en `f32` sans écrêtage. Toutes les sources
sont prises telles quelles (i32) : MAME divise aussi l'OKI (`adpcm * volume`) par 32768 (ref/mame/okim6295.cpp, `generate_adpcm`).
Les filtres analogiques ne sont pas émulés.
