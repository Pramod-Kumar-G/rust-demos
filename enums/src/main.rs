mod coins;

#[derive(Debug)]
enum Ip {
    V4(String),
    V6(String),
}

fn main() {
    //let my_ip = Ip::V4(String::from("192.168.1.1"));
    //println!("{my_ip:?}");
    //let a = Some(22);
    //let mut b: Option<i32> = None;
    //b = Some(22);
    //match b {
    //    None => {
    //        println!("Its none")
    //    }
    //    Some(t) => {
    //        println!("{t}");
    //    }
    //}
    //let five = Option::Some(5);
    //let six = plus_one(five);
    //let none = plus_one(Option::None);
    //let b = "hello";
    //match b {
    //    "yoo" => println!("{}", 5),
    //    //a => println!("{}", a),
    //    _ => println!("catch-all"),
    //    //_ => (),
    //}

    coins::main();
}
fn plus_one(x: Option<i32>) -> Option<i32> {
    match x {
        None => None,
        Some(i) => Some(i + 1),
    }
}
