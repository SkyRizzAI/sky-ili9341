/// Error types for the sky-ili9341 driver.

/// Errors that can occur when communicating with the display.
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Error<BUS> {
    /// Bus communication error (SPI, etc.).
    Bus(BUS),
    /// The DC (data/command) pin failed to change state.
    DcPin,
    /// The reset pin failed to change state.
    ResetPin,
}

impl<BUS> From<BUS> for Error<BUS> {
    fn from(e: BUS) -> Self {
        Self::Bus(e)
    }
}
