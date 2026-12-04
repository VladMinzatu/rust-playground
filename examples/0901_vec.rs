fn main() {
    let mut numbers: Vec<i32> = vec![]; // empty vec, no heap allocation done at this point (capacity=0)
    println!("numbers count: {:?}. so is empty: {}", numbers.len(), numbers.is_empty());

    let mut words = vec!["hello", "world", "from", "Rust"];
    let mut buffer = vec![0u8; 1024]; // vec with 1024 zeroed-out bytes

    numbers.push(1); // heap allocation done here (capacity=4)

    let second_word: &str = words[1];
    println!("in the {}", second_word);

    let first_number: i32 = *numbers.first().unwrap_or(&0);
    println!("first number: {}", first_number);

    let last_number: i32 = numbers.pop().unwrap_or(0);
    println!("last number: {}", last_number);

    words.resize_with(7, || "tam");
    println!("words: {:?}", words);

    let mut byte_vec = b"Misssisssipppppi".to_vec();
    byte_vec.dedup();
    assert_eq!(byte_vec, b"Misisipi");
}