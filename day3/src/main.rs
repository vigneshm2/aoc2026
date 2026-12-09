use std::io::Read;

#[derive(Debug, Clone, Copy)]
struct Point {
    row: i32,
    col: i32,
}

impl Point {
    fn check_grid(&self, grid: &[Vec<bool>]) -> bool {
        if self.row < 0
            || self.col < 0
            || self.row >= grid.len() as i32
            || self.col >= grid[0].len() as i32
        {
            return false;
        }
        let x = usize::try_from(self.row).expect("row should be nonneg");
        let y = usize::try_from(self.col).expect("col should be nonneg");
        grid[x][y]
    }
}

fn has_square(grid: &[Vec<bool>], left: Point, right: Point) -> bool {
    assert_eq!(left.row, right.row);
    assert!(left.col < right.col);
    assert!(left.row <= right.row);
    let rside = right.row - left.row;
    let cside = right.col - left.col;
    let bl = Point {
        row: left.row + cside,
        col: left.col - rside,
    };
    let br = Point {
        row: right.row + rside,
        col: right.col - cside,
    };
    if bl.check_grid(grid) && br.check_grid(grid) {
        println!("Square: {left:?} {right:?}");
        println!("        {bl:?} {br:?}");
    }
    bl.check_grid(grid) && br.check_grid(grid)
}

fn main() {
    let mut input = String::new();
    std::io::stdin()
        .read_to_string(&mut input)
        .expect("Failed to read input");

    let grid: Vec<Vec<bool>> = input
        .lines()
        .map(|line| line.chars().map(|ch| ch == '#').collect())
        .collect();
    let mut total = 0;
    for (rowidx, row) in grid.iter().enumerate() {
        for i in 0..row.len() {
            for j in (i + 1)..row.len() {
                if row[i]
                    && row[j]
                    && has_square(
                        &grid,
                        Point {
                            row: rowidx as i32,
                            col: i as i32,
                        },
                        Point {
                            row: rowidx as i32,
                            col: j as i32,
                        },
                    )
                {
                    total += 1;
                }
            }
        }
    }
    println!("Total squares: {total}");
}
