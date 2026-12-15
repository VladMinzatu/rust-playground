fn main() {
    let twenty = 20;
    let fifty: i32 = 50i32;

    let sum = twenty + fifty;
    println!("Sum: {}", sum);
    println!("Sum^2: {}", sum.pow(2));

    let a: i32 = 10;
    let b: u16 = 20;

    if a < (b as i32) { // need to explicitly cast b to i32 for comparison
        println!("a is less than b");
    } else {
        println!("a is greater than or equal to b");
    }

    let x = (-42.0f32).sqrt();
    assert!(x.is_nan());
    // assert_eq!(x, x); // NaN is not equal to itself - will panic
}