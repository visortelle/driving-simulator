//! The physical world: Rapier's `PhysicsWorld` with gravity, the step length and the flat ground. Built in the
//! same order every time, so handles and internal layouts are the same in every run.

use rapier3d::prelude::*;

use crate::DT;

/// Half the side of the ground's square, in metres. The training ground drawn by the game is 300 m wide; the
/// physical ground is larger so a car driven off the painted area keeps rolling instead of falling.
const GROUND_HALF_EXTENT: f32 = 1000.0;
const GROUND_HALF_THICKNESS: f32 = 0.5;

/// A world holding only the ground, whose top face is the plane y = 0.
pub fn new_physics() -> PhysicsWorld {
    let mut physics = PhysicsWorld::new();
    physics.gravity = Vector::new(0.0, -9.81, 0.0);
    physics.integration_parameters.dt = DT;
    // One solver sub-step per tick. The vehicle controller (a port of Bullet's) applies its suspension and tyre
    // impulses once per step, as Bullet integrates gravity once per step; with Rapier's default of four
    // sub-steps a car at rest settles with a constant false vertical velocity of -0.375 g dt.
    physics.integration_parameters.num_solver_iterations = 1;
    physics.insert_collider(
        ColliderBuilder::cuboid(
            GROUND_HALF_EXTENT,
            GROUND_HALF_THICKNESS,
            GROUND_HALF_EXTENT,
        )
        .translation(Vector::new(0.0, -GROUND_HALF_THICKNESS, 0.0))
        .friction(1.0),
        None,
    );
    physics
}
