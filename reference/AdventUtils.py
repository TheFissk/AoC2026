# Extracted from https://github.com/norvig/pytudes/blob/ea49fef2090cb54e1856a6b10db2cce9424fecda/ipynb/AdventUtils.ipynb
# Copyright (c) Peter Norvig, MIT License. Code cells only, unmodified.

# ---- cell 1
from collections import Counter, defaultdict, namedtuple, deque, abc
from dataclasses import dataclass, field
from itertools   import permutations, combinations, cycle, chain, islice, accumulate, batched
from itertools   import takewhile, count as count_from, product as cross_product
from typing      import Iterable, Iterator, Sequence, Collection, Callable
from statistics  import mean, median
from math        import ceil, floor, factorial, gcd, log, log2, log10, sqrt, isqrt, inf, atan2

import matplotlib.pyplot as plt
import ast
import fractions
import functools
import heapq
import operator
import pathlib
import re
import string
import sys
import time

# ---- cell 3
current_year = 2026    # Subdirectory name for input files

lines = str.splitlines # By default, split input text into lines

def paragraphs(text: str) -> list[str]: "Split text into paragraphs"; return text.split('\n\n')

def parse(day: int | str, parser=str, sections=lines, show=8) -> tuple:
    """Split the input text into `sections`, and apply `parser` to each.
    The first argument is either the text itself, or the day number of a text file."""
    if isinstance(day, str) and show == 8: 
        show = 0 # By default, don't show lines when parsing example text.
    if sections == None:
        sections = lambda text: [text]
    text = get_text(day)
    show_items('Puzzle input', text.splitlines(), show)
    records = mapt(parser, sections(text.rstrip()))
    if parser != str or sections != lines:
        show_items('Parsed representation', records, show)
    if show:
        print(dash_line)
    return records

def get_text(day_or_text: int | str) -> str:
    """The text used as input to the puzzle: either a string or the day number,
    which denotes the file 'AOC/year/input{day}.txt'."""
    if isinstance(day_or_text, str):
        return day_or_text
    else:
        filename = f'AOC/{current_year}/input{day_or_text}.txt'
        return pathlib.Path(filename).read_text()

dash_line = "─" * 100

def show_items(source, items, show:int):
    """Show the first few items, in a pretty format."""
    if show:
        types = Counter(map(type, items))
        counts = ', '.join(f'{n} {t.__name__}{"" if n == 1 else "s"}' for t, n in types.items())
        if len(types) == 1 and hasattr(items[0], '__len__'):
            size = f' of size {describe_range(mapt(len, items))}'
        elif len(types) == 1 and hasattr(items[0], '__lt__'):
            size = f' in range {min(items)} to {max(items)}'
        else:
            size = ''
        print(f'{dash_line}\n{source} ➜ {counts}{size}:\n{dash_line}')
        for line in items[:show]:
            print(truncate(line))
        if show < len(items):
            print('...')

def describe_range(numbers) -> str:
    mini, maxi = min(numbers), max(numbers)
    return str(mini) if mini == maxi else f'{mini} to {maxi}'     

# ---- cell 5
Char = str               # Intended as the type of a one-character string
Atom = str | float | int # The type of a string or number
Ints = Sequence[int]

def ints(text: str) -> tuple[int]:
    """A tuple of all the integers in text, ignoring non-number characters."""
    return mapt(int, re.findall(r'-?[0-9]+', text))

def positive_ints(text: str) -> tuple[int]:
    """A tuple of all the integers in text, ignoring non-number characters."""
    return mapt(int, re.findall(r'[0-9]+', text))

def digits(text: str) -> tuple[int]:
    """A tuple of all the digits in text (as ints 0–9), ignoring non-digit characters."""
    return mapt(int, re.findall(r'[0-9]', text))

def words(text: str) -> tuple[str]:
    """A tuple of all the alphabetic words in text, ignoring non-letters."""
    return tuple(re.findall(r'[a-zA-Z]+', text))

