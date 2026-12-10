//! BizHawk (`.bk2`) ZIP archive backend

use crate::backends::TasBackend;
use crate::ir::{Buttons, FrameState};
use anyhow::Result;
use std::fmt::Write as FmtWrite;
use std::fs::File;
use std::io::Write;
use std::path::Path;
use zip::write::SimpleFileOptions;
use zip::ZipWriter;

pub struct Bk2Backend;

impl TasBackend for Bk2Backend {
    fn name(&self) -> &'static str {
        "BizHawk (.bk2 Deflate ZIP Archive)"
    }

    fn export(&self, timeline: &[FrameState], output_path: &Path) -> Result<()> {
        let mut header = String::new();
        writeln!(header, "MovieVersion BizHawk v2.9.1")?;
        writeln!(header, "Author RustTasCompiler")?;
        writeln!(header, "Platform NES")?;
        writeln!(header, "Core NesHawk")?;
        writeln!(header, "Frames {}", timeline.len())?;

        let mut log = String::with_capacity(timeline.len() * 18 + 128);
        log.push_str(
            "[Input]\nLogKey:#Reset|Power|#P1 Up|P1 Down|P1 Left|P1 Right|P1 Select|P1 Start|P1 B|P1 A|\n",
        );
        for f in timeline {
            log.push_str("|..|");
            log.push(if f.buttons.contains(Buttons::UP) { 'U' } else { '.' });
            log.push(if f.buttons.contains(Buttons::DOWN) { 'D' } else { '.' });
            log.push(if f.buttons.contains(Buttons::LEFT) { 'L' } else { '.' });
            log.push(if f.buttons.contains(Buttons::RIGHT) { 'R' } else { '.' });
            log.push(if f.buttons.contains(Buttons::SELECT) { 's' } else { '.' });
            log.push(if f.buttons.contains(Buttons::START) { 'S' } else { '.' });
            log.push(if f.buttons.contains(Buttons::B) { 'B' } else { '.' });
            log.push(if f.buttons.contains(Buttons::A) { 'A' } else { '.' });
            log.push_str("|\n");
        }
        log.push_str("[/Input]\n");

        let mut zip = ZipWriter::new(File::create(output_path)?);
        let opts =
            SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
        zip.start_file("Header.txt", opts)?;
        zip.write_all(header.as_bytes())?;
        zip.start_file("Input Log.txt", opts)?;
        zip.write_all(log.as_bytes())?;
        zip.start_file("SyncSettings.json", opts)?;
        zip.write_all(b"{\"o\":{}}")?;
        zip.finish()?;
        Ok(())
    }
}
