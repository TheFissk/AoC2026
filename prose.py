"""Show an Advent of Code 2026 puzzle's text in the terminal.

Usage:
    uv run prose.py 8              # print day 8's puzzle text
    uv run prose.py 8 --refresh    # download the page again first

The puzzle page's HTML is saved to data/prose/NN.html (gitignored) and reused
on later runs, so the AoC server is only contacted when there's no saved copy
or you pass --refresh. Once you've solved part 1, the page also contains
part 2: `just submit` refreshes the saved copy when a part is accepted.
"""

import argparse
from pathlib import Path

from aocd.models import Puzzle
from bs4 import BeautifulSoup

YEAR = 2026
ROOT = Path(__file__).parent
PROSE_DIR = ROOT / "data" / "prose"


def prose_path(day: int) -> Path:
    return PROSE_DIR / f"{day:02d}.html"


def download(day: int) -> Path:
    """Fetch the puzzle page (with your login, so part 2 is included once
    unlocked) and save it. Returns the saved file's path."""
    puzzle = Puzzle(year=YEAR, day=day)
    # aocd has no public way to fetch the page; this is its internal fetch,
    # which also records your accepted answers in aocd's cache.
    puzzle._request_puzzle_page()
    path = prose_path(day)
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(puzzle._last_resp.data.decode(), encoding="utf-8")
    return path


def as_text(html: str) -> str:
    """The puzzle's description sections as plain text."""
    soup = BeautifulSoup(html, "html.parser")
    blocks = []
    for article in soup.find_all("article", class_="day-desc"):
        for el in article.find_all(recursive=False):
            if el.name == "ul":
                blocks.append("\n".join(f"  - {li.get_text()}" for li in el.find_all("li")))
            elif el.name == "pre":
                blocks.append(el.get_text().rstrip("\n"))
            else:
                blocks.append(el.get_text().strip())
    return "\n\n".join(b for b in blocks if b)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("day", type=int)
    parser.add_argument("--refresh", action="store_true",
                        help="download the page again even if a saved copy exists")
    args = parser.parse_args()

    path = prose_path(args.day)
    if args.refresh or not path.exists():
        download(args.day)
    print(as_text(path.read_text(encoding="utf-8")))


if __name__ == "__main__":
    main()
