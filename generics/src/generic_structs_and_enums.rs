pub fn main() {
    struct Point<T, Y> {
        x: T,
        y: Y,
    }
    let p = Point { x: 22.0, y: 32.1 };
    println!("{} {}", p.x, p.x + p.y);
    //#[derive(Debug)]
    enum Gender<T> {
        _Male,
        _Female,
        Other(T),
    }
    let gender = Gender::Other(24);
    match gender {
        Gender::_Male => println!("its male"),
        Gender::_Female => println!("its female"),
        Gender::Other(t) => println!("its {}", t),
    }
}