def atoms(text: str) -> tuple[Atom]:
    """A tuple of all the atoms (numbers or identifiers) in text. Skip punctuation."""
    return mapt(atom, re.findall(r'[+-]?\d+\.?\d*|\w+', text))

def atom(text: str) -> Atom:
    """Parse text into a single float or int or str."""
    try:
        x = float(text)
        return round(x) if x.is_integer() else x
    except ValueError:
        return text.strip()

# ---- cell 7
answers = {} # `answers` is a dict of {puzzle_number: answer}

unknown = 'unknown'

class answer:
    """Verify that calling `code` computes the `solution` to `puzzle`. 
    Record results in the dict `answers`."""
    def __init__(self, puzzle: float, solution, code:Callable):
        self.puzzle, self.solution, self.code = puzzle, solution, code
        answers[puzzle] = self
        self.check()
        
    def check(self) -> bool:
        """Check if the code computes the correct solution; record run time."""
        start      = time.time()
        self.got   = self.code()
        self.msecs = (time.time() - start) * 1000.
        self.ok    = (self.got == self.solution)
        return self.ok
    
    def __repr__(self) -> str:
        """The repr of an answer shows what happened."""
        correct  = 'correct' if self.ok else 'WRONG!!! ' * 4
        expected = ''        if self.ok else f'; EXPECTED: {self.solution}'
        return f'Puzzle {self.puzzle:4.1f}: {self.msecs:7,.1f} msec, {correct} answer: {str(self.got):<15}{expected}'

def summary(answers: dict):
    """Summary report on the answers."""
    times = [answer.msecs for answer in answers.values()]
    def stat(fn, times): return f'{fn.__name__} = {fn(times):,.1f}'
    stats = [stat(fn, times) for fn in (sum, mean, median, max)]
    print(f'Time in milliseconds: {", ".join(stats)}\n')
    for day in sorted(answers):
        print(answers[day])

# ---- cell 9
class multimap(defaultdict):
    """A mapping of {key: [val1, val2, ...]}."""
    def __init__(self, pairs:Iterable[tuple]=(), symmetric=False):
        """Given (key, val) pairs, return {key: [val, ...], ...}.
        If `symmetric` is True, treat (key, val) as (key, val) plus (val, key)."""
        self.default_factory = list
        for (key, val) in pairs:
            self[key].append(val)
            if symmetric:
                self[val].append(key)

def prod(numbers) -> float: # Will be math.prod in Python 3.8
    """The product formed by multiplying `numbers` together."""
    result = 1
    for x in numbers:
        result *= x
    return result

def T(matrix: Sequence[Sequence]) -> list[tuple]:
    """The transpose of a matrix: T([(1,2,3), (4,5,6)]) == [(1,4), (2,5), (3,6)]"""
    return list(zip(*matrix))

def total(counter: Counter) -> int: 
    """The sum of all the counts in a Counter."""
    return sum(counter.values())

def minmax(numbers) -> tuple[int, int]:
    """A tuple of the (minimum, maximum) of numbers."""
    numbers = list(numbers)
    return min(numbers), max(numbers)

def cover(*integers) -> range:
    """A `range` that covers all the given integers, and any in between them.
    cover(lo, hi) is an inclusive (or closed) range, equal to range(lo, hi + 1).
    The same range results from cover(hi, lo) or cover([hi, lo])."""
    if len(integers) == 1: integers = the(integers)
    return range(min(integers), max(integers) + 1)

def the(sequence) -> object:
    """Return the one item in a sequence. Raise error if not exactly one."""
    for i, item in enumerate(sequence, 1):
        if i > 1: raise ValueError(f'Expected exactly one item in the sequence.')
    return item

def split_at(sequence, i) -> tuple[Sequence, Sequence]:
    """The sequence split into two pieces: (before position i, and i-and-after)."""
    return sequence[:i], sequence[i:]

def ignore(*args) -> None: "Ignore arguments."

def is_int(x) -> bool: "Is x an int?"; return isinstance(x, int)  

def sign(x) -> int: "0, +1, or -1"; return (0 if x == 0 else +1 if x > 0 else -1)

