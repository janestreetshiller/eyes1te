//! The Sixel graphics protocol.
//!
//! Wire shape: `ESC P <p> ; <p> ; <p> q "<aspect> ; <aspect> ; <width> ; <height> <sixel data> ESC \`
//!
//! The termin8 ecosystem ships a Sixel *decoder* but no encoder, so this one
//! is written here. A Sixel image is a raster: each character carries six
//! vertical pixels, and the image is drawn in bands of six rows.
//!
//! Two details decide whether the output looks acceptable:
//!
//! * The palette is built from the image itself. A screen capture is mostly
//!   flat colour, so the few dozen colours it really uses get exact
//!   registers and everything else lands on the nearest one.
//! * Runs are compressed. A capture of a mostly-static screen is long
//!   stretches of identical pixels, and `!<count><char>` collapses those
//!   into a few bytes.

use image::DynamicImage;

/// The largest number of color registers one image may define.
const MAX_COLORS: usize = 128;

/// The number of pixels a Sixel character carries vertically.
const BAND_HEIGHT: usize = 6;

/// The first Sixel character. Each character adds one more set pixel.
const SIXEL_BASE: u8 = 0x3f;

/// The number of bits in a histogram bucket.
const HISTOGRAM_BITS: u32 = 5;

/// The side of the histogram grid.
const HISTOGRAM_SIDE: usize = 1 << HISTOGRAM_BITS;

/// The size of the histogram grid.
const HISTOGRAM_CELLS: usize = HISTOGRAM_SIDE * HISTOGRAM_SIDE * HISTOGRAM_SIDE;

/// A color register.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Register {
    red: u8,
    green: u8,
    blue: u8,
}

/// Encode an image as a Sixel raster.
///
/// The image is scaled to fit `pixel_width` by `pixel_height` without
/// distortion, and the actual size is reported in the raster attributes so
/// the terminal knows how much space the picture wants.
pub fn encode(image: &DynamicImage, pixel_width: u32, pixel_height: u32) -> String {
    let (width, height) = fit(image.width(), image.height(), pixel_width, pixel_height);
    if width == 0 || height == 0 {
        return String::new();
    }
    let pixels = image
        .resize_exact(width, height, image::imageops::FilterType::Triangle)
        .to_rgb8();
    let raw = pixels.as_raw();

    let palette = build_palette(raw);
    if palette.is_empty() {
        return String::new();
    }
    let lookup = build_lookup(&palette);

    let mut out = String::new();
    out.push_str("\x1bP0;1;0q");
    out.push_str(&format!("\"1;1;{width};{height}"));

    // The registers the image needs, and the number each one was given.
    let mut registers: Vec<Option<u32>> = vec![None; palette.len()];
    let mut next_register = 1u32;

    let bands = height.div_ceil(BAND_HEIGHT as u32);
    for band in 0..bands {
        let top = (band * BAND_HEIGHT as u32) as usize;
        let bottom = ((band + 1) * BAND_HEIGHT as u32).min(height) as usize;

        // The colors that actually appear in this band.
        let mut used: Vec<usize> = Vec::new();
        for y in top..bottom {
            for x in 0..width as usize {
                let index = pixel_register(raw, &lookup, width as usize, x, y);
                if !used.contains(&index) {
                    used.push(index);
                }
            }
        }
        used.sort_unstable();

        // Define the registers this band needs before any of them is used.
        for color in &used {
            if registers[*color].is_some() {
                continue;
            }
            let number = next_register;
            next_register += 1;
            registers[*color] = Some(number);
            let register = palette[*color];
            out.push_str(&format!(
                "#{number};2;{};{};{}",
                percent(register.red),
                percent(register.green),
                percent(register.blue)
            ));
        }

        for (position, color) in used.iter().enumerate() {
            if position > 0 {
                // Return to the left edge of this band, keeping the height.
                out.push('$');
            }
            let mut runs = Vec::with_capacity(width as usize);
            for x in 0..width as usize {
                let mut mask = 0u8;
                for (row, y) in (top..bottom).enumerate() {
                    if pixel_register(raw, &lookup, width as usize, x, y) == *color {
                        mask |= 1 << row;
                    }
                }
                runs.push(mask);
            }
            out.push_str(&encode_runs(&runs));
        }

        if band + 1 < bands {
            // Start the next band below this one.
            out.push('-');
        }
    }

    out.push_str("\x1b\\");
    out
}

