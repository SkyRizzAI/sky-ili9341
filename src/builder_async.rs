/// Async builder for constructing and initializing the ILI9341 display.

use crate::display_async::AsyncDisplay;
use crate::error::Error;
use crate::interface_async::AsyncInterface;
use crate::options::{
    ColorInversion, ColorOrder, DisplayOptions, HorizontalRefreshOrder, Orientation,
    VerticalRefreshOrder,
};
use embedded_hal::delay::DelayNs;
use embedded_hal::digital::OutputPin;

/// Async builder for configuring and initializing an ILI9341 display.
///
/// # Example
///
/// ```ignore
/// use sky_ili9341::{AsyncBuilder, AsyncSpiInterface, Orientation};
///
/// let di = AsyncSpiInterface::new(spi, dc);
/// let mut display = AsyncBuilder::new(di)
///     .orientation(Orientation::Landscape)
///     .init(&mut reset_pin, &mut delay)
///     .await
///     .unwrap();
/// ```
pub struct AsyncBuilder<DI> {
    interface: DI,
    options: DisplayOptions,
}

impl<DI: AsyncInterface> AsyncBuilder<DI> {
    /// Create a new async builder with default options.
    pub fn new(interface: DI) -> Self {
        Self {
            interface,
            options: DisplayOptions::default(),
        }
    }

    /// Create a new async builder with pre-configured options (e.g. from [`crate::presets`]).
    pub fn with_options(interface: DI, options: DisplayOptions) -> Self {
        Self { interface, options }
    }

    /// Set the display orientation.
    pub fn orientation(mut self, orientation: Orientation) -> Self {
        self.options.orientation = orientation;
        self
    }

    /// Set the subpixel color order.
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

    /// Set the physical display size in portrait orientation.
    pub fn display_size(mut self, width: u16, height: u16) -> Self {
        self.options.display_size = (width, height);
        self
    }

    /// Set a pixel offset for the visible area.
    pub fn display_offset(mut self, x: u16, y: u16) -> Self {
        self.options.display_offset = (x, y);
        self
    }

    /// Initialize the display with the configured options.
    pub async fn init<RST, DELAY>(
        self,
        reset: &mut RST,
        delay: &mut DELAY,
    ) -> Result<AsyncDisplay<DI>, Error<DI::Error>>
    where
        RST: OutputPin,
        DELAY: DelayNs,
    {
        AsyncDisplay::from_options(self.interface, reset, delay, self.options).await
    }
}
