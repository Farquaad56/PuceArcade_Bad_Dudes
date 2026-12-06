# Architecture — PuceArcade Bad Dudes
Cible : Bad Dudes vs. Dragonninja (Data East USA 1988), pilote MAME 0.287 `dataeast/dec0.cpp`, configuration `baddudes`
(carte DE-0297-1 / DE-0299-1). Clone pris en charge en fin de projet : `drgninja`.

## Crates
| Crate | Rôle | Dépend de | Cartes |
|---|---|---|---|
| bd-common | horloges, image 256x240, ports, CRC (GELÉ, écrit) | — | — |
| bd-cart | romsets (données générées), sources zip/dossier, régions, `bd.toml`, `Game` | common | T100-T102 |
| puce-m68k | 68000 principal (crate externe, rev figée) | — | — |
| bd-r65c02 | R65C02 : CPU son | — | T200-T206 |
| bd-mcs51 | i8751 : copie du cœur MCS-51 du System 16 | — | T300-T301 |
| bd-oki | OKI M6295 (copie de cps-oki) | — | T400 |
| bd-ym2203 | YM2203 (FM + SSG, ymfm via le NeoGeo) | — | T401-T403 |
| bd-ym3812 | YM3812 (OPL2, port de ymfm) | — | T404-T407 |
| bd-bus | état partagé `Hw` (GELÉ), bus 68000, bus MCU, bus son, mixage | common, CPU, puces | T500-T504 |
| bd-gfx | décodage et rendu d'une ligne (fonctions pures) | common | T600-T605 |
| bd-core | machine, ordonnanceur, son, états, débogage | tous | T700-T706 |
| bd-testkit | comparaison avec les captures MAME | common | T707 |
| bd-gui | adaptateur `JammaBoard` / `BoardDriver`, programme | core, cart, puce-jamma(-gui) | T800-T803 |

bd-gfx ne dépend pas de bd-bus : la machine lui passe des tranches (`LineView`). Le frontal (fenêtre, filtres, son, manettes,
menus DIP, états, débogueur) vient de **PuceArcade_JammaGui_Crates** (rev figée dans Cargo.toml) : ne rien réécrire de ce qu'il
fournit. Le 68000 vient de **CPU-Motorola_68K_Crates_Rust** (`puce-m68k`, même rev que CPS1, System 16 et NeoGeo).

## Interfaces entre crates (décidées ; les noms et signatures ne changent pas)
### bd-cart
`source::{FileSource, DirSource, ZipSource, ChainSource, sources_for}` (comme dd-cart),
`regions::build_region(set, region, src, allow_bad_crc) -> Result<Vec<u8>, CartError>`,
`config::Config { roms_dir, saves_dir, mame, game, allow_bad_crc, dips: BTreeMap<String, Dips> }` (`parse`, `load`,
`DEFAULT_PATH = "bd.toml"`), `game::{Game, load_game(cfg, name) -> Result<Game, CartError>}` (champs : spec 05).

### CPU
- puce-m68k : `puce_m68k::cpu::Cpu` (`new`, `reset`, `step(&mut bus) -> u32` horloges, `state()`, `load_state(&CpuState)`),
  `puce_m68k::bus::Bus` (implémenté par `MainBus`). Usage de référence : ref/cps1/cps-core/host68k.rs, state.rs.
- bd-r65c02 : spec 10 §API. bd-mcs51 : spec 11 §API.

### Puces son
```rust
// bd-oki
pub struct Okim6295;  // new(rom: Vec<u8>), reset(), read() -> u8, write(u8), set_pin7(bool), generate() -> i32
// bd-ym2203 / bd-ym3812 (module `clocked`)
pub struct ClockedYm2203; // new(), reset(), read(off: u32) -> u8, write(off: u32, v: u8), advance_to(clocks: u64),
                          // irq() -> bool, take_samples(out: &mut Vec<[i32; 4]>)   // [FM, SSG A, SSG B, SSG C]
pub struct ClockedYm3812; // mêmes méthodes ; take_samples(out: &mut Vec<i32>)
```
`advance_to(c)` produit tous les échantillons dont l'instant (en horloges de la puce) est <= c (conventions de tools/ymfm_golden.cpp).

### bd-bus
```rust
pub struct MainBus<'a>  { pub hw: &'a mut Hw, pub rom: &'a [u8] }                       // impl puce_m68k::bus::Bus
pub struct McuBus<'a>   { pub hw: &'a mut Hw }                                          // impl bd_mcs51::Mcs51Io
pub struct SoundHw      { pub ram: Vec<u8>, pub ym2203: ClockedYm2203, pub ym3812: ClockedYm3812,
                          pub oki: Okim6295, pub mix: Mixer }                            // sound.rs (T503)
pub struct SoundBus<'a> { pub hw: &'a mut Hw, pub snd: &'a mut SoundHw, pub rom: &'a [u8] } // impl bd_r65c02::Bus
pub fn advance_audio(snd: &mut SoundHw, t: Tick, out: &mut Vec<f32>);                    // mix.rs (T504), spec 03 §Mixage
```

