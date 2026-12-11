use std::time::Instant;

mod p1;
mod p2;

fn main() {
    let mut now = Instant::now();
    let result1 = p1::solve(include_str!("../input"));
    let elapsed1 = now.elapsed();
    println!("{} done in {:?}", result1, elapsed1);

    now = Instant::now();
    let result2 = p2::solve(include_str!("../input"));
    let elapsed2 = now.elapsed();
    println!("{} done in {:?}", result2, elapsed2);
}
