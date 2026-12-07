# AGENTS.md — rules for the coding LLM (local model, 135k context)
Project: **PuceArcade Bad Dudes**, arcade emulator in Rust. Reference: MAME 0.287 (`baddudes`, driver `dataeast/dec0.cpp`).
Host: Windows / PowerShell. Hermes profile: `rust-dev`. No ROM in the repository.
Working folder: `H:\__Emulator__\PuceArcade_Bad_Dudes` (never another one).
Note: `docs/` (specs, architecture) and the comments of copied code are written in French. Identifiers, values,
formulas and section names (`§...`) are what matter; card references to `§Name` use the French heading as written in the doc.

## APPLY cards (header `**Mode**: APPLY`): the default from now on
Claude already wrote AND tested the code. Your job is mechanical.
**Patch cards** (header `**Mode**: APPLY (patch)`): the code is in `tasks/patches/<card>.patch`. You do NOT open, read
or write any source file. Use only the `terminal` tool (PowerShell, repository root) and the Hermes kanban tools:
1. `git status --short` must print nothing.
2. `git apply --whitespace=nowarn tasks/patches/<card>.patch` (no output expected).
3. Run the check commands of the card and compare with the expected results; then `powershell scripts/gate.ps1` -> `GATE OK`.
4. Run the commit commands of the card exactly (they add the docs/STATE.md line, `git add`, `git commit`).
5. Call `kanban_complete` yourself with the given summary.
Older text cards ("write"/"edit" steps): before `write_file` on an existing file, `read_file` it completely first (the tool
refuses otherwise); copy the given text character for character; never reformat, rename, "fix" or add anything.
If anything differs (patch does not apply, build error, failed test, gate failure): do NOT try to fix it. Run `git status`,
then call `kanban_block` with the step number and the last 40 lines of output. Claude fixes the card.
Never write report files (`*_REPORT.md`, `*_STATUS.txt`...) and never create files the card does not list.

## Principle: Claude has thought it through, you apply it
Architecture, algorithms, constants, interfaces, test values and acceptance commands are in the cards,
`docs/ARCHITECTURE.md` and `docs/spec/`. You design nothing.

## Work loop
1. Read the end of `docs/STATE.md` (last 15 lines) then ONE card `tasks/Txxx.md`. Read only its "Read" section.
2. First subtask with no `Txxx.n` commit (`git log --oneline -20`). Test first (it must fail), then code.
3. Targeted test, then `powershell scripts/gate.ps1`.
4. Commit `Txxx.n: message` (the commit is the checkmark: do not edit the card).
5. End of card: STATE.md (done / pitfall / next, 5 lines at most), then call the Hermes tool `kanban_complete` YOURSELF
   (summary: done, tests, files). Never `delegate_task` (a sub-agent cannot close the card), never a report file
   (`txxx_completion.json`...). Blocked: `kanban_block` with the reason (and the entry in docs/QUESTIONS.md).
   NEVER modify `tasks/` (board.json, INDEX.md, cards): it is Claude's tool.
6. Create or modify ONLY the files of the "Files to create / modify" section. Never create a crate or a file that is not listed.
   No scratch file in the repository (command outputs: `out/`, ignored by git).

## Context budget (135k)
- One card = one fresh session. The header gives the estimated budget (target ≤ 60k).
- At 90k: finish the current subtask, write STATE.md, stop.
- File > 400 lines: NEVER whole. Read the ranges given by the card:
  `Get-Content f | Select-Object -Skip (A-1) -First (B-A+1)`.
  To find a MAME function: `Select-String -Path ref/mame/dec0.cpp -Pattern 'dec0_s_map' -Context 0,12`.
- Never whole: `ref/mame/dec0.cpp` (4405 lines), `ref/mame/ow65c02.lst`, `ref/mame/om6502.lst`, `ref/ymfm/src/*`,
  `ref/mame/decbac06.cpp`, `tests-data/r65c02/instr.txt`.
- At most 3 complete source files open. Filtered outputs: `cargo test -p <crate> <module> 2>&1 | Select-Object -Last 40`.

## References
`docs/spec/` is authoritative; `ref/` settles a detail. If the two disagree: `docs/QUESTIONS.md`, card `blocked`.
`ref/mame/`: MAME extracts. `ref/ymfm/`: ymfm (sound oracle). `ref/s16/mcs51/`: MCS-51 core to copy (System 16).
`ref/cps1/`: OKI (`cps-oki`) to copy, and 68000 examples (`cps-core`). `ref/ng-ym/`: NeoGeo FM/SSG to copy.
`ref/dd/`: Double Dragon modules to copy or imitate (cartridge, testkit, frontend, core). `ref/puce-jamma/`: frontend contract.

## Code
- One crate per card (unless stated). Files ≤ 400 lines, functions ≤ 60 lines (files COPIED from ref/ keep their
  size).
- FROZEN files (do not modify): `bd-common`, `bd-cart/src/{romset,romsets_data,dips}.rs`,
  `bd-r65c02/src/{bus,regs,tables}.rs`, `bd-bus/src/hw.rs`. `Cargo.toml` files too, unless the card asks.
- Copying a file from `ref/`: by COMMAND (`Copy-Item`), then targeted edits. Never retype it.
- File ported from MAME or ymfm: header `// license:BSD-3-Clause` and `// copyright-holders:` of the source.
- `#![forbid(unsafe_code)]`, no `unwrap` outside tests, determinism (no system clock, no threads
  in the core), `serde` from the start for every state (arrays of more than 32 elements: `Vec`).
- After creating a module: add `mod` in lib.rs and CHECK that its tests show up in cargo test.

## CPU: rules
- A CPU test builds a flat bus (`struct Ram(Vec<u8>)`, 64 KB), puts the program bytes, sets the
  registers by hand, calls `step` and checks registers, P, memory AND the returned duration.
- R65C02 judge: `tests-data/r65c02/instr.txt` (SingleStepTests), read by `crates/bd-r65c02/tests/common/` (written in T200,
  then FROZEN). The card gives the file `tests/v_txxx.rs` to create: never remove a code from it.
- Never run or modify `tools/oracle/` or `tools/ymfm_golden.cpp`.
- Base durations come from `tables`. Never fix a table; if in doubt: QUESTIONS.md.
- Forbidden: `#[allow(unreachable_patterns)]` or any `allow` that hides a `match` warning.

## Anti-loop
At most 3 attempts on the same failure, then reduce the case, write "Blocked" in STATE.md, card `blocked` (`kanban_block`).
A gate failure is never "pre-existing".
A test running more than 60 s without ROM is a bug (endless loop): do not wait or rerun; run with
`-- --test-threads=1` to find its name, then fix.

## Forbidden
`git push`, `git reset --hard`, `git rebase`; modifying `puce-jamma*`, `puce-m68k`, `ref/`, generated files or test
data; disabling or weakening a test; committing a ROM, capture or save state;
web during development (missing information -> `docs/QUESTIONS.md`).
