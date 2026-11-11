//! The lifecycle of a graphic that lives in the terminal.
//!
//! The three protocols behave differently once the picture is on screen, and
//! the differences have to be respected or the terminal is left with an image
//! nobody asked for.
//!
//! * Kitty transmits the pixels once and then *places* them. A resize is a
//!   placement with a new size, not a new upload. Closing the overlay drops
//!   the placement but keeps the pixels, so opening it again costs nothing.
//! * Sixel and iTerm2 have no placement handle. Every draw sends the whole
//!   image again, and closing the overlay simply stops drawing.
//! * The raster is drawn by the widget layer and has no terminal state at
//!   all.
//!
//! The image identifiers are namespaced so they cannot collide with another
//! application that happens to share the terminal.

use std::io::Write;

use image::DynamicImage;
use ratatui::layout::Rect;

use crate::graphics::capabilities::GraphicsProtocol;
use crate::graphics::cell::CellMetrics;
use crate::graphics::{iterm, kitty, sixel};

/// The image identifier used by eyes1te.
const IMAGE_ID: u32 = 0x4559_0001;

/// The placement identifier used by eyes1te.
const PLACEMENT_ID: u32 = 0x4559_0002;

/// A picture that may be on the terminal right now.
pub struct Graphic {
    /// The protocol this graphic speaks.
    protocol: GraphicsProtocol,
    /// Whether the pixels have been transmitted.
    transmitted: bool,
}

impl Graphic {
    /// A graphic that draws through `protocol`.
    pub fn new(protocol: GraphicsProtocol) -> Self {
        Self {
            protocol,
            transmitted: false,
        }
    }

    /// The protocol this graphic speaks.
    pub fn protocol(&self) -> GraphicsProtocol {
        self.protocol
    }

    /// Draw the picture into `area`.
    ///
    /// `area` is the cell rectangle the picture should occupy. `metrics` is
    /// the pixel size of one cell, which the raster protocols need in order
    /// to size the picture.
    pub fn draw<W: Write>(
        &mut self,
        out: &mut W,
        image: &DynamicImage,
        png: &[u8],
        area: Rect,
        metrics: CellMetrics,
    ) -> std::io::Result<()> {
        if area.width == 0 || area.height == 0 {
            return Ok(());
        }
        match self.protocol {
            GraphicsProtocol::Kitty => self.draw_kitty(out, image, png, area),
            GraphicsProtocol::Sixel => {
                kitty::cursor_to(out, area.x, area.y)?;
                let pixels = sixel::encode(
                    image,
                    u32::from(area.width) * u32::from(metrics.width),
                    u32::from(area.height) * u32::from(metrics.height),
                );
                out.write_all(pixels.as_bytes())?;
                Ok(())
            }
            GraphicsProtocol::Iterm2 => {
                kitty::cursor_to(out, area.x, area.y)?;
                out.write_all(iterm::encode(png, area.width, area.height).as_bytes())?;
                Ok(())
            }
            GraphicsProtocol::Raster => Ok(()),
        }
    }

    /// Draw the picture through the Kitty protocol.
    fn draw_kitty<W: Write>(
        &mut self,
        out: &mut W,
        image: &DynamicImage,
        png: &[u8],
        area: Rect,
    ) -> std::io::Result<()> {
        let placement = kitty::Placement {
            id: PLACEMENT_ID,
            x_offset: 0,
            y_offset: 0,
            z: 0,
        };
        kitty::cursor_to(out, area.x, area.y)?;
        if self.transmitted {
            // The pixels are already resident. Only the size changes.
            kitty::place(out, IMAGE_ID, placement, area.width, area.height)?;
        } else {
            kitty::transmit(
                out,
                &kitty::Transmit {
                    id: IMAGE_ID,
                    format: kitty::Format::Png,
                    medium: kitty::Medium::Direct,
                    width: image.width(),
                    height: image.height(),
                    columns: area.width,
                    rows: area.height,
                    payload: png,
                    placement: Some(placement),
                },
            )?;
            self.transmitted = true;
        }
        Ok(())
    }

    /// Take the picture off the screen but keep the pixels.
    ///
    /// This is what closing the overlay does: the picture disappears, and
    /// opening the overlay again is a placement rather than an upload.
    pub fn clear<W: Write>(&mut self, out: &mut W) -> std::io::Result<()> {
        if self.protocol == GraphicsProtocol::Kitty && self.transmitted {
            kitty::delete_placement(out, IMAGE_ID, PLACEMENT_ID)?;
        }
        Ok(())
    }

    /// Free everything the terminal is holding for this picture.
    pub fn release<W: Write>(&mut self, out: &mut W) -> std::io::Result<()> {
        if self.protocol == GraphicsProtocol::Kitty && self.transmitted {
            kitty::delete_image(out, IMAGE_ID)?;
            self.transmitted = false;
        }
        Ok(())
    }

