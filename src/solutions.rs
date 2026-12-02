use crate::Solution;

// All solutions live in `y<year>` submodules. `aoc start` wires new days
// into this file automatically — keep the marker lines intact.

// === YEARS ===
mod y2026;
// === END YEARS ===

pub fn registry() -> Vec<Box<dyn Solution>> {
    vec![
        // === REGISTRY ===
        Box::new(y2026::day_01::Solution),
        // === END REGISTRY ===
    ]
}
