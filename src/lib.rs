#![no_std]

#[cfg(feature = "v1")]
pub use microbit_neopixel_v1::{Neopixel, Color, HEAP};

#[cfg(feature = "v2")]
pub use microbit_neopixel_v2::{Neopixel, HEAP, Color};

use embedded_graphics::{pixelcolor, prelude::*};

#[derive(Debug)]
pub struct OutOfBoundsError;

pub struct Screen {
    pub neopixel: Neopixel,
    pub width: u8,
    pub height: u8,
}

impl Screen {
    pub fn new(neopixel: Neopixel, width: u8, height: u8) -> Self {
        Self {
            neopixel,
            width,
            height,
        }
    }

    pub fn set_pixel(&mut self, x: u8, y: u8, color: &Color) -> Result<(), OutOfBoundsError> {
        if x > self.width || y > self.height {
            return Result::Err(OutOfBoundsError)
        }

        let pixel_index: u16;

        if y % 2 == 0 {
            pixel_index = (self.width + 1) as u16 * y as u16 + x as u16;
        } else {
            pixel_index = (self.width + 1) as u16 * y as u16 + self.width as u16 - 1 - x as u16;
        }

        self.neopixel.set_pixel(pixel_index, color);

        Result::Ok(())
    }

    pub fn show(&mut self) {
        self.neopixel.show();
    }
}

impl OriginDimensions for Screen {
    fn size(&self) -> Size {
        Size {
            width: self.width as u32,
            height: self.height as u32,
        }
    }
}

impl DrawTarget for Screen {
    type Color = pixelcolor::Rgb888;
    type Error = OutOfBoundsError;

    fn draw_iter<I>(&mut self, pixels: I) -> Result<(), Self::Error>
        where
            I: IntoIterator<Item = Pixel<Self::Color>> {
        for pixel in pixels {
            self.set_pixel(
                pixel.0.x as u8,
                self.height - 1 - (pixel.0.y as u8),
                &Color::new(pixel.1.r(), pixel.1.g(), pixel.1.b()),
            )?;
        }

        Result::Ok(())
    }
}
