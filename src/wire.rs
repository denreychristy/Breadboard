// Breadboard - src/wire.rs

// ============================================================================================== //
// region: Imports
// ============================================================================================== //

use std::collections::HashMap;

use crate::*;

// endregion

// ============================================================================================== //
// region: Constants
// ============================================================================================== //

// endregion

// ============================================================================================== //
// region: enum WireColor
// ============================================================================================== //

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WireColor {
    Blue,
    Red,
    Green,
    Yellow,
    Magenta,
    Cyan,
    White,
}

impl WireColor {
    pub const SIGNAL_PALETTE: &'static [WireColor] = &[
        WireColor::Green,
        WireColor::Yellow,
        WireColor::Magenta,
        WireColor::Cyan,
        WireColor::White,
    ];

    pub fn from_palette_index(index: usize) -> Self {
        Self::SIGNAL_PALETTE[index % Self::SIGNAL_PALETTE.len()]
    }

    pub fn ansi_code(self) -> &'static str {
        match self {
            WireColor::Blue => "\x1b[34m",
            WireColor::Red => "\x1b[31m",
            WireColor::Green => "\x1b[32m",
            WireColor::Yellow => "\x1b[33m",
            WireColor::Magenta => "\x1b[35m",
            WireColor::Cyan => "\x1b[36m",
            WireColor::White => "\x1b[37m",
        }
    }
}

// endregion

// ============================================================================================== //
// region: enum WireSection
// ============================================================================================== //

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WireSection {
    Up,
    Right,
    Down,
    Left,
    Vertical,
    Horizontal,
}

impl std::fmt::Display for WireSection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let section_str = match self {
            WireSection::Up => "↑",
            WireSection::Right => "→",
            WireSection::Down => "↓",
            WireSection::Left => "←",
            WireSection::Vertical => "│",
            WireSection::Horizontal => "─",
        };
        write!(f, "{:^3}", section_str)
    }
}
// endregion

// ============================================================================================== //
// region: struct Wire
// ============================================================================================== //

#[derive(Clone, Debug)]
pub struct Wire {
    pub sections: HashMap<Position, WireSection>,
    pub color: WireColor,
    pub net_id: Option<String>,
}

impl Wire {
    pub fn new(sections: HashMap<Position, WireSection>, color: WireColor) -> Self {
        Self {
            sections,
            color,
            net_id: None,
        }
    }

    pub fn with_net(
        sections: HashMap<Position, WireSection>,
        color: WireColor,
        net_id: impl Into<String>,
    ) -> Self {
        Self {
            sections,
            color,
            net_id: Some(net_id.into()),
        }
    }

    pub fn get_color(&self) -> WireColor {
        self.color
    }

    pub fn set_color(&mut self, color: WireColor) {
        self.color = color;
    }

    pub fn get_sections(&self) -> &HashMap<Position, WireSection> {
        &self.sections
    }

    pub fn get_sections_mut(&mut self) -> &mut HashMap<Position, WireSection> {
        &mut self.sections
    }

    pub fn add_section(&mut self, position: Position, section: WireSection) {
        self.sections.insert(position, section);
    }

    pub fn remove_section(&mut self, position: &Position) {
        self.sections.remove(position);
    }

    pub fn get_section(&self, position: &Position) -> Option<&WireSection> {
        self.sections.get(position)
    }

    pub fn contains_position(&self, position: &Position) -> bool {
        self.sections.contains_key(position)
    }

    pub fn list_sections(&self) -> Vec<(Position, WireSection)> {
        self.sections
            .iter()
            .map(|(position, section)| (*position, *section))
            .collect()
    }

    pub fn get_positions(&self) -> Vec<Position> {
        self.sections.keys().cloned().collect()
    }

    pub fn get_positions_mut(&mut self) -> Vec<Position> {
        self.sections.keys().cloned().collect()
    }

    pub fn clear_sections(&mut self) {
        self.sections.clear();
    }

    pub fn is_empty(&self) -> bool {
        self.sections.is_empty()
    }

    pub fn len(&self) -> usize {
        self.sections.len()
    }

    pub fn get_terminal_positions(&self) -> Vec<Position> {
        let mut terminal_positions = Vec::new();

        for (position, section) in &self.sections {
            match section {
                WireSection::Up
                | WireSection::Down
                | WireSection::Left
                | WireSection::Right => {
                    terminal_positions.push(*position);
                }
                _ => {}
            }
        }

        terminal_positions
    }

    pub fn get_other_end(&self, position: &Position) -> Option<Position> {
        let terminal_positions = self.get_terminal_positions();
        if terminal_positions.len() != 2 {
            return None;
        }

        if terminal_positions[0] == *position {
            Some(terminal_positions[1])
        } else if terminal_positions[1] == *position {
            Some(terminal_positions[0])
        } else {
            None
        }
    }
}

// endregion

// ============================================================================================== //