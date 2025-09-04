use rand::Rng;

struct Player {
    fact: u32,
    auto: u32, 
    rmu: u32,
    fiu: u32,
    cash: u32,
    bankrupt: bool
}

struct Bank {
    level: u8
}

// fn update_bank_level(bank: &mut Bank) {
//     [4, ]
// }

fn pay_expenses(player: &mut Player) {
    let cost =
        300*player.rmu +
        500*player.fiu +
        1000*player.fact +
        1500*player.auto;
    if player.cash >= cost {
        player.cash -= cost;
    }
    else {
        player.cash = 0;
        player.bankrupt = true;
    }
}

fn month(players: &mut Vec<Player>, senior: usize) {
    for p in players.iter_mut() {
        pay_expenses(p);
    }

}