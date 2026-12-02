use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::exit;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use clap::{Parser, Subcommand};

use aoc::{DEBUG_ENABLED, Solution};
use solutions::registry;

mod solutions;

#[derive(Parser)]
#[command(
    name = "aoc",
    version,
    about = "Advent of Code runner",
    after_help = "Examples:
  aoc start          scaffold the next unscaffolded day
  aoc run 2 -t       run day 2 against its test input
  aoc run            run the latest scaffolded day of the default year
  aoc run all        run every solution for the default year"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Scaffold files for a new day's solution
    Start {
        /// Puzzle day, between 1 and 25. Defaults to the next day without a folder
        day: Option<u32>,
        /// Puzzle year. Defaults to the current year during December, otherwise the previous year
        #[arg(long)]
        year: Option<u32>,
    },
    /// Run a day's solution
    Run {
        /// Puzzle day, between 1 and 25, or "all". Defaults to the latest scaffolded day
        day: Option<String>,
        /// Puzzle year. Defaults to the current year during December, otherwise the previous year
        #[arg(long)]
        year: Option<u32>,
        /// Read `input.test.txt` instead of `input.txt`
        #[arg(short = 't', long)]
        test: bool,
        /// Print debugging output (from the `debug!` macro)
        #[arg(long)]
        debug: bool,
        /// Print how long each part took
        #[arg(long)]
        time: bool,
    },
}

fn main() {
    let cli = Cli::parse();
    if matches!(cli.command, Command::Run { debug: true, .. }) {
        DEBUG_ENABLED.store(true, Ordering::Relaxed);
    }

    match cli.command {
        Command::Start { day, year } => {
            let year = year.unwrap_or_else(default_year);
            let day = day.unwrap_or_else(|| {
                next_unscaffolded_day(year).unwrap_or_else(|| {
                    error(&format!("all days for {year} are already scaffolded"))
                })
            });
            start(year, day);
        }
        Command::Run {
            day,
            year,
            test,
            time,
            ..
        } => {
            let year = year.unwrap_or_else(default_year);
            let solutions = registry();
            if solutions.is_empty() {
                error("no solutions registered yet — run `cargo run -- start` first");
            }
            match day.as_deref() {
                Some("all") => run_all(&solutions, Some(year), test, time),
                Some(day) => run_one(&solutions, parse_day(day), year, test, time),
                None => run_one(&solutions, latest_scaffolded_day(year), year, test, time),
            }
        }
    }
}

fn error(msg: &str) -> ! {
    eprintln!("error: {msg}");
    exit(1)
}

// --- calendar (no chrono dependency) ---

/// Today's date as `(year, month)`, via Howard Hinnant's civil-from-days.
fn today() -> (i64, u32) {
    let days = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64
        / 86_400;
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    (y, m as u32)
}

fn default_year() -> u32 {
    let (year, month) = today();
    if month == 12 {
        year as u32
    } else {
        (year - 1) as u32
    }
}

// --- shared helpers ---

fn parse_day(day: &str) -> u32 {
    day.parse()
        .ok()
        .filter(|d| (1..=25).contains(d))
        .unwrap_or_else(|| error(&format!("day must be between 1 and 25, got `{day}`")))
}

fn project_root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn input_dir(year: u32, day: u32) -> PathBuf {
    project_root()
        .join("inputs")
        .join(year.to_string())
        .join(format!("day_{day:02}"))
}

fn solution_file(year: u32, day: u32) -> PathBuf {
    project_root()
        .join("src/solutions")
        .join(format!("y{year}"))
        .join(format!("day_{day:02}.rs"))
}

fn write_file(path: &Path, contents: impl AsRef<[u8]>) {
    fs::write(path, contents).unwrap_or_else(|e| panic!("failed to write {}: {e}", path.display()));
}

fn fmt() {
    let _ = std::process::Command::new("cargo").args(["fmt"]).output();
}

// --- start ---

