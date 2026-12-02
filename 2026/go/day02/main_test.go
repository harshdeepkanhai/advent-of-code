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
