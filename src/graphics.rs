/// `embedded-graphics-core` `DrawTarget` implementation.
///
/// When the `graphics` feature is enabled, [`Display`] implements
/// [`DrawTarget`](embedded_graphics_core::draw_target::DrawTarget) with:
///
/// - **`fill_contiguous`** — streams pixels to a window in a single SPI burst
/// - **`fill_solid`** — optimized solid rectangle fill (no per-pixel overhead)
/// - **`clear`** — full-screen clear via `clear_screen`
/// - **`draw_iter`** — fallback per-pixel drawing (prefer the above when possible)

use crate::display::Display;
use crate::error::Error;
use crate::interface::Interface;
use embedded_graphics_core::{
    pixelcolor::{raw::RawU16, Rgb565},
    prelude::*,
    primitives::Rectangle,
};

impl<DI: Interface> OriginDimensions for Display<DI> {
    fn size(&self) -> Size {
        Size::new(self.width() as u32, self.height() as u32)
    }
}

impl<DI: Interface> DrawTarget for Display<DI> {
    type Color = Rgb565;
    type Error = Error<DI::Error>;

    fn draw_iter<I>(&mut self, pixels: I) -> Result<(), Self::Error>
    where
        I: IntoIterator<Item = Pixel<Self::Color>>,
    {
        let bb = self.bounding_box();

        for Pixel(point, color) in pixels {
            if bb.contains(point) {
                let x = point.x as u16;
                let y = point.y as u16;
                let raw = RawU16::from(color).into_inner();
                self.draw_pixel(x, y, raw)?;
            }
        }
        Ok(())
    }

    fn fill_contiguous<I>(&mut self, area: &Rectangle, colors: I) -> Result<(), Self::Error>
    where
        I: IntoIterator<Item = Self::Color>,
    {
        let drawable_area = area.intersection(&self.bounding_box());

        if let Some(bottom_right) = drawable_area.bottom_right() {
            let x0 = drawable_area.top_left.x as u16;
            let y0 = drawable_area.top_left.y as u16;
            let x1 = bottom_right.x as u16;
            let y1 = bottom_right.y as u16;

            if area == &drawable_area {
                // Entire area is on screen — set window once, stream all pixels
                self.write_pixels(
                    x0,
                    y0,
                    x1,
                    y1,
                    area.points()
                        .zip(colors)
                        .map(|(_, c)| RawU16::from(c).into_inner()),
                )?;
            } else {
                // Partial — filter to only on-screen pixels
                self.write_pixels(
                    x0,
                    y0,
                    x1,
                    y1,
                    area.points()
                        .zip(colors)
                        .filter(|(p, _)| drawable_area.contains(*p))
                        .map(|(_, c)| RawU16::from(c).into_inner()),
                )?;
            }
        }

        Ok(())
    }

    fn fill_solid(&mut self, area: &Rectangle, color: Self::Color) -> Result<(), Self::Error> {
        let drawable_area = area.intersection(&self.bounding_box());

        if let Some(bottom_right) = drawable_area.bottom_right() {
            let raw = RawU16::from(color).into_inner();
            self.fill_rect(
                drawable_area.top_left.x as u16,
                drawable_area.top_left.y as u16,
                bottom_right.x as u16,
                bottom_right.y as u16,
                raw,
            )?;
        }

        Ok(())
    }

    fn clear(&mut self, color: Self::Color) -> Result<(), Self::Error> {
        let raw = RawU16::from(color).into_inner();
        self.clear_screen(raw)
    }
}
