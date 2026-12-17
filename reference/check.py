"""Check your Rust answers against Peter Norvig's 2026 Python solutions.

Usage:
    uv run --group reference reference/check.py 1     (or: just check 1)

Runs Norvig's solution for that day on YOUR input (data/inputs/NN.txt),
runs your Rust binary on the same input, and compares the two.
The reference code lives in Advent_2026.py / AdventUtils.py (unmodified
code cells from github.com/norvig/pytudes); this script just runs the
cells for one day, skipping the ones that only explore or print things.
"""

import os
import re
import subprocess
import sys
from pathlib import Path

os.environ.setdefault("MPLBACKEND", "Agg")  # plots render off-screen, never open windows

HERE = Path(__file__).parent
ROOT = HERE.parent

# Notebook cell numbers belonging to each day (see "# ---- cell N" markers).
DAY_CELLS = {
    1: range(4, 11),
    2: range(12, 19),
    3: range(20, 27),
    4: range(28, 35),
    5: range(36, 47),
    6: range(48, 59),
    7: range(60, 80),
    8: range(81, 87),
    9: range(88, 104),
    10: range(105, 112),
    11: range(113, 122),
    12: range(123, 131),
}
# Cells that only explore or print, or assert facts about Norvig's own input.
SKIP_CELLS = {10, 39, 66, 68, 70, 72, 74, 79, 95, 103}


def day8_input(ns: dict) -> None:
    """Day 8's notebook types Norvig's input into cell 81 (`seed, start, length`)
    instead of reading a file. Replace it with the values from your input."""
    text = ns["get_text"](8)
    words = re.findall(r"\b[a-z]+\b", text)
    numbers = [int(n) for n in re.findall(r"\d+", text)]
    if len(words) != 1 or len(numbers) != 2:
        sys.exit("Day 8 input should hold one lowercase seed word and two numbers "
                 f"(start, length); found words {words} and numbers {numbers}.")
    ns["seed"], (ns["start"], ns["length"]) = words[0], numbers
    ns["data8"] = (ns["seed"], ns["start"], ns["length"])


# Run after the given cell, to swap Norvig's typed-in input for yours.
AFTER_CELL = {81: day8_input}


def cells(path: Path) -> dict[int, str]:
    parts = re.split(r"^# ---- cell (\d+)\n", path.read_text(), flags=re.M)
    return {int(n): code for n, code in zip(parts[1::2], parts[2::2])}


def reference_answers(day: int) -> dict[int, object]:
    ns: dict = {}
    for code in cells(HERE / "AdventUtils.py").values():
        exec(code, ns)

    # Read your input instead of Norvig's, and don't print input previews.
    ns["get_text"] = lambda d: d if isinstance(d, str) else (
        ROOT / "data" / "inputs" / f"{d:02d}.txt").read_text()
    original_parse = ns["parse"]
    ns["parse"] = lambda *a, **kw: original_parse(*a, **{**kw, "show": 0})

    # Record what the code computes instead of comparing to Norvig's answers.
    results: dict[int, object] = {}
    ns["answer"] = lambda puzzle, solution, code: results.__setitem__(
        round(puzzle * 10) % 10, code())

    solution_cells = cells(HERE / "Advent_2026.py")
    for n in DAY_CELLS[day]:
        if n in solution_cells and n not in SKIP_CELLS:
            exec(solution_cells[n], ns)
            if n in AFTER_CELL:
                AFTER_CELL[n](ns)
    return results


def as_text(value: object) -> str:
    """Format an answer the way the Rust binaries print it: points as `x,y`."""
    if isinstance(value, tuple):
        return ",".join(str(v) for v in value)
    return str(value)


def rust_answers(day: int) -> dict[int, str]:
    """Run each part with `--part N --raw`, which prints just the answer."""
    found: dict[int, str] = {}
    for part in (1, 2):
        proc = subprocess.run(
            ["cargo", "run", "--release", "--quiet", "--bin", f"{day:02d}", "--",
             "input", "--part", str(part), "--raw"],
            cwd=ROOT, capture_output=True, text=True,
        )
        lines = proc.stdout.strip().splitlines()
        if proc.returncode == 0 and lines:
            found[part] = lines[-1].strip()  # last line, in case of debug prints
        else:
            err = proc.stderr.strip().splitlines()
            print(f"Your day {day} part {part} didn't run: {err[-1] if err else 'failed'}")
    return found


def main() -> None:
    if len(sys.argv) != 2 or not sys.argv[1].isdigit() or int(sys.argv[1]) not in DAY_CELLS:
        sys.exit("usage: check.py DAY   (1-12)")
    day = int(sys.argv[1])
    if not (ROOT / "data" / "inputs" / f"{day:02d}.txt").exists():
        sys.exit(f"No input for day {day}; run `just fetch {day}` first.")

    expected = reference_answers(day)
    mine = rust_answers(day)

    for part in (1, 2):
        want = as_text(expected[part]) if part in expected else "?"
        got = mine.get(part)
        if got is None:
            status = "-  (no output)"
        elif got == want:
            status = "✓  correct"
        else:
            status = "✗  wrong"
        print(f"Part {part}: {status:<16} yours: {got or '-':<18} reference: {want}")


if __name__ == "__main__":
    main()
