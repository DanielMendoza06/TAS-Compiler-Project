//! libTAS Linux PC (`.ltm`) gzipped tarball archive

use crate::backends::TasBackend;
use crate::ir::{Buttons, FrameState};
use anyhow::Result;
use flate2::write::GzEncoder;
use flate2::Compression;
use std::fmt::Write as FmtWrite;
use std::fs::File;
use std::path::Path;
use tar::{Builder as TarBuilder, Header as TarHeader};

pub struct LibTasBackend;

impl TasBackend for LibTasBackend {
    fn name(&self) -> &'static str {
        "libTAS Linux PC (.ltm tar.gz Archive)"
    }

    fn export(&self, timeline: &[FrameState], output_path: &Path) -> Result<()> {
        let mut inputs = String::with_capacity(timeline.len() * 24);
        for f in timeline {
            let mut mask: u16 = 0;
            if f.buttons.contains(Buttons::A) { mask |= 1 << 0; }
            if f.buttons.contains(Buttons::B) { mask |= 1 << 1; }
            let ax = (f.main_stick.0 as i16) * 256;
            let ay = (f.main_stick.1 as i16) * 256;
            writeln!(inputs, "|C1 {}:{}:0:0:0:0:{}|", ax, ay, mask)?;
        }
        let cfg = format!(
            "[General]\nframe_count={}\nframerate_num=60\nframerate_den=1\n",
            timeline.len()
        );

        let enc = GzEncoder::new(File::create(output_path)?, Compression::default());
        let mut tar = TarBuilder::new(enc);
        for (name, data) in [("inputs", inputs.as_bytes()), ("config.ini", cfg.as_bytes())] {
            let mut hdr = TarHeader::new_gnu();
            hdr.set_size(data.len() as u64);
            hdr.set_mode(0o644);
            hdr.set_cksum();
            tar.append_data(&mut hdr, name, data)?;
        }
        tar.into_inner()?.finish()?;
        Ok(())
    }
}
