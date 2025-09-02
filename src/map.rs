use std::vec;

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
        match res {
            Some(colors) => {return (c, colors);}
            None => {}
        }
    }
    panic!("impossible?");
}

pub fn test(graph: &Vec<Vec<usize>>) {
    let (num, colors) = solve(&graph);
    println!("{num} colors:");
    show_colored_graph(&graph, &colors);
}

pub fn cube_test() {
    test(&vec![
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

pub fn k4_test() {
    test(&vec![
        vec![1, 2, 3],
        vec![0, 2, 3],
        vec![0, 1, 3],
        vec![0, 1, 2],
    ]);
}

pub fn petersen_test() {
    test(&vec![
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
