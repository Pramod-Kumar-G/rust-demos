//fn main() {
//    let s = String::from("hello world");
//    //let n = first_word(&s);
//    let ss = "hello";
//    let nnn = &ss[1..4];
//    //println!("{n}");
//    print!("{}", nnn);
//}
//
//fn first_word(s: &String) -> &str {
//    let bytes = s.as_bytes();
//    for (i, &byte) in bytes.iter().enumerate() {
//        if byte == b' ' {
//            println!("{}", byte);
//            return &s[..i];
//        }
//    }
//    return &s[..];
//}
fn main() {
    let tt = (2, 3);
    t(tt);
}

fn t(t: (i32, i32)) {}
