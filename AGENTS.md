# AGENTS.md — règles pour le LLM codeur (modèle local, contexte 135k)
Projet : **PuceArcade Bad Dudes**, émulateur arcade en Rust. Référence : MAME 0.287 (`baddudes`, pilote `dataeast/dec0.cpp`).
Hôte : Windows / PowerShell. Profil Hermes : `rust-dev`. Aucune ROM dans le dépôt.

## Principe : Claude a réfléchi, tu appliques
Architecture, algorithmes, constantes, interfaces, valeurs de test et commandes d'acceptation sont dans les cartes,
`docs/ARCHITECTURE.md` et `docs/spec/`. Tu ne conçois rien.

## Boucle de travail
1. Lire la fin de `docs/STATE.md` (15 dernières lignes) puis UNE carte `tasks/Txxx.md`. Lire seulement sa section « À lire ».
2. Première sous-tâche sans commit `Txxx.n` (`git log --oneline -20`). Test d'abord (il doit échouer), puis code.
3. Test ciblé, puis `powershell scripts/gate.ps1`.
4. Commit `Txxx.n: message` (le commit vaut coche : ne pas éditer la carte).
5. Fin de carte : STATE.md (fait / piège / suite, 5 lignes au plus), puis appeler TOI-MÊME l'outil Hermes `kanban_complete` (résumé :
   fait, tests, fichiers). Jamais `delegate_task` (un sous-agent ne peut pas fermer la carte), jamais de fichier de compte rendu
   (`txxx_completion.json`...). Bloqué : `kanban_block` avec la raison (et l'entrée de docs/QUESTIONS.md).
   Ne JAMAIS modifier `tasks/` (board.json, INDEX.md, cartes) : c'est l'outil de Claude.
6. Ne créer ou modifier QUE les fichiers de la section « Fichiers à créer / modifier ». Aucun fichier de brouillon dans le dépôt
   (sorties de commandes : `out/`, ignoré par git).

## Budget de contexte (135k)
- Une carte = une session neuve. L'en-tête donne le budget estimé (cible ≤ 60k).
- À 90k : finir la sous-tâche en cours, écrire STATE.md, s'arrêter.
- Fichier > 400 lignes : JAMAIS en entier. Lire les plages données par la carte :
  `Get-Content f | Select-Object -Skip (A-1) -First (B-A+1)`.
  Pour trouver une fonction MAME : `Select-String -Path ref/mame/dec0.cpp -Pattern 'dec0_s_map' -Context 0,12`.
- Jamais en entier : `ref/mame/dec0.cpp` (4405 lignes), `ref/mame/ow65c02.lst`, `ref/mame/om6502.lst`, `ref/ymfm/src/*`,
  `ref/mame/decbac06.cpp`, `tests-data/r65c02/instr.txt`.
- Au plus 3 fichiers source complets ouverts. Sorties filtrées : `cargo test -p <crate> <module> 2>&1 | Select-Object -Last 40`.

## Références
`docs/spec/` fait foi ; `ref/` sert à lever un détail. Si les deux se contredisent : `docs/QUESTIONS.md`, carte `blocked`.
`ref/mame/` : extraits de MAME. `ref/ymfm/` : ymfm (oracle son). `ref/s16/mcs51/` : cœur MCS-51 à copier (System 16).
`ref/cps1/` : OKI (`cps-oki`) à copier, et exemples 68000 (`cps-core`). `ref/ng-ym/` : FM/SSG du NeoGeo à copier.
`ref/dd/` : modules de Double Dragon à copier ou imiter (cartouche, testkit, frontal, cœur). `ref/puce-jamma/` : contrat du frontal.

## Code
- Un crate par carte (sauf indication). Fichiers ≤ 400 lignes, fonctions ≤ 60 lignes (les fichiers COPIÉS de ref/ gardent leur
  taille).
- Fichiers GELÉS (ne pas modifier) : `bd-common`, `bd-cart/src/{romset,romsets_data,dips}.rs`,
  `bd-r65c02/src/{bus,regs,tables}.rs`, `bd-bus/src/hw.rs`. Les `Cargo.toml` aussi, sauf si la carte le demande.
- Copie d'un fichier de `ref/` : par COMMANDE (`Copy-Item`), puis éditions ciblées. Ne jamais le retaper.
- Fichier porté de MAME ou de ymfm : en-tête `// license:BSD-3-Clause` et `// copyright-holders:` de la source.
- `#![forbid(unsafe_code)]`, pas d'`unwrap` hors tests, déterminisme (pas d'horloge système, pas de threads
  dans le cœur), `serde` dès l'écriture pour tout état (tableaux de plus de 32 éléments : `Vec`).
- Après création d'un module : ajouter `mod` dans lib.rs et VÉRIFIER que ses tests apparaissent dans cargo test.

## CPU : règles
- Un test CPU construit un bus plat (`struct Ram(Vec<u8>)`, 64 Ko), pose les octets du programme, règle les
  registres à la main, appelle `step` et vérifie registres, P, mémoire ET durée rendue.
- Juge du R65C02 : `tests-data/r65c02/instr.txt` (SingleStepTests), lu par `crates/bd-r65c02/tests/common/` (écrit en T200,
  puis GELÉ). La carte donne le fichier `tests/v_txxx.rs` à créer : ne jamais en retirer un code.
- Ne jamais lancer ni modifier `tools/oracle/` ni `tools/ymfm_golden.cpp`.
- Les durées de base viennent de `tables`. Ne jamais corriger une table ; en cas de doute : QUESTIONS.md.
- Interdit : `#[allow(unreachable_patterns)]` ou tout `allow` qui masque un avertissement de `match`.

## Anti-boucle
3 essais au plus sur le même échec, puis réduire le cas, noter dans STATE.md « Blocage », carte `blocked`.
Un échec du gate n'est jamais « préexistant ».
Un test de plus de 60 s sans ROM est un bug (boucle sans fin) : ne pas attendre ni relancer ; lancer avec
`-- --test-threads=1` pour trouver son nom, puis corriger.

## Interdits
`git push`, `git reset --hard`, `git rebase` ; modifier `puce-jamma*`, `puce-m68k`, `ref/`, les fichiers générés ou les données
de test ; désactiver ou affaiblir un test ; commit de ROM, capture ou sauvegarde ;
web pendant le développement (information manquante -> `docs/QUESTIONS.md`).
