#!/bin/zsh

. ./lib.sh

file=day2_input.txt
expanded=$(fold -w1 "$file")
tmplog <<< "$expanded"
printf 'Expanded input has %s lines\n' $(line_count <<< "$expanded")
translated=$(tr '
