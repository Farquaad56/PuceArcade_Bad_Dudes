# 01 — Carte mémoire du 68000 (baddudes)
Source : ref/mame/dec0.cpp lignes 388-433 (`dec0_control_w`, `drgninjab_state::dec0_control_w`) et 474-511 (`dec0_map`) ;
ref/mame/dec0_m.cpp lignes 30-62 (`dec0_controls_r`). Bus 24 bits, mots big-endian. Accès octet : UDS = octet pair (bits 15-8),
LDS = octet impair (bits 7-0). Les adresses non listées : lecture 0xFFFF, écriture ignorée (journal de débogage seulement).

| Adresses | Accès | Contenu |
|---|---|---|
| 0x000000-0x05FFFF | L | ROM programme (région `maincpu`, 0x60000) |
| 0x240000-0x240007 | E | BAC06 n°0 (texte) : registres de contrôle `ctrl[0..4]` (mot n = (adr-base)/2) |
| 0x240010-0x240017 | E | BAC06 n°0 : registres de défilement `scroll[0..4]` |
| 0x242000-0x24207F | L/E | BAC06 n°0 : colscroll (0x40 mots) |
| 0x242400-0x2427FF | L/E | BAC06 n°0 : rowscroll (0x200 mots) |
| 0x242800-0x243FFF | L/E | RAM (Robocop seulement ; gardée pour la fidélité, 0xC00 mots) |
| 0x244000-0x245FFF | L/E | BAC06 n°0 : VRAM (0x1000 mots) |
| 0x246000-0x246007 / 0x246010-0x246017 | E | BAC06 n°1 (tiles1) : ctrl / scroll |
| 0x248000-0x24807F / 0x248400-0x2487FF | L/E | BAC06 n°1 : colscroll / rowscroll |
| 0x24A000-0x24A7FF | L/E | BAC06 n°1 : VRAM (0x400 mots) |
| 0x24C000-0x24C007 / 0x24C010-0x24C017 | E | BAC06 n°2 (tiles2) : ctrl / scroll |
| 0x24C800-0x24C87F / 0x24CC00-0x24CFFF | L/E | BAC06 n°2 : colscroll / rowscroll |
| 0x24D000-0x24D7FF | L/E | BAC06 n°2 : VRAM (0x400 mots) |
| 0x300000-0x300001, 0x300008-0x300009 | L | AN0 / AN1 (rotatifs absents : 0x0000) |
| 0x30C000 | L | INPUTS (spec 06) |
| 0x30C002 | L | SYSTEM : octet bas = ports système + bit 7 VBLANK (actif haut) ; octet haut 0x00 (bits non déclarés dans MAME) |
| 0x30C004 | L | DSW (octet bas SW1, octet haut SW2) |
| 0x30C006, 0x30C00A | L | 0xFFFF |
| 0x30C008 | L | `i8751_return` (réponse de la MCU, spec 02) |
| 0x30C010 | E | priorité : `pri` = mot écrit (COMBINE_DATA : seuls les octets sélectionnés changent) |
| 0x30C012 | E (L = 0) | DMA sprites : copie `spriteram` (0x400 mots) dans `sprite_buf` ; lecture renvoie 0 sans effet |
| 0x30C014 | E | latch son : si LDS, `sound_latch` = bits 7-0 et `sound_pending` = vrai (spec 03) |
| 0x30C016 | E | commande MCU : `i8751_command` = mot écrit ; si bit 3 de P2 MCU = 1 : INT1 MCU active (spec 02) |
| 0x30C018 | E (L = 0) | acquittement : IRQ 6 retombe |
| 0x30C01A, 0x30C01C | E | ignorés |
| 0x30C01E | E | « reset » MCU : `i8751_return` = 0 et `i8751_command` = 0 (la MCU n'est PAS réinitialisée) |
| 0x310000-0x3107FF | L/E | palette, mots 0x000-0x3FF : bits 7-0 = R, 15-8 = G |
| 0x314000-0x3147FF | L/E | palette_ext, mots 0x000-0x3FF : bits 7-0 = B (bits 15-8 ignorés pour la couleur) |
| 0x318000-0x31BFFF | L/E | miroir de la RAM principale |
| 0x31C000-0x31C7FF | L/E | miroir de spriteram |
| 0xFF8000-0xFFBFFF | L/E | RAM principale (0x2000 mots) |
| 0xFFC000-0xFFC7FF | L/E | spriteram (0x400 mots) |

## Interruptions du 68000
- Niveau 6 (VBLANK) : `main_irq6`, levé ligne 248, baissé par l'écriture 0x30C018. Autovecteur (VPA).
- Niveau 5 (MCU) : `main_irq5`, levé par la MCU (spec 02), mode HOLD_LINE : baissé par le cycle d'acquittement du niveau 5.
- `ipl()` = 6 si `main_irq6`, sinon 5 si `main_irq5`, sinon 0. `int_ack(5)` baisse `main_irq5` ; `int_ack` rend toujours `None`.
- Le 68000 n'a pas d'états d'attente (`wait_clocks` = 0).
