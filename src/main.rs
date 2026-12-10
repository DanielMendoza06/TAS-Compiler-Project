//! `cli` -> `parser` -> `middle_end` -> `backends` (with optional `visualizer` dumps)

use anyhow::{ensure, Result};
use clap::Parser;
use std::fs;
use tas_compiler::backends::create_backend;
use tas_compiler::cli::Cli;
use tas_compiler::middle_end::unroll;
use tas_compiler::parser::parse_script_with_tree;
use tas_compiler::visualizer::{dump_frontend_phases, dump_ir_phase, dump_output_phase};

fn main() -> Result<()> {
    let cli = Cli::parse();
    ensure!(cli.input.exists(), "Input script not found: {:?}", cli.input);

    // lexer, parser, y AST
    let source = fs::read_to_string(&cli.input)?;
    let parsed = parse_script_with_tree(&source)?;
    if cli.dump_phases {
        dump_frontend_phases(&parsed.parse_tree, &parsed.ast);
    }

    // Semantica
    let mut timeline = Vec::new();
    unroll(&parsed.ast, &mut timeline)?;
    if cli.dump_phases {
        dump_ir_phase(&timeline, cli.full_ir);
    }

    // backend
    let backend = create_backend(cli.target);
    backend.export(&timeline, &cli.output)?;
    if cli.dump_phases {
        dump_output_phase(backend.name(), cli.target, &cli.output)?;
    }

    println!(
        "Successfully compiled {} frames to {:?}",
        timeline.len(),
        cli.output
    );
    Ok(())
}
