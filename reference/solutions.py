"""Reference solutions for Advent of Code 2026.

Each function takes the puzzle input text and returns the answer.
Days without a reference solution return 0.
"""

from collections import deque
from itertools import product
from math import isqrt


def _parse_graph(text: str) -> dict[int, set[int]]:
    adj: dict[int, set[int]] = {}
    for line in text.strip().splitlines():
        head, _, rest = line.partition("-")
        a = int(head)
        adj.setdefault(a, set())
        for b in map(int, filter(None, rest.split(","))):
            adj[a].add(b)
            adj.setdefault(b, set()).add(a)
    return adj


def _bfs(adj: dict[int, set[int]], start: int) -> dict[int, int]:
    dist = {start: 0}
    queue = deque([start])
    while queue:
        v = queue.popleft()
        for w in adj[v]:
            if w not in dist:
                dist[w] = dist[v] + 1
                queue.append(w)
    return dist


def _layout(adj: dict[int, set[int]]) -> tuple[int, dict[int, tuple[int, int]]]:
    """Place every light on an n x n grid (one of the 8 orientations)."""
    n = isqrt(len(adj))
    assert n * n == len(adj), "lights do not form a square grid"
    corners = [v for v, ns in adj.items() if len(ns) == 2]
    a = corners[0]
    da = _bfs(adj, a)
    b = next(c for c in corners if da[c] == n - 1)
    db = _bfs(adj, b)
    # a is at (0, 0), b at (n-1, 0): da = x + y, db = (n-1-x) + y
    pos = {}
    for v in adj:
        x2 = da[v] - db[v] + (n - 1)
        y2 = da[v] + db[v] - (n - 1)
        pos[v] = (x2 // 2, y2 // 2)
    return n, pos


# Anchor coordinates from the part 2 puzzle text (specific to this account).
DAY6_ANCHORS = {1: (47, 30), 2: (29, 59), 3: (56, 35)}
DAY6_TARGET = 2026


def _day6_part2(adj, anchors, target) -> str:
    _, pos = _layout(adj)
    # The 8 rotations/flips as integer 2x2 matrices.
    for swap, sx, sy in product((False, True), (1, -1), (1, -1)):
        def orient(p, swap=swap, sx=sx, sy=sy):
            x, y = (p[1], p[0]) if swap else p
            return (sx * x, sy * y)

        ox, oy = orient(pos[1])
        tx, ty = anchors[1][0] - ox, anchors[1][1] - oy
        if all(
            (orient(pos[i])[0] + tx, orient(pos[i])[1] + ty) == anchors[i]
            for i in anchors
        ):
            x, y = orient(pos[target])
            return f"{x + tx},{y + ty}"
    raise ValueError("no orientation matches the anchors")


def solve_day6(part: int, text: str, anchors=DAY6_ANCHORS, target=DAY6_TARGET):
    adj = _parse_graph(text)
    if part == 1:
        n, pos = _layout(adj)
        mid = ((n - 1) // 2, (n - 1) // 2)
        return next(v for v, p in pos.items() if p == mid)
    return _day6_part2(adj, anchors, target)


SOLVERS = {6: solve_day6}


def solve(day: int, part: int, text: str) -> object:
    solver = SOLVERS.get(day)
    return solver(part, text) if solver else 0
