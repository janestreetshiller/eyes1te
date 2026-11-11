//! The Kitty graphics protocol wire format.
//!
//! Wire shape: `ESC _ G <k=v,…> ; <base64 payload> ESC \`
//!
//! This encoder is grafted from the termin8 `hvy-palette` crate, which is
//! where the proven emitter in this ecosystem lives. Two corrections are
//! carried over from the copy in termin8's `te2minate` tool, which is known
//! to be wrong:
//!
//! * every chunk is terminated with `ESC \`. A chunk without it leaves the
//!   terminal waiting for the end of the sequence, and the next one arrives
//!   as literal text.
//! * every continuation chunk repeats `q=2`. Without it the terminal answers
//!   each chunk, and the answers arrive in the input stream where the next
//!   keystroke is expected.
//!
//! The protocol is the only one of the three that can place an image over
//! the cells beneath it without redrawing them, which is why it wins when a
//! terminal offers more than one.

use std::io::Write;

/// The start of an APC sequence.
pub const APC_START: &[u8] = b"\x1b_G";

/// The end of an APC sequence.
pub const APC_END: &[u8] = b"\x1b\\";

/// The largest payload one chunk may carry, per the protocol.
pub const CHUNK: usize = 4096;

/// The payload format.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    /// 24-bit RGB, no alpha.
    Rgb = 24,
    /// 32-bit straight (non-premultiplied) RGBA.
    Rgba = 32,
    /// A PNG.
    Png = 100,
}

/// How the payload reaches the terminal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Medium {
    /// The payload is base64 in the escape sequence.
    Direct,
    /// The payload is the name of a shared memory object. Zero-copy: the
    /// terminal maps it and unlinks it.
    SharedMem,
    /// The payload is the path of a file the terminal should delete.
    TempFile,
}

impl Medium {
    /// The protocol key for this medium.
    pub fn key(self) -> u8 {
        match self {
            Medium::Direct => b'd',
            Medium::SharedMem => b's',
            Medium::TempFile => b't',
        }
    }
}

/// What the command does with the image.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// Transmit only; place it later.
    Transmit,
    /// Transmit and place in one round trip.
    TransmitAndPut,
    /// Place an image that is already resident.
    Put,
    /// Delete.
    Delete,
}

impl Action {
    /// The protocol key for this action.
    pub fn key(self) -> u8 {
        match self {
            Action::Transmit => b't',
            Action::TransmitAndPut => b'T',
            Action::Put => b'p',
            Action::Delete => b'd',
        }
    }
}

/// Where an image sits on the screen.
///
/// `x_offset` and `y_offset` are sub-cell pixel offsets and must be smaller
/// than one cell.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Placement {
    /// The placement identifier.
    pub id: u32,
    /// Horizontal offset inside the anchor cell.
    pub x_offset: u16,
    /// Vertical offset inside the anchor cell.
    pub y_offset: u16,
    /// The stacking order. Higher draws on top.
    pub z: i32,
}

/// A command that carries an image.
#[derive(Clone, Copy, Debug)]
pub struct Transmit<'a> {
    /// The image identifier.
    pub id: u32,
    /// The payload format.
    pub format: Format,
    /// How the payload travels.
    pub medium: Medium,
    /// The image width in pixels.
    pub width: u32,
    /// The image height in pixels.
    pub height: u32,
    /// The size of the cell area the image should occupy.
    pub columns: u16,
    /// The size of the cell area the image should occupy.
    pub rows: u16,
    /// The payload bytes.
    pub payload: &'a [u8],
    /// Where to place the image, if this command places it.
    pub placement: Option<Placement>,
}

