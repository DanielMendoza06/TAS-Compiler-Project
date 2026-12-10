
use clap::{Parser as ClapParser, ValueEnum};
use std::path::PathBuf;

/// Formatos
#[derive(Copy, Clone, Debug, PartialEq, Eq, ValueEnum)]
pub enum TargetFormat {
    Bk2,
    Dtm,
    Fm2,
    M64,
    Lmp,
    Ltm,
}

/// --argumentos.
#[derive(ClapParser, Debug)]
#[command(
    name = "tas-compiler",
    about = "Multi-Target DSL Compiler for Tool-Assisted Speedruns"
)]
pub struct Cli {
    /// donde esta .tas
    pub input: PathBuf,
    /// formato objetivo
    #[arg(short, long, value_enum)]
    pub target: TargetFormat,
    /// en donde?
    #[arg(short, long)]
    pub output: PathBuf,
    /// Detalle
    #[arg(long, default_value_t = false)]
    pub dump_phases: bool,
    #[arg(long, default_value_t = false)]
    pub full_ir: bool,
}
