fn main() {
    let condition = false;
    let number = if condition { 4 } else { 3 };
    println!("{number}");

    if number % 3 == 0 {
        println!("number is divisible by 3");
    } else if number % 2 == 0 {
        println!("number is divisible by 2");
    } else {
        println!("number is not divisible by 3 and 2");
    }
}
