use std::collections::HashMap;
use std::collections::VecDeque;
use std::fmt::Debug;
use std::fmt::Formatter;
use std::io::Read;
use std::str::FromStr;

#[derive(Clone, Copy)]
struct Point {
    x: i32,
    y: i32,
}

#[derive(Debug)]
enum Rule {
    Known(Point),
    From(String, Point),
    Between(String, String),
}

impl Debug for Point {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{},{}", self.x, self.y)
    }
}

impl FromStr for Point {
    type Err = Box<dyn std::error::Error>;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.split_once(',') {
            None => Err("No , found".into()),
            Some((xs, ys)) => Ok(Point {
                x: xs.parse()?,
                y: ys.parse()?,
            }),
        }
    }
}
impl FromStr for Rule {
    type Err = Box<dyn std::error::Error>;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if let Some(ps) = s.strip_prefix("at ") {
            Ok(Self::Known(Point::from_str(ps)?))
        } else if let Some(rest) = s.strip_prefix("between ") {
            let (ls, rs) = rest.split_once(" and ").ok_or("no and found")?;
            Ok(Self::Between(ls.to_string(), rs.to_string()))
        } else {
            let (ls, rs) = s.split_once(" from ").ok_or("no from")?;
            Ok(Self::From(rs.to_string(), Point::from_str(ls)?))
        }
    }
}

fn main() {
    let mut input = String::new();
    std::io::stdin()
        .read_to_string(&mut input)
        .expect("Failed to read input");

    let mut instrs: HashMap<String, Rule> = HashMap::new();

    input.lines().for_each(|line| {
        let (loc, instr) = line.split_once(" is ").unwrap();
        instrs.insert(loc.to_string(), Rule::from_str(instr).unwrap());
    });
    // println!("{instrs:?}");

    let mut knowns: HashMap<String, Point> = HashMap::new();
    let mut stack: VecDeque<String> = VecDeque::new();
    stack.push_front(String::from("SHOVEL"));
    while let Some(loc) = stack.pop_front() {
        if !knowns.contains_key(&loc) {
            if let Some(rule) = instrs.get(&loc) {
                if let Some(p) = match rule {
                    Rule::Known(p) => Some(*p),
                    Rule::From(loc2, p) => {
                        if let Some(p2) = knowns.get(loc2) {
                            Some(Point {
                                x: p.x + p2.x,
                                y: p.y + p2.y,
                            })
                        } else {
                            stack.push_front(loc.clone());
                            stack.push_front(loc2.clone());
                            None
                        }
                    }
                    Rule::Between(loc2, loc3) => {
                        if knowns.contains_key(loc2) && knowns.contains_key(loc3) {
                            let p2 = knowns.get(loc2).unwrap();
                            let p3 = knowns.get(loc3).unwrap();
                            Some(Point {
                                x: (p2.x + p3.x) / 2,
                                y: (p2.y + p3.y) / 2,
                            })
                        } else {
                            stack.push_front(loc.clone());
                            stack.push_front(loc2.clone());
                            stack.push_front(loc3.clone());
                            None
                        }
                    }
                } {
                    knowns.insert(loc, p);
                }
            } else {
                panic!("No instruction for key {loc}")
            }
        }
    }
    const DUMMY: Point = Point {
        x: i32::MAX,
        y: i32::MAX,
    };
    let shovel = knowns.get("SHOVEL").unwrap_or(&DUMMY);
    println!("Shovel: {shovel:?}");
}
