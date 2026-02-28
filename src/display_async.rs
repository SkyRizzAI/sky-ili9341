/// Async ILI9341 display driver.

use crate::commands::Command;
use crate::error::Error;
use crate::interface_async::AsyncInterface;
use crate::options::{
    ColorInversion, ColorOrder, DisplayOptions, Orientation, FRAMEBUFFER_HEIGHT,
};
use embedded_hal::delay::DelayNs;
use embedded_hal::digital::OutputPin;

const BUF_SIZE: usize = 512;

/// Async ILI9341 display driver.
///
/// Mirrors `Display` but all bus operations are `async`, enabling DMA-backed SPI transfers.
pub struct AsyncDisplay<DI> {
    interface: DI,
    options: DisplayOptions,
    width: u16,
    height: u16,
}

impl<DI: AsyncInterface> AsyncDisplay<DI> {
    /// Create an async display from a pre-configured interface and options, then initialize.
    ///
    /// Note: `reset` and `delay` remain blocking — reset is a GPIO toggle and delay is short.
    pub async fn from_options<RST, DELAY>(
        interface: DI,
        reset: &mut RST,
        delay: &mut DELAY,
        options: DisplayOptions,
    ) -> Result<Self, Error<DI::Error>>
    where
        RST: OutputPin,
        DELAY: DelayNs,
    {
        let (width, height) = options.display_dimensions();
        let mut display = Self {
            interface,
            options,
            width,
            height,
        };

        display.hard_reset(reset, delay)?;
        display.init_sequence(delay).await?;

        Ok(display)
    }

    fn hard_reset<RST, DELAY>(
        &mut self,
        reset: &mut RST,
        delay: &mut DELAY,
    ) -> Result<(), Error<DI::Error>>
    where
        RST: OutputPin,
        DELAY: DelayNs,
    {
        reset.set_high().map_err(|_| Error::ResetPin)?;
        delay.delay_ms(5);
        reset.set_low().map_err(|_| Error::ResetPin)?;
        delay.delay_us(20);
        reset.set_high().map_err(|_| Error::ResetPin)?;
        delay.delay_ms(120);
        Ok(())
    }

    async fn init_sequence<DELAY>(&mut self, delay: &mut DELAY) -> Result<(), Error<DI::Error>>
    where
        DELAY: DelayNs,
    {
        self.command(Command::SoftwareReset, &[]).await?;
        delay.delay_ms(150);

        self.command(Command::SleepOut, &[]).await?;
        delay.delay_ms(150);

        self.command(Command::PowerControlA, &[0x39, 0x2C, 0x00, 0x34, 0x02])
            .await?;
        self.command(Command::PowerControlB, &[0x00, 0xC1, 0x30])
            .await?;
        self.command(Command::DriverTimingControlA, &[0x85, 0x00, 0x78])
            .await?;
        self.command(Command::DriverTimingControlB, &[0x00, 0x00])
            .await?;
        self.command(
            Command::PowerOnSequenceControl,
            &[0x64, 0x03, 0x12, 0x81],
        )
        .await?;
        self.command(Command::PumpRatioControl, &[0x20]).await?;

        self.command(Command::PowerControl1, &[0x23]).await?;
        self.command(Command::PowerControl2, &[0x10]).await?;
        self.command(Command::VcomControl1, &[0x3E, 0x28]).await?;
        self.command(Command::VcomControl2, &[0x86]).await?;

        let madctl = self.options.madctl();
        self.command(Command::MemoryAccessControl, &[madctl]).await?;

        self.command(Command::PixelFormatSet, &[0x55]).await?;

        self.command(Command::FrameRateControlNormal, &[0x00, 0x1B])
            .await?;
        self.command(Command::DisplayFunctionControl, &[0x08, 0x82, 0x27])
            .await?;

        self.command(Command::Enable3Gamma, &[0x00]).await?;
        self.command(Command::GammaSet, &[0x01]).await?;

        self.command(
            Command::PositiveGammaCorrection,
            &[
                0x0F, 0x31, 0x2B, 0x0C, 0x0E, 0x08, 0x4E, 0xF1, 0x37, 0x07, 0x10, 0x03, 0x0E,
                0x09, 0x00,
            ],
        )
        .await?;

        self.command(
            Command::NegativeGammaCorrection,
            &[
                0x00, 0x0E, 0x14, 0x03, 0x11, 0x07, 0x31, 0xC1, 0x48, 0x08, 0x0F, 0x0C, 0x31,
                0x36, 0x0F,
            ],
        )
        .await?;

        match self.options.invert_colors {
            ColorInversion::Normal => self.command(Command::InvertOff, &[]).await?,
            ColorInversion::Inverted => self.command(Command::InvertOn, &[]).await?,
        }

        self.command(Command::NormalModeOn, &[]).await?;
        self.command(Command::DisplayOn, &[]).await?;

        Ok(())
    }

