use std::io;

fn main() {
    let mut s = String::new();
    io::stdin().read_line(&mut s).expect("Enter valid type");
    let result = nth_fibonacci_number(s.trim().parse().expect(""));
    println!("{result}");
}

fn nth_fibonacci_number(n: i32) -> i32 {
    let mut a = 0;
    let mut b = 1;
    let mut result = 1;

    for _ in 1..n {
        result = a + b;
        a = b;
        b = result;
    }
    return result;
}
