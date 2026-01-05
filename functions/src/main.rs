use std::io;

fn main() {
    //let a = another_function(2);
    //println!("function returned: {a}");
    println!("Enter a number: ");
    let mut s = String::new();

    io::stdin()
        .read_line(&mut s)
        .expect("Failed to get what you have entered");

    let number: i32 = s
        .trim()
        .parse()
        .expect("Failed to get what you have entered");

    let is_even: bool = is_even(number);

    if is_even {
        print!("The given number is even");
    } else {
        print!("The given number is odd");
    }
}

//fn another_function(a: i32) -> i32 {
//    println!("Another function. {}", a);
//    a * 2
//}

fn is_even(number: i32) -> bool {
    if number % 2 == 0 {
        return true;
    }
    false
}

//fn name(arg: Type) -> RetType {
//    todo!();
//}
