//! Lo feo
//!
//! Each target implements [`TasBackend`] to serialize the unified `FrameState` IR into
//! plain-text logs, compressed archives, or packed little-endian binary movie files

pub mod bk2;
pub mod dtm;
pub mod fm2;
pub mod lmp;
pub mod ltm;
pub mod m64;

use crate::cli::TargetFormat;
use crate::ir::FrameState;
use anyhow::Result;
use std::path::Path;

pub trait TasBackend {
    fn name(&self) -> &'static str;
    fn export(&self, timeline: &[FrameState], output_path: &Path) -> Result<()>;
}
pub fn create_backend(target: TargetFormat) -> Box<dyn TasBackend> {
    match target {
        TargetFormat::Bk2 => Box::new(bk2::Bk2Backend),
        TargetFormat::Dtm => Box::new(dtm::DtmBackend),
        TargetFormat::Fm2 => Box::new(fm2::Fm2Backend),
        TargetFormat::M64 => Box::new(m64::M64Backend),
        TargetFormat::Lmp => Box::new(lmp::DoomLmpBackend),
        TargetFormat::Ltm => Box::new(ltm::LibTasBackend),
    }
}
