"""Advent of Code 2026, Day 1: Dusty Shed."""

from collections import Counter
from math import prod
from pathlib import Path

INPUT_FILE = Path(__file__).parent / "input.txt"


def parse(text: str) -> list[int]:
    """Return the IDs, skipping blank lines."""
    return [int(line) for line in text.splitlines() if line.strip()]


def rank(ids: list[int]) -> list[tuple[int, int]]:
    """Return (id, count) pairs: most common first, ties by smaller id."""
    counts = Counter(ids)
    return sorted(counts.items(), key=lambda pair: (-pair[1], pair[0]))


def part1(ranked: list[tuple[int, int]]) -> int:
    return prod(id_ for id_, _ in ranked[:3])


def part2(ranked: list[tuple[int, int]]) -> int:
    return prod(id_ for id_, _ in ranked[-3:])


def main() -> None:
    ranked = rank(parse(INPUT_FILE.read_text()))
    print("Part 1:", part1(ranked))
    print("Part 2:", part2(ranked))


if __name__ == "__main__":
    main()
