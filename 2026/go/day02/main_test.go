package main

import "testing"

func TestColorIndex(t *testing.T) {
	cases := []struct {
		in   rune
		want int
	}{
		{'r', 0},
		{'v', 5},
	}
	for _, c := range cases {
		if got := colorIndex(c.in); got != c.want {
			t.Errorf("colorIndex(%q) = %d, want %d", c.in, got, c.want)
		}
	}
}

func TestDistance(t *testing.T) {
	cases := []struct{ cur, target, want int }{
		{0, 1, 1},
		{4, 1, 3},
		{5, 0, 1},
		{3, 3, 6},
	}
	for _, c := range cases {
		if got := distance(c.cur, c.target); got != c.want {
			t.Errorf("distance(%d, %d) = %d, want %d", c.cur, c.target, got, c.want)
		}
	}
}

func TestTravel(t *testing.T) {
	cases := []struct {
		prog string
		want int
	}{
		{"obbvb", 16},
		{"roygbv", 11},
		{"vbgyor", 30},
		{"vvvvvv", 35},
	}
	for _, c := range cases {
		if got := travel(c.prog); got != c.want {
			t.Errorf("travel(%q) = %d, want %d", c.prog, got, c.want)
		}
	}
}

func TestCountColors(t *testing.T) {
	want := [n]int{2, 0, 2, 0, 2, 0}
	if got := countColors("rybryb"); got != want {
		t.Errorf("countColors = %v, want %v", got, want)
	}
}
