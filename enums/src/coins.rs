#[derive(Debug)]
enum UsState {
    Alabama,
    Alaska,
}
#[derive(Debug)]
enum Coins {
    Penny,
    Nickel,
    Dime,
    Quarter(UsState),
}

pub fn main() {
    println!("{}", value_in_cents(Coins::Quarter(UsState::Alabama)));
    let a = (UsState::Alabama);
    println!("{:?}", a);
}
fn value_in_cents(coin: Coins) -> u8 {
    match coin {
        Coins::Quarter(UsState) => {
            //println!("{}", coin);
            let state = match UsState {
                UsState::Alabama => "Alabama",
                UsState::Alaska => "Alaska",
            };
            println!("{}", state);
            25
        }
        Coins::Dime => 10,
        Coins::Penny => 1,
        Coins::Nickel => 5,
    }
}
