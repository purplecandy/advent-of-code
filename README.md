# Advent of Code (Rust)

A Rust take on [xavdid's Python AoC template](https://github.com/xavdid/advent-of-code-python-template):
a tiny CLI (`aoc`) that scaffolds each day's solution, runs it against your real
or test input, times it, and makes sure already-solved answers never silently
break.

## Quickstart

1. Solve puzzles with:

   ```sh
   cargo run -- start        # scaffold the next unscaffolded day
   cargo run -- run 1 -t     # run day 1 against its test input
   cargo run -- run 1        # run day 1 against your real input
   ```

   Typing `cargo run --` all the time gets old — consider an alias:

   ```sh
   alias aoc='cargo run -q --'
   ```

## Commands

### `aoc start`

> `aoc start [day] [--year YEAR]`

Scaffolds everything needed to start a new day:

- `src/solutions/y<YEAR>/day_NN.rs` — a stub implementing the `Solution` trait,
  registered automatically (you never touch registration files)
- `inputs/YEAR/day_NN/input.txt` — paste your personal puzzle input here
  (never committed, never shared)
- `inputs/YEAR/day_NN/input.test.txt` — the example input from the puzzle page
- `inputs/YEAR/day_NN/README.md` — notes for the day

`day` defaults to the next day without a folder, `--year` defaults to the
current year during December, otherwise the previous year.

Examples: `aoc start`, `aoc start 2`, `aoc start 3 --year 2019`

### `aoc run`

> `aoc run [day|all] [--year YEAR] [-t|--test] [--debug] [--time]`

Runs a day's solution and prints both parts. `day` defaults to the latest
scaffolded day of the year.

- `-t, --test` — read `input.test.txt` instead of `input.txt`; answer
  assertions are skipped
- `--debug` — print output from the `debug!` macro
- `--time` — print how long each part took
- `all` — run every registered solution (optionally restricted with `--year`)

Examples: `aoc run`, `aoc run 2`, `aoc run 5 --year 2019`, `aoc run 7 -t --debug`

## Writing solutions

Each day is a unit struct named `Solution` that implements the `aoc::Solution`
trait (the scaffold generates the skeleton for you):

```rust
pub struct Solution;

impl crate::Solution for Solution {
    fn year(&self) -> u32 { 2026 }
    fn day(&self) -> u32 { 5 }

    fn part_1(&self, input: &str) -> String {
        // your puzzle input is `input`, as one string
        input.lines().count().to_string()
    }

    fn part_2(&self, input: &str) -> String {
        todo!("part 2");
    }

    fn expected(&self) -> (Option<&'static str>, Option<&'static str>) {
        (Some("1234"), None) // lock in answers once solved
    }
}
```

### Saving answers

The equivalent of the Python template's `@answer` decorator is `expected()`:
return the known-good answers there and the runner fails (nonzero exit) if a
later edit changes the result. Assertions are ignored with `-t` so you can
iterate against the example input freely.

### Debugging

Use the `debug!` macro anywhere in a solution; it only prints when the CLI is
invoked with `--debug`:

```rust
aoc::debug!("grid: {grid:?}");
```

### Panic safety

If a part panics (e.g. a stubbed `todo!()` or a parsing bug), the runner
reports `PANIC: ...` for that part and still runs the other one instead of
crashing mid-run.

## File structure

```
src/solutions.rs          # registry — edited automatically by `aoc start`
src/solutions/
├── y2024/
│   ├── day_01.rs
│   ├── day_02.rs
│   └── ...
inputs/
├── 2024/
│   ├── day_01/
│   │   ├── input.txt        # personal input — gitignored
│   │   ├── input.test.txt   # example input from the puzzle
│   │   └── README.md        # notes
│   └── day_02/
```

Notes:

- `input.txt` files are gitignored (AoC asks you not to share them);
  `input.test.txt` files are safe to commit.
- `debug` build is fine for scaffolding and small days; use `cargo run --release`
  for slow puzzles — everything else behaves identically.
