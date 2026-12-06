# 06 — Entrées et DIP switches
Source : ref/mame/dec0.cpp lignes 953-980 (`dec0`), 1013-1023 (pièces), 1281-1338 (`baddudes`, `drgninja`).
Type : `bd_common::InputPorts { inputs: u16, system: u8 }`, `Dips { dsw: u16 }` (GELÉS). Actifs BAS sauf VBLANK.

| Port | Bit | Fonction |
|---|---|---|
| INPUTS | 0, 1, 2, 3 | J1 haut, bas, gauche, droite |
| INPUTS | 4, 5 | J1 attaque (bouton 1), saut (bouton 2) |
| INPUTS | 8, 9, 10, 11 | J2 haut, bas, gauche, droite |
| INPUTS | 12, 13 | J2 attaque, saut |
| INPUTS | 6, 7, 14, 15 | inutilisés (1) |
| SYSTEM | 0, 1 | inutilisés (1) |
| SYSTEM | 2, 3 | start 1, start 2 |
| SYSTEM | 4, 5 | pièce 1, pièce 2 |
| SYSTEM | 6 | service |
| SYSTEM | 7 | VBLANK (actif HAUT, calculé par le bus) |

Au repos : `inputs = 0xFFFF`, `system = 0x7F`. Lecture 0x30C002 = `0x00 << 8 | (system & 0x7F) | (vblank ? 0x80 : 0)`.

## DIP (mot DSW, défaut 0xFFFF)
Octet bas = SW1, octet haut = SW2. Définitions : `crates/bd-cart/src/dips.rs` (GELÉ) : pièces A/B, mode service (SW1:5),
sons de démonstration (SW1:6), écran retourné (SW1:7) ; vies (SW2:1-2, valeurs selon le set), difficulté (SW2:3-4),
continuer (SW2:5). Le bit SW1:8 et SW2:6-8 sont inutilisés (laisser à 1).

## Frontal (JAMMA)
Bouton 1 = attaque, bouton 2 = saut, start, pièces 1-2, service. 2 joueurs, 2 boutons.
