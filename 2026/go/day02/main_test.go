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

func TestBestNext(t *testing.T) {
	cases := []struct {
		pos    int
		counts [n]int
		wantC  int
		wantOK bool
	}{
		{0, [n]int{2, 0, 2, 0, 2, 0}, 0, true}, // on r, r available → r
		{0, [n]int{0, 0, 2, 0, 2, 0}, 4, true}, // r and v empty → b
		{4, [n]int{0, 0, 2, 0, 0, 0}, 2, true}, // on b, only y left → y
		{5, [n]int{1, 0, 0, 0, 0, 0}, 0, true}, // on v, only r left (the blind-spot catcher 🙈)
		{0, [n]int{}, 0, false},                // empty army → not found
	}
	for _, c := range cases {
		gotC, gotOK := bestNext(c.pos, c.counts)
		if gotC != c.wantC || gotOK != c.wantOK {
			t.Errorf("bestNext(%d, %v) = (%d, %v), want (%d, %v)",
				c.pos, c.counts, gotC, gotOK, c.wantC, c.wantOK)
		}
	}
}

func TestTravelGreedy(t *testing.T) {
	cases := []struct {
		prog string
		want int
	}{
		{"rybryb", 32},
		{"vrvbvg", 33},
		{"groovyyoyo", 55},
		{"roygbvroygbvroygbv", 103},
	}
	for _, c := range cases {
		if got := travelGreedy(c.prog); got != c.want {
			t.Errorf("travelGreedy(%q) = %d, want %d", c.prog, got, c.want)
		}
	}
}
