# Tests et oracles
| Bloc | Oracle | Force |
|---|---|---|
| R65C02 | `tests-data/r65c02/instr.txt` : 6400 cas (25 par code) de SingleStepTests rockwell65c02 (MIT) : registres, octets écrits, nombre de cycles | forte, instruction par instruction |
| i8751 | tests du cœur MCS-51 du System 16 (repris) + protocole dec0 synthétique (T301) + ROM réelle (T706) | moyenne (pas d'oracle MAME) |
| YM2203, YM3812 | vecteurs ymfm (`tests-data/ym2203`, `tests-data/ym3812`, tools/ymfm_golden.cpp) | forte, échantillon par échantillon |
| OKI M6295 | vecteurs MAME de CPS1 (`tests-data/oki`) | forte |
| Décodage GFX, BAC06, MXC06, bus | valeurs exactes tirées de dec0.cpp, decbac06.cpp, decmxc06.cpp (cartes) | bonne |
| 68000 | `puce-m68k` : 317 500 cas SingleStepTests (dans son propre dépôt) | forte |
| Image | captures PNG de MAME 0.287 sur la machine de l'utilisateur (T707) | forte, bout en bout |

## Limites des oracles
- R65C02 : 25 cas tirés au hasard par code ; interruptions, WAI, STP (codes CB, DB exclus) : valeurs écrites dans les cartes.
- MCS-51 : pas d'oracle instruction par instruction ; un écart se voit au démarrage réel (T706 : journal de la MCU).
- Les vecteurs ymfm ne couvrent que les scénarios de tools/ymfm_golden.cpp.
Les vecteurs sont reproductibles : `tools/oracle/sst_r65c02.py` (réseau) et `tools/ymfm_golden.cpp` (g++). Outils amont, non
nécessaires au développement.
Un écart trouvé avec la ROM (T706 : journal des dernières instructions, T707 : images) devient un test unitaire AVANT la correction.

## Tests avec ROM
Marqués `#[ignore]`, lancés à la main : `cargo test --workspace -- --ignored` (nécessite `bd.toml`).
Ils ne font jamais partie de la gate.

## Mesures
Une suite à score écrit `metrics/<suite>.json` = `{"pass":n,"fail":m,"total":t}` ; `tools/check_metrics.ps1` refuse toute baisse.

## Vérification manuelle du frontal (utilisateur, fin de P8)
Démarrage, démonstration, pièce, start, 2 joueurs, attaque et saut, DIP, sauvegarde/chargement d'état,
son (musique YM, bruitages, voix OKI « I'm bad! »), pause, plein écran, manette.
