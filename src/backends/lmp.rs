//! Vanilla Doom / PrBoom+ / DSDA-Doom (`.lmp`) demo
//!

use crate::backends::TasBackend;
use crate::ir::{Buttons, FrameState};
use anyhow::Result;
use byteorder::WriteBytesExt;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;

pub struct DoomLmpBackend;

impl TasBackend for DoomLmpBackend {
    fn name(&self) -> &'static str {
        "Doom / DSDA-Doom (.lmp v1.9 Binary Demo)"
    }

    fn export(&self, timeline: &[FrameState], output_path: &Path) -> Result<()> {
        let mut w = BufWriter::new(File::create(output_path)?);
        // 13-byte Doom v1.9 header: version=109, skill=UV(3), episode=1, map=1, single-player
        // mas versiones es mas complicado
        w.write_all(&[109, 3, 1, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0])?;
        for f in timeline {
            let forward = ((f.main_stick.1 as i16 * 50) / 127) as i8;
            let side = ((f.main_stick.0 as i16 * 50) / 127) as i8;
            let turn = f.c_stick.0;
            let mut doom_btns: u8 = 0;
            if f.buttons.contains(Buttons::A) { doom_btns |= 1 << 0; } // Fire
            if f.buttons.contains(Buttons::B) { doom_btns |= 1 << 1; } // Use
            w.write_i8(forward)?;
            w.write_i8(side)?;
            w.write_i8(turn)?;
            w.write_u8(doom_btns)?;
        }
        w.write_u8(0x80)?; // Mandatory Doom demo EOF marker
        w.flush()?;
        Ok(())
    }
}
