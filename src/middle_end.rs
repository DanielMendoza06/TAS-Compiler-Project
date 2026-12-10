//! Middle-end: Validacion Semantica

use crate::ast::Stmt;
use crate::ir::{Buttons, FrameState};
use anyhow::{anyhow, Result};

/// AST -> IR recursivamente
pub fn unroll(stmts: &[Stmt], timeline: &mut Vec<FrameState>) -> Result<()> {
    for stmt in stmts {
        match stmt {
            Stmt::Hold { buttons, frames } => {
                validate_socd(*buttons)?;
                let state = FrameState {
                    buttons: *buttons,
                    ..Default::default()
                };
                timeline.extend(std::iter::repeat(state).take(*frames));
            }
            Stmt::Wait { frames } => {
                timeline.extend(std::iter::repeat(FrameState::default()).take(*frames));
            }
            Stmt::Repeat { count, body } => {
                for _ in 0..*count {
                    unroll(body, timeline)?;
                }
            }
            Stmt::Stick { x, y, frames } => {
                let state = FrameState {
                    main_stick: (*x, *y),
                    ..Default::default()
                };
                timeline.extend(std::iter::repeat(state).take(*frames));
            }
            Stmt::Sr50 { right, tics } => {
                let side_val = if *right { 127 } else { -127 };
                let state = FrameState {
                    main_stick: (side_val, 127),
                    ..Default::default()
                };
                timeline.extend(std::iter::repeat(state).take(*tics));
            }
            Stmt::Turn {
                angle_per_tic,
                tics,
            } => {
                let state = FrameState {
                    c_stick: (*angle_per_tic, 0),
                    ..Default::default()
                };
                timeline.extend(std::iter::repeat(state).take(*tics));
            }
        }
    }
    Ok(())
}

/// no se puede presionar direccionales opuestas
fn validate_socd(buttons: Buttons) -> Result<()> {
    if buttons.contains(Buttons::LEFT | Buttons::RIGHT) {
        return Err(anyhow!(
            "Semantic Error: Simultaneous LEFT + RIGHT D-pad input (SOCD violation)"
        ));
    }
    if buttons.contains(Buttons::UP | Buttons::DOWN) {
        return Err(anyhow!(
            "Semantic Error: Simultaneous UP + DOWN D-pad input (SOCD violation)"
        ));
    }
    Ok(())
}
