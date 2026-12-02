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

func main() {}
