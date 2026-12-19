# Extracted from https://github.com/norvig/pytudes/blob/ea49fef2090cb54e1856a6b10db2cce9424fecda/ipynb/Advent-2026.ipynb
# Copyright (c) Peter Norvig, MIT License. Code cells only, unmodified except cell 81,
# which parses the day 8 input file instead of hardcoding Norvig's values.

# ---- cell 1
%run AdventUtils.ipynb

current_year = 2026

# ---- cell 4
data1 = parse(day=1, parser=int)

# ---- cell 6
answer(1.1, 39288496, lambda: 
       prod(ID for ID,_ in Counter(data1).most_common(3)))

# ---- cell 8
answer(1.2, 102181716, lambda: 
       prod(ID for ID,_ in Counter(data1).most_common()[-3:]))

# ---- cell 10
counts = [c for (ID, c) in Counter(data1).most_common()]
assert counts[2] > counts[3] > counts[-4] > counts[-3]

# ---- cell 12
data2 = the(parse(2))

# ---- cell 14
def robot_walk(program, pos=0, colors="roygbv") -> int:
    """From the start `pos`, follow the `program` and return the final position."""
    for color in program:
        pos += clock_mod(colors.index(color) - pos, len(colors))
    return pos

# ---- cell 15
answer(2.1, 3384, lambda: 
       robot_walk(data2))

# ---- cell 17
answer(2.2, 5587, lambda: 
       robot_walk(sorted(data2, key="rvbgyo".index)))

# ---- cell 20
data3 = parse(3)

# ---- cell 22
def count_squares(grid: Grid) -> int:
    """The number of times that four trees occur at the corners of a grid-aligned square."""
    width, height = grid.size
    trees = set(grid.findall('#'))
    
    def is_square(x, y, d) -> bool:
        """Is (x, y) the upper left corner of a square with edge length d?"""
        return (x + d, y) in trees and (x, y + d) in trees and (x + d, y + d) in trees
        
    return quantify(is_square(x, y, d) 
                    for (x, y) in trees
                    for d in range(1, min(width - x, height - y)))

# ---- cell 23
answer(3.1, 427, lambda:
       count_squares(Grid(data3)))

# ---- cell 25
def count_rotated_squares(grid: Grid) -> int:
    """The number of times that four trees occur at the corners of a square."""
    trees = set(grid.findall('#'))
    
    def is_rotated_square(PQ: tuple[Point, Point]) -> bool:
        """Are P and Q two adjacent vertexes of the square with (-dy, +dx) rotation?"""
        (x1, y1), (x2, y2) = PQ
        dx, dy = x2 - x1, y2 - y1
        return (x2 - dy, y2 + dx) in trees and (x1 - dy, y1 + dx) in trees

    PQ_pairs = combinations(sorted(trees), 2)
    return quantify(PQ_pairs, is_rotated_square) // 2

# ---- cell 26
answer(3.2, 2675, lambda:
       count_rotated_squares(Grid(data3)))

# ---- cell 28
data4 = parse(4)

# ---- cell 30
def shortest_instructions(line: str) -> str:
    """Consider increasing lengths, starting from 1, 
    returning the shortest possible valid sequence of instructions."""
    return first_true(valid_instructions(line, length) for length in count_from(1))

def valid_instructions(line: str, length: int) -> str | None:
    """An instruction sequence of given `length` that produces `line`; or `None` if not possible.
    instructions[i] prints the characters at line[i::length], so they can't contain two different 
    colors (ignoring '?'). If they do, we can exit early with result None."""
    instructions = ''
    for i in range(length):
        colors = set(line[i::length]) - {'?'} # All the colors at position i mod length
        if len(colors) > 1:
            return None
        instructions += first(colors, default='r')    # Arbitrarily pick 'r' to replace '?'s
    return instructions

# ---- cell 31
answer(4.1, 7835, lambda:
       sum(len(shortest_instructions(line)) for line in data4))

# ---- cell 33
answer(4.2, 1832, lambda:
       len(shortest_instructions(cat(data4))))

# ---- cell 36
data5 = the(parse(5, lambda keypad: re.findall(r'\[(.*?)\]', keypad)))

