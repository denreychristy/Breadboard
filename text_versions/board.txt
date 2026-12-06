// Breadboard - src/board.rs

// ============================================================================================== //
// region: Imports
// ============================================================================================== //

use std::collections::{HashMap, HashSet};

use crate::*;

// endregion

// ============================================================================================== //
// region: Constants
// ============================================================================================== //

pub const COLUMNS_PER_BOARD: usize = 14;

// endregion

// ============================================================================================== //
// region: enum Component
// ============================================================================================== //

#[derive(Clone, Debug)]
pub enum Component {
	Device(Device),
	Wire(Wire),
}

// endregion

// ============================================================================================== //
// region: enum Column
// ============================================================================================== //

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Column {
	GroundLeft,
	GroundRight,
	HotLeft,
	HotRight,
	A,
	B,
	C,
	D,
	E,
	F,
	G,
	H,
	I,
	J,
}

impl std::fmt::Display for Column {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		let column_str = match self {
			Column::GroundLeft => "-",
			Column::HotLeft => "+",
			Column::A => "A",
			Column::B => "B",
			Column::C => "C",
			Column::D => "D",
			Column::E => "E",
			Column::F => "F",
			Column::G => "G",
			Column::H => "H",
			Column::I => "I",
			Column::J => "J",
			Column::GroundRight => "-",
			Column::HotRight => "+",
		};
		write!(f, "{:^3}", column_str)
	}
}

impl Column {
	/// Maps each column on a single breadboard to a 0..14 left-to-right index.
	pub fn index(self) -> usize {
		match self {
			Column::GroundLeft => 0,
			Column::HotLeft => 1,
			Column::A => 2,
			Column::B => 3,
			Column::C => 4,
			Column::D => 5,
			Column::E => 6,
			Column::F => 7,
			Column::G => 8,
			Column::H => 9,
			Column::I => 10,
			Column::J => 11,
			Column::GroundRight => 12,
			Column::HotRight => 13,
		}
	}

	pub fn from_index(index: usize) -> Self {
		Column::all()[index % COLUMNS_PER_BOARD]
	}

	pub fn all() -> &'static [Column] {
		&[
			Column::GroundLeft,
			Column::HotLeft,
			Column::A,
			Column::B,
			Column::C,
			Column::D,
			Column::E,
			Column::F,
			Column::G,
			Column::H,
			Column::I,
			Column::J,
			Column::GroundRight,
			Column::HotRight,
		]
	}

	pub fn grounds() -> &'static [Column] {
		&[Column::GroundLeft, Column::GroundRight]
	}

	pub fn hots() -> &'static [Column] {
		&[Column::HotLeft, Column::HotRight]
	}

	pub fn bank_a_e() -> &'static [Column] {
		&[Column::A, Column::B, Column::C, Column::D, Column::E]
	}

	pub fn bank_f_j() -> &'static [Column] {
		&[Column::F, Column::G, Column::H, Column::I, Column::J]
	}
}

// endregion

// ============================================================================================== //
// region: struct Row
// ============================================================================================== //

pub struct Row {
	cells: HashMap<Column, Option<Component>>,
}

// endregion

// ============================================================================================== //
// region: struct Position
// ============================================================================================== //

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct Position {
	pub row: u8,
	pub board: u8,
	pub column: Column,
}

impl Position {
	pub fn new(row: u8, board: u8, column: Column) -> Self {
		Self { row, board, column }
	}
}

// endregion

// ============================================================================================== //
// region: Breadboard
// ============================================================================================== //

pub struct Breadboard {
	length: u8,
	boards: u8,
	rows: HashMap<u8, Vec<Row>>, // Key: board number, Value: vector of rows
	components: HashMap<u32, Component>,
	next_component_id: u32,
	signal_net_colors: HashMap<String, WireColor>,
	next_palette_index: usize,
}

impl Breadboard {
	// ================================================== //
	// region: Constructors
	// ================================================== //

