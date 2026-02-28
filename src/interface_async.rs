/// Async hardware interface trait and async SPI implementation.

use crate::error::Error;

/// Async abstraction over the display communication bus.
pub trait AsyncInterface {
    /// The underlying bus error type.
    type Error;

    /// Send a command byte followed by optional parameter bytes.
    #[allow(async_fn_in_trait)]
    async fn send_command(&mut self, command: u8, args: &[u8]) -> Result<(), Error<Self::Error>>;

    /// Send pixel data as a contiguous byte slice.
    ///
    /// `MemoryWrite` (0x2C) must already have been sent before calling this.
    #[allow(async_fn_in_trait)]
    async fn send_data(&mut self, data: &[u8]) -> Result<(), Error<Self::Error>>;
}

/// Blanket impl for mutable references.
impl<T: AsyncInterface> AsyncInterface for &mut T {
    type Error = T::Error;

    async fn send_command(&mut self, command: u8, args: &[u8]) -> Result<(), Error<Self::Error>> {
        T::send_command(self, command, args).await
    }

    async fn send_data(&mut self, data: &[u8]) -> Result<(), Error<Self::Error>> {
        T::send_data(self, data).await
    }
}

/// Async SPI interface using `embedded-hal-async`.
///
/// `SPI` must implement `embedded_hal_async::spi::SpiDevice`.
/// `DC` is the data/command selection pin (blocking `OutputPin` is fine — pin toggles are instant).
pub struct AsyncSpiInterface<SPI, DC> {
    spi: SPI,
    dc: DC,
}

impl<SPI, DC> AsyncSpiInterface<SPI, DC> {
    /// Create a new async SPI interface.
    pub fn new(spi: SPI, dc: DC) -> Self {
        Self { spi, dc }
    }

    /// Release the SPI bus and DC pin.
    pub fn release(self) -> (SPI, DC) {
        (self.spi, self.dc)
    }
}

impl<SPI, DC> AsyncInterface for AsyncSpiInterface<SPI, DC>
where
    SPI: embedded_hal_async::spi::SpiDevice,
    DC: embedded_hal::digital::OutputPin,
{
    type Error = SPI::Error;

    async fn send_command(&mut self, command: u8, args: &[u8]) -> Result<(), Error<Self::Error>> {
        // DC low = command
        self.dc.set_low().map_err(|_| Error::DcPin)?;
        self.spi.write(&[command]).await.map_err(Error::Bus)?;

        if !args.is_empty() {
            // DC high = data (parameters)
            self.dc.set_high().map_err(|_| Error::DcPin)?;
            self.spi.write(args).await.map_err(Error::Bus)?;
        }

        Ok(())
    }

    async fn send_data(&mut self, data: &[u8]) -> Result<(), Error<Self::Error>> {
        // DC high = data
        self.dc.set_high().map_err(|_| Error::DcPin)?;
        self.spi.write(data).await.map_err(Error::Bus)?;
        Ok(())
    }
}