    // -- Public drawing API --

    /// Set the address window for subsequent pixel writes.
    pub async fn set_address_window(
        &mut self,
        sx: u16,
        sy: u16,
        ex: u16,
        ey: u16,
    ) -> Result<(), Error<DI::Error>> {
        let (ox, oy) = self.options.display_offset();

        let sx = sx + ox;
        let ex = ex + ox;
        let sy = sy + oy;
        let ey = ey + oy;

        self.command(
            Command::ColumnAddressSet,
            &[(sx >> 8) as u8, sx as u8, (ex >> 8) as u8, ex as u8],
        )
        .await?;
        self.command(
            Command::PageAddressSet,
            &[(sy >> 8) as u8, sy as u8, (ey >> 8) as u8, ey as u8],
        )
        .await?;
        Ok(())
    }

    /// Send MemoryWrite command then stream raw pixel bytes.
    pub async fn write_pixels_raw(&mut self, data: &[u8]) -> Result<(), Error<DI::Error>> {
        self.command(Command::MemoryWrite, &[]).await?;
        self.interface.send_data(data).await
    }

    /// Continue streaming pixel data without re-sending MemoryWrite.
    pub async fn write_pixels_continue(&mut self, data: &[u8]) -> Result<(), Error<DI::Error>> {
        self.interface.send_data(data).await
    }

    /// Set an address window and write pixels from a u16 iterator (RGB565).
    pub async fn write_pixels(
        &mut self,
        sx: u16,
        sy: u16,
        ex: u16,
        ey: u16,
        pixels: impl IntoIterator<Item = u16>,
    ) -> Result<(), Error<DI::Error>> {
        self.set_address_window(sx, sy, ex, ey).await?;
        self.command(Command::MemoryWrite, &[]).await?;
        self.flush_pixels(pixels).await
    }

    async fn flush_pixels(
        &mut self,
        pixels: impl IntoIterator<Item = u16>,
    ) -> Result<(), Error<DI::Error>> {
        let mut buf = [0u8; BUF_SIZE];
        let mut pos = 0;

        for pixel in pixels {
            let bytes = pixel.to_be_bytes();
            buf[pos] = bytes[0];
            buf[pos + 1] = bytes[1];
            pos += 2;

            if pos >= buf.len() {
                self.interface.send_data(&buf[..pos]).await?;
                pos = 0;
            }
        }

        if pos > 0 {
            self.interface.send_data(&buf[..pos]).await?;
        }

        Ok(())
    }

    /// Fill a rectangular region with a single RGB565 color.
    pub async fn fill_rect(
        &mut self,
        sx: u16,
        sy: u16,
        ex: u16,
        ey: u16,
        color: u16,
    ) -> Result<(), Error<DI::Error>> {
        self.set_address_window(sx, sy, ex, ey).await?;
        self.command(Command::MemoryWrite, &[]).await?;

        let pixel_count = (ex as u32 - sx as u32 + 1) * (ey as u32 - sy as u32 + 1);

        let hi = (color >> 8) as u8;
        let lo = color as u8;
        let mut buf = [0u8; BUF_SIZE];
        for i in (0..buf.len()).step_by(2) {
            buf[i] = hi;
            buf[i + 1] = lo;
        }

        let pixels_per_chunk = (buf.len() / 2) as u32;
        let full_chunks = pixel_count / pixels_per_chunk;
        let remainder = (pixel_count % pixels_per_chunk) as usize * 2;

        for _ in 0..full_chunks {
            self.interface.send_data(&buf).await?;
        }

        if remainder > 0 {
            self.interface.send_data(&buf[..remainder]).await?;
        }

        Ok(())
    }

    /// Fill the entire screen with a single RGB565 color.
    pub async fn clear_screen(&mut self, color: u16) -> Result<(), Error<DI::Error>> {
        self.fill_rect(0, 0, self.width - 1, self.height - 1, color)
            .await
    }

    /// Draw a single pixel.
    pub async fn draw_pixel(
        &mut self,
        x: u16,
        y: u16,
        color: u16,
    ) -> Result<(), Error<DI::Error>> {
        self.set_address_window(x, y, x, y).await?;
        self.write_pixels_raw(&color.to_be_bytes()).await
    }

