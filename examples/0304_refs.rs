struct MyStruct {
    value: i32
}
fn main() {
    let mut s = MyStruct { value: 0 };
    process(&mut s);
    println!("Value: {}", s.value);
}

fn process(s: &mut MyStruct) {
    s.value += 1;
}