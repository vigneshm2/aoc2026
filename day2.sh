#!/bin/zsh

. ./lib.sh

file=day2_input.txt
expanded=$(fold -w1 "$file" | tr 'roygbv' '612345')
printf 'Expanded input has %s lines\n' $(line_count <<< "$expanded")
calc_diff() {
	awk '{print $0 - prev} {prev=$0}' | sed 's/0/6/g;s/-/6-/g' | paste -sd'+' | bc
}

printf 'Answer: %s\n' $(calc_diff <<< "$expanded")

printf 'Answer Part 2: %s\n' $(sort -r <<< "$expanded" | calc_diff)