    /// Whether the pixels are currently resident in the terminal.
    pub fn transmitted(&self) -> bool {
        self.transmitted
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{ImageBuffer, Rgb};

    fn picture() -> (DynamicImage, Vec<u8>) {
        let image = DynamicImage::ImageRgb8(ImageBuffer::from_pixel(4, 4, Rgb([255, 0, 0])));
        (image, b"png-bytes".to_vec())
    }

    fn text(out: &[u8]) -> String {
        String::from_utf8(out.to_vec()).expect("the graphic writes text")
    }

    #[test]
    fn the_raster_protocol_writes_nothing_to_the_terminal() {
        let mut out = Vec::new();
        let (image, png) = picture();
        let mut graphic = Graphic::new(GraphicsProtocol::Raster);
        graphic
            .draw(
                &mut out,
                &image,
                &png,
                Rect::new(4, 2, 20, 10),
                CellMetrics::ASSUMED,
            )
            .expect("the graphic writes");
        assert!(out.is_empty());
    }

    #[test]
    fn kitty_transmits_once_and_then_only_places() {
        let mut out = Vec::new();
        let (image, png) = picture();
        let mut graphic = Graphic::new(GraphicsProtocol::Kitty);
        let area = Rect::new(4, 2, 20, 10);

        graphic
            .draw(&mut out, &image, &png, area, CellMetrics::ASSUMED)
            .expect("the graphic writes");
        let first = text(&out);
        assert!(first.contains("a=T"));
        assert!(first.contains("f=100"));
        assert!(graphic.transmitted());

        out.clear();
        graphic
            .draw(&mut out, &image, &png, area, CellMetrics::ASSUMED)
            .expect("the graphic writes");
        let second = text(&out);
        assert!(second.contains("a=p"));
        assert!(!second.contains("a=T"));
        assert!(!second.contains("png-bytes"));
    }

    #[test]
    fn a_kitty_resize_keeps_the_pixels() {
        let mut out = Vec::new();
        let (image, png) = picture();
        let mut graphic = Graphic::new(GraphicsProtocol::Kitty);
        graphic
            .draw(
                &mut out,
                &image,
                &png,
                Rect::new(0, 0, 20, 10),
                CellMetrics::ASSUMED,
            )
            .expect("the graphic writes");
        out.clear();
        graphic
            .draw(
                &mut out,
                &image,
                &png,
                Rect::new(0, 0, 30, 12),
                CellMetrics::ASSUMED,
            )
            .expect("the graphic writes");
        let sequence = text(&out);
        assert!(sequence.contains("a=p"));
        assert!(sequence.contains("c=30"));
        assert!(sequence.contains("r=12"));
    }

    #[test]
    fn clearing_a_kitty_picture_keeps_the_pixels_resident() {
        let mut out = Vec::new();
        let (image, png) = picture();
        let mut graphic = Graphic::new(GraphicsProtocol::Kitty);
        graphic
            .draw(
                &mut out,
                &image,
                &png,
                Rect::new(0, 0, 20, 10),
                CellMetrics::ASSUMED,
            )
            .expect("the graphic writes");
        out.clear();
        graphic.clear(&mut out).expect("the graphic writes");
        let sequence = text(&out);
        assert!(sequence.contains("a=d,d=i"));
        assert!(!sequence.contains("d=I"));
        assert!(graphic.transmitted());
    }

    #[test]
    fn releasing_a_kitty_picture_frees_the_pixels() {
        let mut out = Vec::new();
        let (image, png) = picture();
        let mut graphic = Graphic::new(GraphicsProtocol::Kitty);
        graphic
            .draw(
                &mut out,
                &image,
                &png,
                Rect::new(0, 0, 20, 10),
                CellMetrics::ASSUMED,
            )
            .expect("the graphic writes");
        out.clear();
        graphic.release(&mut out).expect("the graphic writes");
        let sequence = text(&out);
        assert!(sequence.contains("d=I"));
        assert!(!graphic.transmitted());
    }

    #[test]
    fn sixel_sends_the_whole_picture_every_time() {
        let mut out = Vec::new();
        let (image, png) = picture();
        let mut graphic = Graphic::new(GraphicsProtocol::Sixel);
        let area = Rect::new(2, 1, 16, 8);
        graphic
            .draw(&mut out, &image, &png, area, CellMetrics::ASSUMED)
            .expect("the graphic writes");
        let first = text(&out);
        assert!(first.contains("\x1bP0;1;0q"));
        assert!(!graphic.transmitted());

        out.clear();
        graphic
            .draw(&mut out, &image, &png, area, CellMetrics::ASSUMED)
            .expect("the graphic writes");
        assert!(text(&out).contains("\x1bP0;1;0q"));
    }

    #[test]
    fn iterm_sends_the_whole_picture_every_time() {
        let mut out = Vec::new();
        let (image, png) = picture();
        let mut graphic = Graphic::new(GraphicsProtocol::Iterm2);
        let area = Rect::new(2, 1, 16, 8);
        graphic
            .draw(&mut out, &image, &png, area, CellMetrics::ASSUMED)
            .expect("the graphic writes");
        assert!(text(&out).contains("\x1b]1337;File="));
    }

    #[test]
    fn a_zero_sized_area_draws_nothing() {
        let mut out = Vec::new();
        let (image, png) = picture();
        let mut graphic = Graphic::new(GraphicsProtocol::Kitty);
        graphic
            .draw(
                &mut out,
                &image,
                &png,
                Rect::new(0, 0, 0, 0),
                CellMetrics::ASSUMED,
            )
            .expect("the graphic writes");
        assert!(out.is_empty());
        assert!(!graphic.transmitted());
    }

    #[test]
    fn the_cursor_moves_to_the_anchor_cell() {
        let mut out = Vec::new();
        let (image, png) = picture();
        let mut graphic = Graphic::new(GraphicsProtocol::Kitty);
        graphic
            .draw(
                &mut out,
                &image,
                &png,
                Rect::new(6, 3, 20, 10),
                CellMetrics::ASSUMED,
            )
            .expect("the graphic writes");
        assert!(text(&out).starts_with("\x1b[4;7H"));
    }
}
