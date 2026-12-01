// Advent of Code 2026, Day 1: Dusty Shed.
import { readFileSync } from 'node:fs'
import { join } from 'node:path'

const INPUT_FILE = join(import.meta.dirname, 'input.txt')

/** @returns {number[]} IDs, skipping blank lines. */
function parse(text) {
  return text
    .split('\n')
    .map((line) => line.trim())
    .filter((line) => line !== '')
    .map(Number)
}

/** @returns {[number, number][]} [id, count]: most common first, ties by smaller id. */
function rank(ids) {
  const counts = new Map()
  for (const id of ids) {
    counts.set(id, (counts.get(id) ?? 0) + 1)
  }
  return [...counts].sort((a, b) => b[1] - a[1] || a[0] - b[0])
}

const product = (ranked) => ranked.reduce((acc, [id]) => acc * id, 1)

function main() {
  const ranked = rank(parse(readFileSync(INPUT_FILE, 'utf8')))
  console.log('Part 1:', product(ranked.slice(0, 3)))
  console.log('Part 2:', product(ranked.slice(-3)))
}

main()
