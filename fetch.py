"""Fetch Advent of Code 2026 input for the Rust project.

Usage:
    uv run fetch.py          # today's puzzle (during December)
    uv run fetch.py 5        # day 5

Creates:
    data/inputs/05.txt     your puzzle input (gitignored)
    data/tests/05.txt      empty file to paste the example into (never overwritten)
    src/bin/05.rs          copied from template.rs, if that file exists (never overwritten)
    data/prose/05.html     the puzzle page, for `just prose 5` (gitignored; downloaded only if missing)

Auth: aocd reads your session cookie from the AOC_SESSION env var or
~/.config/aocd/token. aocd also caches inputs locally, so re-running
this does not re-download.
"""

import argparse
import datetime as dt
import sys
from pathlib import Path

from aocd.models import Puzzle

from prose import download, prose_path

YEAR = 2026
LAST_DAY = 12  # assumed 12 puzzles, as in 2025; update once announced
ROOT = Path(__file__).parent


def default_day() -> int:
    # Puzzles unlock at midnight US Eastern (UTC-5).
    now = dt.datetime.now(dt.timezone(dt.timedelta(hours=-5)))
    if now.year == YEAR and now.month == 12 and now.day <= LAST_DAY:
        return now.day
    sys.exit("Not currently an AoC 2026 puzzle day; pass a day number.")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("day", type=int, nargs="?", help=f"1-{LAST_DAY}")
    day = parser.parse_args().day or default_day()
    if not 1 <= day <= LAST_DAY:
        sys.exit(f"Day must be between 1 and {LAST_DAY}.")

    nn = f"{day:02d}"
    puzzle = Puzzle(year=YEAR, day=day)
    created = []

    input_path = ROOT / "data" / "inputs" / f"{nn}.txt"
    input_path.parent.mkdir(parents=True, exist_ok=True)
    input_path.write_text(puzzle.input_data + "\n")
    created.append(input_path)

    test_path = ROOT / "data" / "tests" / f"{nn}.txt"
    test_path.parent.mkdir(parents=True, exist_ok=True)
    if not test_path.exists():
        test_path.touch()
        created.append(test_path)

    template = ROOT / "template.rs"
    bin_path = ROOT / "src" / "bin" / f"{nn}.rs"
    if template.exists() and not bin_path.exists():
        bin_path.parent.mkdir(parents=True, exist_ok=True)
        bin_path.write_text(template.read_text().replace("{{DAY}}", nn))
        created.append(bin_path)

    if not prose_path(day).exists():
        created.append(download(day))

    print(f"Day {day}: {puzzle.title}")
    for path in created:
        print(f"  {path.relative_to(ROOT)}")
    print(f"  {puzzle.url}")


if __name__ == "__main__":
    main()
