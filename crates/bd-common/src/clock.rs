//! Base de temps entière : 1 tick = 1/120 MHz (PPCM des quartz 20, 12 et 8 MHz de la carte DE-0297).
//! spec: docs/spec/00-clock-timing.md

/// Instant ou durée en ticks à 120 MHz.
pub type Tick = u64;

pub const TICK_HZ: u64 = 120_000_000;
/// Une horloge du 68000 principal (20 MHz / 2 = 10 MHz).
pub const MAIN_CLOCK: Tick = 12;
/// Un cycle du R65C02 son (12 MHz / 8 = 1,5 MHz).
pub const SOUND_CYCLE: Tick = 80;
/// Un cycle machine de l'i8751 (quartz 8 MHz, 12 périodes par cycle machine).
pub const MCU_CYCLE: Tick = 180;
/// Une horloge du YM2203 (12 MHz / 8 = 1,5 MHz) ; un échantillon toutes les 12 horloges (fidélité MED de MAME).
pub const YM2203_CLOCK: Tick = 80;
pub const YM2203_CLOCKS_PER_SAMPLE: u64 = 12;
/// Une horloge du YM3812 (12 MHz / 4 = 3 MHz) ; un échantillon toutes les 72 horloges.
pub const YM3812_CLOCK: Tick = 40;
pub const YM3812_CLOCKS_PER_SAMPLE: u64 = 72;
/// Un échantillon de l'OKI M6295 (20 MHz / 2 / 10 = 1 MHz, broche 7 haute : diviseur 132).
pub const OKI_SAMPLE: Tick = 132 * 120;
/// Fréquence de sortie audio de la machine = celle du YM3812 (3 MHz / 72).
pub const AUDIO_HZ: f64 = 3_000_000.0 / 72.0;
pub const AUDIO_SAMPLE: Tick = YM3812_CLOCK * YM3812_CLOCKS_PER_SAMPLE;

/// Pixel 6 MHz, 384 pixels par ligne, 272 lignes ; zone visible x 0..256, lignes 8..248.
pub const PIXEL: Tick = 20;
pub const LINE: Tick = PIXEL * 384;
pub const LINES_PER_FRAME: u64 = 272;
/// Première et dernière+1 lignes visibles (écran de 240 lignes).
pub const FIRST_VISIBLE_LINE: u64 = 8;
pub const VBLANK_START_LINE: u64 = 248;
pub const FRAME: Tick = LINE * LINES_PER_FRAME;
pub const REFRESH_HZ: f64 = TICK_HZ as f64 / FRAME as f64;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dividers() {
        assert_eq!(MAIN_CLOCK * 10_000_000, TICK_HZ);
        assert_eq!(SOUND_CYCLE * 1_500_000, TICK_HZ);
        assert_eq!(MCU_CYCLE * 8_000_000, TICK_HZ * 12);
        assert_eq!(YM3812_CLOCK * 3_000_000, TICK_HZ);
        assert_eq!(OKI_SAMPLE, 15_840);
        assert_eq!(AUDIO_SAMPLE, 2_880);
        assert_eq!(FRAME, 2_088_960);
        assert!((REFRESH_HZ - 57.4449).abs() < 0.0001);
    }
}
