// Advent of Code 2026, Day 1: Dusty Shed.

const INPUT_FILE = new URL("./input.txt", import.meta.url);

type Ranked = [id: number, count: number][];

function parse(text: string): number[] {
  return text
    .split("\n")
    .map((line) => line.trim())
    .filter((line) => line !== "")
    .map(Number);
}

function rank(ids: number[]): Ranked {
  const counts = new Map<number, number>();
  for (const id of ids) {
    counts.set(id, (counts.get(id) ?? 0) + 1);
  }
  return [...counts].sort((a, b) => b[1] - a[1] || a[0] - b[0]);
}

function product(ranked: Ranked): number {
  return ranked.reduce((acc, [id]) => acc * id, 1);
}

function main(): void {
  const ranked = rank(parse(Deno.readTextFileSync(INPUT_FILE)));
  console.log("Part 1:", product(ranked.slice(0, 3)));
  console.log("Part 2:", product(ranked.slice(-3)));
}

if (import.meta.main) {
  main();
}
