use std::collections::HashMap;
mod h1;
mod h2;
mod h3;
use h1::{median, mode};
use h2::pig_latin;
use h3::{add_employee, get_all_employee_of_department};
fn main() {
    //let mut v = vec![88, 66, 74, 95, 84, 63];
    //println!("Median = {}", median(&mut v));
    //
    //let v = vec![4, 2, 3, 6, 1, 6, 2, 3, 6, 3];
    //match mode(&v) {
    //    Some(mode) => println!("Mode = {}", mode),
    //    None => println!("No mode"),
    //}
    //
    //println!("{}", pig_latin(String::from("apple")));

    let mut map: HashMap<String, Vec<String>> = HashMap::new();
    add_employee(String::from("pramod"), String::from("EIE"), &mut map);
    add_employee(String::from("zz"), String::from("EIE"), &mut map);
    add_employee(String::from("aa"), String::from("EIE"), &mut map);
    add_employee(String::from("bb"), String::from("EIE"), &mut map);
    add_employee(String::from("rahul"), String::from("EIE"), &mut map);
    get_all_employee_of_department(String::from("EIE"), &map);

    //
    //let name = "pramod";
    //let dept = "EIE";
    //let v = map.entry(dept).or_insert(vec![]);
    //v.push(name);
    //println!("{:?}", map.get(dept));
    //map.get_mut("EIE").unwrap().sort();
    //let name = "rahul";
    //let dept = "EIE";
    //let v = map.entry(dept).or_insert(vec![]);
    //v.push(name);
    //println!("{:?}", map.get("yyy"));
}

//pub fn add_employee(name: String, dept: String, map: &mut HashMap<String, Vec<String>>) {
//    //let mut map: HashMap<String, Vec<String>> = HashMap::new();
//    let v = map.entry(dept).or_insert(vec![]);
//    v.push(name);
//    //map.entry(dept).or_insert(vec![]).push(name);
//}
//
//pub fn get_all_employee_of_department(dept: String, map: &HashMap<String, Vec<String>>) {
//    if let Some(employee) = map.get(&dept) {
//        println!("{employee:?}");
//    } else {
//        println!("No employee found for the given department");
//    }
//}
