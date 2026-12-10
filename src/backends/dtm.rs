//! Dolphin GameCube/Wii (`.dtm`) binary

use crate::backends::TasBackend;
use crate::ir::{Buttons, FrameState};
use anyhow::Result;
use byteorder::{LittleEndian, WriteBytesExt};
use std::fs::File;
use std::io::{BufWriter, Seek, SeekFrom, Write};
use std::path::Path;

pub struct DtmBackend;

impl TasBackend for DtmBackend {
    fn name(&self) -> &'static str {
        "Dolphin GameCube (.dtm Little-Endian Binary)"
    }

    fn export(&self, timeline: &[FrameState], output_path: &Path) -> Result<()> {
        let mut w = BufWriter::new(File::create(output_path)?);
        w.write_all(&[0u8; 256])?;
        w.seek(SeekFrom::Start(0))?;
        w.write_all(b"DTM\x1A")?;
        w.write_all(b"GALE01")?;
        w.write_u8(0)?; // GameCube
        w.write_u8(1)?; // Port 1 connected
        w.write_u8(0)?; // Power-on boot
        w.write_u64::<LittleEndian>(timeline.len() as u64)?;
        w.write_u64::<LittleEndian>(timeline.len() as u64)?;
        w.seek(SeekFrom::Start(0x031))?;
        let author = b"RustTasCompiler";
        w.write_all(author)?;
        w.seek(SeekFrom::Start(0x081))?;
        w.write_u64::<LittleEndian>(1_700_000_000)?;
        w.write_all(&[1, 1, 1, 0, 0, 1, 0, 1])?;
        w.seek(SeekFrom::Start(256))?;

        for f in timeline {
            let mut b0: u8 = 0;
            if f.buttons.contains(Buttons::START) { b0 |= 1 << 0; }
            if f.buttons.contains(Buttons::A)     { b0 |= 1 << 1; }
            if f.buttons.contains(Buttons::B)     { b0 |= 1 << 2; }
            if f.buttons.contains(Buttons::X)     { b0 |= 1 << 3; }
            if f.buttons.contains(Buttons::Y)     { b0 |= 1 << 4; }
            if f.buttons.contains(Buttons::Z)     { b0 |= 1 << 5; }
            if f.buttons.contains(Buttons::UP)    { b0 |= 1 << 6; }
            if f.buttons.contains(Buttons::DOWN)  { b0 |= 1 << 7; }

            let mut b1: u8 = 1 << 6; // Mandatory controller-connected bit
            if f.buttons.contains(Buttons::LEFT)  { b1 |= 1 << 0; }
            if f.buttons.contains(Buttons::RIGHT) { b1 |= 1 << 1; }
            if f.buttons.contains(Buttons::L)     { b1 |= 1 << 2; }
            if f.buttons.contains(Buttons::R)     { b1 |= 1 << 3; }

            w.write_u8(b0)?;
            w.write_u8(b1)?;
            w.write_u8(f.trigger_l)?;
            w.write_u8(f.trigger_r)?;
            w.write_u8((f.main_stick.0 as i16 + 128) as u8)?;
            w.write_u8((f.main_stick.1 as i16 + 128) as u8)?;
            w.write_u8((f.c_stick.0 as i16 + 128) as u8)?;
            w.write_u8((f.c_stick.1 as i16 + 128) as u8)?;
        }
        w.flush()?;
        Ok(())
    }
}
