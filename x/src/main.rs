use anyhow::{Context, Result, bail, ensure};
use chrono::Datelike;
use clap::{Args, Parser, Subcommand};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use yansi::{Color, Condition, Paint, Style};

const GREY: Color = Color::Fixed(241);
const PINK: Color = Color::Fixed(198);

const MAIN_TEMPLATE: &str = r#"use lib::*;

fn main() {
    let input: String = lib::read_input!();
}

#[cfg(test)]
mod test {
    use super::*;
}
"#;

#[derive(Parser)]
#[command(about = "Advent of Code workspace tooling", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Option<Cmd>,
}

#[derive(Subcommand)]
enum Cmd {
    /// Initialize your workspace (creates the .env file).
    Init,

    /// Create a new day project and download its input.
    New {
        /// Day to create. Defaults to the day after the latest existing one.
        #[arg(short, long)]
        day: Option<u32>,
        /// Puzzle year. Defaults to AOC_YEAR (env or .env) or the current year.
        #[arg(short, long)]
        year: Option<i32>,
    },

    /// Check and commit (and push) the latest day solution.
    Commit {
        /// Do not push after committing.
        #[arg(long)]
        no_push: bool,
    },

    /// Run all unit tests.
    Test {
        /// Additional arguments passed to `cargo test`.
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },

    /// Run a solution with user input (also runs test input if present).
    #[command(visible_alias = "r")]
    Run(RunArgs),

    /// Run a solution with test input only.
    #[command(visible_alias = "rt")]
    Runtest(DayArg),

    /// Run a solution in release mode.
    #[command(visible_alias = "rr")]
    Releaserun(DayArg),

    /// Run a solution in release mode with test input only.
    #[command(visible_alias = "rrt")]
    Releaseruntest(DayArg),
}

#[derive(Args, Default)]
struct DayArg {
    /// Day to run. Defaults to the latest day.
    day: Option<u32>,
}

#[derive(Args, Default)]
struct RunArgs {
    #[command(flatten)]
    day: DayArg,
    /// Only run with the test input.
    #[arg(short, long)]
    test: bool,
    /// Build and run in release mode.
    #[arg(short, long)]
    release: bool,
}