# ---- cell 38
def convert_button(b: str) -> str:
    """Convert the text of a button into code representing a function
    that takes the display `n` as input and returns the updated display."""
    code = ('n*10+' + b if b.isnumeric()  else     # [A]
            'n' + b     if b[0] in '/*'   else     # [*A], [/A]
            'f"{n:o}"'  if b == 'oct'     else     # [oct]
            'n // 10'   if b == 'bksp'    else     # [bksp]
            f'str(n).replace("{b[0]}", "{b[-1]}")') # [A->B]
    return f"lambda n: int({code})"

# ---- cell 39
mapt(convert_button, data5)

# ---- cell 41
def reachable_numbers(buttons: list[str], presses: int) -> set[int]:
    """The set of numbers reachable in at most `presses` of buttons."""
    buttons = [eval(convert_button(b)) for b in buttons]
    reachable = new = {0}
    for press in range(presses):
        new = {button(n) for button in buttons for n in new}
        reachable.update(new)
    return reachable

# ---- cell 42
answer(5.1, 18827, lambda:
       sum(reachable_numbers(data5, presses=3)))

# ---- cell 44
def reachable_numbers(buttons: list[str], presses=None, digits=4) -> set[int]:
    """The set of numbers reachable in at most `presses` of buttons,
    with at most `digits` digits of display."""
    buttons = [eval(convert_button(b)) for b in buttons]
    reachable = new = {0}
    for press in range(presses or 10 ** digits):
        new = {n2 for button in buttons for n in new
               if (n2 := button(n)) < 10 ** digits and n2 not in reachable}
        if not new:
            return reachable
        reachable.update(new)
    return reachable

# ---- cell 45
answer(5.2, 40752998, lambda:
       sum(reachable_numbers(data5)))

# ---- cell 48
data6 = parse(6, positive_ints)

# ---- cell 50
def find_middle(G: Graph) -> int:
    """The ID number of the node exactly in the middle of the grid-connected graph."""
    depth = defaultdict(int) # The depth of each node
    frontier = {v: 1 for v in G if G.arity(v) < 4} # The exterior has depth 1
    # Expand the frontier, incrementing depth each time, until all nodes have a depth.
    for d in count_from(2):
        depth.update(frontier)
        frontier = {w: d for v in frontier for w in G[v] if not depth[w]}
        if not frontier: # All vertexes have a depth; return the max
            return max(G, key=depth.get)

# ---- cell 51
answer(6.1, 1245, lambda:
       find_middle(Graph(data6, directed=False)))

# ---- cell 53
G = Graph(data6, directed=False)
sqrt(len(G))

# ---- cell 55
known_points = {1: (47, 30), 2: (29, 59), 3: (56, 35)}

# ---- cell 57
def layout_grid(G) -> dict[int, Point]:
    """Build a dict of {ID: (x, y)}, going row by row, incrementing x and y."""
    # Walk Row 0 from one corner to an adjacent corner, recording (x, y) locations
    corner = next(v for v in G if G.arity(v) == 2)
    row = [corner, first(G[corner])] # The first two lights in the first row
    locations = {corner: (0, 0), row[1]: (1, 0)} # An evolving dict of {ID: location}
    while G.arity(row[-1]) > 2:
        v = next(n for n in G[row[-1]] if n not in locations and G.arity(n) <= 3)
        locations[v] = (len(row), 0)
        row.append(v)
    # Add the remaining rows, one at a time
    def the_unplaced_neighbor(v: int) -> Point: 
        return the(n for n in G[v] if n not in locations)
    for y in range(1, len(row)):
        row = mapt(the_unplaced_neighbor, row)
        for x, v in enumerate(row):
            locations[v] = (x, y)
    return locations

def transforms(points: dict[int, Point]) -> Iterable[dict[int, Point]]:
    """Yield the 8 rotations and reflections of an {ID: (x, y)} dict."""
    for sx in (1, -1):
        for sy in (1, -1):
            yield {ID: (sx * x, sy * y) for ID, (x, y) in points.items()} # (±x, ±y)
            yield {ID: (sx * y, sy * x) for ID, (x, y) in points.items()} # (±y, ±x)

