fn main() {
    call_it_bro();
}
fn call_it_bro() {
    let a: Result<i32, String> = Err("bom baka".to_string());
    //let bb = match a {
    //    Ok(T) => {
    //        print!("yeah buddy");
    //        T
    //    }
    //    Err(error) => {
    //        print!("{error}");
    //        return error;
    //    }
    //};
    a?
    //"nah nah nah nah".to_string()
}
//fn main() {
//    //let mut s = String::from("Hello world");
//    ////s.push_str(" myself pramod");
//    //s = s + "value";
//    let mut x = 22;
//    let y = &mut x;
//    *y = 33;
//    println!("x = {x}");
//    //println!("{y} = {y}");
//    //let mut x = 2; // `x` is mutable
//    //let y = &mut x; // `y` is a mutable reference to `x`
//    //
//    //*y = 10; // Modify the value of `x` through `y`
//    //println!("x: {}", x); // Output: 10
//}
//fn main() {
//    //let reference_to_nothing = dangle();
//    let mut s = String::from("hello");
//
//    let r2 = &mut s;
//    println!("{}", r2);
//    {
//        let r1 = &mut s;
//        println!("{}", r1);
//    } // r1 goes out of scope here, so we can make a new reference with no problems.
//    println!("{}", r2);
//}

//fn dangle() -> &String {
//    let s = String::from("hello");
//
//    let ss = &s;
//    println!("hello");
//    return ss;
//}
//fn main() {
//    let mut x = 42; // A regular variable
//    let ptr = &mut x; // A pointer (reference) to `x`
//    *ptr = 22;
//    println!("Address: {:p}", ptr); // Prints the memory address of `x`
//    println!("Value: {}", *ptr); // Dereferencing the pointer to access `x`
//    println!("Value: {}", x); // Dereferencing the pointer to access `x`
//}
//fn main() {
//    let s1 = String::from("hello");
//
//    let len = calculate_length(&s1);
//
//    println!("The length of '{s1}' is {len}.");
//}
//
//fn calculate_length(s: &String) -> usize {
//    println!("{}", s);
//    s.len()
//}
//
//fn main() {
//    let mut s = String::from("hello");
//    //let s = String::from("hello");
//    let r1 = &s;
//    let r2 = &s;
//    //let r1 = &mut s;
//    println!("{}", r1);
//    println!("{}", s);
//    println!("{}", r1);
//    s.push_str("hello1");
//}
