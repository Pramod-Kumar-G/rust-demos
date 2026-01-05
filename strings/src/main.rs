fn main() {
    //let mut s = String::new();
    //s.push_str("yeah buddy");
    //println!("{}", s);
    //
    //let data = "yeah buddy";
    //let mut s1 = data.to_string();
    //let mut s2 = "light weight".to_string();
    //println!("{}", s1 + data);
    //println!("{}", format!("light{}!", "weight"));
    //
    //let s = String::from("yeah buddy light weight");
    //println!("{}", s);
    //let a = String::from("hello");
    //let b = &a;
    //print!("{}", a);

    //let strings = vec![
    //    String::from("Hello, "),
    //    String::from("world"),
    //    String::from("!"),
    //];
    //let result = strings.concat(); // Concatenate all strings in the Vec
    //println!("{}", result);
    //let mut s = String::from("hello");
    //let a = "yoo";
    //s.push_str(a);
    //print!("{}", a);
    //let s = String::from("hello world");
    //let hello = &s[0..5];
    //let world = &s[6..11];

    //let s1 = String::from("tic");
    //let s2 = String::from("tac");
    //let s3 = String::from("toe");
    //
    ////let s = s1 + "-" + &s2 + "-" + &s3;
    //let s = format!("{s1}-{s2}-{s3}");
    //print!("{}", s);

    //let hello = "Здравствуйте";
    //
    //let s = &hello[0..1];
    //print!("{}", s);

    let s = "yellow";
    //let s1 = s[0];
    let s1 = &s[0..2];
    let s = "hello world";
    let s1 = s.find("llo");
    match s1 {
        Some(pos) => print!("{pos}"),
        _ => (),
    }
    //println!("{}", s1);
    println!("{}", s);
}