def locate_point(G: Graph, target=2026, known=known_points) -> Point:
    """First lay out the graph of connections onto a grid, then find the location of `target`,
    using the transformation where all known points have the same offset."""
    grid = layout_grid(G) # a dict of {ID: Point}, with the points forming a square grid
    grid = {v: grid[v] for v in (*known, target)} # only keep the known and target points in grid
    for grid2 in transforms(grid):
        offsets = {sub2(known[v], grid2[v]) for v in known}
        if len(offsets) == 1:
            return add2(grid2[target], the(offsets))

# ---- cell 58
answer(6.2, (39, 40), lambda:
       locate_point(Graph(data6, directed=False), target=2026))

# ---- cell 60
data7 = parse(7, atoms)

# ---- cell 62
def find_location(target: str, instructions: tuple|dict) -> Point:
    """Find the location of the target, given the instructions."""
    if not isinstance(instructions, dict):
        # Convert instructions from tuples into a dict (if necessary) for faster lookup
        instructions = {name: rest for (name, *rest) in instructions}
    match instructions.get(target):
        case ('is', 'at', X, Y): 
            return (X, Y)
        case ('is', DX, DY, 'from', Q): 
            return add2(find_location(Q, instructions), (DX, DY))
        case ('is', 'between', Q, 'and', R): 
            return div2(add2(find_location(Q, instructions), find_location(R, instructions)), 2)
        case _:
            return (inf, inf) # A quiet way of signaling failure

# ---- cell 63
answer(7.1, (14381, 17240), lambda:
       round2(find_location('SHOVEL', data7)))

# ---- cell 66
find_location('X', data7)

# ---- cell 68
{row for row in data7 if 'X' in row}

# ---- cell 70
{row for row in data7 if 'WJSJP' in row}

# ---- cell 72
lhs = [row[0] for row in data7]
Counter(Counter(lhs).values())

# ---- cell 74
IDs = {X for row in data7 for X in row if isinstance(X, str) and X.isupper()}

print(f'{len(data7)} equations with {len(IDs)} unknowns; {len(IDs - set(lhs))} on rhs only')

# ---- cell 76
from scipy.sparse import coo_matrix   # A sparse matrix
from scipy.sparse.linalg import lsqr  # A sparse system of linear equations solver

def find_location_by_lsqr(target, instructions) -> Point:
    """Find the location of target, given the instructions, by least squares
    solving of a sparse system of linear equations, A X = B. The x and y
    coordinates are independent, so we solve for them separately."""
    eqs = mapt(convert_row, instructions)
    names = sorted({V for lhs, _ in eqs for V, _ in lhs})
    index = {n: j for j, n in enumerate(names)} # A mapping from a name to its index number
    rows, cols, coeffs = zip(*[(i, index[V], c) 
                               for i, (lhs, _) in enumerate(eqs) 
                               for V, c in lhs])
    A = coo_matrix((coeffs, (rows, cols)), shape=(len(eqs), len(names))).tocsr()
    Bx = [bx for (_, (bx, by)) in eqs]
    By = [by for (_, (bx, by)) in eqs]
    return (solve_lsqr(A, Bx, index[target]), solve_lsqr(A, By, index[target]))

def solve_lsqr(A, B, i) -> int:
    """Solve A X = B by least squares; return element i of the solution, rounded."""
    X = lsqr(A, B, atol=1e-12, btol=1e-12)[0]
    return round(X[i])

def convert_row(instruction):
    "Convert one instruction into ([(ID, coeff), ...], (Bx, By))."
    match instruction:
        case (P, 'is', 'at', X, Y):              
            return [(P, 1)], (X, Y)                       # P * 1 = (X, Y)          
        case (P, 'is', DX, DY, 'from', Q):
            return [(P, 1), (Q, -1)], (DX, DY)            # P * 1 + Q * -1 = (DX, DY)
        case (P, 'is', 'between', Q, 'and', R):
            return [(P, 1), (Q, -1/2), (R, -1/2)], (0, 0) # P * 1 + Q * -1/2 + R * -1/2 = (0, 0)

# ---- cell 77
answer(7.2, (13215, 14202), lambda:
       find_location_by_lsqr('X', data7))

