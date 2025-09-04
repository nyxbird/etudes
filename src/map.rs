use std::vec;
use rand::Rng;

fn ansi_color(n: usize) -> String {
	match n {
		0 => "\x1b[31m",
		1 => "\x1b[34m",
		2 => "\x1b[32m",
		3 => "\x1b[33m",
		4 => "\x1b[35m",
		5 => "\x1b[36m",
		_ => ""
	}.to_string()
}

fn show_colors(colors: Vec<usize>) {
	for (i, &col) in colors.iter().enumerate() {
		println!("{i}: {col}");
	}
}

fn show_colored_graph(graph: &Vec<Vec<usize>>, colors: &Vec<usize>) {
	for i in 0..graph.len() {
		print!("{}{i}({})\x1b[0m-> ",
			ansi_color(colors[i]), colors[i]
		);
		for &j in graph[i].iter() {
			print!("{}{j}({})\x1b[0m, ",
				ansi_color(colors[j]), colors[j]
			);
		}
		println!();
	}
}

pub fn solve_with_max(graph: &Vec<Vec<usize>>, max_colors: usize) -> Option<Vec<usize>> {
	let mut colors = vec![0; graph.len()];
	let mut n = 0;
	while n < graph.len() {
		// backtrack
		if colors[n] >= max_colors {
			colors[n] = 0;
			if n == 0 {return None;}
			n -= 1;
			colors[n] += 1;
			continue;
		}
		let mut valid = true;
		for &i in graph[n].iter() {
			if i < n && colors[n] == colors[i] {
				valid = false;
				break;
			}
		}
		if valid {n += 1;}
		else {colors[n] += 1;}
	}
	Some(colors)
}

pub fn solve(graph: &Vec<Vec<usize>>) -> (usize, Vec<usize>) {
	for c in 1..=graph.len() {
		let res = solve_with_max(graph, c);
		// match res {
		//     Some(colors) => {return (c, colors);}
		//     None => {}
		// }
		if let Some(colors) = res {return (c, colors);}
	}
	panic!("impossible?");
}

pub fn run(graph: &Vec<Vec<usize>>) {
	let (num, colors) = solve(&graph);
	println!("{num} colors:");
	show_colored_graph(&graph, &colors);
}

pub fn run_cube() {
	run(&vec![
		vec![1, 2, 4],
		vec![0, 3, 5],
		vec![0, 6, 3],
		vec![1, 2, 7],
		vec![0, 5, 6],
		vec![1, 4, 7],
		vec![2, 4, 7],
		vec![3, 5, 6]
	]);
}

pub fn run_k4() {
	run(&vec![
		vec![1, 2, 3],
		vec![0, 2, 3],
		vec![0, 1, 3],
		vec![0, 1, 2],
	]);
}

pub fn run_petersen() {
	run(&vec![
		vec![1, 2, 3],
		vec![0, 6, 7],
		vec![0, 4, 8],
		vec![0, 5, 9],
		vec![2, 5, 7],
		vec![3, 4, 6],
		vec![1, 5, 8],
		vec![1, 4, 9],
		vec![2, 6, 9],
		vec![3, 7, 8]
	]);
}

pub fn run_complete(n: usize) {
   let mut graph = Vec::new();
   for i in 0..n {
      let mut adj = Vec::new();
      for j in 0..n {
         if j != i {adj.push(j);}
      }
      graph.push(adj);
   }
	run(&graph);
}

pub fn run_rand(n: usize, p: f64) {
   let mut rng = rand::rng();
   let mut graph = vec![Vec::new(); n];
   for i in 0..n {
      for j in i..n {
         if j == i {continue;}
         if rng.random_bool(p) {
            graph[i].push(j);
            graph[j].push(i);
         }
      }
   }
	run(&graph);
}