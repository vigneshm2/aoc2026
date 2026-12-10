use std::io::Read;

fn test_len(s: &str, l: usize) -> bool {
    let cs: Vec<char> = s.chars().collect();
    // s[i+l*k] must all be same or ?
    for i in 0..l {
        let mut curr: char = '?'; // check s[i+l*k]
        let mut i_ok = true;
        for j in (i..cs.len()).step_by(l) {
            if cs[j] != '?' {
                // = '?', dont care
                if cs[j] != curr {
                    if curr == '?' {
                        curr = cs[j];
                    } else {
                        i_ok = false;
                        break;
                    }
                }
            }
        }
        if !i_ok {
            return false;
        }
    }
    true
}

fn score(s: &str) -> i32 {
    for len in 1..=s.len() {
        if test_len(s, len) {
            return len as i32;
        }
    }
    panic!("shouldnt happen")
}

fn main() {
    let mut input = String::new();
    std::io::stdin()
        .read_to_string(&mut input)
        .expect("Failed to read input");

    let total: i32 = input.lines().map(score).sum();
    println!("total: {total}");

    let part2_concat: String = input.lines().collect();
    let len = part2_concat.len();
    println!("gonna do len {len}");
    let part2: i32 = score(&part2_concat);
    println!("part2: {part2}");
}
