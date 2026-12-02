COLORS = "roygbv"
N = len(COLORS)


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