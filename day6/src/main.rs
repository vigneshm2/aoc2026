use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::collections::HashMap;
use std::collections::HashSet;
use std::io::Read;

type Graph = HashMap<usize, HashSet<usize>>;
const INF: i32 = i32::MAX;

fn dijkstra(source: &usize, graph: &Graph) -> HashMap<usize, i32> {
    let mut distances = HashMap::new();

    let mut pq: BinaryHeap<Reverse<(i32, usize)>> = BinaryHeap::new();
    pq.push(Reverse((0, *source)));

    while let Some(Reverse((d, v))) = pq.pop() {
        if d < *distances.get(&v).unwrap_or(&INF) {
            // distances.entry(v).insert_entry(d);
            distances.insert(v, d);
            for u in graph.get(&v).unwrap() {
                pq.push(Reverse((d + 1, *u)));
            }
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

    let mut corners: Vec<usize> = vec![];
    let mut cornerdists: Vec<HashMap<usize, i32>> = vec![];
    for (v, list) in &graph {
        if list.len() == 2 {
            corners.push(*v);
            let dist = dijkstra(v, &graph);
            cornerdists.push(dist);
        }
    }

    let mut center: Option<usize> = None;
    for &v in graph.keys() {
        let vdist = cornerdists[0][&v];
        if cornerdists
            .iter()
            .skip(1)
            .all(|dist| *dist.get(&v).unwrap() == vdist)
        {
            center = Some(v);
            break;
        }
    }
    println!("Center: {center:?}");
}
