use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::collections::HashMap;
use std::collections::HashSet;
use std::io::Read;

type Graph = HashMap<usize, HashSet<usize>>;
type Dist = HashMap<usize, i32>;
const INF: i32 = i32::MAX;

fn dijkstra(source: usize, graph: &Graph) -> Dist {
    let mut distances = HashMap::new();

    let mut pq: BinaryHeap<Reverse<(i32, usize)>> = BinaryHeap::new();
    pq.push(Reverse((0, source)));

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

fn coords(source: usize, side: i32, c0: &Dist, c1: &Dist) -> (i32, i32) {
    // c0 d = x+y
    // c1 d = n-x+y
    let d0 = c0[&source];
    let d1 = c1[&source];
    let y = (d0 + d1 - side) / 2;
    (d0 - y + 1, y + 1)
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
        lists.split(',').map(|l| l.parse().unwrap()).for_each(|v| {
            graph.entry(u).or_default().insert(v);
            graph.entry(v).or_default().insert(u);
        });
    }

    let mut cornerdists: Vec<Dist> = vec![];
    let mut corners: Vec<usize> = vec![];
    for (v, list) in &graph {
        if list.len() == 2 {
            corners.push(*v);
            let dist = dijkstra(*v, &graph);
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
    println!("Corners: {corners:?}");
    println!("Center: {center:?}");

    let c0 = corners[0];
    let mut c3_idx = 0;
    let mut c3d = 0;
    for (idx, c) in corners.iter().enumerate() {
        let d = cornerdists[idx][&c0];
        if d > c3d {
            c3_idx = idx;
            c3d = d;
        }
        println!("{c0} {c} = {d}");
    }
    let c3 = corners[c3_idx];
    let n = c3d / 2;
    println!("{c0} opposite {c3} ({c3_idx})");

    corners.swap(2, c3_idx);
    cornerdists.swap(2, c3_idx);

    println!("Corners: {corners:?}");
    for idx1 in 0..4 {
        for d in 0..=1i32 {
            let idx2 = (idx1 + 2 * d - 1 + 4) % 4;
            for v in [1, 2, 3, 2026] {
                let coord = coords(
                    v,
                    n,
                    &cornerdists[idx1 as usize],
                    &cornerdists[idx2 as usize],
                );
                print!("{v} -> {coord:?} ");
            }
            println!();
        }
    }
    // gold = 1 -> (28, 5) 2 -> (10, 34) 3 -> (37, 10) 2026 -> (26, 32)
}
