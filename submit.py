"""Submit a day's answer to Advent of Code 2026.

Usage:
    uv run submit.py 5          # the next unsolved part of day 5
    uv run submit.py 5 2        # part 2 of day 5

Steps:
    1. Runs that part's example test (cargo test --bin NN partN_example).
    2. Runs the binary on your real input with `--part N --raw`, which
       prints only the answer.
    3. Refuses to submit the template's placeholder answer `0`.
    4. Submits with aocd, with no confirmation prompt.

aocd prints AoC's response. It also remembers your past submissions, so it
won't resend an answer already marked wrong, and it won't resubmit a part
that's already solved.
"""

import argparse
import subprocess
import sys
from pathlib import Path

from aocd import submit
from aocd.models import Puzzle

YEAR = 2026
ROOT = Path(__file__).parent


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("day", type=int)
    parser.add_argument("part", type=int, nargs="?", choices=(1, 2),
                        help="default: the first part not yet solved")
    args = parser.parse_args()
    day, part = args.day, args.part
    nn = f"{day:02d}"

    if part is None:
        puzzle = Puzzle(year=YEAR, day=day)
        if not puzzle.answered_a:
            part = 1
        elif not puzzle.answered_b:
            part = 2
        else:
            sys.exit(f"Day {day} is already fully solved.")

    test = subprocess.run(
        ["cargo", "test", "--quiet", "--bin", nn, f"part{part}_example"], cwd=ROOT,
    )
    if test.returncode != 0:
        sys.exit(f"Part {part} example test failed; not submitting.")

    run = subprocess.run(
        ["cargo", "run", "--release", "--quiet", "--bin", nn, "--",
         "input", "--part", str(part), "--raw"],
        cwd=ROOT, stdout=subprocess.PIPE, text=True,
    )
    if run.returncode != 0:
        sys.exit(f"Day {day} exited with code {run.returncode}; not submitting.")

    lines = run.stdout.strip().splitlines()
    if len(lines) != 1 or not lines[0].strip():
        sys.exit(f"Expected exactly one line of output, got:\n{run.stdout}")
    answer = lines[0].strip()
    if answer == "0":
        sys.exit(f"Part {part} answer is 0 (the template placeholder); not submitting.")

    print(f"Day {day} part {part}: {answer}")
    submit(answer, part="ab"[part - 1], day=day, year=YEAR, reopen=False)


if __name__ == "__main__":
    main()