### bd-gfx
```rust
pub struct GfxSet { pub chars: Vec<u8>, pub tiles1: Vec<u8>, pub tiles2: Vec<u8>, pub sprites: Vec<u8> } // un octet par pixel
impl GfxSet { pub fn decode(chars: &[u8], tiles1: &[u8], tiles2: &[u8], sprites: &[u8]) -> GfxSet; }
pub struct PfView<'a> { pub ctrl: [u16; 4], pub scroll: [u16; 4], pub vram: &'a [u16],
                        pub rowscroll: &'a [u16], pub colscroll: &'a [u16] }
pub struct LineView<'a> { pub palette: &'a [u16], pub palette_ext: &'a [u16], pub pf: [PfView<'a>; 3],
                          pub sprites: &'a [u16], pub pri: u16, pub flip: bool, pub frame: u64 }
pub const LAYER_TEXT: u32 = 1; pub const LAYER_PF1: u32 = 2; pub const LAYER_PF2: u32 = 4;
pub const LAYER_SPRITES: u32 = 8; pub const LAYER_ALL: u32 = 15;
pub fn render_line(gfx: &GfxSet, v: &LineView, y: usize, layers: u32, out: &mut [u32]); // y = ligne écran 8..248 ; out : 256 pixels
```
Une couche masquée (débogage) est simplement sautée ; si bg est masqué, l'étape 1 de la composition écrit la couleur 0 de la palette.

### bd-core
```rust
pub struct Machine { /* game, main: Cpu, mcu: Mcs51, sound: R65c02, hw: Hw, snd: SoundHw, gfx, fb, horloges, frame */ }
impl Machine {
    pub fn new(game: Game) -> Machine;  pub fn reset(&mut self);
    pub fn run_frame(&mut self);        pub fn frame_count(&self) -> u64;
    pub fn framebuffer(&self) -> &Framebuffer;
    pub fn take_audio(&mut self, out: &mut Vec<f32>);   // ajoute à la fin
    pub fn set_inputs(&mut self, p: InputPorts);  pub fn set_dips(&mut self, d: Dips);  pub fn dips(&self) -> Dips;
    pub fn save_state(&self) -> Vec<u8>;  pub fn load_state(&mut self, b: &[u8]) -> Result<(), String>;
}
```
`testutil::synthetic_game(main: &[u8], mcu: &[u8], sound: &[u8]) -> Game` (T700) : régions à zéro, programmes posés au début de
`maincpu` (avec vecteurs), de `mcu`, et à 0x8000 de `audiocpu` (vecteurs 0xFFFA-0xFFFF pris dans le programme si fournis).

## Ordonnanceur (décidé)
Entrelacement à l'instruction près, base 120 MHz (`Tick`). Horloges locales `t_main`, `t_mcu`, `t_sound`.
Prochain événement de ligne : `next_line * LINE` (`next_line` compte les lignes depuis le reset).
Boucle :
1. `t` = plus petite des trois horloges.
2. Si l'événement de ligne est à un instant <= `t` : le traiter (spec 00 et §Événement de ligne), recommencer.
3. Sinon exécuter UNE étape du CPU en retard (égalité : 68000, puis MCU, puis son) :
   - 68000 : `main.step(&mut MainBus)` ; `t_main += max(clocks, 4) * MAIN_CLOCK` (0 = code illégal ou arrêt : avancer quand même) ;
   - MCU : `mcu.set_int1(hw.mcu_int1)`, `step(&mut McuBus)`, `t_mcu += cycles * MCU_CYCLE` ;
   - son : `advance_audio(snd, t_sound, &mut audio)`, `sound.set_nmi(hw.sound_pending)`, `sound.set_irq(snd.ym2203.irq() || snd.ym3812.irq())`,
     `step(&mut SoundBus)`, `t_sound += cycles * SOUND_CYCLE`.
### Événement de ligne (ligne L = `next_line % 272`)
`advance_audio(snd, instant, &mut audio)` ; si `9 <= L <= 248` : rendre la ligne écran `L - 1` dans le framebuffer (ligne `L - 9`) ;
si `L == 248` : `hw.vblank = true`, `hw.main_irq6 = true`, `frame += 1`, fin de `run_frame` après cet événement ;
si `L == 8` : `hw.vblank = false`. Puis `next_line += 1`.
Tout est déterministe : pas d'horloge système, pas de threads, pas de flottant dans l'état (sauf le tampon audio).

## Sauvegarde d'état
`bincode` d'une structure `State { version: u32, set: String, main: (d, a, usp, ssp, sr, pc, prefetch), mcu: Mcs51State,
sound: R65c02, hw: Hw, snd: SoundHw, horloges, next_line, frame, fb }` (comme ref/cps1/cps-core/state.rs pour le 68000).
Les ROM et la `GfxSet` ne sont pas sauvegardées. `load_state` refuse un autre jeu ou une autre version.

## Hors périmètre
Autres jeux dec0 (Heavy Barrel, Birdie Try, Robocop, Hippodrome, Sly Spy, Midnight Resistance, Boulder Dash), bootlegs
(drgninjab, drgninjab2), compteur de pièces, filtres analogiques, port série de la MCU.
