package main

import (
	"fmt"
	"os"
	"sort"
	"strconv"
	"strings"
)

type pair struct {
	id    uint64
	count int
}

func main() {
	data, err := os.ReadFile("input.txt")
	if err != nil {
		panic(err)
	}
	counts := make(map[uint64]int)
	for _, line := range strings.Split(string(data), "\n") {
		line = strings.TrimSpace(line)
		if line == "" {
			continue
		}
		id, err := strconv.ParseUint(line, 10, 64)
		if err != nil {
			panic(err)
		}
		counts[id]++
	}
	var v []pair
	for id, c := range counts {
		v = append(v, pair{id, c})
	}
	sort.Slice(v, func(i, j int) bool {
		if v[i].count != v[j].count {
			return v[i].count < v[j].count
		}
		return v[i].id > v[j].id
	})
	part1 := uint64(1)
	for _, p := range v[len(v)-3:] {
		part1 *= p.id
	}
	part2 := uint64(1)
	for _, p := range v[:3] {
		part2 *= p.id
	}
	fmt.Println("Part 1:", part1)
	fmt.Println("Part 2:", part2)
}
