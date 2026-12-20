//! Read-only cab values from the current welcome. Each call makes fresh Godot containers.

use super::{WIRE_LOOKS, vector};
use godot::prelude::*;
use sim_protocol::{VehicleClass, Welcome};

pub(super) fn vehicle_class(welcome: &Welcome) -> GString {
    match welcome.vehicle.class {
        VehicleClass::Car => "car",
        VehicleClass::Van => "van",
        VehicleClass::Truck => "truck",
        VehicleClass::TractorUnit => "tractor_unit",
    }
    .into()
}

pub(super) fn mirrors(welcome: &Welcome) -> VarArray {
    let mut mirrors = VarArray::new();
    for mirror in &welcome.vehicle.cab.mirrors {
        let look = WIRE_LOOKS
            .iter()
            .position(|&look| look == mirror.look)
            .expect("every wire look has an input number");
        let mut entry = VarDictionary::new();
        entry.set("look", look as i32);
        entry.set("center", vector(mirror.center));
        entry.set("normal", vector(mirror.normal));
        entry.set("width", mirror.width);
        entry.set("height", mirror.height);
        mirrors.push(&entry.to_variant());
    }
    mirrors
}
