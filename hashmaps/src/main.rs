use std::collections::{hash_map::Entry, HashMap};

fn main() {
    //let mut map = HashMap::new();
    //let team1 = String::from("Blue");
    //let team2 = String::from("Yellow");
    //map.insert("1", &team1);
    //map.insert("2", &team2);
    //println!("{}", team2);
    //
    //if let Some(value) = map.get("1") {
    //    println!("{}", value);
    //}
    //for (key, value) in &map {
    //    println!("{key} - {value}");
    //}

    //let mut map = HashMap::new();
    //map.insert(String::from("Blue"), 10);
    //map.insert(String::from("Blue"), 25);
    //println!("{map:?}");

    //let mut map = HashMap::new();
    //map.insert(String::from("Blue"), 10);
    //map.entry(String::from("Blue")).or_insert(22);
    //map.entry(String::from("Yellow")).or_insert(22);
    //
    ////print!("{blue:?}");
    //println!("{map:?}");

    let mut map: HashMap<&str, u32> = HashMap::new();
    let text = "yeah yeah buddy light weight";
    //let count = map.entry("yeah").or_insert(0);
    ////map.get("yeah");
    //*count = *count + 1;
    //map.get("yeah");

    for word in text.split_whitespace() {
        let count = map.entry(word).or_insert(0);
        *count = *count + 1;
    }
    println!("{map:?}");
}