fn main() {
    yansi::whenever(Condition(|| Condition::clicolor() && Condition::no_color()));

    if let Err(err) = run() {
        eprintln!(
            "{} {err:#}",
            "error:".fg(PINK).bold().whenever(Condition::STDERR_IS_TTY)
        );
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let cli = Cli::parse();
    let root = workspace_root();
    std::env::set_current_dir(&root)
        .with_context(|| format!("failed to enter workspace root {}", root.display()))?;

    match cli.command.unwrap_or(Cmd::Run(RunArgs::default())) {
        Cmd::Init => cmd_init(),
        Cmd::New { day, year } => cmd_new_day(day, year),
        Cmd::Commit { no_push } => cmd_commit(no_push),
        Cmd::Test { args } => cmd_test(args),
        Cmd::Run(args) => cmd_run_day(args),
        Cmd::Runtest(day) => cmd_run_day(RunArgs {
            day,
            test: true,
            release: false,
        }),
        Cmd::Releaserun(day) => cmd_run_day(RunArgs {
            day,
            test: false,
            release: true,
        }),
        Cmd::Releaseruntest(day) => cmd_run_day(RunArgs {
            day,
            test: true,
            release: true,
        }),
    }
}

fn cmd_init() -> Result<()> {
    ensure!(
        !Path::new(".env").exists(),
        "Workspace has already been initialized."
    );
    fs::write(".env", "SESSION_TOKEN=\"\"\n")?;
    println!("Created .env - put your adventofcode.com session cookie into SESSION_TOKEN.");
    Ok(())
}

fn cmd_new_day(day: Option<u32>, year: Option<i32>) -> Result<()> {
    load_env()?;
    let token = env_var("SESSION_TOKEN").context(
        "SESSION_TOKEN is not set (in the environment or .env file)! Run `cargo x init` first.",
    )?;

    let year = match year {
        Some(y) => y,
        None => match env_var("AOC_YEAR") {
            Some(y) => y.parse().context("invalid AOC_YEAR")?,
            None => chrono::Local::now().year(),
        },
    };

    let day = match day {
        Some(d) => d,
        None => latest_day()?.map_or(1, |d| d + 1),
    };
    ensure!((1..=25).contains(&day), "invalid day {day}");

    let name = day_name(day);
    ensure!(!Path::new(&name).exists(), "{name} already exists!");

    let input = fetch_input(year, day, &token)?;

    add_workspace_member(&name)?;
    cargo(["new", "--bin", "--vcs=none", &name])?;
    cargo(["add", "-p", &name, "lib", "--path=lib"])?;

    let dir = PathBuf::from(&name);

    fs::write(dir.join("input.txt"), input)?;
    println!("Downloaded input for {year} day {day}.");

    fs::write(dir.join("src/main.rs"), MAIN_TEMPLATE)?;
    fs::write(dir.join("challenge.txt"), "")?;
    fs::write(dir.join("test_input.txt"), "")?;

    println!("Created {name}.");
    Ok(())
}

fn cmd_commit(no_push: bool) -> Result<()> {
    let day = latest_day()?.context("no day project found")?;
    let name = day_name(day);
    let dir = PathBuf::from(&name);

    let main_rs = fs::read_to_string(dir.join("src/main.rs")).context("failed to read main.rs")?;
    let todos: Vec<_> = main_rs
        .lines()
        .enumerate()
        .filter(|(_, l)| l.contains("TODO:"))
        .collect();
    if !todos.is_empty() {
        for (i, l) in &todos {
            println!(
                "{}:{}: {}",
                dir.join("src/main.rs").display(),
                i + 1,
                l.trim()
            );
        }
        bail!("main.rs still contains TODOs!");
    }

    let challenge = fs::metadata(dir.join("challenge.txt"))
        .map(|m| m.len())
        .unwrap_or(0);
    ensure!(challenge > 0, "challenge.txt is empty!");

    cargo(["build", "--release", "-p", &name]).context("Build fails!")?;
    cmd(binary_path(&name, true), Vec::<String>::new()).context("Run fails!")?;
    cargo(["test", "-p", &name]).context("Unit Tests fail!")?;

    let test_input = dir.join("test_input.txt");
    if test_input.exists() {
        fs::remove_file(&test_input)?;
    }

    cmd("git", ["add", "."])?;
    cmd("git", ["commit", "-m", &format!("add day {day} solution")])?;
    if !no_push {
        cmd("git", ["push"])?;
    }
    Ok(())
}

fn cmd_test(args: Vec<String>) -> Result<()> {
    cargo(["test"].into_iter().map(String::from).chain(args))?;
    Ok(())
}

fn cmd_run_day(args: RunArgs) -> Result<()> {
    let day = match args.day.day {
        Some(d) => d,
        None => latest_day()?.context("no day project found - create one with `cargo x new`")?,
    };
    let name = day_name(day);
    ensure!(Path::new(&name).is_dir(), "{name} does not exist");

    let mut build = vec!["build", "-p", &name];
    if args.release {
        build.push("--release");
    }
    cargo(build)?;

    let bin = binary_path(&name, args.release);

    let has_test_input =
        fs::metadata(Path::new(&name).join("test_input.txt")).is_ok_and(|m| m.len() > 0);

    if args.test || has_test_input {
        println!(
            "\n{}",
            "----- Test Input -----"
                .fg(GREY)
                .whenever(Condition::STDOUT_IS_TTY)
        );
        cmd(&bin, ["--test"])?;
    }

    if !args.test {
        println!(
            "\n{}",
            "----- Real Input -----"
                .fg(GREY)
                .whenever(Condition::STDOUT_IS_TTY)
        );

        let style = Style::new().fg(PINK);
        let enabled = yansi::is_enabled() && Condition::stdout_is_tty();
        if enabled {
            print!("{}", style.prefix());
            std::io::stdout().flush()?;
        }
        let res = cmd(&bin, Vec::<String>::new());
        if enabled {
            print!("{}", style.suffix());
            std::io::stdout().flush()?;
        }
        res?;
    }
    Ok(())
}

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask has a parent directory")
        .to_path_buf()
}

