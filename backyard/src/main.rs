pub mod garden;
pub mod garden::vegetables::Asparagus;

fn main() {
    let plant = Asparagus {};
    println!("I'm growing {plant:?}!");
}
