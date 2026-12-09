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
    assert!(left.col < right.col);
    assert!(left.row <= right.row);
    let rside = right.row - left.row;
    let cside = right.col - left.col;
    let bl = Point {
        row: left.row + cside,
        col: left.col - rside,
    };
    let br = Point {
        row: right.row + cside,
        col: right.col - rside,
    };
    left.check_grid(grid) && right.check_grid(grid) && bl.check_grid(grid) && br.check_grid(grid)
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
    for row1 in 0..grid.len() {
        for row2 in row1..grid.len() {
            for col1 in 0..grid[0].len() {
                for col2 in (col1 + 1)..grid[0].len() {
                    if has_square(
                        &grid,
                        Point {
                            row: row1 as i32,
                            col: col1 as i32,
                        },
                        Point {
                            row: row2 as i32,
                            col: col2 as i32,
                        },
                    ) {
                        total += 1;
                    }
                }
            }
        }
    }
    println!("Total squares: {total}");
}
