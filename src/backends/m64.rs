//! Mupen64 N64 (`.m64`) little-endian binary

use crate::backends::TasBackend;
use crate::ir::{Buttons, FrameState};
use anyhow::Result;
use byteorder::{LittleEndian, WriteBytesExt};
use std::fs::File;
use std::io::{BufWriter, Seek, SeekFrom, Write};
use std::path::Path;

pub struct M64Backend;

impl TasBackend for M64Backend {
    fn name(&self) -> &'static str {
        "Mupen64 N64 (.m64 Little-Endian Binary)"
    }

    fn export(&self, timeline: &[FrameState], output_path: &Path) -> Result<()> {
        let mut w = BufWriter::new(File::create(output_path)?);
        w.write_all(&[0u8; 1024])?;
        w.seek(SeekFrom::Start(0))?;
        w.write_all(b"M64\x1A")?;
        w.write_u32::<LittleEndian>(3)?;
        w.write_u32::<LittleEndian>(0)?;
        w.write_u32::<LittleEndian>(timeline.len() as u32)?;
        w.write_u32::<LittleEndian>(0)?;
        w.write_u8(60)?;
        w.write_u8(1)?;
        w.write_u16::<LittleEndian>(0)?;
        w.write_u32::<LittleEndian>(timeline.len() as u32)?;
        w.write_u16::<LittleEndian>(2)?;
        w.write_u16::<LittleEndian>(0)?;
        w.write_u32::<LittleEndian>(1)?;
        w.seek(SeekFrom::Start(0x400))?;

        for f in timeline {
            let mut btns: u16 = 0;
            // se ve horrible pero no funciona de otra manera
            if f.buttons.contains(Buttons::RIGHT) { btns |= 1 << 0; }
            if f.buttons.contains(Buttons::LEFT)  { btns |= 1 << 1; }
            if f.buttons.contains(Buttons::DOWN)  { btns |= 1 << 2; }
            if f.buttons.contains(Buttons::UP)    { btns |= 1 << 3; }
            if f.buttons.contains(Buttons::START) { btns |= 1 << 4; }
            if f.buttons.contains(Buttons::Z)     { btns |= 1 << 5; }
            if f.buttons.contains(Buttons::B)     { btns |= 1 << 6; }
            if f.buttons.contains(Buttons::A)     { btns |= 1 << 7; }
            if f.buttons.contains(Buttons::R)     { btns |= 1 << 12; }
            if f.buttons.contains(Buttons::L)     { btns |= 1 << 13; }
            w.write_u16::<LittleEndian>(btns)?;
            w.write_i8(f.main_stick.0)?;
            w.write_i8(f.main_stick.1)?;
        }
        w.flush()?;
        Ok(())
    }
}