/// Emit a transmit command, and a placement if one was given.
///
/// The caller has already positioned the cursor at the anchor cell. `C=1` is
/// always set so the placement does not move the cursor afterwards.
pub fn transmit<W: Write>(out: &mut W, command: &Transmit<'_>) -> std::io::Result<()> {
    let payload = crate::graphics::base64::encode(command.payload);
    let action = if command.placement.is_some() {
        Action::TransmitAndPut
    } else {
        Action::Transmit
    };

    let mut head = Vec::with_capacity(96);
    write!(
        &mut head,
        "a={},f={},t={},s={},v={},i={},c={},r={}",
        action.key() as char,
        command.format as u32,
        command.medium.key() as char,
        command.width,
        command.height,
        command.id,
        command.columns,
        command.rows
    )?;
    if let Some(placement) = command.placement {
        write!(
            &mut head,
            ",p={},X={},Y={},z={},C=1",
            placement.id, placement.x_offset, placement.y_offset, placement.z
        )?;
    }
    // q=2 suppresses both the OK and the error reply. Without it every frame
    // pushes a response back up the pty that the input loop would then read
    // as a keystroke.
    head.extend_from_slice(b",q=2");

    if payload.len() <= CHUNK {
        out.write_all(APC_START)?;
        out.write_all(&head)?;
        out.write_all(b";")?;
        out.write_all(payload.as_bytes())?;
        out.write_all(APC_END)?;
        return Ok(());
    }

    // Chunked: the full key set rides on the first chunk, `m=1` on every
    // chunk that has a successor, and `m=0` on the last.
    let mut first = true;
    let mut rest = payload.as_bytes();
    while !rest.is_empty() {
        let take = rest.len().min(CHUNK);
        let (this, next) = rest.split_at(take);
        let more = if next.is_empty() { b'0' } else { b'1' };

        out.write_all(APC_START)?;
        if first {
            out.write_all(&head)?;
            write!(out, ",m={}", more as char)?;
            first = false;
        } else {
            write!(out, "m={},q=2", more as char)?;
        }
        out.write_all(b";")?;
        out.write_all(this)?;
        out.write_all(APC_END)?;
        rest = next;
    }
    Ok(())
}

/// Place an image that is already resident. Cheap: no payload travels.
///
/// `columns` and `rows` are the size of the cell area the image should
/// occupy. The terminal scales the resident pixels into that area, so a
/// resize is a placement rather than another upload.
pub fn place<W: Write>(
    out: &mut W,
    id: u32,
    placement: Placement,
    columns: u16,
    rows: u16,
) -> std::io::Result<()> {
    out.write_all(APC_START)?;
    write!(
        out,
        "a=p,i={},p={},X={},Y={},z={},c={},r={},C=1,q=2",
        id, placement.id, placement.x_offset, placement.y_offset, placement.z, columns, rows
    )?;
    out.write_all(b";")?;
    out.write_all(APC_END)
}

/// Drop a placement but keep the image data resident.
pub fn delete_placement<W: Write>(out: &mut W, id: u32, placement: u32) -> std::io::Result<()> {
    out.write_all(APC_START)?;
    write!(out, "a=d,d=i,i={},p={},q=2", id, placement)?;
    out.write_all(b";")?;
    out.write_all(APC_END)
}

/// Drop the placements and free the image data.
///
/// The upper-case delete verb frees the pixels. The lower-case one keeps
/// them, which is what a hide-and-show cycle wants: re-showing the image is
/// then a placement with no upload.
pub fn delete_image<W: Write>(out: &mut W, id: u32) -> std::io::Result<()> {
    out.write_all(APC_START)?;
    write!(out, "a=d,d=I,i={},q=2", id)?;
    out.write_all(b";")?;
    out.write_all(APC_END)
}

