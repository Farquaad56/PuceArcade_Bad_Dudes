# Cartes (chaîne linéaire : chaque carte dépend de la précédente)


## P0 Prise en main
| Carte | Titre | Lignes de code | Session estimée |
|---|---|---|---|
| [T000](T000.md) | Prise en main : gate verte, configuration, dépôt git | 5 | 16k |

## P1 Cartouche
| Carte | Titre | Lignes de code | Session estimée |
|---|---|---|---|
| [T100](T100.md) | bd-cart : sources de fichiers (dossier, zip, chaîne) | 60 | 22k |
| [T101](T101.md) | bd-cart : construction des régions (entrelacement, ROM_CONTINUE) et CRC | 110 | 30k |
| [T102](T102.md) | bd-cart : bd.toml et chargement d'un jeu complet | 140 | 33k |

## P2 CPU R65C02
| Carte | Titre | Lignes de code | Session estimée |
|---|---|---|---|
| [T200](T200.md) | r65c02 : cœur, reset, décodage, adressage, chargements et rangements | 220 | 41k |
| [T201](T201.md) | r65c02 : ALU (ADC/SBC binaire et décimal, logique, comparaisons, BIT) | 200 | 37k |
| [T202](T202.md) | r65c02 : lecture-modification-écriture, TSB/TRB, RMB/SMB | 160 | 32k |
| [T203](T203.md) | r65c02 : transferts, pile, drapeaux, NOP | 170 | 33k |
| [T204](T204.md) | r65c02 : branchements, BRA, BBR/BBS, JMP, JSR/RTS | 170 | 33k |
| [T205](T205.md) | r65c02 : interruptions, BRK, RTI, WAI, STP | 150 | 30k |
| [T206](T206.md) | r65c02 : balayage des 254 codes et programmes de contrôle | 90 | 26k |

## P3 MCU i8751
| Carte | Titre | Lignes de code | Session estimée |
|---|---|---|---|
| [T300](T300.md) | bd-mcs51 : copie du cœur MCS-51 du System 16 | 25 | 20k |
| [T301](T301.md) | bd-mcs51 : protocole dec0 (programme 8051 synthétique) et sauvegarde d'état | 120 | 29k |

## P4 Puces son
| Carte | Titre | Lignes de code | Session estimée |
|---|---|---|---|
| [T400](T400.md) | bd-oki : copie de cps-oki et vecteurs MAME | 15 | 19k |
| [T401](T401.md) | bd-ym2203 : copie du moteur FM et SSG du NeoGeo | 20 | 20k |
| [T402](T402.md) | bd-ym2203 : registres OPN (opn_registers_base<false>) | 90 | 30k |
| [T403](T403.md) | bd-ym2203 : puce Ym2203, ClockedYm2203 et vecteurs ymfm | 230 | 45k |
| [T404](T404.md) | bd-ym3812 : copie du moteur et registres OPL2 (opl_registers_base<2>) | 230 | 43k |
| [T405](T405.md) | bd-ym3812 : moteur 2 opérateurs (OPL) | 200 | 42k |
| [T406](T406.md) | bd-ym3812 : mode rythme et bruit | 170 | 35k |
| [T407](T407.md) | bd-ym3812 : puce Ym3812, ClockedYm3812 et vecteurs ymfm | 160 | 34k |

## P5 Bus
| Carte | Titre | Lignes de code | Session estimée |
|---|---|---|---|
| [T500](T500.md) | bd-bus : MainBus, mémoire et ports d'entrée | 200 | 37k |
| [T501](T501.md) | bd-bus : registres BAC06, DMA, latch son, priorité, interruptions | 110 | 28k |
| [T502](T502.md) | bd-bus : McuBus et registres MCU côté 68000 | 150 | 32k |
| [T503](T503.md) | bd-bus : SoundHw et SoundBus (R65C02) | 130 | 28k |
| [T504](T504.md) | bd-bus : mixage et avance des puces (advance_audio) | 140 | 30k |

## P6 Vidéo
| Carte | Titre | Lignes de code | Session estimée |
|---|---|---|---|
| [T600](T600.md) | bd-gfx : décodage des caractères, tuiles et sprites | 110 | 27k |
| [T601](T601.md) | bd-gfx : palette et vues (LineView, PfView) | 70 | 23k |
| [T602](T602.md) | bd-gfx : BAC06, formes et numéro de case | 150 | 30k |
| [T603](T603.md) | bd-gfx : ligne d'une carte BAC06 (défilement, rowscroll, colscroll, écran retourné) | 150 | 32k |
| [T604](T604.md) | bd-gfx : sprites MXC06 | 160 | 32k |
| [T605](T605.md) | bd-gfx : composition d'une ligne (render_line) | 170 | 32k |

## P7 Machine
| Carte | Titre | Lignes de code | Session estimée |
|---|---|---|---|
| [T700](T700.md) | bd-core : Machine, reset et jeu synthétique | 190 | 37k |
| [T701](T701.md) | bd-core : ordonnanceur (entrelacement des trois CPU, événement de ligne) | 170 | 35k |
| [T702](T702.md) | bd-core : rendu des lignes et run_frame | 120 | 32k |
| [T703](T703.md) | bd-core : son dans la machine (latch, NMI, IRQ des YM, audio) | 110 | 30k |
| [T704](T704.md) | bd-core : sauvegarde et chargement d'état | 160 | 34k |
| [T705](T705.md) | bd-core : accès de débogage et trace | 190 | 39k |
| [T706](T706.md) | bd-core : démarrage sur la vraie ROM (journal MCU et trace) | 120 | 29k |
| [T707](T707.md) | bd-testkit : comparaison avec les captures MAME (golden) | 90 | 26k |

## P8 Frontal
| Carte | Titre | Lignes de code | Session estimée |
|---|---|---|---|
| [T800](T800.md) | bd-gui : carte JAMMA (BdBoard), entrées et informations | 150 | 36k |
| [T801](T801.md) | bd-gui : pilote (catalogue, chargement, états) et programme | 120 | 32k |
| [T802](T802.md) | bd-gui : vues de débogage (CPU, mémoire, vidéo) | 140 | 33k |
| [T803](T803.md) | bd-gui : DIP, réglages, vérification manuelle du frontal | 70 | 24k |

## P9 Finition
| Carte | Titre | Lignes de code | Session estimée |
|---|---|---|---|
| [T900](T900.md) | Conformité : démonstration identique à MAME | 150 | 32k |
| [T901](T901.md) | Performances et contrôle du son | 120 | 28k |
| [T902](T902.md) | Clone drgninja, vies et écran retourné | 100 | 27k |

Fin de chaque phase : revue par Claude (docs/REVIEW.md).