fn day_name(day: u32) -> String {
    format!("day-{day:02}")
}

fn binary_path(name: &str, release: bool) -> PathBuf {
    let target = std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("target"));
    let mut path = target
        .join(if release { "release" } else { "debug" })
        .join(name);
    path.set_extension(std::env::consts::EXE_EXTENSION);
    path
}

fn latest_day() -> Result<Option<u32>> {
    let mut max = None;
    for entry in fs::read_dir(".")? {
        let entry = entry?;
        if !entry.file_type()?.is_dir() {
            continue;
        }
        let Some(day) = entry
            .file_name()
            .to_str()
            .and_then(|n| n.strip_prefix("day-"))
            .and_then(|d| d.parse::<u32>().ok())
        else {
            continue;
        };
        max = max.max(Some(day));
    }
    Ok(max)
}

fn add_workspace_member(name: &str) -> Result<()> {
    let raw = fs::read_to_string("Cargo.toml")?;
    let mut doc: toml_edit::DocumentMut = raw.parse().context("failed to parse Cargo.toml")?;
    let members = doc["workspace"]["members"]
        .as_array_mut()
        .context("workspace.members is not an array")?;

    if members.iter().any(|m| m.as_str() == Some(name)) {
        return Ok(());
    }
    members.push(name);

    let mut names: Vec<String> = members
        .iter()
        .filter_map(|m| m.as_str().map(String::from))
        .collect();
    names.sort_by_key(|n| (n.starts_with("day-"), n.clone()));
    members.clear();
    for n in names {
        members.push_formatted(toml_edit::Value::from(n).decorated("\n    ", ""));
    }
    members.set_trailing("\n");
    members.set_trailing_comma(true);

    fs::write("Cargo.toml", doc.to_string())?;
    Ok(())
}

fn fetch_input(year: i32, day: u32, token: &str) -> Result<String> {
    let url = format!("https://adventofcode.com/{year}/day/{day}/input");
    let body = ureq::get(&url)
        .header("Cookie", &format!("session={token}"))
        .header("User-Agent", "aoc-rust-template xtask")
        .call()
        .with_context(|| format!("GET {url}"))?
        .body_mut()
        .read_to_string()?;
    Ok(body)
}

/// Loads `.env` into the process environment. Variables which are already set
/// in the environment take precedence over the ones in the file.
fn load_env() -> Result<()> {
    match dotenv::dotenv() {
        Ok(_) => Ok(()),
        Err(dotenv::Error::Io(err)) if err.kind() == std::io::ErrorKind::NotFound => {
            ensure!(
                env_var("SESSION_TOKEN").is_some(),
                "No .env file found! Run `cargo x init` first."
            );
            Ok(())
        }
        Err(err) => Err(err).context("failed to load .env"),
    }
}

fn env_var(key: &str) -> Option<String> {
    std::env::var(key).ok().filter(|v| !v.is_empty())
}

fn cargo<I, S>(args: I) -> Result<()>
where
    I: IntoIterator<Item = S>,
    S: AsRef<std::ffi::OsStr>,
{
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    cmd(cargo, args)
}

fn cmd<P, I, S>(program: P, args: I) -> Result<()>
where
    P: AsRef<std::ffi::OsStr>,
    I: IntoIterator<Item = S>,
    S: AsRef<std::ffi::OsStr>,
{
    let program = program.as_ref();
    let status = Command::new(program)
        .args(args)
        .status()
        .with_context(|| format!("failed to execute {}", program.to_string_lossy()))?;
    ensure!(
        status.success(),
        "{} exited with {status}",
        program.to_string_lossy()
    );
    Ok(())
}
