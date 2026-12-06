# 12 — Puces Yamaha : reprise de ymfm via Puce16_NeoGeo
Le NeoGeo porte ymfm (BSD-3, Aaron Giles) en Rust pour le YM2610 : ref/ng-ym/ (common, fm_*, opn_regs, ssg, ym2610...).
Ce portage n'a qu'un seul type de registres concret (OPNA). Bad Dudes a besoin de :

## YM2203 (crate bd-ym2203)
OPN : 3 voies FM, pas de LFO, une sortie FM mono, plus le SSG (3 voies). C'est `opn_registers_base<false>` de ymfm
(ref/ymfm/src/ymfm_opn.h lignes 111-252, ymfm_opn.cpp lignes 61-420 ; `IsOpnA` faux : `CHANNELS = 3`, `REGISTERS = 0x100`, `OUTPUTS = 1`, LFO absent,
`channel_offset(ch) = ch`), et la classe `ym2203` (ymfm_opn.h 419-481, ymfm_opn.cpp 693-990).
Fidélité MED uniquement (celle de MAME) : un échantillon toutes les 12 horloges ; SSG cadencé comme dans `ym2203::generate`.
Sortie : `[FM, SSG A, SSG B, SSG C]` (i32). Oracle : tests-data/ym2203/*.bin (voir tools/ymfm_golden.cpp, en-tête).

## YM3812 (crate bd-ym3812)
OPL2 : 9 voies à 2 opérateurs, mode rythme, 4 formes d'onde. Registres : `opl_registers_base<2>` (ymfm_opl.h lignes 114-274,
ymfm_opl.cpp lignes 65-400). Moteur : `fm_engine_base`, `fm_channel`, `fm_operator` de ymfm_fm.ipp (`output_2op` 913-967, rythme 1084-1178,
`clock`/`output` du moteur 1279-1397), avec les branches OPL que
le NeoGeo n'a pas portées : `output_2op`, `output_rhythm_ch6/7/8`, `rhythm_enable`, horloge du bruit. Classe `ym3812`
(ymfm_opl.h 594-630, ymfm_opl.cpp 1114-1260). Un échantillon toutes les 72 horloges, 1 sortie.
Oracle : tests-data/ym3812/*.bin.

## Interface hôte
Celle du NeoGeo (`YmfmInterface` dans ref/ng-ym/common.rs) : `set_timer`, `set_busy_end`, `is_busy`, `update_irq`.
Adaptateur `Clocked*` (comme `ClockedYm2151` de Double Dragon) : `advance_to(clocks)` produit les échantillons, gère les timers
dans l'ordre chronologique, expose `irq()` et `take_samples()`. Conventions de temps : en-tête de tools/ymfm_golden.cpp.