# ---- cell 79
find_location_by_lsqr('SHOVEL', data7)

# ---- cell 81
data8 = seed, start, length = parse(8, lambda line: atom(line.split(':')[-1]))

# ---- cell 83
def compute_password(seed, start, length):
    """On each step i, take the (i + 1) letters starting from index i, 
    reverse them, and append them to the end of the string. When the string is long enough, return the
    `length` characters starting at `start-1`."""
    password = seed
    for i in count_from(0):
        password += password[i : 2*i + 1][::-1]
        if len(password) >= start + length - 1:
            return password[start-1:start-1+length]

answer(8.1, 'fhdfgshdrwgshqhd', lambda:
       compute_password(seed, start, length))

# ---- cell 85
def compute_password(seed, start, length):
    """Compute the password by tracing back each of the `length` characters starting at `start-1`."""
    return cat(char_at(seed, start - 1 + i) for i in range(length))

def char_at(seed, i):
    """Trace 0-based `i` backward until it lands inside `seed`."""
    L = len(seed)
    while i >= L:
        d = i - L # index into the appended characters
        # Find the step N that generated index `i`
        N = (isqrt(1 + 8 * d) + 1) // 2
        offset = d - N * (N - 1) // 2
        # Map back to the source index in step N's reversed slice
        # Step N reverses password[N-1 : 2N-1], 
        # so appended character offset comes from index 2N-2-offset.
        i = (2 * N - 2) - offset
    return seed[i]

# ---- cell 86
answer(8.2, 'frwhsgfdqfrwgsdh', lambda:
       compute_password(seed, 100000000000000 + start, length))

# ---- cell 88
def ascii_to_unicode_box_characters(string) -> str: 
    """Translate characters into something easier to read."""
    return str.translate(string, str.maketrans("|-F7LJ#", "│─┌┐└┘▒"))
                         
data9 = parse(9, ascii_to_unicode_box_characters)

# ---- cell 90
# The 7 kinds of traces (including damaged) and the directions they point.
shapes = defaultdict(set,
    {'│': {North, South},
     '─': {East,  West},
     '┘': {North, West},
     '└': {North, East},
     '┐': {South, West},
     '┌': {South, East},
     '.': {North, South, East, West}})

shape_for = {frozenset(dirs): ch for ch, dirs in shapes.items()} # Inverse of shapes

def deduce_traces(G: Grid):
    """Deduce and fix damaged '.' traces whenever their 2 connections are uniquely forced.
    That is, exactly 2 definite traces, like '|' to the North and '-' to the East,
    or exactly 2 possible traces, one or both of which might be '.'"""
    damaged = set(G.findall('.'))
    while True:
        deduced = set()
        for P in damaged:
            possible = {d for d in directions4 if neg2(d) in shapes[G[add2(P, d)]]}
            definite = {d for d in possible if G[add2(P, d)] != '.'}
            dirs = definite if len(definite) == 2 else possible
            if len(dirs) == 2:
                G[P] = shape_for[frozenset(dirs)]
                deduced.add(P)
        if not deduced:
            return G
        damaged -= deduced

# ---- cell 92
shape_costs = {'│': 2, '─': 3, '┌': 5, '┐': 7, '└': 11, '┘': 13,  '.': 0, '▒': 0}

def total_print_time(G: Grid) -> int:
    """The sum of each shape's base cost times its position factor:
    1 plus its y component plus 1000 times its x component."""
    return sum(shape_costs[G[x, y]] * (1 + y + 1000 * x)
               for (x, y) in G)

# ---- cell 93
answer(9.1, 8116659078, lambda:
       total_print_time(deduce_traces(Grid(data9)))) 

# ---- cell 95
deduce_traces(Grid(data9)).print()

# ---- cell 97
type Edge    = tuple[Point, Point]
type Changes = dict[Edge, bool | None]
type Tiles   = dict[Point, dict[Vector, Edge]]  # {tile: {direction: edge}} for each trace tile
ON, OFF, UNKNOWN = True, False, None

