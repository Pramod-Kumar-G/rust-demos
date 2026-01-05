#[derive(Debug)]
struct Rectangle {
    length: u32,
    breadth: u32,
}

impl Rectangle {
    fn area(&self) -> u32 {
        return self.length * self.breadth;
    }
    fn can_hold(&self, other: &Rectangle) -> bool {
        return self.breadth > other.breadth && self.length > other.length;
    }
    fn square(size: u32) -> Self {
        Self {
            breadth: size,
            length: size,
        }
    }
}
pub fn main() {
    let rect1 = Rectangle {
        length: 9,
        breadth: 6,
    };

    let rect2 = Rectangle {
        length: 7,
        breadth: 4,
    };
    let rect3 = Rectangle {
        length: 11,
        breadth: 8,
    };

    let rect4 = Rectangle::square(4);
    println!("{:?}", rect4);
    //println!("{:#?}", rectangle);
    //
    //println!("{}", rectangle.area());

    println!("rect1 can hold rect2: {}", rect1.can_hold(&rect2));
    println!("rect1 can hold rect3: {}", rect1.can_hold(&rect3));
}

//fn area_of_rectangle(length: u32, breadth: u32) -> u32 {
//    return length * breadth;
//}
//
//fn area_of_rectangle1(dimensions: (u32, u32)) -> u32 {
//    return dimensions.0 * dimensions.1;
//}
//
//fn area_of_rectangle2(rectangle: &Rectangle) -> u32 {
//    return rectangle.length * rectangle.breadth;
//}