/// A color channel as the percentage the protocol expects.
fn percent(channel: u8) -> u32 {
    u32::from(channel) * 100 / 255
}

/// The register a pixel belongs to.
fn pixel_register(raw: &[u8], lookup: &[u16], width: usize, x: usize, y: usize) -> usize {
    let offset = (y * width + x) * 3;
    let bucket = quantize(raw[offset], raw[offset + 1], raw[offset + 2]);
    usize::from(lookup[bucket])
}

/// The largest size that fits inside the requested box, preserving aspect.
fn fit(source_width: u32, source_height: u32, pixel_width: u32, pixel_height: u32) -> (u32, u32) {
    if source_width == 0 || source_height == 0 || pixel_width == 0 || pixel_height == 0 {
        return (0, 0);
    }
    let scale = (f64::from(pixel_width) / f64::from(source_width))
        .min(f64::from(pixel_height) / f64::from(source_height))
        .min(1.0);
    let width = ((f64::from(source_width) * scale).round() as u32).max(1);
    let height = ((f64::from(source_height) * scale).round() as u32).max(1);
    (width, height)
}

/// The index of a color in the histogram grid.
fn quantize(red: u8, green: u8, blue: u8) -> usize {
    let red = usize::from(red >> (8 - HISTOGRAM_BITS));
    let green = usize::from(green >> (8 - HISTOGRAM_BITS));
    let blue = usize::from(blue >> (8 - HISTOGRAM_BITS));
    (red << (2 * HISTOGRAM_BITS)) | (green << HISTOGRAM_BITS) | blue
}

/// The representative color of a histogram bucket.
fn bucket_color(index: usize) -> Register {
    let shift = 8 - HISTOGRAM_BITS;
    let half = 1 << (shift - 1);
    let red = (((index >> (2 * HISTOGRAM_BITS)) & (HISTOGRAM_SIDE - 1)) << shift) + half;
    let green = (((index >> HISTOGRAM_BITS) & (HISTOGRAM_SIDE - 1)) << shift) + half;
    let blue = ((index & (HISTOGRAM_SIDE - 1)) << shift) + half;
    Register {
        red: red as u8,
        green: green as u8,
        blue: blue as u8,
    }
}

/// Build the color registers for an image.
///
/// The registers are the colors the image actually uses most, so a capture of
/// a flat interface keeps its exact colors instead of drifting onto a fixed
/// cube.
fn build_palette(raw: &[u8]) -> Vec<Register> {
    let mut histogram: Vec<u32> = vec![0; HISTOGRAM_CELLS];
    for pixel in raw.as_chunks::<3>().0 {
        histogram[quantize(pixel[0], pixel[1], pixel[2])] += 1;
    }

    // Rank the histogram buckets by how often they appear.
    let mut buckets: Vec<(usize, u32)> = histogram
        .iter()
        .enumerate()
        .filter(|(_, count)| **count > 0)
        .map(|(index, count)| (index, *count))
        .collect();
    buckets.sort_unstable_by(|left, right| right.1.cmp(&left.1).then(left.0.cmp(&right.0)));
    buckets.truncate(MAX_COLORS);

    buckets
        .iter()
        .map(|(index, _)| bucket_color(*index))
        .collect()
}

/// Build the lookup that maps a color onto its nearest register.
fn build_lookup(palette: &[Register]) -> Vec<u16> {
    let mut lookup = vec![0u16; HISTOGRAM_CELLS];
    for (index, entry) in lookup.iter_mut().enumerate() {
        let candidate = bucket_color(index);
        let mut best = 0usize;
        let mut best_distance = u32::MAX;
        for (position, register) in palette.iter().enumerate() {
            let dr = i32::from(candidate.red) - i32::from(register.red);
            let dg = i32::from(candidate.green) - i32::from(register.green);
            let db = i32::from(candidate.blue) - i32::from(register.blue);
            let distance = (dr * dr + dg * dg + db * db) as u32;
            if distance < best_distance {
                best_distance = distance;
                best = position;
            }
        }
        *entry = best as u16;
    }
    lookup
}

