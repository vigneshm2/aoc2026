#!/bin/zsh

. "./lib.sh"

file=day1_input.txt
printf 'Input has %s lines.\n' $(line_count < "$file")

top5=$(sort $file | uniq -c | sort -r | head -n 5)
printf 'Top 5 items:\n%s\n' "$top5"

top3=$(head -n 3 <<< "$top5" | awk '{print $2}' | paste -s -d'*')
printf 'Top 3: %s\n' "$top3"
printf 'Answer: %s\n' $(bc <<< "$top3")

# Part 2

bot5=$(sort $file | uniq -c | sort | head -n 5)
printf 'Bot 5 items:\n%s\n' "$bot5"

bot3=$(head -n 3 <<< "$bot5" | awk '{print $2}' | paste -s -d'*')
printf 'Bot 3: %s\n' "$bot3"
printf 'Answer: %s\n' $(bc <<< "$bot3")
