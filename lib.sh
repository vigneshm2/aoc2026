#!/bin/zsh

line_count(){
	echo $(wc -l | awk '{print $1}')
}

tmplog(){
	cat > ".tmp.txt"
}