fn next_unscaffolded_day(year: u32) -> Option<u32> {
    (1..=25).find(|day| !input_dir(year, *day).exists() && !solution_file(year, *day).exists())
}

fn start(year: u32, day: u32) {
    if !(1..=25).contains(&day) {
        error(&format!("day must be between 1 and 25, got `{day}`"));
    }

    let dir = input_dir(year, day);
    let solution_path = solution_file(year, day);
    if dir.exists() || solution_path.exists() {
        error(&format!(
            "{} day {day:02} is already scaffolded",
            if dir.exists() {
                "inputs for"
            } else {
                "code for"
            }
        ));
    }

    fs::create_dir_all(&dir).expect("failed to create input directory");

    write_file(&dir.join("input.txt"), "");
    write_file(&dir.join("input.test.txt"), "");
    write_file(
        &dir.join("README.md"),
        format!(
            "# {year} · Day {day:02}\n\n- puzzle: https://adventofcode.com/{year}/day/{day}\n\n## Notes\n"
        ),
    );

    let module = format!("y{year}");
    let module_name = format!("day_{day:02}");

    fs::create_dir_all(solution_path.parent().unwrap())
        .expect("failed to create solutions directory");
    write_file(&solution_path, day_template(year, day));

    let year_mod_path = project_root()
        .join("src/solutions")
        .join(format!("{module}.rs"));
    if !year_mod_path.exists() {
        write_file(
            &year_mod_path,
            format!("// === DAYS ===\npub mod {module_name};\n// === END DAYS ===\n"),
        );
        insert_after_marker(
            &project_root().join("src/solutions.rs"),
            "// === YEARS ===",
            &format!("mod {module};"),
        );
    } else {
        insert_after_marker(
            &year_mod_path,
            "// === DAYS ===",
            &format!("pub mod {module_name};"),
        );
    }

    insert_after_marker(
        &project_root().join("src/solutions.rs"),
        "// === REGISTRY ===",
        &format!("Box::new({module}::{module_name}::Solution),"),
    );

    fmt();

    println!("created inputs/{year}/day_{day:02}/ (input.txt, input.test.txt, README.md)");
    println!("created src/solutions/{module}/{module_name}.rs and registered it");
    println!(
        "\nnext: paste your puzzle input into inputs/{year}/day_{day:02}/input.txt, then run:"
    );
    println!("  cargo run -- run {day} -t   # against the test input");
    println!("  cargo run -- run {day}      # against your real input");
}

fn insert_after_marker(path: &Path, marker: &str, line: &str) {
    let content = fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("failed to read {}: {e}", path.display()));
    if content.lines().any(|l| l.trim() == line) {
        return;
    }
    let mut out = Vec::new();
    let mut inserted = false;
    for l in content.lines() {
        out.push(l.to_string());
        if !inserted && l.trim() == marker {
            out.push(line.to_string());
            inserted = true;
        }
    }
    assert!(
        inserted,
        "marker `{marker}` missing from {}",
        path.display()
    );
    write_file(path, out.join("\n") + "\n");
}

fn day_template(year: u32, day: u32) -> String {
    format!(
        r#"pub struct Solution;

impl Solution {{
    pub const YEAR: u32 = {year};
    pub const DAY: u32 = {day};
}}

impl crate::Solution for Solution {{
    fn year(&self) -> u32 {{
        Self::YEAR
    }}

    fn day(&self) -> u32 {{
        Self::DAY
    }}

    #[allow(unused_variables)]
    fn part_1(&self, input: &str) -> String {{
        todo!("part 1");
    }}

    #[allow(unused_variables)]
    fn part_2(&self, input: &str) -> String {{
        todo!("part 2");
    }}

    fn expected(&self) -> (Option<&'static str>, Option<&'static str>) {{
        // Lock in your answers once a part is solved, e.g.
        // (Some("1234"), Some("5678")). The runner then fails if a later
        // edit changes the result.
        (None, None)
    }}
}}
"#
    )
}

