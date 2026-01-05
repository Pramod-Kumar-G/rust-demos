fn main() {
    let mut v = vec![String::from("cc"), String::from("bb"), String::from("aa")];
    //v.push(4);
    //v[0] = 9;
    //let first = v[2];

    for element in &v {
        print!("{}", v[2]);
        //v[2] = String::from("hello");
        print!("{element}");
    }
    //v.push(value);

    //v.push(String::from("dd"));

    //print!("{}", first);

    //let second = v.get(0);
    //if let Some(element) = second {
    //    print!("{}", element);
    //}
    //match second {
    //    Some(second) => print!("{}", second),
    //    None => print!("No element at index 1"),
    //}

    //let mut vv: Vec<&str> = Vec::new();
    ////vv.push(String::from("hello"));
    //vv.push("hello");
}
//let mut s = String::from("hello");
//let s2 = &mut s; // Immutable borrow
//s.push_str("!");
//print!("{}", s2);
