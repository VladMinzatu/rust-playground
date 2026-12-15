use std::ops::Add;
use std::time::Duration;

fn add<T: Add<Output = T>>(a: T, b: T) -> T {
    a + b
}

fn main() {
    let a: i32 = 5;
    let b: i32 = 10;

    let d_a = Duration::new(5, 0);
    let d_b = Duration::new(10, 0);

    println!("{} + {} = {}", a, b, add(a, b));
    println!("{:?} + {:?} = {:?}", d_a, d_b, add(d_a, d_b));
}