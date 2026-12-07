# Cards (linear chain: each card depends on the previous one)


## P0 Getting started
| Card | Title | Lines of code | Estimated session |
|---|---|---|---|
| [T000](T000.md) | Getting started: green gate, configuration, git repository | 5 | 16k |

## P1 Cartridge
| Card | Title | Lines of code | Estimated session |
|---|---|---|---|
| [T100](T100.md) | bd-cart: file sources (folder, zip, chain) | 60 | 22k |
| [T101](T101.md) | bd-cart: region building (interleave, ROM_CONTINUE) and CRC | 110 | 30k |
| [T102](T102.md) | bd-cart: bd.toml and loading a complete game | 140 | 33k |

## P2 CPU R65C02
| Card | Title | Lines of code | Estimated session |
|---|---|---|---|
| [T200](T200.md) | r65c02: core skeleton (testutil, reset, step, stack helpers) | 90 | 24k |
| [T200b](T200b.md) | r65c02: addressing modes (ea) | 80 | 25k |
| [T200c](T200c.md) | r65c02: loads and stores (LDA/LDX/LDY, STA/STX/STY/STZ) and vectors | 80 | 27k |
| [T201](T201.md) | r65c02: ALU code (ADC/SBC binary and decimal, AND/ORA/EOR, CMP/CPX/CPY, BIT) | 0 | 12k |
| [T201b](T201b.md) | r65c02: ALU tests (unit values and v_t201 vectors) | 0 | 12k |
| [T202](T202.md) | r65c02: read-modify-write (shifts, INC/DEC, TSB/TRB, RMB/SMB) with tests | 0 | 12k |
| [T203](T203.md) | r65c02: transfers, stack, flags, NOP with tests | 0 | 12k |
| [T204](T204.md) | r65c02: branches, BBR/BBS, JMP, JSR/RTS with tests | 0 | 12k |
| [T205](T205.md) | r65c02: interrupts, BRK, RTI, WAI, STP with tests | 0 | 12k |
| [T206](T206.md) | r65c02: sweep of the 254 opcodes, metric and check programs | 0 | 12k |

## P3 MCU i8751
| Card | Title | Lines of code | Estimated session |
|---|---|---|---|
| [T300](T300.md) | bd-mcs51: copy of the System 16 MCS-51 core | 0 | 12k |
| [T301](T301.md) | bd-mcs51: dec0 protocol test (synthetic 8051 program) and save state | 0 | 12k |

## P4 Sound chips
| Card | Title | Lines of code | Estimated session |
|---|---|---|---|
| [T400](T400.md) | bd-oki: copy of cps-oki and MAME vectors | 0 | 12k |
| [T401](T401.md) | bd-ym2203: copy of the NeoGeo FM and SSG engine | 0 | 12k |
| [T402](T402.md) | bd-ym2203: OPN registers (opn_registers_base<false>) and OPN tests | 0 | 12k |
| [T403](T403.md) | bd-ym2203: YM2203 SSG resampler and Ym2203 chip | 0 | 12k |
| [T403b](T403b.md) | bd-ym2203: ClockedYm2203 and ymfm vectors | 0 | 12k |
| [T404](T404.md) | bd-ym3812: OPL2 registers (opl_registers_base<2>) and shared tables | 0 | 12k |
| [T405](T405.md) | bd-ym3812: OPL engine (2-operator channels, rhythm outputs) | 0 | 12k |
| [T406](T406.md) | bd-ym3812: Ym3812 chip | 0 | 12k |
| [T407](T407.md) | bd-ym3812: ClockedYm3812 and ymfm vectors | 0 | 12k |

## P5 Bus
| Card | Title | Lines of code | Estimated session |
|---|---|---|---|
| [T500](T500.md) | bd-bus: MainBus, memory and input ports | 0 | 12k |
| [T501](T501.md) | bd-bus: BAC06 registers, DMA, sound latch, priority, interrupts | 0 | 12k |
| [T502](T502.md) | bd-bus: McuBus and MCU registers on the 68000 side | 0 | 12k |
| [T503](T503.md) | bd-bus: SoundHw and SoundBus (R65C02) | 0 | 12k |
| [T504](T504.md) | bd-bus: mixing and chip advance (advance_audio) | 0 | 12k |

## P6 Video
| Card | Title | Lines of code | Estimated session |
|---|---|---|---|
| [T600](T600.md) | bd-gfx: decoding of characters, tiles and sprites | 0 | 12k |
| [T601](T601.md) | bd-gfx: palette and views (LineView, PfView) | 0 | 12k |
| [T602](T602.md) | bd-gfx: BAC06, shapes and tile index | 0 | 12k |
| [T603](T603.md) | bd-gfx: one line of a BAC06 map (scroll, rowscroll, colscroll, flipped screen) | 0 | 12k |
| [T604](T604.md) | bd-gfx: MXC06 sprites | 0 | 12k |
| [T605](T605.md) | bd-gfx: composition of a line (render_line) | 0 | 12k |

## P7 Machine
| Card | Title | Lines of code | Estimated session |
|---|---|---|---|
| [T102b](T102b.md) | bd-cart: fix Game to the Bad Dudes regions (spec 05) | 0 | 12k |
| [T700](T700.md) | bd-core: Machine, reset and synthetic game | 0 | 12k |
| [T701](T701.md) | bd-core: scheduler (interleaving the three CPUs, line event) | 0 | 12k |
| [T702](T702.md) | bd-core: line rendering and run_frame | 0 | 12k |
| [T703](T703.md) | bd-core: sound in the machine (latch, NMI, YM IRQ, audio) | 0 | 12k |
| [T704](T704.md) | bd-core: save and load state | 0 | 12k |
| [T705](T705.md) | bd-core: debug access and trace | 0 | 12k |
| [T706](T706.md) | bd-core: boot on the real ROM (MCU, sound, 1800 frames) | 0 | 12k |
| [T707](T707.md) | bd-testkit: comparison with MAME captures (golden) | 0 | 12k |

## P8 Frontend
| Card | Title | Lines of code | Estimated session |
|---|---|---|---|
| [T800](T800.md) | bd-gui: JAMMA board (BdBoard), inputs and information | 0 | 12k |
| [T801](T801.md) | bd-gui: driver (catalogue, loading, states) and program | 0 | 12k |
| [T802](T802.md) | bd-gui: debug views (CPU, memory, video) | 0 | 12k |
| [T803](T803.md) | bd-gui: DIPs kept, lives per set, frontend ready for the manual check | 0 | 12k |

## P9 Finishing
| Card | Title | Lines of code | Estimated session |
|---|---|---|---|
| [T900](T900.md) | Accuracy: demo identical to MAME up to frame 3600 | 0 | 12k |
| [T901](T901.md) | Performance and sound check (perf.json, demo.wav) | 0 | 12k |
| [T902](T902.md) | drgninja clone and flipped screen identical to MAME | 0 | 12k |

End of each phase: review by Claude (docs/REVIEW.md).
