// unfinished
use std::vec;
use rand::{seq::SliceRandom, Rng};

fn show_table(table: &Vec<Vec<bool>>) -> () {
    for row in table.iter() {
        for &win in row.iter() {
            if win {print!("X ");}
            else {print!("- ");}
        }
        println!();
    }
}

fn show_order(order: Vec<usize>) {
    for i in order {
        print!("{i} ");
    }
    println!();
}

fn robin_table(n : usize) -> Vec<Vec<bool>> {
    let num = 2usize.pow(n as u32);
    let mut table = vec![vec![false; num]; num];
    let mut rng = rand::rng();
    for i in 0..num {
        for j in i+1..num {
            let win = rng.random::<f32>() <
                0.5 + ((j-i) as f32)/(num as f32);
            table[i][j] = win;
            table[j][i] = !win;
        }
    }
    table
}

fn elim_order(table: &Vec<Vec<bool>>) -> Vec<usize> {
    let mut losses: Vec<usize> = vec![0; table.len()];
    let mut rounds: Vec<Vec<usize>> = Vec::new();
    let mut players = Vec::from_iter(0..table.len());
    players.shuffle(&mut rand::rng());
    while players.len() > 1 {
        rounds.push(Vec::new());
        let p2 = players.clone();
        let pairs = p2.chunks(2);
        players = Vec::new();
        for pair in pairs {
            let win = table[pair[0]][pair[1]];
            let winner = if win {pair[0]} else {pair[1]};
            let loser = if win{pair[1]} else {pair[0]};
            losses[loser] = winner;
            rounds.last_mut().unwrap().push(loser);
            players.push(winner);
        }
    }
    let mut order = Vec::new();
    order.push(players[0]);
    for round in rounds.iter_mut().rev() {
        round.sort_by(|&i, &j|{losses[i].cmp(&losses[j])});
        order.append(round);
    }
    order
}

pub fn run(n: usize) {
    let table = robin_table(n);
    show_table(&table);
    println!("robin: {:?}", robin_order(&table));
    println!("elim: {:?}", elim_order(&table));
}

// fn wins(table: &Vec<Vec<bool>>) -> Vec<usize> {
//     let mut wins = vec![0usize; table.len()];
//     for (i, row) in table.iter().enumerate() {
//         for &win in row {
//             if win {wins[i] += 1;}
//         }
//     }
//     wins
// }

fn robin_order(table: &Vec<Vec<bool>>) -> Vec<usize> {
    let mut wins = vec![0usize; table.len()];
    for (i, row) in table.iter().enumerate() {
        for &win in row {
            if win {wins[i] += 1;}
        }
    }
    let mut order = Vec::from_iter(0..table.len());
    order.sort_by(|&i, &j|{
        wins[j].cmp(&wins[i])
    });
    order
}