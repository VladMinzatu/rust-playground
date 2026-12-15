fn main() {
    let arr: [i32; 5] = [1, 2, 3, 4, 5];
    println!("{}", arr.len());

    let arr2 = [-1; 10]; // array of 10 -1s
    println!("{:?}", arr2);

    for x in arr {
        println!("{} is odd: {}", x, is_odd(x));
    }

    let two_is_odd = if is_odd(2) { "yes" } else { "no" };
    println!("is 2 odd? {}", two_is_odd);

    find_the_needle();
}

fn is_odd(num: i32) -> bool {
    num % 2 != 0
}

fn find_the_needle() {
    let needle = 42;
    let haystack = [1, 6, 29, 42, 88, 103, 212];

    for item in &haystack {
        if *item == needle {
            println!("Found the needle!");
            return;
        }
    }
    println!("Needle not found.");
}