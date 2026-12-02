package main

import (
	"fmt"
	"os"
	"strings"
)

const colors = "roygbv"
const n = len(colors)

func bestNext(pos int, counts [n]int) (int, bool) {
	for j := n; j >= 1; j-- {
		c := (pos + j) % n
		if counts[c] > 0 {
			return c, true
		}
	}
	return 0, false
}

func colorIndex(c rune) int {
	i := strings.IndexRune(colors, c)
	if i == -1 {
		panic(fmt.Sprintf("unknown color %q", c))
	}
	return i
}

func countColors(program string) [n]int {
	var counts [n]int
	for _, ch := range strings.TrimSpace(program) {
		counts[colorIndex(ch)]++
	}
	return counts
}

func distance(cur, target int) int {
	return (target+5-cur)%6 + 1
}

func travel(program string) int {
	pos := 0
	total := 0
	for _, ch := range strings.TrimSpace(program) {
		target := colorIndex(ch)
		total += distance(pos, target)
		pos = target
	}
	return total
}

func travelGreedy(program string) int {
	counts := countColors(program)
	pos, total := 0, 0
	for {
		target, ok := bestNext(pos, counts)
		if !ok {
			break
		}
		total += distance(pos, target)
		counts[target]--
		pos = target
	}
	return total
}

func main() {
	data, err := os.ReadFile("input.txt")
	if err != nil {
		panic(err)
	}
	fmt.Println("Part 1:", travel(string(data)))
	fmt.Println("Part 2:", travelGreedy(string(data)))
}