/// Move the cursor to a cell. The cursor address is one-based.
pub fn cursor_to<W: Write>(out: &mut W, column: u16, row: u16) -> std::io::Result<()> {
    write!(
        out,
        "\x1b[{};{}H",
        u32::from(row) + 1,
        u32::from(column) + 1
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(out: &[u8]) -> String {
        String::from_utf8(out.to_vec()).expect("the encoder emits text")
    }

    #[test]
    fn a_transmit_carries_the_payload_and_the_geometry() {
        let mut out = Vec::new();
        transmit(
            &mut out,
            &Transmit {
                id: 7,
                format: Format::Png,
                medium: Medium::Direct,
                width: 800,
                height: 600,
                columns: 40,
                rows: 20,
                payload: b"foo",
                placement: None,
            },
        )
        .expect("the encoder writes");
        let sequence = text(&out);
        assert!(sequence.starts_with("\x1b_Ga=t,f=100,t=d,s=800,v=600,i=7,c=40,r=20,q=2;"));
        assert!(sequence.ends_with("\x1b\\"));
        assert!(sequence.contains("Zm9v"));
    }

    #[test]
    fn a_transmit_with_a_placement_uses_the_combined_action() {
        let mut out = Vec::new();
        transmit(
            &mut out,
            &Transmit {
                id: 7,
                format: Format::Png,
                medium: Medium::Direct,
                width: 800,
                height: 600,
                columns: 40,
                rows: 20,
                payload: b"foo",
                placement: Some(Placement {
                    id: 1,
                    x_offset: 3,
                    y_offset: 9,
                    z: 2,
                }),
            },
        )
        .expect("the encoder writes");
        let sequence = text(&out);
        assert!(
            sequence.starts_with(
                "\x1b_Ga=T,f=100,t=d,s=800,v=600,i=7,c=40,r=20,p=1,X=3,Y=9,z=2,C=1,q=2;"
            )
        );
    }

    #[test]
    fn a_large_payload_is_split_into_chunks() {
        let mut out = Vec::new();
        let payload = vec![0u8; 12_000];
        transmit(
            &mut out,
            &Transmit {
                id: 1,
                format: Format::Rgba,
                medium: Medium::Direct,
                width: 100,
                height: 30,
                columns: 10,
                rows: 4,
                payload: &payload,
                placement: None,
            },
        )
        .expect("the encoder writes");
        let sequence = text(&out);
        assert_eq!(sequence.matches("\x1b_G").count(), 4);
        assert_eq!(sequence.matches("m=1").count(), 3);
        assert_eq!(sequence.matches("m=0").count(), 1);
        // Only the first chunk carries the key set.
        assert_eq!(sequence.matches("f=32").count(), 1);
    }

    #[test]
    fn every_chunk_is_terminated() {
        let mut out = Vec::new();
        let payload = vec![0u8; 12_000];
        transmit(
            &mut out,
            &Transmit {
                id: 1,
                format: Format::Rgba,
                medium: Medium::Direct,
                width: 100,
                height: 30,
                columns: 10,
                rows: 4,
                payload: &payload,
                placement: None,
            },
        )
        .expect("the encoder writes");
        let sequence = text(&out);
        assert_eq!(sequence.matches("\x1b\\").count(), 4);
        assert!(!sequence.ends_with("m=0;"));
    }

    #[test]
    fn every_chunk_suppresses_the_reply() {
        let mut out = Vec::new();
        let payload = vec![0u8; 12_000];
        transmit(
            &mut out,
            &Transmit {
                id: 1,
                format: Format::Rgba,
                medium: Medium::Direct,
                width: 100,
                height: 30,
                columns: 10,
                rows: 4,
                payload: &payload,
                placement: None,
            },
        )
        .expect("the encoder writes");
        let sequence = text(&out);
        assert_eq!(sequence.matches("q=2").count(), 4);
    }

    #[test]
    fn a_shared_memory_payload_is_never_chunked() {
        let mut out = Vec::new();
        transmit(
            &mut out,
            &Transmit {
                id: 7,
                format: Format::Rgba,
                medium: Medium::SharedMem,
                width: 800,
                height: 600,
                columns: 40,
                rows: 20,
                payload: b"/kp1234",
                placement: Some(Placement {
                    id: 1,
                    x_offset: 3,
                    y_offset: 9,
                    z: 2,
                }),
            },
        )
        .expect("the encoder writes");
        let sequence = text(&out);
        assert!(
            sequence.starts_with(
                "\x1b_Ga=T,f=32,t=s,s=800,v=600,i=7,c=40,r=20,p=1,X=3,Y=9,z=2,C=1,q=2;"
            )
        );
        assert_eq!(sequence.matches("\x1b_G").count(), 1);
    }

    #[test]
    fn a_placement_reuses_the_resident_image() {
        let mut out = Vec::new();
        place(
            &mut out,
            1,
            Placement {
                id: 2,
                x_offset: 0,
                y_offset: 0,
                z: 1,
            },
            30,
            12,
        )
        .expect("the encoder writes");
        assert_eq!(
            text(&out),
            "\x1b_Ga=p,i=1,p=2,X=0,Y=0,z=1,c=30,r=12,C=1,q=2;\x1b\\"
        );
    }

    #[test]
    fn a_placement_carries_the_cell_grid() {
        let mut out = Vec::new();
        place(&mut out, 1, Placement::default(), 42, 21).expect("the encoder writes");
        let sequence = text(&out);
        assert!(sequence.contains("c=42"));
        assert!(sequence.contains("r=21"));
    }

    #[test]
    fn deleting_a_placement_keeps_the_pixels() {
        let mut out = Vec::new();
        delete_placement(&mut out, 1, 2).expect("the encoder writes");
        assert_eq!(text(&out), "\x1b_Ga=d,d=i,i=1,p=2,q=2;\x1b\\");
    }

    #[test]
    fn deleting_an_image_frees_the_pixels() {
        let mut out = Vec::new();
        delete_image(&mut out, 1).expect("the encoder writes");
        assert_eq!(text(&out), "\x1b_Ga=d,d=I,i=1,q=2;\x1b\\");
    }

    #[test]
    fn the_cursor_address_is_one_based() {
        let mut out = Vec::new();
        cursor_to(&mut out, 0, 0).expect("the encoder writes");
        assert_eq!(text(&out), "\x1b[1;1H");
        let mut out = Vec::new();
        cursor_to(&mut out, 9, 4).expect("the encoder writes");
        assert_eq!(text(&out), "\x1b[5;10H");
    }
}