def lcm(i, j) -> int: "Least common multiple"; return i * j // gcd(i, j)

def union(sets) -> set: "Union of several sets"; return set().union(*sets)

unique = set # Find the unique elements in a collection

def intersection(sets):
    "Intersection of several sets; error if no sets."
    first, *rest = sets
    return set(first).intersection(*rest)

def accumulate_counts(item_count_pairs: Iterable[tuple[object, int]]) -> Counter:
    """Add up all the (item, count) pairs into a Counter."""
    counter = Counter()
    for (item, count) in item_count_pairs:
        counter[item] += count
    return counter

def accumulate_lists(key_value_pairs: Iterable[tuple[object, object]]) -> defaultdict:
    """Add up all the (item, count) pairs into a Counter."""
    dic = defaultdict(list)
    for (key, value) in key_value_pairs:
        dic[key].append(value)
    return dic

def range_intersection(range1, range2) -> range:
    """Return a range that is the intersection of these two ranges."""
    return range(max(range1.start, range2.start), min(range1.stop, range2.stop))
    
def naked_plot(points, marker='o', size=(10, 10), invert=True, square=False, **kwds):
    """Plot `points` without any axis lines or tick marks.
    Optionally specify size, whether square or not, and whether to invery y axis."""
    if size: plt.figure(figsize=((size, size) if is_int(size) else size))
    plt.plot(*T(points), marker, **kwds)
    if square: plt.axis('square')
    plt.axis('off')
    if invert: plt.gca().invert_yaxis()
    
def clock_mod(i, m) -> int:
    """i % m, but replace a result of 0 with m"""
    # This is like a clock, where 24 mod 12 is 12, not 0.
    return (i % m) or m

def invert_dict(dic) -> dict:
    """Invert a dict, e.g. {1: 'a', 2: 'b'} -> {'a': 1, 'b': 2}."""
    return {dic[x]: x for x in dic}

def truncate(object, width=100, ellipsis=' ...') -> str:
    """Use elipsis to truncate `str(object)` to `width` characters, if necessary."""
    string = str(object)
    return string if len(string) <= width else string[:width-len(ellipsis)] + ellipsis

def translate(text: str, *args) -> str:
    """Do a `text.translate`, using a `str.maketrans` of args."""
    return text.translate(str.maketrans(*args))

def mapt(function: Callable, *sequences) -> tuple:
    """`map`, with the result as a tuple."""
    return tuple(map(function, *sequences))

def mapl(function: Callable, *sequences) -> list:
    """`map`, with the result as a list."""
    return list(map(function, *sequences))

def cat(things: Collection, sep='') -> str:
    """Concatenate the things."""
    return sep.join(map(str, things))
    
cache   = functools.lru_cache(None)
Ø       = frozenset() # empty set

# ---- cell 11
def quantify(iterable, pred=bool) -> int:
    """Count the number of items in iterable for which pred is true."""
    return sum(1 for item in iterable if pred(item))

def dotproduct(vec1, vec2):
    """The dot product of two vectors."""
    return sum(map(operator.mul, vec1, vec2))

def powerset(iterable) -> Iterable[tuple]:
    "powerset([1,2,3]) --> () (1,) (2,) (3,) (1,2) (1,3) (2,3) (1,2,3)"
    s = list(iterable)
    return flatten(combinations(s, r) for r in range(len(s) + 1))

flatten = chain.from_iterable # Yield items from each sequence in turn

def append(sequences) -> Sequence: "Append into a list"; return list(flatten(sequences))

def sliding_window(sequence, n) -> Iterable[Sequence]:
    """All length-n subsequences of sequence."""
    return (sequence[i:i+n] for i in range(len(sequence) + 1 - n))

def first(iterable, default=None) -> object: 
    """The first element in an iterable, or the default if iterable is empty."""
    return next(iter(iterable), default)

def last(iterable) -> object: 
    """The last element in an iterable."""
    for item in iterable:
        pass
    return item

def nth(iterable, n, default=None):
    "Returns the nth item or a default value"
    return next(islice(iterable, n, None), default)

