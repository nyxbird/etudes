#![allow(dead_code)]
mod life;
mod map;
// mod win;
// mod rich;
mod maze;

fn main() {
    // win::run(4);
    // maze::run(30, 20);
    // map::run_complete(10);
    map::run_rand(12, 0.5);
}