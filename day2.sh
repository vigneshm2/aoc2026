#!/bin/zsh

. ./lib.sh

file=day2_input.txt
expanded=$(fold -w1 "$file")
printf 'Expanded input has %s lines\n' $(line_count <<< "$expanded")
calc() {
	tr 'roygbv' '612345' | awk '{print $0 - prev} {prev=$0}' | sed 's/0/6/g;s/-/6-/g' | paste -sd'+' | bc
}

printf 'Answer: %s\n' $(calc <<< "$expanded")