def first_true(iterable, default=False):
    """Returns the first true value in the iterable.
    If no true value is found, returns `default`."""
    return next((x for x in iterable if x), default)

# ---- cell 13
Point  = tuple[int, ...]      # Type for points (either 2D, 3D or more.)
Vector = Point                # E.g., (1, 0) can be a point, or can be a direction, a Vector
Zero   = (0, 0)

directions4 = East, South, West, North = ((1, 0), (0, 1),  (-1, 0), (0, -1))
diagonals   = SE,   NE,    SW,   NW    = ((1, 1), (1, -1), (-1, 1), (-1, -1))
directions8 = directions4 + diagonals
directions5 = directions4 + (Zero,)
directions9 = directions8 + (Zero,)
arrow_direction = {'^': North, 'v': South, '>': East, '<': West, '.': Zero,
                   'U': North, 'D': South, 'R': East, 'L': West}

def X_(point) -> int: "X coordinate of a point"; return point[0]
def Y_(point) -> int: "Y coordinate of a point"; return point[1]
def Z_(point) -> int: "Z coordinate of a point"; return point[2]

def Xs(points) -> tuple[int]: "X coordinates of a collection of points"; return mapt(X_, points)
def Ys(points) -> tuple[int]: "Y coordinates of a collection of points"; return mapt(Y_, points)
def Zs(points) -> tuple[int]: "X coordinates of a collection of points"; return mapt(Z_, points)

# Basic arithmetic on points:
def add(p: Point, q: Point) -> Point:  "Add points";      return mapt(operator.add, p, q)
def sub(p: Point, q: Point) -> Point:  "Subtract points"; return mapt(operator.sub, p, q)
def neg(p: Point)           -> Vector: "Negate a point";  return mapt(operator.neg, p)
def mul(p: Point, k: float) -> Vector: "Scalar multiply"; return Point(k * c for c in p)
def div(p: Point, k: float) -> Vector: "Scalar division"; return Point(c / k for c in p)

# Basic arithmetic on 2D points only; here for efficiency:
def add2(p: Point, q: Point) -> Point:  "Add points";      return (p[0] + q[0], p[1] + q[1])
def sub2(p: Point, q: Point) -> Point:  "Subtract points"; return (p[0] - q[0], p[1] - q[1])
def neg2(p: Point)           -> Vector: "Negate a point";  return (-p[0], -p[1])
def mul2(p: Point, k: float) -> Vector: "Scalar multiply"; return (k * p[0], k * p[1])
def div2(p: Point, k: float) -> Vector: "Scalar division"; return (p[0] / k, p[1] / k)
def round2(p: Point)         -> Vector: "Round to integer";return (round(p[0]), round(p[1]))
    
def distance(p: Point, q: Point) -> float:
    """Euclidean (L2) distance between two points."""
    d = sum((pi - qi) ** 2 for pi, qi in zip(p, q)) ** 0.5
    return int(d) if d.is_integer() else d

def slide(points: set[Point], delta: Vector) -> set[Point]: 
    """Slide all the points in the set of points by the amount delta."""
    return {add(p, delta) for p in points}

def make_turn(facing:Vector, turn:str) -> Vector:
    """Turn 90 degrees left or right. `turn` can be 'L' or 'Left' or 'R' or 'Right' or lowercase."""
    (x, y) = facing
    return (y, -x) if turn[0] in ('L', 'l') else (-y, x)

# Profiling found that `add` and `taxi_distance` were speed bottlenecks; 
# I define below versions that are specialized for 2D points only.

def taxi_distance(p: Point, q: Point) -> int:
    """Manhattan (L1) distance between two 2D Points."""
    return abs(p[0] - q[0]) + abs(p[1] - q[1])

