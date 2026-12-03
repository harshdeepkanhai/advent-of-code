from itertools import pairwise
from pathlib import Path


COLORS = "roygbv"
N = len(COLORS)

def best_next(pos: int, counts: list[int]) -> int | None:
    """
    >>> best_next(0, [2, 0, 2, 0, 2, 0])
    0
    >>> best_next(0, [0, 0, 2, 0, 2, 0])
    4
    >>> best_next(4, [0, 0, 2, 0, 0, 0])
    2
    >>> best_next(5, [1, 0, 0, 0, 0, 0])
    0
    >>> best_next(0, [0] * N) is None
    True
    """
    candidates = ((pos - k) % N for k in range(len(counts)))
    return next((c for c in candidates if counts[c] > 0), None)

def color_index(c: str) -> int:
    """
    >>> color_index("r")
    0
    >>> color_index("v")
    5
    """
    return COLORS.index(c)

def distance(cur: int, target: int) -> int:
    """
    >>> distance(0, 1)
    1
    >>> distance(4, 1)
    3
    >>> distance(5, 0)
    1
    >>> distance(3, 3)
    6
    """
    return (target - cur - 1) % N + 1

def travel(program: str) -> int:
    """
    >>> travel("obbvb")
    16
    >>> travel("roygbv")
    11
    >>> travel("vbgyor")
    30
    >>> travel("vvvvvv")
    35
    """
    stops = [0] + [color_index(ch) for ch in program.strip()]
    return sum(distance(a, b) for a, b in pairwise(stops))

def count_colors(program: str) -> list[int]:
    """
    >>> count_colors("rybryb")
    [2, 0, 2, 0, 2, 0]
    """
    counts = [0] * N
    for ch in program.strip():
        counts[color_index(ch)] += 1
    return counts

def travel_greedy(program: str) -> int:
    """
    >>> travel_greedy("rybryb")
    32
    >>> travel_greedy("vrvbvg")
    33
    >>> travel_greedy("groovyyoyo")
    55
    >>> travel_greedy("roygbvroygbvroygbv")
    103
    """
    counts = count_colors(program)
    pos = total = 0
    while (target := best_next(pos, counts)) is not None:
        total += distance(pos, target)
        counts[target] -= 1
        pos = target
    return total

if __name__ == "__main__":
    text = (Path(__file__).parent / "input.txt").read_text()
    print("Part 1:", travel(text))
    print("Part 2:", travel_greedy(text))
