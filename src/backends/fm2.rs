//! FCEUX NES (`.fm2`) plain-text movie log
use crate::backends::TasBackend;
use crate::ir::{Buttons, FrameState};
use anyhow::Result;
use std::fmt::Write as FmtWrite;
use std::fs;
use std::path::Path;

pub struct Fm2Backend;

impl TasBackend for Fm2Backend {
    fn name(&self) -> &'static str {
        "FCEUX NES (.fm2 Plain-Text Frame Log)"
    }

    fn export(&self, timeline: &[FrameState], output_path: &Path) -> Result<()> {
        let mut out = String::with_capacity(timeline.len() * 16 + 256);
        writeln!(
            out,
            "version 3\nemuVersion 20604\nrerecordCount 0\npalFlag 0\nport0 1\nport1 0\nport2 0"
        )?;
        for f in timeline {
            writeln!(
                out,
                "|0|{}{}{}{}{}{}{}{}|||",
                if f.buttons.contains(Buttons::RIGHT)  { 'R' } else { '.' },
                if f.buttons.contains(Buttons::LEFT)   { 'L' } else { '.' },
                if f.buttons.contains(Buttons::DOWN)   { 'D' } else { '.' },
                if f.buttons.contains(Buttons::UP)     { 'U' } else { '.' },
                if f.buttons.contains(Buttons::START)  { 'T' } else { '.' },
                if f.buttons.contains(Buttons::SELECT) { 'S' } else { '.' },
                if f.buttons.contains(Buttons::B)      { 'B' } else { '.' },
                if f.buttons.contains(Buttons::A)      { 'A' } else { '.' },
            )?;
        }
        fs::write(output_path, out)?;
        Ok(())
    }
}