# ---- cell 15
class Grid(dict):
    """A 2D grid, implemented as a mapping of {(x, y): cell_contents}."""
    def __init__(self, grid=(), directions=directions4, skip=(), default=None, size=None):
        """Initialize one of four ways: 
        `Grid({(0, 0): '#', (1, 0): '.', ...})`
        `Grid(another_grid)
        `Grid(["#..", "..#"])
        `Grid("#..\n..#")`."""
        self.directions = directions
        self.skip = skip
        self.default = default
        if not grid:
            pass
        elif isinstance(grid, abc.Mapping): 
            self.update(grid) 
            self.size = size or (len(cover(Xs(self))), len(cover(Ys(self))))
        else:
            if isinstance(grid, str): 
                grid = grid.splitlines()
            self.size = size or (max(map(len, grid)), len(grid))
            self.update({(x, y): val 
                         for y, row in enumerate(grid) 
                         for x, val in enumerate(row)
                         if val not in skip})
        
    def __missing__(self, point): 
        """If asked for a point off the grid, either return default or raise error."""
        if self.default == KeyError:
            raise KeyError(point)
        else:
            return self.default

    def in_range(self, point) -> bool:
        """Is the point within the range of the grid's size?"""
        return (0 <= X_(point) < X_(self.size) and
                0 <= Y_(point) < Y_(self.size))

    def follow_line(self, start: Point, direction: Vector) -> Iterable[Point]:
        while self.in_range(start):
            yield start
            start = add2(start, direction)

    def copy(self): 
        return Grid(self, directions=self.directions, skip=self.skip, default=self.default)
    
    def neighbors(self, point) -> list[Point]:
        """Points on the grid that neighbor `point`."""
        (x, y) = point
        return [q for (dx, dy) in self.directions 
                if (q := (x + dx, y + dy)) in self or self.default not in (KeyError, None)]
    
    def neighbor_contents(self, point) -> list:
        """The contents of the neighboring points."""
        return [self[p] for p in self.neighbors(point)]

    def findall(self, contents: Collection) -> list[Point]:
        """All points that contain one of the given contents, e.g. grid.findall('#')."""
        return [p for p in self if self[p] in contents]
    
    def to_rows(self, xrange=None, yrange=None) -> list[list[object]]:
        """The contents of the grid, as a rectangular list of lists.
        You can define a window with an xrange and yrange; or they default to the whole grid."""
        xrange = xrange or cover(Xs(self))
        yrange = yrange or cover(Ys(self))
        default = ' ' if self.default in (KeyError, None) else self.default
        return [[self.get((x, y), default) for x in xrange] 
                for y in yrange]

    def print(self, sep='', xrange=None, yrange=None):
        """Print a representation of the grid."""
        for row in self.to_rows(xrange, yrange):
            print(*row, sep=sep)
    
    def plot(self, markers={'#': 's', '.': ','}, figsize=(14, 14), **kwds):
        """Plot a representation of the grid."""
        plt.figure(figsize=figsize)
        plt.gca().invert_yaxis()
        for m in markers:
            plt.plot(*T(p for p in self if self[p] == m), markers[m], **kwds)
            
def neighbors(point, directions=directions4) -> list[Point]:
    """Neighbors of this point, in the given directions.
    (This function can be used outside of a Grid class.)"""
    return [add(point, Δ) for Δ in directions]

# ---- cell 17
def shortest_paths(starts: dict, neighbors: Callable) -> dict:
    """Dijkstra's algorithm: {node: cost of cheapest path from any start}, where `starts` is 
    {start_node: initial_cost} and `neighbors(node)` yields (neighbor, step_cost) pairs."""
    cost = dict(starts)
    frontier = [(c, start) for start, c in starts.items()]
    heapq.heapify(frontier)
    while frontier:
        c, node = heapq.heappop(frontier)
        if c == cost[node]: # If c > cost[node] we can skip this path
            for node2, step in neighbors(node):
                if c + step < cost.get(node2, inf):
                    cost[node2] = c + step
                    heapq.heappush(frontier, (c + step, node2))
    return cost

# ---- cell 18
def A_star_search(problem, h=None):
    """Search nodes with minimum f(n) = path_cost(n) + h(n) value first."""
    h = h or problem.h
    return best_first_search(problem, f=lambda n: (n.path_cost + h(n), h(n)))

