use std::collections::HashMap;

pub fn add_employee(name: String, dept: String, map: &mut HashMap<String, Vec<String>>) {
    let v = map.entry(dept).or_insert(vec![]);
    v.push(name);
}

pub fn get_all_employee_of_department(dept: String, map: &HashMap<String, Vec<String>>) {
    if let Some(employee) = map.get(&dept) {
        let mut employees = employee.clone();
        employees.sort();
        println!("{employees:?}");
    } else {
        println!("No employee found for the given department");
    }
}
