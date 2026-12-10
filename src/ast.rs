//! Abstract Syntax Tree (AST) node definitions for the TAS DSL.

use crate::ir::Buttons;

/// A single high-level statement in a `.tas` source script.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stmt {
    Hold { buttons: Buttons, frames: usize },
    Wait { frames: usize },
    Repeat { count: usize, body: Vec<Stmt> },
    Stick { x: i8, y: i8, frames: usize },
    Sr50 { right: bool, tics: usize },
    Turn { angle_per_tic: i8, tics: usize },
}