	pub fn new(length: u8, boards: u8) -> Self {
		let mut rows = HashMap::new();
		for board in 0..boards {
			let mut board_rows = Vec::new();
			for _row in 0..length {
				let mut cells = HashMap::new();
				for column in Column::all() {
					cells.insert(*column, None);
				}
				board_rows.push(Row { cells });
			}
			rows.insert(board, board_rows);
		}

		Self {
			length,
			boards,
			rows,
			components: HashMap::new(),
			next_component_id: 0,
			signal_net_colors: HashMap::new(),
			next_palette_index: 0,
		}
	}

	// endregion

	// ================================================== //
	// region: Color Assignment
	// ================================================== //

	pub fn assign_wire_color(
		&mut self,
		start: Position,
		end: Position,
		net_id: Option<&str>,
	) -> WireColor {
		let touches_ground = Column::grounds().contains(&start.column)
			|| Column::grounds().contains(&end.column);
		if touches_ground {
			return WireColor::Blue;
		}

		let touches_hot =
			Column::hots().contains(&start.column) || Column::hots().contains(&end.column);
		if touches_hot {
			return WireColor::Red;
		}

		if let Some(key) = net_id {
			if let Some(&existing) = self.signal_net_colors.get(key) {
				return existing;
			}
			let color = WireColor::from_palette_index(self.next_palette_index);
			self.next_palette_index += 1;
			self.signal_net_colors.insert(key.to_string(), color);
			return color;
		}

		let color = WireColor::from_palette_index(self.next_palette_index);
		self.next_palette_index += 1;
		color
	}
	// endregion

	// ================================================== //
	// region: Components
	// ================================================== //

	pub fn add_component(&mut self, component: Component) -> u32 {
		let id = self.next_component_id;
		self.components.insert(id, component);
		self.next_component_id += 1;
		id
	}

	/// Adds a device and sets its `position` if `position` is `Some(...)`.
	pub fn add_device(&mut self, mut device: Device, position: Option<Position>) -> u32 {
		if let Some(pos) = position {
			device.position = Some(pos);
		} else if let (Some(r), Some(b), Some(c)) = (
			device.requested_row,
			device.requested_board,
			device.requested_column,
		) {
			device.position = Some(Position::new(r, b, c));
		}
		self.add_component(Component::Device(device))
	}

	pub fn remove_component(&mut self, id: u32) {
		self.components.remove(&id);
	}

	pub fn get_component(&self, id: u32) -> Option<&Component> {
		self.components.get(&id)
	}

	pub fn get_component_mut(&mut self, id: u32) -> Option<&mut Component> {
		self.components.get_mut(&id)
	}

	pub fn list_components(&self) -> Vec<(u32, &Component)> {
		self.components
			.iter()
			.map(|(&id, component)| (id, component))
			.collect()
	}

	pub fn get_component_at(&mut self, position: &Position) -> Option<&mut Component> {
		for component in self.components.values_mut() {
			match component {
				Component::Wire(wire) => {
					if wire.sections.contains_key(position) {
						return Some(component);
					}
				}
				Component::Device(device) => {
					if device.occupies(position) {
						return Some(component);
					}
				}
			}
		}
		None
	}

	pub fn get_blocked_positions(&self) -> Vec<Position> {
		let mut blocked_positions: Vec<Position> = Vec::new();

		for component in self.components.values() {
			match component {
				Component::Wire(wire) => {
					for position in wire.sections.keys() {
						blocked_positions.push(*position);
					}
				}
				Component::Device(device) => {
					if let Some(pos) = device.position {
						let (eff_width, eff_height) = device.effective_dimensions();
						for r in 0..eff_height {
							let row_idx = pos.row.saturating_add(r);
							if row_idx >= self.length {
								continue;
							}
							for c in 0..eff_width {
								let col_idx = pos.column.index() + c as usize;
								if col_idx < COLUMNS_PER_BOARD {
									blocked_positions.push(Position::new(
										row_idx,
										pos.board,
										Column::from_index(col_idx),
									));
								}
							}
						}
					}
				}
			}
		}

		blocked_positions
	}
	// endregion

	// ================================================== //
	// region: Wires
	// ================================================== //

