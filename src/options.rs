/// Display configuration options.
///
/// These types control how the ILI9341 interprets its internal framebuffer:
/// - [`Orientation`] — rotation of the display (portrait, landscape, flipped variants)
/// - [`ColorOrder`] — RGB vs BGR subpixel order (board-dependent)
/// - [`ColorInversion`] — hardware color inversion
/// - [`DisplayOptions`] — aggregate configuration used by the builder
///
/// For popular boards, use the ready-made configs in [`crate::presets`] instead
/// of constructing `DisplayOptions` manually.

/// Framebuffer size is always 240×320 regardless of orientation.
pub const FRAMEBUFFER_WIDTH: u16 = 240;
pub const FRAMEBUFFER_HEIGHT: u16 = 320;

/// Display orientation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Orientation {
    Portrait,
    PortraitFlipped,
    Landscape,
    LandscapeFlipped,
}

impl Default for Orientation {
    fn default() -> Self {
        Self::Portrait
    }
}

impl Orientation {
    /// Whether this orientation has width > height.
    #[inline]
    pub const fn is_landscape(self) -> bool {
        matches!(self, Self::Landscape | Self::LandscapeFlipped)
    }

    /// Return (width, height) for a given display size based on this orientation.
    pub const fn dimensions(self, width: u16, height: u16) -> (u16, u16) {
        if self.is_landscape() {
            (height, width)
        } else {
            (width, height)
        }
    }
}

/// Subpixel color order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum ColorOrder {
    Rgb,
    Bgr,
}

impl Default for ColorOrder {
    fn default() -> Self {
        Self::Rgb
    }
}

/// Color inversion mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum ColorInversion {
    Normal,
    Inverted,
}

impl Default for ColorInversion {
    fn default() -> Self {
        Self::Normal
    }
}

/// Vertical refresh order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum VerticalRefreshOrder {
    TopToBottom,
    BottomToTop,
}

impl Default for VerticalRefreshOrder {
    fn default() -> Self {
        Self::TopToBottom
    }
}

/// Horizontal refresh order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum HorizontalRefreshOrder {
    LeftToRight,
    RightToLeft,
}

impl Default for HorizontalRefreshOrder {
    fn default() -> Self {
        Self::LeftToRight
    }
}

/// Combined display options passed during initialization.
#[derive(Clone, Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct DisplayOptions {
    pub orientation: Orientation,
    pub color_order: ColorOrder,
    pub invert_colors: ColorInversion,
    pub vertical_refresh: VerticalRefreshOrder,
    pub horizontal_refresh: HorizontalRefreshOrder,
    /// Physical display size (width, height) in portrait orientation.
    pub display_size: (u16, u16),
    /// Pixel offset (x, y) for displays that don't start at (0, 0) in the framebuffer.
    pub display_offset: (u16, u16),
}

impl Default for DisplayOptions {
    fn default() -> Self {
        Self {
            orientation: Orientation::default(),
            color_order: ColorOrder::default(),
            invert_colors: ColorInversion::default(),
            vertical_refresh: VerticalRefreshOrder::default(),
            horizontal_refresh: HorizontalRefreshOrder::default(),
            display_size: (FRAMEBUFFER_WIDTH, FRAMEBUFFER_HEIGHT),
            display_offset: (0, 0),
        }
    }
}

impl DisplayOptions {
    /// Build the MADCTL register byte per ILI9341 datasheet page 209.
    ///
    /// Bit layout:
    /// - D7: MY  (Row Address Order)
    /// - D6: MX  (Column Address Order)
    /// - D5: MV  (Row/Column Exchange)
    /// - D4: ML  (Vertical Refresh Order)
    /// - D3: BGR (Color Order) — 0 = RGB, 1 = BGR
    /// - D2: MH  (Horizontal Refresh Order)
    pub fn madctl(&self) -> u8 {
        let mut val: u8 = 0;

        // Orientation sets MY, MX, MV
        match self.orientation {
            Orientation::Portrait => {
                // MY=0, MX=1, MV=0 → 0x40
                val |= 0x40;
            }
            Orientation::Landscape => {
                // MY=0, MX=0, MV=1 → 0x20
                val |= 0x20;
            }
            Orientation::PortraitFlipped => {
                // MY=1, MX=0, MV=0 → 0x80
                val |= 0x80;
            }
            Orientation::LandscapeFlipped => {
                // MY=1, MX=1, MV=1 → 0xE0
                val |= 0xE0;
            }
        }

        // D4: ML — vertical refresh order
        if matches!(self.vertical_refresh, VerticalRefreshOrder::BottomToTop) {
            val |= 0x10;
        }

        // D3: BGR — color order
        if matches!(self.color_order, ColorOrder::Bgr) {
            val |= 0x08;
        }

        // D2: MH — horizontal refresh order
        if matches!(self.horizontal_refresh, HorizontalRefreshOrder::RightToLeft) {
            val |= 0x04;
        }

        val
    }

    /// Return the display (width, height) accounting for current orientation.
    pub const fn display_dimensions(&self) -> (u16, u16) {
        self.orientation
            .dimensions(self.display_size.0, self.display_size.1)
    }

    /// Return the pixel offset accounting for current orientation.
    pub const fn display_offset(&self) -> (u16, u16) {
        if self.orientation.is_landscape() {
            (self.display_offset.1, self.display_offset.0)
        } else {
            self.display_offset
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn madctl_portrait_rgb() {
        let opts = DisplayOptions {
            orientation: Orientation::Portrait,
            color_order: ColorOrder::Rgb,
            ..Default::default()
        };
        // MY=0, MX=1, MV=0, ML=0, BGR=0, MH=0 → 0x40
        assert_eq!(opts.madctl(), 0x40);
    }

    #[test]
    fn madctl_landscape_bgr() {
        let opts = DisplayOptions {
            orientation: Orientation::Landscape,
            color_order: ColorOrder::Bgr,
            ..Default::default()
        };
        // MY=0, MX=0, MV=1, ML=0, BGR=1, MH=0 → 0x28
        assert_eq!(opts.madctl(), 0x28);
    }

    #[test]
    fn madctl_portrait_flipped_rgb() {
        let opts = DisplayOptions {
            orientation: Orientation::PortraitFlipped,
            color_order: ColorOrder::Rgb,
            ..Default::default()
        };
        // MY=1, MX=0, MV=0 → 0x80
        assert_eq!(opts.madctl(), 0x80);
    }

    #[test]
    fn madctl_landscape_flipped_bgr() {
        let opts = DisplayOptions {
            orientation: Orientation::LandscapeFlipped,
            color_order: ColorOrder::Bgr,
            ..Default::default()
        };
        // MY=1, MX=1, MV=1, BGR=1 → 0xE8
        assert_eq!(opts.madctl(), 0xE8);
    }

    #[test]
    fn dimensions_portrait() {
        let opts = DisplayOptions::default();
        assert_eq!(opts.display_dimensions(), (240, 320));
    }

    #[test]
    fn dimensions_landscape() {
        let opts = DisplayOptions {
            orientation: Orientation::Landscape,
            ..Default::default()
        };
        assert_eq!(opts.display_dimensions(), (320, 240));
    }
}
