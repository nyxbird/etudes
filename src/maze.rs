use std::vec;
use rand::{Rng, seq::IndexedRandom};

struct Maze {
   width: usize,
   height: usize,
   // walls
   rights: Vec<Vec<bool>>,
   downs: Vec<Vec<bool>>
}

fn gen_maze(width: usize, height: usize) -> Maze {
   let mut rng = rand::rng();
   let mut rights = vec![vec![false; width-1]; height];
   let mut downs = vec![vec![false; width]; height-1];

   let mut seen = vec![vec![false; width]; height];
   let mut stack = Vec::new();
   stack.push((0i32, 0i32));
   seen[0][0] = true;

   while !stack.is_empty() {
      let &cell = stack.last().unwrap();
      let adj = vec![
         (cell.0-1, cell.1),
         (cell.0, cell.1+1),
         (cell.0+1, cell.1),
         (cell.0, cell.1-1)
      ];

      let idxs = (0..4).filter(|&i|{
         adj[i].0>=0 && adj[i].0<height as i32 &&
         adj[i].1>=0 && adj[i].1<width as i32 &&
         !seen[adj[i].0 as usize][adj[i].1 as usize]
      }).collect::<Vec<_>>();

      if !idxs.is_empty() {
         let &i = idxs.choose(&mut rng).unwrap();
         let next = adj[i];
         seen[next.0 as usize][next.1 as usize] = true;
         stack.push(next);
         match i {
            0 => {downs[cell.0 as usize-1][cell.1 as usize] = true;},
            1 => {rights[cell.0 as usize][cell.1 as usize] = true;},
            2 => {downs[cell.0 as usize][cell.1 as usize] = true;},
            3 => {rights[cell.0 as usize][cell.1 as usize-1] = true;},
            _ => {}
         }
      }
      else {
         stack.pop();
      }
   }

   Maze {
      width: width,
      height: height,
      rights,
      downs: downs
   }
}

fn rand_grid(width: usize, height: usize) -> Maze {
   let mut rng = rand::rng();
   let mut rights = vec![vec![false; width-1]; height];
   let mut downs = vec![vec![false; width]; height-1];

   for y in 0..height {
      for x in 0..width-1 {
         rights[y][x] = rng.random();
      }
   }
   for y in 0..height-1 {
      for x in 0..width {
         downs[y][x] = rng.random();
      }
   }
   Maze {
      width: width,
      height: height,
      rights,
      downs: downs
   }
}

fn corner_char(above: bool, right: bool, below: bool, left: bool) -> char {
   let id: usize =
      if above {8} else {0}+
      if right {4} else {0}+
      if below {2} else {0}+
      if left  {1} else {0};
   return [
      '┼', '├', '┴', '└',
      '┤', '│', '┘', '╵',
      '┬', '┌', '─', '╶',
      '┐', '╷', '╴', ' ',
   ][id];
}

fn show_maze(maze: &Maze) {
   let mut rights = maze.rights.clone();
   for y in 0..maze.height {
      rights[y].insert(0, false);
      rights[y].push(false);
   }
   rights.insert(0, vec![true; maze.width+1]);
   rights.push(vec![true; maze.width+1]);

   let mut downs = maze.downs.clone();
   downs.insert(0, vec![false; maze.width]);
   downs.push(vec![false; maze.width]);
   for y in 0..maze.height+1 {
      downs[y].insert(0, true);
      downs[y].push(true);
   }

   downs[0][1] = true;
   downs[maze.height][maze.width] = true;

   for y in 0..=maze.height {
      for x in 0..=maze.width {
         print!("{}", corner_char(
            rights[y][x],
            downs[y][x+1],
            rights[y+1][x],
            downs[y][x]
         ));
         if downs[y][x+1] {print!(" ");}
         else {print!("─")}
      }
      println!();
   }
}

pub fn run(w: usize, h: usize) {
   let maze = gen_maze(w, h);
   show_maze(&maze);
}



