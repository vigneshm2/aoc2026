use std::io::Read;
use std::str::FromStr;

#[derive(Debug, Clone)]
enum Op {
    Append(i32),
    Multiply(i32),
    Divide(i32),
    Replace(i32, i32),
    Octal,
    Backspace,
}

impl Op {
    fn apply(&self, inp: i32) -> i32 {
        match *self {
            Op::Multiply(x) => x * inp,
            Op::Divide(x) => inp / x,
            Op::Append(x) => inp * 10 + x,
            Op::Backspace => inp / 10,
            Op::Octal => {
                let mut res = 0;
                let mut inpc = inp;
                let mut pow10 = 1;
                while inpc > 0 {
                    let dig = inpc % 8;
                    res += dig * pow10;
                    pow10 *= 10;
                    inpc /= 8;
                }
                res
            }
            Op::Replace(x, y) => {
                if x == 0 && inp == 0 {
                    return y;
                }
                let mut inpc = inp;
                let mut res = 0;
                let mut pow10 = 1;
                while inpc > 0 {
                    let mut dig = inpc % 10;
                    if dig == x {
                        dig = y;
                    }
                    res += dig * pow10;
                    pow10 *= 10;
                    inpc /= 10;
                }
                res
            }
        }
    }
}

impl FromStr for Op {
    type Err = Box<dyn std::error::Error>;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.as_bytes() {
            b"[oct]" => Ok(Self::Octal),
            b"[bksp]" => Ok(Self::Backspace),
            [b'[', b'*', rest @ .., b']'] => {
                let x: i32 = str::from_utf8(rest)?.parse()?;
                Ok(Self::Multiply(x))
            }
            [b'[', b'/', rest @ .., b']'] => {
                let x: i32 = str::from_utf8(rest)?.parse()?;
                Ok(Self::Divide(x))
            }
            [b'[', rest @ .., b']'] => match str::from_utf8(rest)?.split_once("->") {
                None => {
                    let x: i32 = str::from_utf8(rest)?.parse()?;
                    Ok(Self::Append(x))
                }
                Some((sx, sy)) => {
                    let x: i32 = sx.parse()?;
                    let y: i32 = sy.parse()?;
                    Ok(Self::Replace(x, y))
                }
            },

            _ => Err("Parse Error".into()),
        }
    }
}

use std::collections::HashSet;

fn main() {
    let mut input = String::new();
    std::io::stdin()
        .read_to_string(&mut input)
        .expect("Failed to read input");

    let instr: Vec<Op> = input
        .split_ascii_whitespace()
        .map(Op::from_str)
        .collect::<Result<_, _>>()
        .expect("Parse Failed");

    let mut curr_set: HashSet<i32> = HashSet::from([0]);
    let mut changed = true;
    while changed {
        let mut new_set: HashSet<i32> = HashSet::new();
        for x in &curr_set {
            for op in &instr {
                let res = op.apply(*x);
                if res < 10000 {
                    new_set.insert(res);
                }
            }
        }
        // println!("{new_set:?}");
        if curr_set.len() == new_set.len() {
            changed = false;
        }
        curr_set = new_set;
    }
    let total: i32 = curr_set.iter().sum();
    println!("{total}")
}
