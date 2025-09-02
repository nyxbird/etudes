use std::vec;

fn show_grid(grid: &Vec<Vec<bool>>) {
    println!("\n");
    print!("\x1b[2J\x1b[H");
    print!("┌");
    for _ in 0..2*grid[0].len()+1 {
        print!("─");
    }
    println!("┐");
    for row in grid.iter() {
        print!("│ ");
        for cell in row.iter() {
            if *cell {print!("⏺ ");}
            else {print!("· ")}
        }
        println!("│");
    }
    print!("└");
    for _ in 0..2*grid[0].len()+1 {
        print!("─");
    }
    println!("┘");
}

fn neighbor_count(i: usize, j: usize, grid: &Vec<Vec<bool>>) -> u8 {
    let mut count = 0;
    for di in -1i32..=1 {
        for dj in -1i32..=1 {
            if di==0 && dj==0 {continue;}
            let val = 
                grid
                .get((di+i as i32) as usize)
                .map(|r : &Vec<bool>|
                    r.get((dj+j as i32) as usize)
                    .unwrap_or(&false)
                ).unwrap_or(&false);
            if *val {count += 1;}
        }
    }
    return count;
}

fn step(grid: &mut Vec<Vec<bool>>) {
    let orig = grid.clone();
    for i in 0..grid.len() {
        for j in 0..grid.len() {
            let n = neighbor_count(i, j, &orig);
            if grid[i][j] && (n < 2 || n > 3) {
                grid[i][j] = false;
            }
            else if !grid[i][j] && n == 3 {
                grid[i][j] = true;
            }
        }
    }
}

pub fn run(cells: Vec<(usize, usize)>, h: usize, w: usize, steps: u32) {
    let mut grid = vec![vec![false; w]; h];
    for cell in cells {
        grid[cell.0][cell.1] = true;
    }
    show_grid(&grid);
    for _ in 0..steps {
        step(&mut grid);
        show_grid(&grid);
    }
}