// Copy vs Clone
//
// - Copy is IMPLICIT: assignment / passing by value duplicates the bits, and the
//   original stays valid. It is always a cheap bitwise (memcpy) copy - you can't
//   customize it.
// - Clone is EXPLICIT: you call .clone(). It can run arbitrary code (e.g. allocate
//   a new heap buffer and copy a String's contents).
// - Every Copy type is also Clone (Copy: Clone), but not the other way around.
// - A type can be Copy only if all its fields are Copy and it doesn't implement Drop.
//   Anything owning heap memory (String, Vec, Box) can't be Copy.

fn main() {
    copy_is_implicit();

    non_numeric_copy_types();

    clone_is_explicit();

    derive_copy_on_own_types();

    struct_that_cannot_be_copy();

    copy_when_passing_to_functions();

    clone_vs_copy_of_references();
}

fn copy_is_implicit() {
    let a = 5;
    let b = a; // a is COPIED into b, not moved
    println!("a = {}, b = {}", a, b); // both still valid

    let v = vec![1, 2, 3];
    let w = v; // Vec is not Copy, so this is a move
    // println!("{:?}", v); // compile error: borrow of moved value `v`
    println!("{:?}", w);
}

fn non_numeric_copy_types() {
    // bool and char are Copy
    let t = true;
    let t2 = t;
    let c = 'λ';
    let c2 = c;
    println!("{} {} {} {}", t, t2, c, c2);

    // Shared references &T are Copy - copying the pointer, not the data
    let s = String::from("hello");
    let r1: &String = &s;
    let r2 = r1; // r1 copied, both point to s
    println!("{} {}", r1, r2);

    // &str is a shared reference too, so it's Copy (String literals are &'static str)
    let lit: &str = "static text";
    let lit2 = lit;
    println!("{} {}", lit, lit2);

    // &mut T is NOT Copy - only one mutable reference may exist at a time
    let mut n = 1;
    let m1 = &mut n;
    let m2 = m1; // m1 is MOVED into m2
    // *m1 += 1; // compile error: m1 was moved
    *m2 += 1;
    println!("n = {}", n);

    // Tuples and arrays are Copy if all their elements are Copy
    let pair = (1, 'x', false);
    let pair2 = pair;
    println!("{:?} {:?}", pair, pair2);

    let arr = [0u8; 4];
    let arr2 = arr; // whole array copied
    println!("{:?} {:?}", arr, arr2);

    // ...but not if any element isn't Copy
    let tuple_with_string = (1, String::from("owned"));
    let moved = tuple_with_string;
    // println!("{:?}", tuple_with_string); // compile error: moved
    println!("{:?}", moved);

    // Option<T> is Copy when T is Copy
    let o = Some(42);
    let o2 = o;
    println!("{:?} {:?}", o, o2);

    // Function pointers and the unit type () are Copy as well
    let f: fn() = copy_is_implicit;
    let _g = f;
    let _h = f; // still usable
}

fn clone_is_explicit() {
    let s1 = String::from("Hello");
    let s2 = s1.clone(); // deep copy: new heap allocation with the same contents
    println!("s1 = {}, s2 = {}", s1, s2); // both valid, independent

    let mut v1 = vec![String::from("a"), String::from("b")];
    let v2 = v1.clone(); // clones the Vec AND every String inside it
    v1[0].push('!');
    println!("v1 = {:?}, v2 = {:?}", v1, v2); // v2 unaffected

    // Calling clone() on a Copy type works too - it's just the same as copying
    let x = 7;
    let y = x.clone();
    assert_eq!(x, y);
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}

fn derive_copy_on_own_types() {
    // Structs and enums are NOT Copy by default, even if all fields are Copy.
    // You opt in with #[derive(Clone, Copy)] (Copy requires Clone).
    let p1 = Point { x: 1, y: 2 };
    let mut p2 = p1; // copied, because Point: Copy
    p2.x = 100;
    println!("p1 = {:?}, p2 = {:?}", p1, p2); // p1 unchanged

    // Methods taking `self` by value don't consume a Copy type
    let p3 = p1.shifted(5);
    println!("p1 still usable: {:?}, shifted: {:?}", p1, p3);
}

impl Point {
    fn shifted(self, d: i32) -> Point {
        Point { x: self.x + d, y: self.y + d }
    }
}

#[derive(Debug, Clone)] // adding Copy here would fail: String is not Copy
struct Person {
    name: String,
    age: u32,
}

fn struct_that_cannot_be_copy() {
    let alice = Person { name: String::from("Alice"), age: 30 };
    let alice_twin = alice.clone(); // explicit deep copy
    let moved_alice = alice; // move
    // println!("{:?}", alice); // compile error: moved
    println!("{:?} / {:?}", moved_alice, alice_twin);

    // Individual Copy fields can still be copied out without moving the struct
    let age = moved_alice.age;
    println!("age = {}, struct still usable: {}", age, moved_alice.name);
}

fn copy_when_passing_to_functions() {
    let n = 10;
    takes_i32(n);
    println!("n still usable: {}", n); // copied into the function

    let s = String::from("text");
    takes_string(s.clone()); // pass a clone to keep s
    takes_string(s); // move s itself
    // println!("{}", s); // compile error: moved
}

fn takes_i32(x: i32) {
    println!("got {}", x);
}

fn takes_string(s: String) {
    println!("got {}", s);
}

fn clone_vs_copy_of_references() {
    let s = String::from("shared");
    let r: &String = &s;

    let r_copy: &String = r; // copies the reference (pointer)
    let owned: String = r.clone(); // String::clone through auto-deref: a new owned String

    println!("{} {} {}", r, r_copy, owned);

    // If you want to clone the data behind a &str, use to_string()/to_owned()
    let slice: &str = "borrowed";
    let owned_from_slice: String = slice.to_owned();
    println!("{} {}", slice, owned_from_slice);
}
