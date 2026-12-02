package main

import (
	"fmt"
	"strings"
)

const colors = "roygbv"

func colorIndex(c rune) int {
	i := strings.IndexRune(colors, c)
	if i == -1 {
		panic(fmt.Sprintf("unknown color %q", c))
	}
	return i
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

func main() {}
