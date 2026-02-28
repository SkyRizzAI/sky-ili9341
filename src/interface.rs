/// Hardware interface trait and blocking SPI implementation.

use crate::error::Error;

/// Abstraction over the display communication bus.
///
/// Implementations handle the DC pin toggling and byte-level transport.
pub trait Interface {
    /// The underlying bus error type.
    type Error;

    /// Send a command byte followed by optional parameter bytes.
    fn send_command(&mut self, command: u8, args: &[u8]) -> Result<(), Error<Self::Error>>;

    /// Send pixel data as a contiguous byte slice.
    ///
    /// `MemoryWrite` (0x2C) must already have been sent before calling this.
    fn send_data(&mut self, data: &[u8]) -> Result<(), Error<Self::Error>>;
}

/// Blanket impl for mutable references.
impl<T: Interface> Interface for &mut T {
    type Error = T::Error;

    #[inline]
    fn send_command(&mut self, command: u8, args: &[u8]) -> Result<(), Error<Self::Error>> {
        T::send_command(self, command, args)
    }

    #[inline]
    fn send_data(&mut self, data: &[u8]) -> Result<(), Error<Self::Error>> {
        T::send_data(self, data)
    }
}

/// Blocking SPI interface using `embedded-hal` 1.0.
///
/// `SPI` must implement `embedded_hal::spi::SpiDevice` (manages CS automatically).
/// `DC` is the data/command selection pin.
pub struct SpiInterface<SPI, DC> {
    spi: SPI,
    dc: DC,
}

impl<SPI, DC> SpiInterface<SPI, DC> {
    /// Create a new SPI interface.
    pub fn new(spi: SPI, dc: DC) -> Self {
        Self { spi, dc }
    }

    /// Release the SPI bus and DC pin.
    pub fn release(self) -> (SPI, DC) {
        (self.spi, self.dc)
    }
}

impl<SPI, DC> Interface for SpiInterface<SPI, DC>
where
    SPI: embedded_hal::spi::SpiDevice,
    DC: embedded_hal::digital::OutputPin,
{
    type Error = SPI::Error;

    fn send_command(&mut self, command: u8, args: &[u8]) -> Result<(), Error<Self::Error>> {
        // DC low = command
        self.dc.set_low().map_err(|_| Error::DcPin)?;
        self.spi.write(&[command]).map_err(Error::Bus)?;

        if !args.is_empty() {
            // DC high = data (parameters)
            self.dc.set_high().map_err(|_| Error::DcPin)?;
            self.spi.write(args).map_err(Error::Bus)?;
        }

        Ok(())
    }

    fn send_data(&mut self, data: &[u8]) -> Result<(), Error<Self::Error>> {
        // DC high = data
        self.dc.set_high().map_err(|_| Error::DcPin)?;
        self.spi.write(data).map_err(Error::Bus)?;
        Ok(())
    }
}
