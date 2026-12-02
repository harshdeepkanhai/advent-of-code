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