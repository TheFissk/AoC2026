"""Check your Rust answers against the reference solutions in solutions.py.

Usage:
    uv run reference/check.py 1     (or: just check 1)

Runs the reference solution for that day on YOUR input (data/inputs/NN.txt),
runs your Rust binary on the same input, and compares the two.
"""

import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from solutions import solve  # noqa: E402

ROOT = Path(__file__).parent.parent
LAST_DAY = 12


def reference_answers(day: int) -> dict[int, object]:
    text = (ROOT / "data" / "inputs" / f"{day:02d}.txt").read_text()
    return {part: solve(day, part, text) for part in (1, 2)}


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
    if len(sys.argv) != 2 or not sys.argv[1].isdigit() or not 1 <= int(sys.argv[1]) <= LAST_DAY:
        sys.exit(f"usage: check.py DAY   (1-{LAST_DAY})")
    day = int(sys.argv[1])
    if not (ROOT / "data" / "inputs" / f"{day:02d}.txt").exists():
        sys.exit(f"No input for day {day}; run `just fetch {day}` first.")

    expected = reference_answers(day)
    mine = rust_answers(day)

    for part in (1, 2):
        want = str(expected.get(part, "?"))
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