def best_first_search(problem, f) -> 'Node':
    "Search nodes with minimum f(node) value first."
    node = Node(problem.initial)
    frontier = PriorityQueue([node], key=f)
    reached = {problem.initial: node}
    while frontier:
        node = frontier.pop()
        if problem.is_goal(node.state):
            return node
        for child in expand(problem, node):
            s = child.state
            if s not in reached or child.path_cost < reached[s].path_cost:
                reached[s] = child
                frontier.add(child)
    return search_failure

# ---- cell 19
class SearchProblem:
    """The abstract class for a search problem. A new domain subclasses this,
    overriding `actions` and perhaps other methods.
    The default heuristic is 0 and the default action cost is 1 for all states.
    When you create an instance of a subclass, specify `initial`, and `goal` states 
    (or give an `is_goal` method) and perhaps other keyword args for the subclass."""

    def __init__(self, initial=None, goal=None, **kwds): 
        self.__dict__.update(initial=initial, goal=goal, **kwds) 
        
    def __str__(self):
        return '{}({!r}, {!r})'.format(type(self).__name__, self.initial, self.goal)
    
    def actions(self, state):        raise NotImplementedError
    def result(self, state, action): return action # Simplest case: action is result state
    def is_goal(self, state):        return state == self.goal
    def action_cost(self, s, a, s1): return 1
    def h(self, node):               return 0 # Never overestimate!
    
class GridProblem(SearchProblem):
    """Problem for searching a grid from a start to a goal location.
    A state is just an (x, y) location in the grid."""
    def actions(self, loc):           return self.grid.neighbors(loc)
    def result(self, loc1, loc2):     return loc2
    def h(self, node):                return taxi_distance(node.state, self.goal) 

class Node:
    "A Node in a search tree."
    def __init__(self, state, parent=None, action=None, path_cost=0):
        self.__dict__.update(state=state, parent=parent, action=action, path_cost=path_cost)

    def __repr__(self):      return f'Node({self.state}, path_cost={self.path_cost})'
    def __len__(self):       return 0 if self.parent is None else (1 + len(self.parent))
    def __lt__(self, other): return self.path_cost < other.path_cost
    
search_failure = Node('failure', path_cost=inf) # Indicates an algorithm couldn't find a solution.
    
def expand(problem, node):
    "Expand a node, generating the children nodes."
    s = node.state
    for action in problem.actions(s):
        s2 = problem.result(s, action)
        cost = node.path_cost + problem.action_cost(s, action, s2)
        yield Node(s2, node, action, cost)
        
def path_actions(node):
    "The sequence of actions to get to this node."
    if node.parent is None:
        return []  
    return path_actions(node.parent) + [node.action]

def path_states(node):
    "The sequence of states to get to this node."
    if node in (search_failure, None): 
        return []
    return path_states(node.parent) + [node.state]

# ---- cell 21
class PriorityQueue:
    """A queue in which the item with minimum key(item) is always popped first."""

    def __init__(self, items=(), key=lambda x: x): 
        self.key = key
        self.items = [] # a heap of (score, item) pairs
        for item in items:
            self.add(item)
         
    def add(self, item):
        """Add item to the queue."""
        pair = (self.key(item), item)
        heapq.heappush(self.items, pair)

    def pop(self):
        """Pop and return the item with min f(item) value."""
        return heapq.heappop(self.items)[1]
    
    def top(self): return self.items[0][1]

    def __len__(self): return len(self.items)

# ---- cell 22
class Hdict(dict):
    """A dict, but it is hashable."""
    def __hash__(self): return hash(tuple(sorted(self.items())))
    
class HCounter(Counter):
    """A Counter, but it is hashable."""
    def __hash__(self): return hash(tuple(sorted(self.items())))

# ---- cell 23
class AttrCounter(Counter):
    """A Counter, but `ctr['name']` and `ctr.name` are the same."""
    def __getattr__(self, attr):
        return self[attr]
    def __setattr__(self, attr, value):
        self[attr] = value

