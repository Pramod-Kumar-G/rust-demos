struct Rambo<'a> {
    sword: &'a str,
    gun: String,
    gun2: String,
}
impl<'a> Rambo<'a> {
    fn sss(&self, aaa: &'a str) -> &'a str {
        aaa
    }
}

pub fn main() {
    let rr = String::from("rangula ratnam2");

    let r = Rambo {
        sword: &rr,
        gun: String::from("beretta"),
        gun2: String::from("beretta"),
    };
    //rr = String::from("lasjfkl");
    println!("{}", r.sword);
}