class State(dict):
    """A dict of {edge: ON/OFF/UNKNOWN}, plus two attributes:
    `tiles`: a dict of {tile: {direction: edge}} for each trace tile;
    `ends`: a dict of {end: (other end, number of tiles)} for each open chain of ON edges."""
    def __init__(self, tiles: Tiles):
        super().__init__({e: UNKNOWN for p in tiles for e in tiles[p].values()})
        self.tiles = tiles
        self.ends = {}

type Rule = Callable[[State, Collection[Point]], Changes | None]  # Forced edges, or None on contradiction

# ---- cell 99
def edge(p: Point, q: Point) -> Edge:
    """The canonical (sorted) edge between two points."""
    return (p, q) if p < q else (q, p)

def parse_board(lines: Sequence[str]) -> State:
    """The initial state: all edges UNKNOWN, except those fixed by undamaged traces."""
    grid = Grid(lines, skip='▒')
    tiles = {p: {sub2(q, p): edge(p, q) for q in grid.neighbors(p)} for p in grid}
    changes = {e: ON if d in shapes[grid[p]] else OFF
               for p in grid if grid[p] != '.' 
               for d, e in tiles[p].items()}
    return apply_changes(State(tiles), changes)

def apply_changes(state: State, changes: Changes) -> State:
    """Make the changes, joining chains for each new ON edge."""
    state.update(changes)
    for (p, q), value in changes.items():
        if value is ON:
            join(state.ends, p, q)
    return state

def join(ends: dict[Point, tuple[Point, int]], p: Point, q: Point):
    """Join the chains ending at p and q (a lone tile is a chain of one)."""
    (a, m), (b, n) = ends.pop(p, (p, 1)), ends.pop(q, (q, 1))
    if a != q:  # If a == q, this edge closes the final loop
        ends[a], ends[b] = (b, m + n), (a, m + n)

def two_edge_rule(state: State, points: Collection[Point]) -> Changes:
    """Edges forced because each trace (among `points`) needs exactly two ON edges."""
    changes = {}
    for edges in (state.tiles[p].values() for p in points):
        on, unknown = [[state[e] for e in edges].count(v) for v in (ON, UNKNOWN)]
        if unknown and (on == 2 or on + unknown == 2):
            changes.update({e: ON if on < 2 else OFF for e in edges if state[e] is UNKNOWN})
    return changes

def loop_rule(state: State, points: Collection[Point]) -> Changes:
    """Edges forced OFF because they would join the two ends of a chain that is
    too small to cover the board. (Checks every chain, ignoring `points`.)"""
    joins = (edge(a, b) for a, (b, n) in state.ends.items() if n < len(state.tiles))
    return {e: OFF for e in joins if state.get(e, OFF) is UNKNOWN}

def propagate(state: State, rules: Sequence[Rule] = (two_edge_rule, loop_rule)) -> State:
    """Repeatedly apply the changes from the first rule that forces any, until none does.
    After the first pass, only points touching a just-changed edge need re-examining."""
    points = state.tiles
    while changes := first_true(rule(state, points) for rule in rules):
        apply_changes(state, changes)
        points = union(changes)
    return state

def shape(state: State, p: Point) -> Char | None:
    """The trace shape at `p`, if both of its connections are known."""
    directions = {d for d, e in state.tiles[p].items() if state[e] is ON}
    return first(s for s in shapes if shapes[s] == directions)

def total_shape_print_time(state: State) -> int:
    """Total print time of all traces whose shape is known."""
    return sum(shape_costs[s] * (1 + Y_(p) + 1000 * X_(p)) 
               for p in state.tiles if (s := shape(state, p)))

# ---- cell 101
answer(9.2, 8818499963, lambda:
       total_shape_print_time(propagate(parse_board(data9))))

# ---- cell 103
state = propagate(parse_board(data9))
board = Grid(data9)
board.update({p: shape(state, p) for p in state.tiles})
board.print()

# ---- cell 105
data10 = parse(10, sections=paragraphs)

# ---- cell 107
def shelter_robots(grids: tuple[str]) -> int:
    """The product of (the sum of the robot path lengths in a grid) for all grids."""
    return prod(sum(robot_path_length(grid, robot) 
                    for robot in grid.findall('@'))
                for grid in grids)