	pub fn add_wire(&mut self, start: Position, end: Position) -> Option<u32> {
		self.add_wire_with_net(start, end, None)
	}

	pub fn add_wire_with_net(
		&mut self,
		start: Position,
		end: Position,
		net_id: Option<&str>,
	) -> Option<u32> {
		if start == end {
			return None;
		}

		let color = self.assign_wire_color(start, end, net_id);

		let wire =
			// Horizontal (must be valid adjacent horizontal span on same row)
			if start.row == end.row {
				if !self.is_valid_horizontal_span(start, end) {
					return None;
				}
				let cols_per_board: u8 = COLUMNS_PER_BOARD as u8;
				let global_a: u8 = start.board * cols_per_board + start.column.index() as u8;
				let global_b: u8 = end.board * cols_per_board + end.column.index() as u8;
				let left = global_a.min(global_b);
				let right = global_a.max(global_b);
				let mut sections = HashMap::new();

				for index in left..=right {
					let position = Position::new(
						start.row,
						index / cols_per_board,
						Column::from_index((index % cols_per_board).into()),
					);
					let section = if index == left {
						WireSection::Right
					} else if index == right {
						WireSection::Left
					} else {
						WireSection::Horizontal
					};
					sections.insert(position, section);
				}

				match net_id {
					Some(id) => Wire::with_net(sections, color, id),
					None => Wire::new(sections, color),
				}
			}
			// Vertical (non-adjacent vertical spans allowed along same column & board)
			else if start.column == end.column && start.board == end.board {
				let top = start.row.min(end.row);
				let bottom = start.row.max(end.row);
				let mut sections = HashMap::new();

				for row in top..=bottom {
					let position = Position::new(row, start.board, start.column);
					let section = if row == top {
						WireSection::Down
					} else if row == bottom {
						WireSection::Up
					} else {
						WireSection::Vertical
					};
					sections.insert(position, section);
				}

				match net_id {
					Some(id) => Wire::with_net(sections, color, id),
					None => Wire::new(sections, color),
				}
			} else {
				return None;
			};

		let wire_positions: Vec<Position> = wire.sections.keys().cloned().collect();
		if self.check_blocked(&wire_positions) {
			return None;
		}

		Some(self.add_component(Component::Wire(wire)))
	}

	pub fn get_other_end(&mut self, start: &Position) -> Option<Position> {
		if let Some(component) = self.get_component_at(start) {
			if let Component::Wire(wire) = component {
				return wire.get_other_end(start);
			}
		}
		None
	}
	// endregion

	// ================================================== //
	// region: Electric Connections
	// ================================================== //

	pub fn is_grounded(&mut self, position: &Position) -> bool {
		self.is_grounded_recursive(position, &mut HashSet::new())
	}

	fn is_grounded_recursive(
		&mut self,
		position: &Position,
		checked_positions: &mut HashSet<Position>,
	) -> bool {
		if checked_positions.contains(position) {
			return false;
		}

		checked_positions.insert(*position);

		if matches!(position.column, Column::HotLeft | Column::HotRight) {
			return false;
		}

		let mut is_ground_pin = false;
		let mut wire_other_end = None;

		if let Some(component) = self.get_component_at(position) {
			match component {
				Component::Device(device) => {
					if let Some(pin) = device.get_pin_at(position) {
						is_ground_pin = matches!(
							pin.pin_type,
							PinType::Ground(Ground::Source) | PinType::Ground(Ground::Connected)
						);
					}
				}
				Component::Wire(wire) => {
					if wire.get_terminal_positions().contains(position) {
						wire_other_end = wire.get_other_end(position);
					}
				}
			}
		}

		if is_ground_pin {
			return true;
		}

		if let Some(other_end) = wire_other_end {
			if self.is_grounded_recursive(&other_end, checked_positions) {
				return true;
			}
		}

		let connected_positions: Vec<Position> = if Column::grounds().contains(&position.column) {
			(0..self.rows[&position.board].len())
				.map(|r| Position::new(r as u8, position.board, position.column))
				.collect()
		} else if Column::bank_a_e().contains(&position.column) {
			Column::bank_a_e()
				.iter()
				.map(|&column| Position::new(position.row, position.board, column))
				.collect()
		} else if Column::bank_f_j().contains(&position.column) {
			Column::bank_f_j()
				.iter()
				.map(|&column| Position::new(position.row, position.board, column))
				.collect()
		} else {
			Vec::new()
		};

		for new_position in connected_positions {
			if self.is_grounded_recursive(&new_position, checked_positions) {
				return true;
			}
		}

		false
	}

