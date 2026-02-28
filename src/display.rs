/// The ILI9341 display driver.
///
/// This module contains the core blocking display driver. It handles the
/// hardware initialization sequence, address window management, and all
/// drawing operations through buffered 512-byte SPI writes.
///
/// Use [`Builder`](crate::Builder) to construct a [`Display`] with the
/// correct settings for your board.

use crate::commands::Command;
use crate::error::Error;
use crate::interface::Interface;
use crate::options::{ColorInversion, ColorOrder, DisplayOptions, Orientation};
use embedded_hal::delay::DelayNs;
use embedded_hal::digital::OutputPin;

/// SPI transfer buffer size in bytes.
///
/// 512 bytes = 256 pixels per SPI transaction. This balances stack usage
/// against throughput. ESP32 DMA benefits from larger transfers; this
/// reduces a full-screen clear (240×320 = 76,800 pixels) from 2,400
/// transactions (at 64B) down to 300.
const BUF_SIZE: usize = 512;

/// ILI9341 display driver.
pub struct Display<DI> {
    interface: DI,
    options: DisplayOptions,
    width: u16,
    height: u16,
}

impl<DI: Interface> Display<DI> {
    /// Create a display from a pre-configured interface and options, then initialize.
    pub(crate) fn from_options<RST, DELAY>(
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
        display.init_sequence(delay)?;

        Ok(display)
    }

    /// Perform hardware reset per ILI9341 datasheet timing requirements.
    ///
    /// Sequence: HIGH (stable) → LOW ≥10µs (reset pulse) → HIGH, then wait
    /// ≥5ms before commands and ≥120ms before Sleep Out.
    fn hard_reset<RST, DELAY>(
        &mut self,
        reset: &mut RST,
        delay: &mut DELAY,
    ) -> Result<(), Error<DI::Error>>
    where
        RST: OutputPin,
        DELAY: DelayNs,
    {
        // Ensure reset starts high
        reset.set_high().map_err(|_| Error::ResetPin)?;
        delay.delay_ms(5);
        // Active-low reset pulse (min 10µs per datasheet)
        reset.set_low().map_err(|_| Error::ResetPin)?;
        delay.delay_us(20);
        // Release reset
        reset.set_high().map_err(|_| Error::ResetPin)?;
        // Wait for display to stabilize after reset (datasheet: 5ms before
        // commands, 120ms before Sleep Out — we cover both)
        delay.delay_ms(120);
        Ok(())
    }

    /// Run the standard ILI9341 initialization sequence.
    fn init_sequence<DELAY>(&mut self, delay: &mut DELAY) -> Result<(), Error<DI::Error>>
    where
        DELAY: DelayNs,
    {
        // Software reset
        self.command(Command::SoftwareReset, &[])?;
        delay.delay_ms(150);

        // Exit sleep mode (required before any display command)
        self.command(Command::SleepOut, &[])?;
        delay.delay_ms(150);

        // --- Extended command set (power + timing) ---
        self.command(Command::PowerControlA, &[0x39, 0x2C, 0x00, 0x34, 0x02])?;
        self.command(Command::PowerControlB, &[0x00, 0xC1, 0x30])?;
        self.command(Command::DriverTimingControlA, &[0x85, 0x00, 0x78])?;
        self.command(Command::DriverTimingControlB, &[0x00, 0x00])?;
        self.command(Command::PowerOnSequenceControl, &[0x64, 0x03, 0x12, 0x81])?;
        self.command(Command::PumpRatioControl, &[0x20])?;

        // VCOM and power levels
        self.command(Command::PowerControl1, &[0x23])?;
        self.command(Command::PowerControl2, &[0x10])?;
        self.command(Command::VcomControl1, &[0x3E, 0x28])?;
        self.command(Command::VcomControl2, &[0x86])?;

        // --- Display configuration ---

        // MADCTL — orientation + color order from our configurable options
        let madctl = self.options.madctl();
        self.command(Command::MemoryAccessControl, &[madctl])?;

        // 16-bit pixel format: RGB565 for both MCU and RGB interfaces
        self.command(Command::PixelFormatSet, &[0x55])?;

        // Frame rate: 70Hz (division ratio=0, 27 clocks per line)
        self.command(Command::FrameRateControlNormal, &[0x00, 0x1B])?;

        // Display function: non-display area ISC[3:0]=0b1000, scan cycle, LCD driver lines
        self.command(Command::DisplayFunctionControl, &[0x08, 0x82, 0x27])?;

        // --- Gamma ---
        self.command(Command::Enable3Gamma, &[0x00])?;
        self.command(Command::GammaSet, &[0x01])?;
        self.command(
            Command::PositiveGammaCorrection,
            &[
                0x0F, 0x31, 0x2B, 0x0C, 0x0E, 0x08, 0x4E, 0xF1, 0x37, 0x07, 0x10, 0x03, 0x0E,
                0x09, 0x00,
            ],
        )?;
        self.command(
            Command::NegativeGammaCorrection,
            &[
                0x00, 0x0E, 0x14, 0x03, 0x11, 0x07, 0x31, 0xC1, 0x48, 0x08, 0x0F, 0x0C, 0x31,
                0x36, 0x0F,
            ],
        )?;

        // --- Color inversion (configurable per board) ---
        match self.options.invert_colors {
            ColorInversion::Normal => self.command(Command::InvertOff, &[])?,
            ColorInversion::Inverted => self.command(Command::InvertOn, &[])?,
        }

        // Normal display mode, then display ON
        self.command(Command::NormalModeOn, &[])?;
        self.command(Command::DisplayOn, &[])?;

        Ok(())
    }

