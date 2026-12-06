// Breadboard - src/device.rs

// ============================================================================================== //
// region: Imports
// ============================================================================================== //

use crate::*;

// endregion

// ============================================================================================== //
// region: Constants
// ============================================================================================== //

// endregion

// ============================================================================================== //
// region: enum PinType
// ============================================================================================== //

#[derive(Clone, Debug, PartialEq)]
pub enum PinType {
    Ground(Ground),
    Hot(Hot),
    Custom(String),
}

impl From<Ground> for PinType {
    fn from(g: Ground) -> Self {
        PinType::Ground(g)
    }
}

impl From<Hot> for PinType {
    fn from(h: Hot) -> Self {
        PinType::Hot(h)
    }
}

impl From<&str> for PinType {
    fn from(s: &str) -> Self {
        PinType::Custom(s.to_string())
    }
}

impl From<f32> for Voltage {
    fn from(v: f32) -> Self {
        Voltage(v)
    }
}

// endregion

// ============================================================================================== //
// region: struct Pin
// ============================================================================================== //

#[derive(Clone, Debug, PartialEq)]
pub struct Pin {
    pub label: Option<String>,
    pub pin_type: PinType,
}

impl Pin {
    pub fn new(pin_type: PinType) -> Self {
        Self {
            label: None,
            pin_type,
        }
    }

    pub fn with_label(label: impl Into<String>, pin_type: PinType) -> Self {
        Self {
            label: Some(label.into()),
            pin_type,
        }
    }
}

// endregion

// ============================================================================================== //
// region: struct ConnectionRequest
// ============================================================================================== //

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConnectionRequest {
    pub from_pin: String,
    pub to_target: String,
}

// endregion

// ============================================================================================== //
// region: struct Device
// ============================================================================================== //

#[derive(Clone, Debug)]
pub struct Device {
    pub name: String,
    pub width: u8,
    pub height: u8,
    pub top: Vec<Option<Pin>>,
    pub right: Vec<Option<Pin>>,
    pub bottom: Vec<Option<Pin>>,
    pub left: Vec<Option<Pin>>,
    pub connections: Vec<ConnectionRequest>,
    pub position: Option<Position>,
    pub requested_row: Option<u8>,
    pub requested_board: Option<u8>,
    pub requested_column: Option<Column>,
    pub can_rotate: bool,
    pub rotation: u8,
}

impl Device {
    pub fn new(
        name: impl Into<String>,
        size: (u8, u8),
        requested_position: (Option<u8>, Option<u8>, Option<Column>),
    ) -> Self {
        Device {
            name: name.into(),
            width: size.0.max(1),
            height: size.1.max(1),
            top: vec![None; size.0 as usize],
            right: vec![None; size.1 as usize],
            bottom: vec![None; size.0 as usize],
            left: vec![None; size.1 as usize],
            connections: Vec::new(),
            position: None,
            requested_row: requested_position.0,
            requested_board: requested_position.1,
            requested_column: requested_position.2,
            can_rotate: true,
            rotation: 0,
        }
    }

    pub fn set_top<const N: usize>(&mut self, pins: [impl Into<PinType>; N]) -> &mut Self {
        for (slot, pin) in self.top.iter_mut().zip(pins) {
            *slot = Some(Pin::new(pin.into()));
        }
        self
    }

    pub fn set_connections<const N: usize>(&mut self, conns: [(&str, &str); N]) -> &mut Self {
        self.connections = conns
            .into_iter()
            .map(|(from_pin, to_target)| ConnectionRequest {
                from_pin: from_pin.to_string(),
                to_target: to_target.to_string(),
            })
            .collect();
        self
    }

    /// Effective column span (width) and row span (height) for the current 90-degree rotation.
    pub fn effective_dimensions(&self) -> (u8, u8) {
        if self.rotation % 2 == 1 {
            (self.height, self.width)
        } else {
            (self.width, self.height)
        }
    }

    /// Returns true if `target` lies inside this placed device's footprint.
    pub fn occupies(&self, target: &Position) -> bool {
        let Some(position) = self.position else {
            return false;
        };

        let (eff_width, eff_height) = self.effective_dimensions();

        // Check row
        let row_start = position.row as u16;
        let row_end = row_start + eff_height as u16;
        let target_row = target.row as u16;
        if !(row_start..row_end).contains(&target_row) {
            return false;
        }

        // Check column across boards safely
        let Some(board_offset) = target.board.checked_sub(position.board) else {
            return false;
        };
        let column_start = position.column.index();
        let column_end = column_start + eff_width as usize;
        let target_column = target.column.index() + (board_offset as usize) * COLUMNS_PER_BOARD;
        if !(column_start..column_end).contains(&target_column) {
            return false;
        }

        true
    }

    pub fn get_pin_at(&mut self, target: &Position) -> Option<&mut Pin> {
        if !self.occupies(target) {
            return None;
        }

        let position = self.position?;
        let (eff_width, eff_height) = self.effective_dimensions();

        let board_offset = target.board.checked_sub(position.board)? as usize;
        let row_offset = target.row.checked_sub(position.row)? as usize;
        let target_global_col = target.column.index() + board_offset * COLUMNS_PER_BOARD;
        let col_offset = target_global_col.checked_sub(position.column.index())?;

        if row_offset >= eff_height as usize || col_offset >= eff_width as usize {
            return None;
        }

        if row_offset == 0 {
            let logical_side = (0 + self.rotation) % 4;
            self.side_mut(logical_side as usize)
                .get_mut(col_offset)?
                .as_mut()
        } else if row_offset == eff_height as usize - 1 {
            let logical_side = (2 + self.rotation) % 4;
            self.side_mut(logical_side as usize)
                .get_mut(col_offset)?
                .as_mut()
        } else if col_offset == 0 {
            let logical_side = (3 + self.rotation) % 4;
            self.side_mut(logical_side as usize)
                .get_mut(row_offset)?
                .as_mut()
        } else if col_offset == eff_width as usize - 1 {
            let logical_side = (1 + self.rotation) % 4;
            self.side_mut(logical_side as usize)
                .get_mut(row_offset)?
                .as_mut()
        } else {
            None
        }
    }

    fn side_mut(&mut self, logical_side: usize) -> &mut Vec<Option<Pin>> {
        match logical_side.rem_euclid(4) {
            0 => &mut self.top,
            1 => &mut self.right,
            2 => &mut self.bottom,
            _ => &mut self.left,
        }
    }
}

// endregion

// ============================================================================================== //