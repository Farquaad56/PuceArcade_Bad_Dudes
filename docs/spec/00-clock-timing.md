# 00 — Horloges et temps
Source : ref/mame/dec0.cpp (lignes 1791-1866 : `set_screen_raw_params`, `dec0`, `dec0_base`) et lignes 2114-2131 (`baddudes`).

## Quartz et diviseurs
| Élément | MAME | Fréquence | Ticks (1 tick = 1/120 MHz) |
|---|---|---|---|
| 68000 principal | XTAL 20 MHz / 2 | 10 MHz | `MAIN_CLOCK` = 12 par horloge |
| R65C02 son | XTAL 12 MHz / 8 | 1,5 MHz | `SOUND_CYCLE` = 80 par cycle |
| i8751 MCU | XTAL 8 MHz, 12 périodes par cycle machine | 666 666,67 Hz | `MCU_CYCLE` = 180 par cycle machine |
| YM2203 | 12 MHz / 8 | 1,5 MHz | `YM2203_CLOCK` = 80 ; 1 échantillon / 12 horloges = 960 ticks |
| YM3812 | 12 MHz / 4 | 3 MHz | `YM3812_CLOCK` = 40 ; 1 échantillon / 72 horloges = 2880 ticks |
| OKI M6295 | 20 MHz / 2 / 10, broche 7 haute | 1 MHz / 132 | `OKI_SAMPLE` = 15 840 ticks |
| Pixel | 12 MHz / 2 | 6 MHz | `PIXEL` = 20 |

Toutes ces constantes sont dans `bd-common/src/clock.rs` (GELÉ). Aucun flottant dans l'état : le temps est un `u64` de ticks.

## Écran
`set_raw(12 MHz / 2, 384, 0, 256, 272, 8, 248)` : 384 pixels par ligne (256 visibles), 272 lignes, lignes visibles 8 à 247.
`LINE` = 7680 ticks, `FRAME` = 2 088 960 ticks, 57,4449 Hz. Image de sortie 256 x 240 : la ligne écran `y` (8..248) va à la
ligne `y - 8` du framebuffer.
- VBLANK : actif de la ligne 248 (incluse) à la fin de la trame et sur les lignes 0..8 (MAME : `vblank` vrai hors de 8..248).
- IRQ 6 du 68000 : levée au début de la ligne 248 (`set_vblank_int`), tenue jusqu'à l'écriture à 0x30C018 (spec 01).
- Rendu : une ligne écran est composée au début de la ligne suivante, à partir de l'état courant (spec 04 §Instant du rendu).

## Ordre des événements à instant égal
Ligne (rendu, VBLANK, IRQ 6) puis échantillons audio (YM2203, YM3812, OKI), puis CPU (68000, puis MCU, puis R65C02).
