//! Floating-point functions whose results Rust's standard library does not fix across platforms or releases
//! (sin, cos and the other transcendental functions). sim-core takes them from here only; they come from the
//! `libm` crate, a pure-Rust port of musl's libm, so every platform computes the same bits and a replacement
//! touches this one file. Rapier's own transcendental calls go through libm too (`enhanced-determinism`).
//! Square roots need no wrapper: IEEE 754 rounds them exactly on every platform.

pub fn sin_cos(x: f32) -> (f32, f32) {
    (libm::sinf(x), libm::cosf(x))
}
