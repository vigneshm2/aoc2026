use std::io::Read;

fn has_square_2(grid: &[Vec<bool>], left: (usize, usize), right: (usize, usize)) -> bool {
    assert_eq!(left.0, right.0);
    let row = left.0;
    let side = right.1 - left.1;
    if row + side >= grid.len() {
        false
    } else {
        grid[row + side][left.1] && grid[row + side][right.1]
    }
}

fn has_square(grid: &[Vec<bool>], row: usize, left: usize, right: usize) -> bool {
    let side = right - left;
    if row + side >= grid.len() {
        false
    } else {
        grid[row + side][left] && grid[row + side][right]
    }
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
                if row[i] && row[j] && has_square_2(&grid, (rowidx, i), (rowidx, j)) {
                    total += 1;
                }
                // if row[i] && row[j] && has_square(&grid, rowidx, i, j) {
                //     total += 1;
                // }
            }
        }
    }
    println!("Total squares: {total}");
}