    // -- Public drawing API --

    /// Set the address window for subsequent pixel writes.
    ///
    /// Coordinates are in display space (orientation-aware). Offsets from
    /// `DisplayOptions::display_offset` are applied automatically.
    pub fn set_address_window(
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
        )?;
        self.command(
            Command::PageAddressSet,
            &[(sy >> 8) as u8, sy as u8, (ey >> 8) as u8, ey as u8],
        )?;
        Ok(())
    }

    /// Send the MemoryWrite command then stream pixel data bytes.
    ///
    /// Data must be pre-encoded as RGB565 big-endian byte pairs.
    /// Use this for large, pre-built buffers (e.g., DMA source buffers).
    pub fn write_pixels_raw(&mut self, data: &[u8]) -> Result<(), Error<DI::Error>> {
        self.command(Command::MemoryWrite, &[])?;
        self.interface.send_data(data)
    }

    /// Continue streaming pixel data to the current address window without
    /// re-sending the MemoryWrite command. Use after `write_pixels_raw` for
    /// additional chunks within the same window.
    pub fn write_pixels_continue(&mut self, data: &[u8]) -> Result<(), Error<DI::Error>> {
        self.interface.send_data(data)
    }

    /// Set an address window and write pixels from a u16 iterator (RGB565).
    pub fn write_pixels(
        &mut self,
        sx: u16,
        sy: u16,
        ex: u16,
        ey: u16,
        pixels: impl IntoIterator<Item = u16>,
    ) -> Result<(), Error<DI::Error>> {
        self.set_address_window(sx, sy, ex, ey)?;
        self.command(Command::MemoryWrite, &[])?;
        self.flush_pixels(pixels)
    }

    /// Stream pixel data from an iterator into the current window.
    ///
    /// The address window and MemoryWrite command must already be set.
    /// Uses an internal 512-byte buffer to batch SPI transactions.
    fn flush_pixels(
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
                self.interface.send_data(&buf[..pos])?;
                pos = 0;
            }
        }

        if pos > 0 {
            self.interface.send_data(&buf[..pos])?;
        }

        Ok(())
    }

    /// Fill a rectangular region with a single RGB565 color.
    pub fn fill_rect(
        &mut self,
        sx: u16,
        sy: u16,
        ex: u16,
        ey: u16,
        color: u16,
    ) -> Result<(), Error<DI::Error>> {
        self.set_address_window(sx, sy, ex, ey)?;
        self.command(Command::MemoryWrite, &[])?;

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
            self.interface.send_data(&buf)?;
        }

        if remainder > 0 {
            self.interface.send_data(&buf[..remainder])?;
        }

        Ok(())
    }

    /// Fill the entire screen with a single RGB565 color.
    pub fn clear_screen(&mut self, color: u16) -> Result<(), Error<DI::Error>> {
        self.fill_rect(0, 0, self.width - 1, self.height - 1, color)
    }

    /// Draw a single pixel at (x, y) with a RGB565 color.
    pub fn draw_pixel(&mut self, x: u16, y: u16, color: u16) -> Result<(), Error<DI::Error>> {
        self.set_address_window(x, y, x, y)?;
        self.write_pixels_raw(&color.to_be_bytes())
    }

    // -- Display control API --

    /// Change orientation at runtime.
    pub fn set_orientation(&mut self, orientation: Orientation) -> Result<(), Error<DI::Error>> {
        let was_landscape = self.options.orientation.is_landscape();
        self.options.orientation = orientation;
        let madctl = self.options.madctl();
        self.command(Command::MemoryAccessControl, &[madctl])?;

        if was_landscape != orientation.is_landscape() {
            core::mem::swap(&mut self.width, &mut self.height);
        }

        Ok(())
    }

    /// Change color order at runtime.
    pub fn set_color_order(&mut self, order: ColorOrder) -> Result<(), Error<DI::Error>> {
        self.options.color_order = order;
        let madctl = self.options.madctl();
        self.command(Command::MemoryAccessControl, &[madctl])
    }

    /// Enter sleep mode.
    pub fn sleep<DELAY: DelayNs>(&mut self, delay: &mut DELAY) -> Result<(), Error<DI::Error>> {
        self.command(Command::SleepIn, &[])?;
        delay.delay_ms(120);
        Ok(())
    }

    /// Exit sleep mode.
    pub fn wake<DELAY: DelayNs>(&mut self, delay: &mut DELAY) -> Result<(), Error<DI::Error>> {
        self.command(Command::SleepOut, &[])?;
        delay.delay_ms(120);
        Ok(())
    }

    /// Turn the display on.
    pub fn display_on(&mut self) -> Result<(), Error<DI::Error>> {
        self.command(Command::DisplayOn, &[])
    }

    /// Turn the display off (content preserved in GRAM).
    pub fn display_off(&mut self) -> Result<(), Error<DI::Error>> {
        self.command(Command::DisplayOff, &[])
    }

    /// Enable color inversion.
    pub fn invert_on(&mut self) -> Result<(), Error<DI::Error>> {
        self.command(Command::InvertOn, &[])
    }

    /// Disable color inversion.
    pub fn invert_off(&mut self) -> Result<(), Error<DI::Error>> {
        self.command(Command::InvertOff, &[])
    }

    /// Enter idle mode (reduced color depth to 8 colors).
    pub fn idle_on(&mut self) -> Result<(), Error<DI::Error>> {
        self.command(Command::IdleModeOn, &[])
    }

    /// Exit idle mode.
    pub fn idle_off(&mut self) -> Result<(), Error<DI::Error>> {
        self.command(Command::IdleModeOff, &[])
    }

    /// Set display brightness (0–255).
    pub fn set_brightness(&mut self, brightness: u8) -> Result<(), Error<DI::Error>> {
        self.command(Command::SetBrightness, &[brightness])
    }

    /// Define a vertical scroll area.
    ///
    /// `top_fixed` and `bottom_fixed` are the number of lines that stay fixed.
    /// The scroll area is the region between them.
    pub fn set_scroll_region(
        &mut self,
        top_fixed: u16,
        bottom_fixed: u16,
    ) -> Result<(), Error<DI::Error>> {
        let scroll_area = crate::options::FRAMEBUFFER_HEIGHT - top_fixed - bottom_fixed;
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
    }

    /// Set the vertical scroll start address.
    pub fn set_scroll_offset(&mut self, offset: u16) -> Result<(), Error<DI::Error>> {
        self.command(
            Command::VerticalScrollStartAddr,
            &[(offset >> 8) as u8, offset as u8],
        )
    }

    // -- Accessors --

    /// Current display width in pixels (orientation-aware).
    pub fn width(&self) -> u16 {
        self.width
    }

    /// Current display height in pixels (orientation-aware).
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

    // -- Internal helpers --

    fn command(&mut self, cmd: Command, args: &[u8]) -> Result<(), Error<DI::Error>> {
        self.interface.send_command(cmd.opcode(), args)
    }
}