    // -- Display control API --

    /// Change orientation at runtime.
    pub async fn set_orientation(
        &mut self,
        orientation: Orientation,
    ) -> Result<(), Error<DI::Error>> {
        let was_landscape = self.options.orientation.is_landscape();
        self.options.orientation = orientation;
        let madctl = self.options.madctl();
        self.command(Command::MemoryAccessControl, &[madctl])
            .await?;

        if was_landscape != orientation.is_landscape() {
            core::mem::swap(&mut self.width, &mut self.height);
        }

        Ok(())
    }

    /// Change color order at runtime.
    pub async fn set_color_order(&mut self, order: ColorOrder) -> Result<(), Error<DI::Error>> {
        self.options.color_order = order;
        let madctl = self.options.madctl();
        self.command(Command::MemoryAccessControl, &[madctl]).await
    }

    /// Enter sleep mode.
    pub async fn sleep<DELAY: DelayNs>(
        &mut self,
        delay: &mut DELAY,
    ) -> Result<(), Error<DI::Error>> {
        self.command(Command::SleepIn, &[]).await?;
        delay.delay_ms(120);
        Ok(())
    }

    /// Exit sleep mode.
    pub async fn wake<DELAY: DelayNs>(
        &mut self,
        delay: &mut DELAY,
    ) -> Result<(), Error<DI::Error>> {
        self.command(Command::SleepOut, &[]).await?;
        delay.delay_ms(120);
        Ok(())
    }

    /// Turn the display on.
    pub async fn display_on(&mut self) -> Result<(), Error<DI::Error>> {
        self.command(Command::DisplayOn, &[]).await
    }

    /// Turn the display off.
    pub async fn display_off(&mut self) -> Result<(), Error<DI::Error>> {
        self.command(Command::DisplayOff, &[]).await
    }

    /// Enable color inversion.
    pub async fn invert_on(&mut self) -> Result<(), Error<DI::Error>> {
        self.command(Command::InvertOn, &[]).await
    }

    /// Disable color inversion.
    pub async fn invert_off(&mut self) -> Result<(), Error<DI::Error>> {
        self.command(Command::InvertOff, &[]).await
    }

    /// Enter idle mode.
    pub async fn idle_on(&mut self) -> Result<(), Error<DI::Error>> {
        self.command(Command::IdleModeOn, &[]).await
    }

    /// Exit idle mode.
    pub async fn idle_off(&mut self) -> Result<(), Error<DI::Error>> {
        self.command(Command::IdleModeOff, &[]).await
    }

    /// Set display brightness (0–255).
    pub async fn set_brightness(&mut self, brightness: u8) -> Result<(), Error<DI::Error>> {
        self.command(Command::SetBrightness, &[brightness]).await
    }

    /// Define a vertical scroll area.
    pub async fn set_scroll_region(
        &mut self,
        top_fixed: u16,
        bottom_fixed: u16,
    ) -> Result<(), Error<DI::Error>> {
        let scroll_area = FRAMEBUFFER_HEIGHT - top_fixed - bottom_fixed;
        self.command(
            Command::VerticalScrollDefinition,
            &[
                (top_fixed >> 8) as u8,
                top_fixed as u8,
                (scroll_area >> 8) as u8,
                scroll_area as u8,
                (bottom_fixed >> 8) as u8,
                bottom_fixed as u8,
            ],
        )
        .await
    }

    /// Set the vertical scroll start address.
    pub async fn set_scroll_offset(&mut self, offset: u16) -> Result<(), Error<DI::Error>> {
        self.command(
            Command::VerticalScrollStartAddr,
            &[(offset >> 8) as u8, offset as u8],
        )
        .await
    }

    // -- Accessors --

    /// Current display width in pixels.
    pub fn width(&self) -> u16 {
        self.width
    }

    /// Current display height in pixels.
    pub fn height(&self) -> u16 {
        self.height
    }

    /// Current display options.
    pub fn options(&self) -> &DisplayOptions {
        &self.options
    }

    /// Access the underlying interface.
    pub fn interface(&mut self) -> &mut DI {
        &mut self.interface
    }

    /// Release the interface, consuming the display.
    pub fn release(self) -> DI {
        self.interface
    }

    // -- Internal --

    async fn command(&mut self, cmd: Command, args: &[u8]) -> Result<(), Error<DI::Error>> {
        self.interface.send_command(cmd.opcode(), args).await
    }
}