	// endregion

	// ================================================== //
	// region: Build
	// ================================================== //

	pub fn build(&mut self) {
		for component in self.components.values_mut() {
			if let Component::Device(device) = component {
				if device.position.is_none() {
					if let (Some(r), Some(b), Some(c)) = (
						device.requested_row,
						device.requested_board,
						device.requested_column,
					) {
						device.position = Some(Position::new(r, b, c));
					} else {
						device.position = Some(Position::new(0, 0, Column::J));
					}
				}
			}
		}
	}
	// endregion

	// ================================================== //
	// region: Print Functions
	// ================================================== //

	pub fn print_ascii(&mut self) {
		let single_board_columns = Column::all();
		let columns_per_board: u8 = single_board_columns.len() as u8;
		let total_columns: u8 = columns_per_board * self.boards;

		println!();

		let mut header = String::new();
		for column_number in 0..total_columns {
			if column_number % columns_per_board == 0 {
				header.push('|');
			}
			let column = Column::from_index((column_number % columns_per_board).into());
			header.push_str(&format!("{:^3}", column));
		}
		header.push('|');
		println!("{}", header);

		for row in 0..self.length {
			let mut row_str = String::new();
			for board in 0..self.boards {
				for column in single_board_columns {
					let position = Position::new(row, board, *column);

					if column.index() == 0 {
						row_str.push('|');
					}

					if let Some(component) = self.get_component_at(&position) {
						match component {
							Component::Wire(wire) => {
								let section = wire.get_section(&position).unwrap();
								row_str.push_str(&format!(
									"{}{}\x1b[0m",
									wire.color.ansi_code(),
									section
								));
							}
							Component::Device(_) => {
								row_str.push_str("\x1b[33m X \x1b[0m");
							}
						};
					} else {
						let empty_cell = match column {
							Column::GroundLeft | Column::GroundRight => "\x1b[34m • \x1b[0m",
							Column::HotLeft | Column::HotRight => "\x1b[31m • \x1b[0m",
							_ => "\x1b[90m • \x1b[0m",
						};
						row_str.push_str(empty_cell);
					}
				}
			}
			row_str.push('|');
			println!("{}", row_str);
		}

		println!();
	}
	// endregion

	// ================================================== //
	// region: Helpers
	// ================================================== //

	pub fn is_valid_horizontal_span(&self, start: Position, end: Position) -> bool {
		if start.row != end.row {
			return false;
		}

		let same_board = start.board == end.board;
		let adjacent = start.board.min(end.board) + 1 == start.board.max(end.board);
		if !(adjacent || same_board) {
			return false;
		}

		let start_index = start.column.index().min(end.column.index());
		let start_column = Column::from_index(start_index);
		let end_index = start.column.index().max(end.column.index());
		let end_column = Column::from_index(end_index);

		matches!(
			(start_column, end_column),
			(Column::GroundLeft, Column::A)
				| (Column::HotLeft, Column::A)
				| (Column::E, Column::F)
				| (Column::J, Column::GroundRight)
				| (Column::J, Column::HotRight)
				| (Column::J, Column::A)
				| (Column::GroundRight, Column::GroundLeft)
				| (Column::HotRight, Column::HotLeft)
		)
	}

	pub fn check_blocked(&self, positions: &Vec<Position>) -> bool {
		let blocked_positions = self.get_blocked_positions();

		for position in positions {
			if blocked_positions.contains(position) {
				return true;
			}
		}

		false
	}
	
	// endregion
}

// ============================================================================================== //