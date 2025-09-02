use std::vec;
use rand::Rng;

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

pub fn run(n: usize) {
    let table = robin_table(n);
    show_table(&table);
    print!("robin: ");
    show_order(robin_order(&table));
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