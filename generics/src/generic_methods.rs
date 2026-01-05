struct Point<T> {
    x: T,
    y: T,
}
impl<T> Point<T> {
    fn x(&self) -> &T {
        &self.x
    }
}
impl Point<f32> {
    fn distance_from_origin(&self) -> f32 {
        (self.x.powi(2) + self.y.powi(2)).sqrt()
    }
}

pub fn main() {
    //let point = Point { x: 3, y: 5 };
    let point = Point { x: 3.0_f32, y: 4.0 };
    println!("{}", point.x());
    println!("{}", point.distance_from_origin());
    println!("{}", hello(344));
}
fn hello<T>(n: T) -> T {
    //println!("{n}");
    n
}
