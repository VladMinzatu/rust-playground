struct MyStruct {
    value: i32
}
fn main() {
    let mut s = MyStruct { value: 0 };
    process(&mut s);
    println!("Value: {}", s.value);
}

fn process(s: &mut MyStruct) { // we usually use & T or &mut T - ownership might be needed in some cases, like if the function should adjust the lifetime of the arguments.
    s.value += 1;
}