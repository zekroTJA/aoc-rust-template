# Advent of Code Rust Template

You can use this template repository to set up a workspace to solve Advent of Code challenges using Rust with a lot of handy tooling.

## Usage

All tooling is implemented in Rust in the `x` crate and is available via the cargo alias `x`. No additional tools need to be installed.

Use `cargo x --help` to see which commands are available.

```
Advent of Code workspace tooling

Usage: x [COMMAND]

Commands:
  init            Initialize your workspace (creates the .env file)
  new             Create a new day project and download its input
  commit          Check and commit (and push) the latest day solution
  test            Run all unit tests
  run             Run a solution with user input (also runs test input if present) [alias: r]
  runtest         Run a solution with test input only [alias: rt]
  releaserun      Run a solution in release mode [alias: rr]
  releaseruntest  Run a solution in release mode with test input only [alias: rrt]
  help            Print this message or the help of the given subcommand(s)

Options:
  -h, --help  Print help
```

### Setup

To setup your workspace, first use `cargo x init`. After that, a `.env` file is created with a variable `SESSION_TOKEN`. Now, log in to [adventofcode.com](https://adventofcode.com), open your browser's developer tools and copy the `session` cookie value to the variable.

### Workflow

Each day, you can now run `cargo x new` to create a new directory for the next day. This directory contains your user input (`input.txt`) as well as a file `test_input.txt`, which you can use to run your code on the test input declared in the challenge. Simply swap the input reading macro with the onw for the testing input.

```diff
  fn main() {
-     let input: String = lib::read_input!();
+     let input: String = lib::read_test_input!();
  }
```

When you have developed your solution, you can run the current day with `cargo x run` (or just `cargo x`). Alternatively, you can also select the day to be run with `cargo x run 12`. Use `cargo x rt` to only run the test input, and `cargo x rr` / `cargo x rrt` to do the same in release mode.

The year used to download inputs defaults to the current year. You can override it with `cargo x new --year 2024` or by setting `AOC_YEAR` in your `.env` file. A specific day can be created with `cargo x new --day 5`.

After that, you can use `cargo x commit` to automatically commit and push your solution. This also checks that all tests pass and that the code compiles and runs before committing.
