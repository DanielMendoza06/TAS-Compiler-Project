//! Frontend: PEG Lexer/Parser and AST

use crate::ast::Stmt;
use crate::ir::Buttons;
use anyhow::Result;
use pest::iterators::{Pair, Pairs};
use pest::Parser;
use pest_derive::Parser;
use std::fmt::Write as FmtWrite;

#[derive(Debug, Clone)]
pub struct ParseOutput {
    pub parse_tree: String,
    pub ast: Vec<Stmt>,
}

#[derive(Parser)]
#[grammar = "grammar.pest"]
pub struct TasParser;

/// Parses a `.tas` source script into an AST (`Vec<Stmt>`).
pub fn parse_script(source: &str) -> Result<Vec<Stmt>> {
    Ok(parse_script_with_tree(source)?.ast)
}

/// lo mismo pero para visualizar
pub fn parse_script_with_tree(source: &str) -> Result<ParseOutput> {
    let pairs = TasParser::parse(Rule::program, source)?;
    let parse_tree = format_parse_tree(pairs.clone());
    let mut ast = Vec::new();

    for pair in pairs {
        if pair.as_rule() == Rule::program {
            for inner in pair.into_inner() {
                if inner.as_rule() == Rule::statement {
                    ast.push(build_stmt(inner)?);
                }
            }
        }
    }

    Ok(ParseOutput { parse_tree, ast })
}

fn format_parse_tree(pairs: Pairs<Rule>) -> String {
    let mut out = String::new();
    for pair in pairs {
        write_pair(pair, 0, &mut out);
    }
    out
}

fn write_pair(pair: Pair<Rule>, depth: usize, out: &mut String) {
    let indent = "  ".repeat(depth);
    let rule = pair.as_rule();
    let (line, col) = pair.as_span().start_pos().line_col();
    let text = pair.as_str().trim();
    let mut inner = pair.into_inner().peekable();

    if inner.peek().is_none() {
        let _ = writeln!(out, "{indent}{rule:?} ({line}:{col}) => {text:?}");
    } else {
        let _ = writeln!(out, "{indent}{rule:?} ({line}:{col})");
        for child in inner {
            write_pair(child, depth + 1, out);
        }
    }
}

fn build_stmt(pair: Pair<Rule>) -> Result<Stmt> {
    let inner = pair.into_inner().next().unwrap();
    match inner.as_rule() {
        Rule::hold_stmt => {
            let mut parts = inner.into_inner();
            let btn_list = parts.next().unwrap();
            let frames: usize = parts.next().unwrap().as_str().parse()?;
            let mut buttons = Buttons::empty();
            for btn in btn_list.into_inner() {
                buttons |= match btn.as_str() {
                    "UP" => Buttons::UP,
                    "DOWN" => Buttons::DOWN,
                    "LEFT" => Buttons::LEFT,
                    "RIGHT" => Buttons::RIGHT,
                    "A" | "FIRE" => Buttons::A,
                    "B" | "USE" => Buttons::B,
                    "X" => Buttons::X,
                    "Y" => Buttons::Y,
                    "Z" => Buttons::Z,
                    "L" => Buttons::L,
                    "R" => Buttons::R,
                    "START" => Buttons::START,
                    "SELECT" => Buttons::SELECT,
                    _ => unreachable!(),
                };
            }
            Ok(Stmt::Hold { buttons, frames })
        }
        Rule::wait_stmt => {
            let frames: usize = inner.into_inner().next().unwrap().as_str().parse()?;
            Ok(Stmt::Wait { frames })
        }
        Rule::repeat_stmt => {
            let mut parts = inner.into_inner();
            let count: usize = parts.next().unwrap().as_str().parse()?;
            let body = parts.map(build_stmt).collect::<Result<Vec<_>>>()?;
            Ok(Stmt::Repeat { count, body })
        }
        Rule::stick_stmt => {
            let mut parts = inner.into_inner();
            let x: i8 = parts.next().unwrap().as_str().parse()?;
            let y: i8 = parts.next().unwrap().as_str().parse()?;
            let frames: usize = parts.next().unwrap().as_str().parse()?;
            Ok(Stmt::Stick { x, y, frames })
        }
        Rule::sr50_stmt => {
            let mut parts = inner.into_inner();
            let dir = parts.next().unwrap().as_str();
            let tics: usize = parts.next().unwrap().as_str().parse()?;
            Ok(Stmt::Sr50 {
                right: dir == "RIGHT",
                tics,
            })
        }
        Rule::turn_stmt => {
            let mut parts = inner.into_inner();
            let angle_per_tic: i8 = parts.next().unwrap().as_str().parse()?;
            let tics: usize = parts.next().unwrap().as_str().parse()?;
            Ok(Stmt::Turn {
                angle_per_tic,
                tics,
            })
        }
        _ => unreachable!(),
    }
}
