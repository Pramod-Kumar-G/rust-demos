fn main() {
    //print!("Enter temperature: ");
    let t = C_to_F(98.0);
    print!("temperature: {t}C");
}

fn F_to_C(temperature: f64) -> f64 {
    return ((temperature - 32.0) * 5.0) / 9.0;
}

fn C_to_F(temperature: f64) -> f64 {
    return ((temperature * 9.0) / 5.0) + 32.0;
}

//0f -- 32c
//98f -- 40c
