//! --dump-phases
//!
//! Debugging

use crate::ast::Stmt;
use crate::cli::TargetFormat;
use crate::ir::FrameState;
use anyhow::Result;
use std::fmt::Write as FmtWrite;
use std::fs;
use std::path::Path;

pub fn dump_frontend_phases(parse_tree: &str, ast: &[Stmt]) {
    println!("================ PHASE 1: LEXING & PARSE TREE (PEST) ================");
    print!("{parse_tree}");
    println!("================ PHASE 2: ABSTRACT SYNTAX TREE (AST) ================");
    println!("{ast:#?}");
}

pub fn dump_ir_phase(timeline: &[FrameState], full_ir: bool) {
    println!("========== PHASE 3: MIDDLE-END IR (VALIDATED & UNROLLED) ============");
    println!("Total frames/tics generated: {}", timeline.len());
    print!("{}", format_ir_table(timeline, full_ir));
}

pub fn dump_output_phase(
    backend_name: &str,
    target: TargetFormat,
    output_path: &Path,
) -> Result<()> {
    let bytes = fs::read(output_path)?;
    println!("================ PHASE 4: CODE GENERATION OUTPUT ====================");
    println!("Backend     : {backend_name}");
    println!("Output Path : {}", output_path.display());
    println!("File Size   : {} bytes", bytes.len());

    match target {
        TargetFormat::Fm2 => {
            let text = String::from_utf8_lossy(&bytes);
            println!("Text Preview (first 15 lines):");
            for line in text.lines().take(15) {
                println!("  {line}");
            }
        }
        _ => {
            let preview_len = bytes.len().min(32);
            print!("Hex Preview (first {preview_len} bytes): ");
            for b in &bytes[..preview_len] {
                print!("{b:02X} ");
            }
            println!();
        }
    }
    println!("=====================================================================");
    Ok(())
}

/// Renders `Vec<FrameState>` IR as table
pub fn format_ir_table(timeline: &[FrameState], full: bool) -> String {
    let mut out = String::new();
    let _ = writeln!(
        out,
        "{:<6} | {:<18} | {:<14} | {:<14} | {:<10}",
        "Frame", "Buttons", "Main Stick", "C-Stick", "Triggers"
    );
    let _ = writeln!(out, "{}", "-".repeat(74));

    let total = timeline.len();
    if full || total <= 40 {
        for (idx, f) in timeline.iter().enumerate() {
            write_ir_row(&mut out, idx, f);
        }
    } else {
        for (idx, f) in timeline.iter().enumerate().take(25) {
            write_ir_row(&mut out, idx, f);
        }
        let omitted = total - 35;
        let _ = writeln!(
            out,
            "... ({omitted} intermediate frames omitted; pass --full-ir to print all {total} frames) ..."
        );
        for (idx, f) in timeline.iter().enumerate().skip(total - 10) {
            write_ir_row(&mut out, idx, f);
        }
    }

    out
}

fn write_ir_row(out: &mut String, idx: usize, f: &FrameState) {
    let _ = writeln!(
        out,
        "{:<6} | {:<18} | ({:>4}, {:>4})   | ({:>4}, {:>4})   | ({:>3}, {:>3})",
        idx,
        f.format_buttons(),
        f.main_stick.0,
        f.main_stick.1,
        f.c_stick.0,
        f.c_stick.1,
        f.trigger_l,
        f.trigger_r
    );
}
