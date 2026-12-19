"""Report per-part Rust timings in milliseconds for release binaries."""

import os
from pathlib import Path
import subprocess


def measure(day):
    exe = Path("target/release") / (day + (".exe" if os.name == "nt" else ""))
    result = subprocess.run(
        [exe, "input", "--bench"], stdout=subprocess.DEVNULL, stderr=subprocess.PIPE
    )
    # Solutions may print diagnostics before the timing record.
    lines = result.stderr.splitlines()
    if result.returncode or not lines or not lines[-1].startswith(b"BENCH "):
        return None, None
    _, first, second = lines[-1].split()
    return tuple(int(t) if t.isdigit() else None for t in (first, second))


def ms(ns):
    return "FAILED" if ns is None else f"{ns / 1_000_000:.3f}"


def row(day, first, second):
    total = "-" if None in (first, second) else ms(first + second)
    print(f"{day:<5} {ms(first):>10} {ms(second):>10} {total:>10}")


print(f"{'day':<5} {'part 1':>10} {'part 2':>10} {'total':>10}")
total1 = total2 = 0
for src in sorted(Path("src/bin").glob("*.rs")):
    day = src.stem
    if not Path(f"data/inputs/{day}.txt").is_file():
        continue
    first, second = measure(day)
    row(day, first, second)
    if None not in (first, second):
        total1 += first
        total2 += second
row("total", total1, total2)
