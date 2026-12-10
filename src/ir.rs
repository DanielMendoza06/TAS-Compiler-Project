//! Intermediate Representation (IR)

use bitflags::bitflags;

bitflags! {
    /// Compact 16-bit hardware-aligned digital button bitmask.
    #[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
    pub struct Buttons: u16 {
        const UP     = 1 << 0;
        const DOWN   = 1 << 1;
        const LEFT   = 1 << 2;
        const RIGHT  = 1 << 3;
        const A      = 1 << 4;
        const B      = 1 << 5;
        const X      = 1 << 6;
        const Y      = 1 << 7;
        const Z      = 1 << 8;
        const L      = 1 << 9;
        const R      = 1 << 10;
        const START  = 1 << 11;
        const SELECT = 1 << 12;
    }
}

/// Target gnostic state per frame/tic
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub struct FrameState {
    pub buttons: Buttons,
    pub main_stick: (i8, i8), // -128..127 (0 = neutral)
    pub c_stick: (i8, i8),    // -128..127 (0 = neutral)
    pub trigger_l: u8,        // 0..255
    pub trigger_r: u8,        // 0..255
    pub reset_console: bool,
}

impl FrameState {
    /// Formats active buttons as a string
    pub fn format_buttons(&self) -> String {
        if self.buttons.is_empty() {
            return "NONE".to_string();
        }
        let mut names = Vec::new();
        let mapping = [
            (Buttons::UP, "UP"),
            (Buttons::DOWN, "DOWN"),
            (Buttons::LEFT, "LEFT"),
            (Buttons::RIGHT, "RIGHT"),
            (Buttons::A, "A"),
            (Buttons::B, "B"),
            (Buttons::X, "X"),
            (Buttons::Y, "Y"),
            (Buttons::Z, "Z"),
            (Buttons::L, "L"),
            (Buttons::R, "R"),
            (Buttons::START, "START"),
            (Buttons::SELECT, "SELECT"),
        ];
        for (flag, label) in mapping {
            if self.buttons.contains(flag) {
                names.push(label);
            }
        }
        names.join("|")
    }
}
