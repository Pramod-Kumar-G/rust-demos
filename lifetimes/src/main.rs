mod lifetime_on_structs;
fn main() {
    lifetime_on_structs::main();
    let r;
    {
        let x = 2;
        r = &x;
    }
    //println!("{}", r);
    let string1 = String::from("veeradi veerudu");
    let result;
    {
        let string2 = "yeah buddy";
        //THIS WONT WORK as string2 is not a string literal and is stored in heap and has ownership
        //and the any references to it will dangle if its scope has ended
        //let string2 = String::from("yeah buddy");
        result = longest(&string1, &string2);
    }
    println!("{result}");
}

fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() {
        x
    } else {
        y
    }
}

//fn longest1(x: &str, y: &String) -> &str { // this will not work should have only one borrow
//value to work without specifying the lifetime parameter
fn longest1(x: &str, y: String) -> &str {
    x
}
fn longest2<'a>(x: &'a str, y: &str) -> &'a str {
    x
}
fn longest3(x: &str, y: String) -> &str {
    let sss = "hello";
    sss
    //let sss = String::from("hello");
    //sss.as_str()
}
