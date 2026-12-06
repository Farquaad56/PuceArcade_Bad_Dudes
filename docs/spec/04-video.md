# 04 — Vidéo : palette, BAC06 x 3, MXC06, composition
Sources : ref/mame/dec0.cpp lignes 1694-1760 (décodage), 1800-1828 (`dec0_base`) ; ref/mame/dec0_v.cpp lignes 85-115
(`baddudes_tile_cb`, `screen_update_baddudes`), 307-336 (priorité, `VIDEO_START baddudes`) ; ref/mame/decbac06.cpp
lignes 1-60 (registres), 138-212 (formes et tuiles), 250-395 (`custom_tilemap_draw`, `draw`) ; ref/mame/decmxc06.cpp lignes 57-178.

## Palette
1024 entrées. Couleur `i` : R = `palette[i] & 0xFF`, G = `palette[i] >> 8`, B = `palette_ext[i] & 0xFF`.
Pixel de sortie `0x00RRGGBB`. Bases : texte 0 (couleurs 0-255), sprites 256, tiles1 512, tiles2 768. Indice = base + 16 * couleur + pen.

## Décodage des graphismes (un octet par pixel, valeur 0-15)
Convention MAME : le PREMIER plan listé est le bit de poids FORT du pen (bit 3) ; le bit 0x80 d'un octet est le pixel le plus à gauche.
- Caractères 8x8 (région `char`, 0x10000 -> 2048 caractères ; quart Q = 0x4000) : plans MAME `0/4, 2/4, 1/4, 3/4`, donc
  pen bit 3 = quart 0, bit 2 = quart 2, bit 1 = quart 1, bit 0 = quart 3. Ligne `y` = octet `8*c + y` de chaque quart ;
  pixel `x` = bit `7 - x`.
- Tuiles 16x16 (`tiles1` 0x40000 -> 2048, `tiles2` 0x20000 -> 1024, `sprites` 0x80000 -> 4096 ; Q = taille / 4) : plans MAME
  `1/4, 3/4, 0/4, 2/4`, donc pen bit 3 = quart 1, bit 2 = quart 3, bit 1 = quart 0, bit 0 = quart 2. 32 octets par tuile et
  par quart ; ligne `y` : pixels 0-7 = octet `32*t + 16 + y`, pixels 8-15 = octet `32*t + y`, pixel = bit `7 - (x & 7)`.
  (MAME : `STEP8(16*8,1), STEP8(0,1)` en x, `STEP16(0,8)` en y.)

## BAC06 (trois puces : 0 = texte 8x8, 1 = tiles1 16x16, 2 = tiles2 16x16)
Registres : `ctrl[0]` b0 = tuiles 8x8, b1 = rangée majeure (sinon colonne majeure), b2 rowscroll, b3 colscroll,
b7 (puce 0 seulement) = écran retourné ; `ctrl[3] & 3` = forme (0 : 1024x256, 1 : 512x512, 2 : 256x1024, 3 traité comme 1).
`scroll[0]` = X, `scroll[1]` = Y, `scroll[2] & 0xF` = décalage colscroll, `scroll[3] & 0xF` = décalage rowscroll.
Puce 0 n'utilise que des 8x8, puces 1 et 2 que des 16x16 (MAME : `set_gfx_region_wide(0, n, 0)`, wide = 0).
Mot de VRAM : couleur = bits 15-12, numéro = bits 11-0. Un numéro (tuile ou sprite) au-delà du nombre d'éléments décodés
est pris modulo ce nombre (MAME : `code % elements`). Numéro de case dans la VRAM selon la forme (col, row en tuiles) :
- 16x16 forme 0 (64x16) : rangée majeure `(col & 0xF) + ((row & 0xF) << 4) + ((col & 0x1F0) << 4)` ;
  colonne majeure `(row & 0xF) + ((63 - col) << 4)` ; forme 1 (32x32) : `(col & 0xF) + ((row & 0x1F) << 4) + ((col & 0xF0) << 5)` ;
  forme 2 (16x64) : `(col & 0xF) + ((row & 0x3F) << 4) + ((col & 0x70) << 6)`.
- 8x8 forme 0 (128x32) : `(col & 0x1F) + ((row & 0x1F) << 5) + ((col & 0x60) << 5)` ; forme 1 (64x64) :
  `(col & 0x1F) + ((row & 0x1F) << 5) + ((row & 0x20) << 5) + ((col & 0x20) << 6)` ; forme 2 (32x128) : `(col & 0x1F) + ((row & 0x7F) << 5)`.
