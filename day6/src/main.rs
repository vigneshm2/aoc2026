use std::collections::BinaryHeap;
use std::collections::HashMap;
use std::collections::HashSet;
use std::io::Read;

type Graph = HashMap<usize, HashSet<usize>>;

fn dijkstra(source: usize, graph: &Graph) -> HashMap<usize, i32> {
    let mut distances = HashMap::new();

    let mut pq: BinaryHeap<(i32, usize)> = BinaryHeap::new();
    pq.push((0, source));

    while !pq.is_empty() {
        let (d, v) = pq.pop().unwrap();
        distances.insert(v, d);
        for u in graph.get(&v).unwrap() {
            pq.push((d + 1, *u));
        }
    }

    distances
}

fn main() {
    let mut input = String::new();
    std::io::stdin()
        .read_to_string(&mut input)
        .expect("Failed to read input");

    let mut graph: Graph = HashMap::new();

    for line in input.lines() {
        let (us, lists) = line.split_once('-').unwrap();
        let u: usize = us.parse().unwrap();
        let list: Vec<usize> = lists.split(',').map(|u| u.parse().unwrap()).collect();
        for v in list {
            graph.entry(u).or_default().insert(v);
            graph.entry(v).or_default().insert(u);
        }
    }

    //println!("{graph:#?}");

    let mut corners: Vec<usize> = vec![];
    for (v, list) in graph {
        if list.len() == 2 {
            corners.push(v);
        }
    }
    println!("Corners: {corners:?}");
}
