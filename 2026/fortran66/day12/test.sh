#!/bin/sh
# Builds the FORTRAN 66 program and checks it against the puzzle's example.
set -e
gfortran -std=legacy -fimplicit-none -O2 -o day12 day12.f
./day12 < example.txt > example.out
cat example.out
grep -Eq 'LEVEL +0 EXACT +40\. FAST +40\.' example.out
grep -Eq 'PART 1: +19472200\.' example.out
echo "all checks passed"