- Colonne majeure (`ctrl[0]` b1 = 0) : tuile retournée en X, et `scrollx = -scroll[0] - 0x100`. Sinon `scrollx = scroll[0]`.
- Case hors de la VRAM de la puce : l'indice est pris modulo la taille de la VRAM (0x1000 ou 0x400 mots).

### Pixel d'une ligne (custom_tilemap_draw, non retourné)
Pour la ligne écran `y` (8..248) : `src_y = scroll[1] + y` ; `src_x = scrollx + (rowscroll[(src_y >> rs) & (0x1FF >> rs)]` si
rowscroll actif, sinon 0), `rs = scroll[3] & 0xF`. Pour `x` de 0 à 255 : `col_off = colscroll[((src_x >> 3) >> cs) & (0x3F >> cs)]`
si colscroll actif (sinon 0), `cs = scroll[2] & 0xF` ; pixel de la carte à `((src_y + col_off) & (H-1), src_x & (W-1))`, puis `src_x += 1`.
Écran retourné : `src_y = (H - 256) - scroll[1] + y`, `src_x = (W - 256) - src_x_calculé`, et la carte entière est retournée :
le pixel `(px, py)` lu vaut le pixel `(W - 1 - px, H - 1 - py)` de la carte normale (MAME : `set_flip(TILEMAP_FLIPX | TILEMAP_FLIPY)`).
(W, H : taille en pixels de la carte de la forme.) Les décalages sont des entiers 32 bits signés ; masquer en dernier.

### Couches de pixels (transmask de baddudes, puces 1 et 2)
Groupe 0 (couleur < 8) : pen 0 transparent, pens 1-15 = couche L1. Groupe 1 (couleur >= 8) : pen 0 transparent, pens 1-7 = L1,
pens 8-15 = L0. Puce 0 (texte) : pen 0 transparent, autres = L0.

## Composition (screen_update_baddudes, une ligne)
`fg = 1, bg = 2` si `pri & 1`, sinon `fg = 2, bg = 1`. Dans l'ordre :
1. bg OPAQUE (tous les pixels, pen 0 compris) ;
2. fg : pixels L0 ou L1 ;
3. si `pri & 2` : bg, pixels L0 seulement ;
4. sprites (pen 0 transparent) ;
5. si `pri & 4` : fg, pixels L0 seulement ;
6. texte (puce 0) : pixels L0.

## Sprites (MXC06, `sprite_buf` = copie DMA, 0x400 mots)
Pour `offs` = 0, 4, 8, ... < 0x400 : `d0 = buf[offs]`, `d2 = buf[offs + 2]`. Si `d0 & 0x8000 == 0` : `offs += 4`, suivant.
Couleur = `d2 >> 12` ; clignotant = `d2 & 0x800` (dessiné seulement les trames impaires de `frame_count`) ;
`flipx = d0 & 0x2000`, `flipy = d0 & 0x4000` ; hauteur `h = 1 << ((d0 >> 11) & 3)`, largeur `w = 1 << ((d0 >> 9) & 3)` ;
`sx = d2 & 0x1FF`, `sy = d0 & 0x1FF` (>= 256 : moins 512), puis `sx = 240 - sx`, `sy = 240 - sy`, `mult = -16`.
Écran retourné : `sx = 240 - sx`, `sy = 240 - sy`, flips inversés, `mult = 16`.
Pour chaque colonne `x` de 0 à w-1 (tant que `offs < 0x400`) : `code = buf[offs + 1] & 0x1FFF & !(h - 1)` ; si flipy initial :
`incy = -1`, sinon `code += h - 1`, `incy = 1` ; pour `y` de 0 à h-1 : tuile `code - y * incy` à (`sx + mult * x`, `sy + mult * y`) ;
puis `offs += 4`. Les sprites suivants recouvrent les précédents. Coordonnées en lignes écran (0..272) : ligne fb = `y - 8`.

## Instant du rendu
La ligne écran `y` (8..247) est composée au DÉBUT de la ligne `y + 1`, avec l'état courant (VRAM, scroll, palette, `pri`).
`sprite_buf` ne change qu'à l'écriture 0x30C012. Le compteur de trame avance au début de la ligne 248.