def robot_path_length(grid: Grid, robot: Point):
    """The number of steps it takes one robot to get to a shelter, by breadth-first search."""
    frontier = deque([robot])
    depth = {robot: 0}
    while frontier:
        p = frontier.popleft()
        for n in grid.neighbors(p):
            if grid[n] == 'S':
                return depth[p] + 1
            elif grid[n] == '.' and n not in depth:
                depth[n] = depth[p] + 1
                frontier.append(n)

# ---- cell 108
answer(10.1, 53528903680, lambda:
       shelter_robots(map(Grid, data10)))

# ---- cell 110
def broadcast_path_length(grid: Grid) -> int:
    """The fewest broadcast instructions to get all the robots in `grid` into shelters.
    A* search where a state is a tuple of robot positions. The heuristic is the farthest 
    distance any one robot is from a shelter (each broadcast moves a robot at most one step).
    Ties in f are broken in favor of smaller h (closer to the goal)."""
    
    distance_to_shelter = shelter_distances(grid)
    def h(state): return max([distance_to_shelter[robot] for robot in state])
        
    def result(state, instruction):
        dx, dy = instruction
        return tuple([n if grid[(n := (x + dx, y + dy))] != '#' else (x, y) 
                     for (x, y) in state])
        
    start = tuple(grid.findall('@'))
    path_cost = {start: 0}
    frontier = [(0 + h(start), h(start), start)]  # A heap of (f, h, state) triples
    
    while frontier:
        f, hs, state = heapq.heappop(frontier)
        if hs == 0:  # All robots are in shelters
            return f
        g = f - hs
        if g > path_cost[state]:  # A stale entry; we already found a cheaper path to state
            continue
        for dir in directions4:
            state2 = result(state, dir)
            if g + 1 < path_cost.get(state2, inf):
                path_cost[state2] = g + 1
                h2 = h(state2)
                heapq.heappush(frontier, (g + 1 + h2, h2, state2))

def shelter_distances(grid: Grid) -> dict[Point, int]:
    """For each non-wall point, the number of steps for a lone robot to reach the nearest shelter.
    Computed by breadth-first search backwards from all the shelters at once."""
    distance = {s: 0 for s in grid.findall('S')}
    frontier = deque(distance)
    while frontier:
        p = frontier.popleft()
        for q in grid.neighbors(p):
            if grid[q] != '#' and q not in distance:
                distance[q] = distance[p] + 1
                frontier.append(q)
    return distance

def broadcast_shelter_robots(grids) -> int:
    """The product of the `broadcast_path_length` of each grid."""
    return prod(map(broadcast_path_length, grids))

# ---- cell 111
answer(10.2, 1182799800, lambda: 
       broadcast_shelter_robots(map(Grid, data10)))

# ---- cell 113
data11 = parse(11)

# ---- cell 115
def execute(lines: tuple[str], **registers) -> dict:
    """Translate the lines into Python and execute them, returning the updated registers."""
    def fix_line(line) -> str: return line + ('if' in line) * " else acc" 
    exec('\n'.join(map(fix_line, lines)), registers)
    return registers

# ---- cell 116
answer(11.1, 12252155, lambda:
       execute(data11, acc=2026)['acc'])

# ---- cell 120
type Ranges = list[tuple[int, int]]  # A list of (lo, hi) (inclusive) ranges

def possible_inputs(program: Sequence[str], target=2026) -> Ranges:
    """All possible input values of `acc` that make the program end with `acc == target`.
    Work backward from the target, unexecuting each instruction from last to first."""
    ranges = [(target, target)]
    for instruction in reversed(program):
        ranges = unexecute(instruction, ranges)
    return ranges

def unexecute(instruction: str, ranges: Ranges) -> Ranges:
    """If `acc` has possible values `ranges` after this instruction, what were the ranges before?"""
    match instruction.split():
        case ('acc', '=', 'acc', '+', X, *test):
            before = [(lo - int(X), hi - int(X)) for (lo, hi) in ranges]
        case ('acc', '=', X, '-', 'acc', *test):
            before = [(int(X) - hi, int(X) - lo) for (lo, hi) in ranges]
    match test:
        case (): 
            ranges = before
        case ('if', 'acc', '<', Y): # Either acc < Y, and the update to acc ran; or acc >= Y, and it didn't
            ranges = clip(before, hi=int(Y) - 1) + clip(ranges, lo=int(Y))
        case ('if', 'acc', '>', Y): # Either acc > Y, and the update to acc ran; or acc <= Y, and it didn't
            ranges = clip(before, lo=int(Y) + 1) + clip(ranges, hi=int(Y))
    return merge(ranges)

