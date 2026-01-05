use std::{
    fs::File,
    io::{self, ErrorKind},
};

fn main() -> Result<(), io::Error> {
    let greeting_file_result = File::open("src/hello.txt")?;
    return Ok(());
    //let greeting_file = match greeting_file_result {
    //    Ok(file) => file,
    //    Err(error) => match error.kind() {
    //        ErrorKind::NotFound => match File::create("src/hello.txt") {
    //            Ok(fc) => fc,
    //            Err(err) => panic!("{}", err),
    //        },
    //        other_error => panic!("{}", other_error),
    //    },
    //};

    //let greeting_file = File::open("src/hello1.txt").unwrap();
    //let greeting_file = File::open("src/hello1.txt").expect("File src/hello.txt cannot be opened");
    println!("{}", yoo());
}
fn yoo() -> String {
    let a = "one";
    let out = match a {
        "one" => {
            println!("yoo");
            String::from("its one")
        }
        "two" => return String::from("its two"),
        other => {
            return String::from(other);
        }
    };
    //println!("{out}");
    String::from("its none")
}