// --- run ---

fn find(solutions: &[Box<dyn Solution>], year: u32, day: u32) -> &dyn Solution {
    solutions
        .iter()
        .find(|s| s.year() == year && s.day() == day)
        .map(|b| b.as_ref())
        .unwrap_or_else(|| {
            error(&format!(
                "no solution registered for {year} day {day:02} — run `cargo run -- start {day} --year {year}` first"
            ))
        })
}

fn latest_scaffolded_day(year: u32) -> u32 {
    (1..=25)
        .filter(|day| solution_file(year, *day).exists())
        .max()
        .unwrap_or_else(|| {
            error(&format!(
                "no scaffolded days for {year} yet — run `cargo run -- start` first"
            ))
        })
}

fn run_one(solutions: &[Box<dyn Solution>], day: u32, year: u32, test: bool, time: bool) {
    let solution = find(solutions, year, day);
    let file = if test { "input.test.txt" } else { "input.txt" };
    let path = input_dir(year, day).join(file);
    let input = fs::read_to_string(&path).unwrap_or_else(|e| {
        error(&format!(
            "could not read {}: {e}\n(is your puzzle input in place? see `aoc start`)",
            path.display()
        ))
    });
    run_solution(solution, &input, test, time);
}

fn run_all(solutions: &[Box<dyn Solution>], year: Option<u32>, test: bool, time: bool) {
    for solution in solutions {
        if let Some(y) = year
            && solution.year() != y
        {
            continue;
        }
        let path = input_dir(solution.year(), solution.day()).join(if test {
            "input.test.txt"
        } else {
            "input.txt"
        });
        let Ok(input) = fs::read_to_string(&path) else {
            println!("── {} ── missing {}", solution.id(), path.display());
            continue;
        };
        run_solution(solution.as_ref(), &input, test, time);
        println!();
    }
}

fn run_solution(solution: &dyn Solution, input: &str, test: bool, time: bool) {
    println!("── {} ──", solution.id());
    let input = input.trim_end();

    let (p1, t1) = timed(|| catch_panic(|| solution.part_1(input)));
    let (p2, t2) = timed(|| catch_panic(|| solution.part_2(input)));
    let display = |r: Result<String, String>| match r {
        Ok(s) => s,
        Err(e) => format!("PANIC: {e}"),
    };
    let (a1, a2) = (display(p1), display(p2));

    println!("Part 1: {a1}");
    println!("Part 2: {a2}");

    if time {
        println!(
            "Time: part 1 {}, part 2 {} (total {})",
            fmt_duration(t1),
            fmt_duration(t2),
            fmt_duration(t1 + t2)
        );
    }

    if test {
        return;
    }

    let (e1, e2) = solution.expected();
    let mut ok = true;
    if let Some(expected) = e1
        && a1 != expected
    {
        println!("Part 1 FAILED: expected {expected}, got {a1}");
        ok = false;
    }
    if let Some(expected) = e2
        && a2 != expected
    {
        println!("Part 2 FAILED: expected {expected}, got {a2}");
        ok = false;
    }
    if !ok {
        exit(1);
    }
}

fn catch_panic<F: FnOnce() -> String>(f: F) -> Result<String, String> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).map_err(|payload| {
        if let Some(s) = payload.downcast_ref::<String>() {
            s.clone()
        } else if let Some(s) = payload.downcast_ref::<&str>() {
            (*s).to_string()
        } else {
            "unknown panic".to_string()
        }
    })
}

fn timed<F: FnOnce() -> T, T>(f: F) -> (T, Duration) {
    let start = Instant::now();
    (f(), start.elapsed())
}

fn fmt_duration(d: Duration) -> String {
    if d.as_secs() >= 1 {
        format!("{:.2}s", d.as_secs_f64())
    } else if d.as_micros() >= 1000 {
        format!("{:.1}ms", d.as_micros() as f64 / 1000.0)
    } else {
        format!("{}µs", d.as_micros())
    }
}