def clip(ranges: Ranges, lo=-inf, hi=inf) -> Ranges:
    """Keep only the parts of the ranges that are between lo and hi, inclusive."""
    return [(max(a, lo), min(b, hi)) 
            for (a, b) in ranges if a <= hi and b >= lo]

def merge(ranges: Ranges) -> Ranges:
    """Combine ranges that overlap or touch."""
    merged = []
    for (lo, hi) in sorted(ranges):
        if merged and lo <= (prev := merged[-1])[1] + 1:
            merged[-1] = (prev[0], max(hi, prev[1]))
        else:
            merged.append((lo, hi))
    return merged

def count_ranges(ranges: Ranges) -> int:
    """The total number of values in these ranges."""
    return sum(hi - lo + 1 for (lo, hi) in ranges)

# ---- cell 121
answer(11.2, 211632906308828, lambda:
       count_ranges(possible_inputs(data11)))

# ---- cell 123
data12 = parse(12, paragraphs, sections=lambda text: text.split('\n\n\n'))

# ---- cell 125
Room = namedtuple('Room', 'name, template, mundane')

def rooms_dict(data=data12) -> dict[Char, Room]:
    """Turn the data into a dict of {name: Room}."""
    rooms = [Room(header.split('"')[1], Grid(template), Grid(mundane)) 
             for (header, template, mundane) in data]
    return {room.name: room for room in rooms}

# ---- cell 127
type Doors = tuple[Vector, Vector] # A pair of (direction1, direction2) door entry directions

def room_distances(mundane: Grid) -> dict[Doors, int]:
    """The number of steps between doors, {(door1, door2): steps}, for a mundane room."""
    door = {d: middle(mundane, d) for d in directions4}
    def neighbors(p): return [(q, 1) for q in mundane.neighbors(p) if mundane[q] == '.']
    D = {} # {(door, door2): path_length}
    for a in directions4:
        steps = shortest_paths({door[a]: 0}, neighbors)
        for b in directions4:
            D[a, b] = steps.get(door[b], inf)
    return D

def middle(grid: Grid, direction: Vector) -> Point:
    """The point in the middle of the grid's side in the given direction."""
    (dx, dy), mid = direction, grid.size[0] // 2
    return (mid + mid * dx, mid + mid * dy)

# ---- cell 129
def shortest_crossing(rooms: dict[Char, Room], top='T', expansions=8, enter=West, exit=East) -> int:
    """Fewest steps from the `enter` door to the `exit` door of the fully expandded room named `top`.
    By default, from the West door to the East door of the 8-times expanded room T."""
    
    @cache
    def distances(name: Char, level: int) -> dict[Doors, int]:
        """{(door1, door2): steps} for room `name` after `level` expansions (level 0 is mundane)."""
        if level == 0:
            return room_distances(rooms[name].mundane)
        template = rooms[name].template
        sub = {p: distances(template[p], level - 1) for p in template}  # Distances in each sub-block

        @cache
        def neighbors(node) -> list[tuple]:
            """A node is (sub-block, door). Move to another door of the same sub-block,
            or step through the door into the neighboring sub-block."""
            p, door = node
            result = [((p, door2), sub[p][door, door2]) for door2 in directions4
                      if door2 != door and sub[p][door, door2] < inf]
            if (q := add2(p, door)) in template:
                result.append(((q, neg2(door)), 1))
            return result
        
        D = {}
        for a in directions4:
            steps = shortest_paths({(middle(template, a), a): 0}, neighbors)
            for b in directions4:
                D[a, b] = steps.get((middle(template, b), b), inf)
        return D
    
    return distances(top, expansions + 1)[enter, exit]

# ---- cell 130
answer(12.1, 917387126952128, lambda:
       shortest_crossing(rooms_dict(data12)))

# ---- cell 132
summary(answers)

# ---- cell 134

