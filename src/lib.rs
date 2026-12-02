use std::sync::atomic::AtomicBool;

pub static DEBUG_ENABLED: AtomicBool = AtomicBool::new(false);

/// Print debugging output, but only when the CLI was invoked with `--debug`.
///
/// ```
/// debug!("grid: {grid:?}");
/// ```
#[macro_export]
macro_rules! debug {
    ($($arg:tt)*) => {
        if $crate::DEBUG_ENABLED.load(std::sync::atomic::Ordering::Relaxed) {
            eprintln!($($arg)*);
        }
    };
}

/// A single day's puzzle solution.
///
/// Implement this trait for a unit struct called `Solution` in
/// `src/solutions/y<year>/day_NN.rs` (the `aoc start` command scaffolds it).
pub trait Solution {
    fn year(&self) -> u32;
    fn day(&self) -> u32;

    fn part_1(&self, input: &str) -> String;
    fn part_2(&self, input: &str) -> String;

    /// Once a part is solved, lock in its answer here, e.g.
    /// `(Some("1234"), Some("5678"))`. The runner then fails (with a nonzero
    /// exit code) if your code no longer produces that answer.
    ///
    /// Assertions are skipped when running with `--test`.
    fn expected(&self) -> (Option<&'static str>, Option<&'static str>) {
        (None, None)
    }

    /// Display name like `2025 · day 01`.
    fn id(&self) -> String {
        format!("{} · day {:02}", self.year(), self.day())
    }
}
