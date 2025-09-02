mod life;

fn main() {
    life::run(
        vec![(0, 0), (1, 1), (1, 2), (2, 0), (2, 1)],
        8, 8,
        16
    );
}