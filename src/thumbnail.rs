//! Deterministic terminal-native thumbnails.
//!
//! Each terminal cell is drawn as an upper half block, so one cell carries
//! two pixels: the top half in the foreground color and the bottom half in
//! the background color. That doubles the vertical resolution without
//! requiring a terminal graphics protocol, and the result is identical on
//! every terminal that supports truecolor.
//!
//! Unsupported terminals are not a special case: the cell raster always
//! renders, so a capture is never reduced to a blank panel.

use image::imageops::FilterType;
use image::{DynamicImage, Rgba};

/// A truecolor triple.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb {
    pub red: u8,
    pub green: u8,
    pub blue: u8,
}

/// One terminal cell: the upper half block foreground and background colors.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cell {
    pub foreground: Rgb,
    pub background: Rgb,
}

/// A terminal-sized raster of half-block cells.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Thumbnail {
    pub cols: u16,
    pub rows: u16,
    pub cells: Vec<Cell>,
}

impl Thumbnail {
    /// Rasterize `image` into a `cols` by `rows` cell grid.
    ///
    /// The image is filtered down to `cols` by `rows * 2` pixels, so every
    /// cell averages the two source pixels it represents.
    pub fn from_image(image: &DynamicImage, cols: u16, rows: u16) -> Self {
        let cols = cols.max(1);
        let rows = rows.max(1);
        let width = u32::from(cols);
        let height = u32::from(rows) * 2;
        let source = image
            .resize_exact(width, height, FilterType::Triangle)
            .to_rgba8();
        let mut cells = Vec::with_capacity(width as usize * rows as usize);
        for row in 0..u32::from(rows) {
            for col in 0..width {
                let top = source.get_pixel(col, row * 2);
                let bottom = source.get_pixel(col, row * 2 + 1);
                cells.push(Cell {
                    foreground: rgb(top),
                    background: rgb(bottom),
                });
            }
        }
        Self { cols, rows, cells }
    }

    /// The cell at a terminal position, if it exists.
    pub fn cell(&self, col: u16, row: u16) -> Option<Cell> {
        if col >= self.cols || row >= self.rows {
            return None;
        }
        let index = usize::from(row) * usize::from(self.cols) + usize::from(col);
        self.cells.get(index).copied()
    }
}

fn rgb(pixel: &Rgba<u8>) -> Rgb {
    Rgb {
        red: pixel.0[0],
        green: pixel.0[1],
        blue: pixel.0[2],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{ImageBuffer, Rgba};

    fn solid(width: u32, height: u32, color: [u8; 4]) -> DynamicImage {
        DynamicImage::ImageRgba8(ImageBuffer::from_pixel(width, height, Rgba(color)))
    }

    /// True when a rendered color is within a generous tolerance of the
    /// expected value. Resampling softens edges, so exact equality is wrong.
    fn close(actual: Rgb, expected: (u8, u8, u8)) -> bool {
        const TOLERANCE: u16 = 48;
        let channels = [
            (actual.red, expected.0),
            (actual.green, expected.1),
            (actual.blue, expected.2),
        ];
        channels
            .iter()
            .all(|(value, want)| i16::from(*value).abs_diff(i16::from(*want)) < TOLERANCE)
    }

    #[test]
    fn rasterizes_the_requested_grid() {
        let image = solid(40, 20, [10, 20, 30, 255]);
        let thumbnail = Thumbnail::from_image(&image, 8, 4);
        assert_eq!(thumbnail.cols, 8);
        assert_eq!(thumbnail.rows, 4);
        assert_eq!(thumbnail.cells.len(), 32);
    }

    #[test]
    fn preserves_a_flat_color() {
        let image = solid(40, 20, [10, 20, 30, 255]);
        let thumbnail = Thumbnail::from_image(&image, 8, 4);
        let cell = thumbnail.cell(0, 0).unwrap();
        assert_eq!(cell.foreground, cell.background);
        assert!(
            close(cell.foreground, (10, 20, 30)),
            "unexpected color {:?}",
            cell.foreground
        );
    }

    #[test]
    fn splits_vertical_bands_into_halves() {
        // Top half white, bottom half black. The resampling filter softens the
        // boundary, so the property under test is that the upper half of each
        // cell carries the brighter source band.
        let mut buffer = ImageBuffer::from_pixel(4, 4, Rgba([0, 0, 0, 255]));
        for x in 0..4 {
            for y in 0..2 {
                buffer.put_pixel(x, y, Rgba([255, 255, 255, 255]));
            }
        }
        let thumbnail = Thumbnail::from_image(&DynamicImage::ImageRgba8(buffer), 2, 1);
        let cell = thumbnail.cell(0, 0).unwrap();
        assert!(
            cell.foreground.red > cell.background.red,
            "expected the upper half to be brighter, got {:?} over {:?}",
            cell.foreground,
            cell.background
        );
        assert_eq!(cell.foreground.blue, cell.foreground.red);
        assert_eq!(cell.background.blue, cell.background.red);
    }

    #[test]
    fn never_produces_an_empty_grid() {
        let image = solid(4, 4, [1, 2, 3, 255]);
        let thumbnail = Thumbnail::from_image(&image, 0, 0);
        assert_eq!(thumbnail.cols, 1);
        assert_eq!(thumbnail.rows, 1);
        assert_eq!(thumbnail.cells.len(), 1);
    }

    #[test]
    fn preserves_a_horizontal_split() {
        // Left half white, right half black. The resampling kernel is wide at
        // high reduction ratios, so the absolute values are blurred, but the
        // left cell must still be brighter than the right one.
        let mut buffer = ImageBuffer::from_pixel(16, 16, Rgba([0, 0, 0, 255]));
        for x in 0..8 {
            for y in 0..16 {
                buffer.put_pixel(x, y, Rgba([255, 255, 255, 255]));
            }
        }
        let thumbnail = Thumbnail::from_image(&DynamicImage::ImageRgba8(buffer), 2, 1);

        let left = thumbnail.cell(0, 0).unwrap();
        let right = thumbnail.cell(1, 0).unwrap();
        assert!(
            left.foreground.red > right.foreground.red,
            "expected the left cell to be brighter, got {:?} and {:?}",
            left.foreground,
            right.foreground
        );
    }

    #[test]
    fn reports_missing_cells() {
        let image = solid(4, 4, [1, 2, 3, 255]);
        let thumbnail = Thumbnail::from_image(&image, 2, 2);
        assert!(thumbnail.cell(1, 1).is_some());
        assert!(thumbnail.cell(2, 0).is_none());
        assert!(thumbnail.cell(0, 2).is_none());
    }
}