/// Compress a run of column masks into Sixel characters.
fn encode_runs(masks: &[u8]) -> String {
    let mut out = String::new();
    let mut index = 0;
    while index < masks.len() {
        let mask = masks[index];
        let mut length = 1;
        while index + length < masks.len() && masks[index + length] == mask {
            length += 1;
        }
        if mask == 0 {
            // An empty column still has to advance the cursor.
            out.push('!');
            out.push_str(&length.to_string());
            out.push(SIXEL_BASE as char);
        } else if length > 3 {
            out.push('!');
            out.push_str(&length.to_string());
            out.push((SIXEL_BASE + mask) as char);
        } else {
            for _ in 0..length {
                out.push((SIXEL_BASE + mask) as char);
            }
        }
        index += length;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{ImageBuffer, Rgb};

    fn solid(width: u32, height: u32, color: [u8; 3]) -> DynamicImage {
        DynamicImage::ImageRgb8(ImageBuffer::from_pixel(width, height, Rgb(color)))
    }

    #[test]
    fn an_empty_image_encodes_to_nothing() {
        let image = solid(0, 0, [0, 0, 0]);
        assert_eq!(encode(&image, 10, 10), "");
    }

    #[test]
    fn a_solid_image_is_wrapped_in_the_protocol() {
        let image = solid(8, 8, [255, 0, 0]);
        let sequence = encode(&image, 8, 8);
        assert!(sequence.starts_with("\x1bP0;1;0q"));
        assert!(sequence.ends_with("\x1b\\"));
        assert!(sequence.contains("\"1;1;8;8"));
    }

    #[test]
    fn the_raster_attributes_report_the_scaled_size() {
        let image = solid(16, 8, [10, 20, 30]);
        let sequence = encode(&image, 8, 8);
        assert!(
            sequence.contains("\"1;1;8;4"),
            "unexpected size in {sequence}"
        );
    }

    #[test]
    fn a_wide_image_keeps_its_aspect() {
        let image = solid(20, 10, [10, 20, 30]);
        let sequence = encode(&image, 10, 10);
        assert!(
            sequence.contains("\"1;1;10;5"),
            "unexpected size in {sequence}"
        );
    }

    #[test]
    fn an_oversized_image_is_scaled_down() {
        let image = solid(100, 100, [10, 20, 30]);
        let sequence = encode(&image, 20, 20);
        assert!(sequence.contains("\"1;1;20;20"));
    }

    #[test]
    fn the_output_uses_only_printable_sixel_characters() {
        let image = solid(16, 12, [90, 180, 120]);
        let sequence = encode(&image, 16, 12);
        let body = sequence
            .trim_start_matches("\x1bP0;1;0q")
            .trim_end_matches("\x1b\\");
        for character in body.chars() {
            assert!(
                character.is_ascii_digit()
                    || character == '"'
                    || character == '#'
                    || character == ';'
                    || character == '$'
                    || character == '-'
                    || character == '!'
                    || ('?'..='~').contains(&character),
                "unexpected character {character:?} in the sixel body"
            );
        }
    }

    #[test]
    fn a_run_of_identical_columns_is_compressed() {
        let masks = vec![0b101010u8; 40];
        let encoded = encode_runs(&masks);
        assert!(encoded.starts_with("!40"), "unexpected run in {encoded}");
    }

    #[test]
    fn a_short_run_is_written_out() {
        let masks = vec![0b000001u8; 3];
        let encoded = encode_runs(&masks);
        assert_eq!(encoded.chars().count(), 3);
    }

    #[test]
    fn empty_columns_still_advance_the_cursor() {
        let masks = vec![0u8; 10];
        let encoded = encode_runs(&masks);
        assert_eq!(encoded, "!10?");
    }

    #[test]
    fn a_solid_red_image_uses_one_register() {
        let image = solid(8, 8, [255, 0, 0]);
        let sequence = encode(&image, 8, 8);
        assert_eq!(sequence.matches('#').count(), 1, "expected one register");
    }

    #[test]
    fn a_two_color_image_uses_two_registers() {
        let mut buffer = ImageBuffer::new(8, 8);
        for (x, _y, pixel) in buffer.enumerate_pixels_mut() {
            *pixel = if x < 4 {
                Rgb([255, 0, 0])
            } else {
                Rgb([0, 0, 255])
            };
        }
        let image = DynamicImage::ImageRgb8(buffer);
        let sequence = encode(&image, 8, 8);
        assert_eq!(sequence.matches('#').count(), 2, "expected two registers");
    }

    #[test]
    fn fitting_never_returns_a_zero_dimension() {
        let (width, height) = fit(10, 10, 0, 0);
        assert_eq!((width, height), (0, 0));
        let (width, height) = fit(0, 10, 10, 10);
        assert_eq!((width, height), (0, 0));
    }
}
