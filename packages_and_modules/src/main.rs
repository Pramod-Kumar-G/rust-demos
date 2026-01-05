mod shapes;
//use shapes::polygon;
use shapes::polygon::rectangle;
fn main() {
    //let area = shapes::rectangle::area(3, 4);
    //println!("{area}");
    //println!("{}", shapes::polygon::rectangle::area(3, 8));
    println!("{}", rectangle::area(4, 8));
    let mut arr = ["hello"; 3];
    //arr[0] = "yy";
    println!("{}", arr[0]);
}
