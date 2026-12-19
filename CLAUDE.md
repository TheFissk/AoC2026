# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

Advent of Code 2026 solutions in Rust (edition 2024, no dependencies). Python (via `uv`) is used only for tooling: fetching inputs and checking answers against a reference.

The intent is for the user to learn Rust. Agents are welcome to answer specific questions and to provide guidance on the language and features but should avoid providing solutions to the AoC problems themselves.

## Commands

All day numbers are plain integers (`1`, not `01`); the justfile zero-pads them.

- `just fetch N`: download day N's input (and its puzzle page to `data/prose/`, if not already saved) and scaffold its files (needs an AoC session cookie in `AOC_SESSION` or `~/.config/aocd/token`)
- `just run N`: run day N on the real input; `just run N test` runs it on the example input
- `just test N`: run day N's `#[test]` functions (equivalent to `cargo test --bin NN`; add a test name to run one test, e.g. `cargo test --bin 03 part2_example`)
- `just check N`: compare day N's Rust answers with the reference Python solutions run on your input
- `just prose N [--refresh]`: print day N's puzzle text. The page HTML is saved to `data/prose/NN.html` (gitignored) and reused; `--refresh` downloads it again
- `just submit N [PART]`: run the part's example test, run day N with `input --part P --raw`, and submit the answer with aocd immediately, with no confirmation prompt. Without PART it submits the first unsolved part. It refuses the placeholder answer `0`.

## Structure

- Each day is a standalone binary at `src/bin/NN.rs`, created by `fetch.py` from `template.rs` (with `{{DAY}}` replaced). It has `part1`/`part2` functions that take `&str` and return `i64`, a `main` that calls `run(DAY, part1, part2)` from `src/lib.rs`, and tests that run against the example input.
- `src/lib.rs` provides `read_input(day, InputKind)`, which reads `data/inputs/NN.txt` (`Input`) or `data/tests/NN.txt` (`Test`) relative to the crate root. A binary's first CLI argument (`input` or `test`) selects which one.
- `run` parses the binary's arguments: `[input|test] [--part 1|2] [--raw]`. By default it prints `Part 1: …` / `Part 2: …`; `--part N` computes only that part; `--raw` (which requires `--part`) prints just the answer. Debug output must go to stderr (`eprintln!`/`dbg!`) so stdout stays clean. Exit code 2 means a usage error.
- `data/inputs/` is gitignored (puzzle inputs must not be committed). `data/tests/NN.txt` starts empty, and you paste the puzzle's example into it. The template's tests assert `0` until the real expected example answers are filled in.
- `fetch.py` never overwrites an existing `src/bin/NN.rs` or `data/tests/NN.txt`.

## Reference checker

`reference/Advent_2026.py` and `reference/AdventUtils.py` are Peter Norvig's notebook code cells (github.com/norvig/pytudes, MIT License), extracted with `# ---- cell N` markers. Don't edit them, except for one change: cell 81 (day 8) originally hardcoded Norvig's input, and now parses `data/inputs/08.txt` like the other days. `reference/check.py` executes the cells for one day (mapping in `DAY_CELLS`, exploration-only cells in `SKIP_CELLS`), monkeypatches `get_text`/`parse`/`answer` so they read your input and record results, and formats point answers as `x,y`. The checker needs the `reference` dependency group (matplotlib, numpy, scipy), which `just check` passes. `reference/solutions.py` is the older hand-written reference and is no longer used. The checker then runs your binary once per part with `input --part N --raw` and takes the last line of stdout as the answer, so the human-readable `Part N:` format can change freely, but `--raw` must keep printing the bare answer last.
