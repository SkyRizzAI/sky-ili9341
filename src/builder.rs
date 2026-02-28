/// Builder for constructing and initializing the ILI9341 display.

use crate::display::Display;
use crate::error::Error;
use crate::interface::Interface;
use crate::options::{
    ColorInversion, ColorOrder, DisplayOptions, HorizontalRefreshOrder, Orientation,
    VerticalRefreshOrder,
};
use embedded_hal::delay::DelayNs;
use embedded_hal::digital::OutputPin;

/// Builder for configuring and initializing an ILI9341 display.
///
/// # Example
///
/// ```ignore
/// use sky_ili9341::{Builder, SpiInterface, Orientation, ColorOrder};
///
/// let di = SpiInterface::new(spi, dc);
/// let mut display = Builder::new(di)
///     .orientation(Orientation::Landscape)
///     .color_order(ColorOrder::Bgr)
///     .init(&mut reset_pin, &mut delay)
///     .unwrap();
///
/// display.clear_screen(0x0000).unwrap();
/// ```
pub struct Builder<DI> {
    interface: DI,
    options: DisplayOptions,
}

impl<DI: Interface> Builder<DI> {
    /// Create a new builder with default options (Portrait, RGB, 240×320).
    pub fn new(interface: DI) -> Self {
        Self {
            interface,
            options: DisplayOptions::default(),
        }
    }

    /// Create a new builder with pre-configured options (e.g. from [`crate::presets`]).
    ///
    /// # Example
    ///
    /// ```ignore
    /// use sky_ili9341::{Builder, SpiInterface, presets};
    ///
    /// let di = SpiInterface::new(spi, dc);
    /// let mut display = Builder::with_options(di, presets::esp32_2432s028r())
    ///     .init(&mut reset, &mut delay)
    ///     .unwrap();
    /// ```
    pub fn with_options(interface: DI, options: DisplayOptions) -> Self {
        Self { interface, options }
    }

    /// Set the display orientation.
    pub fn orientation(mut self, orientation: Orientation) -> Self {
        self.options.orientation = orientation;
        self
    }

    /// Set the subpixel color order (RGB or BGR).
    pub fn color_order(mut self, order: ColorOrder) -> Self {
        self.options.color_order = order;
        self
    }

    /// Enable or disable hardware color inversion.
    pub fn invert_colors(mut self, inversion: ColorInversion) -> Self {
        self.options.invert_colors = inversion;
        self
    }

    /// Set the vertical refresh order.
    pub fn vertical_refresh(mut self, order: VerticalRefreshOrder) -> Self {
        self.options.vertical_refresh = order;
        self
    }

    /// Set the horizontal refresh order.
    pub fn horizontal_refresh(mut self, order: HorizontalRefreshOrder) -> Self {
        self.options.horizontal_refresh = order;
        self
    }

    /// Set the physical display size in portrait orientation (width, height).
    ///
    /// Defaults to (240, 320). Only change this for non-standard panels.
    pub fn display_size(mut self, width: u16, height: u16) -> Self {
        self.options.display_size = (width, height);
        self
    }

    /// Set a pixel offset for displays whose visible area doesn't start at (0, 0).
    pub fn display_offset(mut self, x: u16, y: u16) -> Self {
        self.options.display_offset = (x, y);
        self
    }

    /// Initialize the display with the configured options.
    pub fn init<RST, DELAY>(
        self,
        reset: &mut RST,
        delay: &mut DELAY,
    ) -> Result<Display<DI>, Error<DI::Error>>
    where
        RST: OutputPin,
        DELAY: DelayNs,
    {
        Display::from_options(self.interface, reset, delay, self.options)
    }
}
