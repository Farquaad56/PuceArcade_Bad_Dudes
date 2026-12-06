# ADR-001 — Choix de départ (Sebastien, 2026-12-06)
Statut : accepté
## Contexte
Nouveau projet sur le modèle de PuceArcade_Taito_DoubleDragon ; cinq questions de cadrage posées avant d'écrire les cartes.
## Décision
1. Kanban : cartes Hermes dans `tasks/` (comme Double Dragon), pas d'issues GitHub.
2. MCU i8751 : vraie MCU (ROM dumpée), cœur MCS-51 repris de PuceArcade_System16.
3. CPU son : nouveau crate `bd-r65c02`, jugé par SingleStepTests rockwell65c02.
4. Jeux : `baddudes`, puis `drgninja` en clone (carte de finition). Autres jeux dec0 hors périmètre.
5. Son complet en v1 : YM2203 (FM + SSG du NeoGeo), YM3812 (port de ymfm), OKI (cps-oki).
## Conséquences
Pas de HLE de protection ; deux copies du moteur FM de ymfm (OPN et OPL) ; WAI/STP du R65C02 hors vecteurs.
