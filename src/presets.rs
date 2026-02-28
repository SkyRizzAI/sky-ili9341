/// Pre-configured `DisplayOptions` for popular ILI9341 boards.
///
/// These presets configure the correct color order, inversion, and offsets
/// so you don't have to figure them out from the board schematic.
///
/// # Example
///
/// ```ignore
/// use sky_ili9341::{Builder, SpiInterface, presets};
///
/// let di = SpiInterface::new(spi, dc);
/// let mut display = Builder::with_options(di, presets::skyrizz_e32())
///     .init(&mut reset_pin, &mut delay)
///     .unwrap();
/// ```

use crate::options::{
    ColorInversion, ColorOrder, DisplayOptions, Orientation,
};

/// SkyRizz E32 Board — 2.4" ILI9341 240×320 (Portrait, RGB, no inversion).
///
/// This is the primary reference board for `sky-ili9341`.
pub fn skyrizz_e32() -> DisplayOptions {
    DisplayOptions {
        orientation: Orientation::Portrait,
        color_order: ColorOrder::Rgb,
        invert_colors: ColorInversion::Normal,
        display_size: (240, 320),
        ..Default::default()
    }
}

/// ESP-WROVER-KIT v4.1 (320×240 landscape, BGR, no inversion).
pub fn esp_wrover_kit() -> DisplayOptions {
    DisplayOptions {
        orientation: Orientation::Landscape,
        color_order: ColorOrder::Bgr,
        ..Default::default()
    }
}

/// ESP32-2432S028R "Cheap Yellow Display" (CYD) 2.8" 240×320.
///
/// Uses BGR color order and inverted colors.
pub fn esp32_2432s028r() -> DisplayOptions {
    DisplayOptions {
        orientation: Orientation::Portrait,
        color_order: ColorOrder::Bgr,
        invert_colors: ColorInversion::Inverted,
        ..Default::default()
    }
}

/// M5Stack Core (320×240 landscape, BGR, inverted).
pub fn m5stack() -> DisplayOptions {
    DisplayOptions {
        orientation: Orientation::Landscape,
        color_order: ColorOrder::Bgr,
        invert_colors: ColorInversion::Inverted,
        ..Default::default()
    }
}

/// M5Stack Core2 (320×240 landscape, BGR, inverted).
pub fn m5stack_core2() -> DisplayOptions {
    DisplayOptions {
        orientation: Orientation::Landscape,
        color_order: ColorOrder::Bgr,
        invert_colors: ColorInversion::Inverted,
        ..Default::default()
    }
}

/// ESP32-S2-Kaluga-1 kit (320×480 variant, portrait, BGR).
pub fn esp32_s2_kaluga() -> DisplayOptions {
    DisplayOptions {
        orientation: Orientation::Portrait,
        color_order: ColorOrder::Bgr,
        display_size: (320, 480),
        ..Default::default()
    }
}

/// Generic ILI9341 240×320 with default settings (Portrait, RGB, no inversion).
pub fn generic_240x320() -> DisplayOptions {
    DisplayOptions::default()
}
