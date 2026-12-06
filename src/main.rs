// Breadboard - src/main.rs

#![allow(unused, dead_code)]

// ============================================================================================== //
// region: Imports
// ============================================================================================== //

use breadboard::*;

// endregion

// ============================================================================================== //
// region: Constants
// ============================================================================================== //

// endregion

// ============================================================================================== //
// region: fn main
// ============================================================================================== //

fn main() {
    let mut breadboard = Breadboard::new(10, 2);

    let mut device = Device::new(
        "power_unit",
        (1, 1),
        (Some(0), Some(0), Some(Column::J)),
    );
    device.top[0] = Some(Pin::with_label("GND", Ground::Source.into()));
    breadboard.add_component(Component::Device(device));

    breadboard.add_wire_with_net(
        Position::new(0, 0, Column::GroundLeft),
        Position::new(0, 0, Column::A),
        Some("gnd_rail"),
    );
    breadboard.add_wire_with_net(
        Position::new(0, 0, Column::E),
        Position::new(0, 0, Column::F),
        Some("i2c_sda"),
    );
    breadboard.add_wire_with_net(
        Position::new(1, 0, Column::E),
        Position::new(1, 0, Column::F),
        Some("i2c_scl"),
    );

    breadboard.build();
    breadboard.print_ascii();

    let is_grounded = breadboard.is_grounded(&Position::new(2, 0, Column::GroundLeft));
    println!("{}", is_grounded);
}

// endregion

// ============================================================================================== //