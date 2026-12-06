# PuceArcade Bad Dudes
Émulateur arcade **Bad Dudes vs. Dragonninja** (Data East, 1988) en Rust. Référence : MAME 0.287 (`dataeast/dec0.cpp`).
Matériel : MC68000 10 MHz, R65C02 1,5 MHz (son), i8751 8 MHz (protection), YM2203, YM3812, OKI M6295,
3 x BAC06 (plans) + MXC06 (sprites), 256 x 240 à 57,44 Hz.
Frontal : [PuceArcade_JammaGui_Crates](https://github.com/Farquaad56/PuceArcade_JammaGui_Crates).
CPU 68000 : [CPU-Motorola_68K_Crates_Rust](https://github.com/Farquaad56/CPU-Motorola_68K_Crates_Rust). Aucune ROM n'est fournie.

## État
Squelette prêt ; le développement suit les cartes de `tasks/` (voir tasks/INDEX.md). Choix de départ : docs/adr/001.

## Démarrer
1. `Copy-Item bd.example.toml bd.toml` puis régler `paths.roms_dir` (docs/ROMS.md).
2. `powershell scripts/gate.ps1` (Python 3 requis).
3. Cartes dans Hermes : `powershell scripts/kanban_import.ps1` (chaque carte épinglée sur le modèle local `Qwen4-35B-A3B`, fournisseur `custom:local-(127.0.0.1:8080)` ; `-Model ""` pour garder celui du profil), puis débloquer T000.

## Licence
Voir LICENSE. `ref/mame/` : extraits de MAME sous licence BSD-3-Clause (en-têtes conservés). `ref/ymfm/` : ymfm (BSD-3-Clause).
`tests-data/r65c02/` dérive de SingleStepTests/65x02 (MIT). `tests-data/ym2203`, `ym3812` : produits par ymfm.
`crates/bd-cart/src/romsets_data.rs` et `crates/bd-r65c02/src/tables.rs` reprennent des données de MAME.