# ---- cell 24
class Graph(defaultdict):
    """A graph of {node: {neighboring_nodes...}}. 
    Contents can be [(A, B1, B2), ...] or {A: [B1, B2], ...}
    if directed is False, then connections both ways are inserted."""
    def __init__(self, connections, directed=True, **kwds):
        self.default_factory = set
        self.__dict__.update(**kwds)
        if not isinstance(connections, dict):
            connections = {A: Bs for (A, *Bs) in connections}
        for A in connections:
            for B in connections[A]:
                self[A].add(B)
                if not directed:
                    self[B].add(A)
            
    def arity(self, node) -> int: 
        """The number of nodes this node is connected to."""
        return len(self[node])
        
def bidirected_graph(connections: tuple[tuple]) -> dict:
    """A graph where, all connections are bidirectional."""
    return Graph(connections, directed=False)

# ---- cell 26
def tests():
    """Run tests on utility functions. Also serves as usage examples."""
    
    # PARSER

    assert parse("hello\nworld", show=0) == ('hello', 'world')
    assert parse("123\nabc7", digits, show=0) == ((1, 2, 3), (7,))
    assert truncate('hello world', 99) == 'hello world'
    assert truncate('hello world', 8)  == 'hell ...'

    assert         atoms('hello, cruel_world! 24-7') == ('hello', 'cruel_world', 24, -7)
    assert         words('hello, cruel_world! 24-7') == ('hello', 'cruel', 'world')
    assert        digits('hello, cruel_world! 24-7') == (2, 4, 7)
    assert          ints('hello, cruel_world! 24-7') == (24, -7)
    assert positive_ints('hello, cruel_world! 24-7') == (24, 7)

    # UTILITIES

    assert multimap(((i % 3), i) for i in range(9)) == {0: [0, 3, 6], 1: [1, 4, 7], 2: [2, 5, 8]}
    assert prod([2, 3, 5]) == 30
    assert total(Counter('hello, world')) == 12
    assert cover(3, 1, 4, 1, 5) == range(1, 6)
    assert minmax([3, 1, 4, 1, 5, 9]) == (1, 9)
    assert T([(1, 2, 3), (4, 5, 6)]) == [(1, 4), (2, 5), (3, 6)]
    assert the({1}) == 1
    assert split_at('hello, world', 6) == ('hello,', ' world')
    assert is_int(-42) and not is_int('one')
    assert sign(-42) == -1 and sign(0) == 0 and sign(42) == +1
    assert union([{1, 2}, {3, 4}, {5, 6}]) == {1, 2, 3, 4, 5, 6}
    assert intersection([{1, 2, 3}, {2, 3, 4}, {2, 4, 6, 8}]) == {2}
    assert clock_mod(24, 12) == 12 and 24 % 12 == 0
    assert cat(['hello', 'world']) == 'helloworld'

    # ITERTOOL RECIPES

    assert quantify(words('This is a test'), str.islower) == 3
    assert dotproduct([1, 2, 3, 4], [1000, 100, 10, 1]) == 1234
    assert list(flatten([{1, 2, 3}, (4, 5, 6), [7, 8, 9]])) == [1, 2, 3, 4, 5, 6, 7, 8, 9]
    assert append(([1, 2], [3, 4], [5, 6])) == [1, 2, 3, 4, 5, 6]
    assert list(batched(range(11), 3)) == [(0, 1, 2), (3, 4, 5), (6, 7, 8), (9, 10)]
    assert list(sliding_window('abcdefghi', 3)) == ['abc', 'bcd', 'cde', 'def', 'efg', 'fgh', 'ghi']
    assert first('abc') == 'a'
    assert first('') == None
    assert last('abc') == 'c'
    assert first_true([0, None, False, 42, 99]) == 42
    assert first_true([0, None, '', 0.0]) == False

    # POINTS

    p, q = (0, 3), (4, 0)
    assert Y_(p) == 3 and X_(q) == 4
    assert distance(p, q) == 5
    assert taxi_distance(p, q) == 7
    assert add(p, q) == (4, 3)
    assert sub(p, q) == (-4, 3)
    assert add(North, South) == (0, 0)
    
tests()
