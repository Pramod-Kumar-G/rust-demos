trait GeometricalProperties {
    fn area(&self) -> i32;
    fn area_in_m(&self) -> i32 {
        self.area() * 1000
    }
    fn greet() {
        println!("helloooooooooo the area isssss: ");
    }
}

struct Rectangle {
    length: i32,
    breadth: i32,
}

impl GeometricalProperties for Rectangle {
    fn area(&self) -> i32 {
        self.length * self.breadth
    }
}

struct Square {
    side: i32,
}

impl GeometricalProperties for Square {
    fn area(&self) -> i32 {
        self.side * self.side
    }
    fn area_in_m(&self) -> i32 {
        println!("Area in metres function for square is called");
        self.area() * 1000
    }
    fn greet() {
        println!("helll");
    }
}
//impl Square {
//    fn greet(&self) {}
//}

fn main() {
    let rec = Rectangle {
        length: 3,
        breadth: 6,
    };
    println!("Area of the rectangle: {}", rec.area_in_m());
    let sq = Square { side: 4 };
    println!("Area of the square: {}", sq.area_in_m());
    //Square::greet(&sq);
    Rectangle::greet();
    lambo(&rec);
}

fn lambo(item: &impl GeometricalProperties) -> i32 {
    println!("{}", item.area_in_m());
    item.area()
}

fn _rambo() -> impl GeometricalProperties {
    Rectangle {
        length: 2,
        breadth: 5,
    }
}
