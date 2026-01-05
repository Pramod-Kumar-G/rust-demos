pub fn greeting(name: &str) -> String {
    format!("hello {}", name)
}
struct Guess {
    value: i32,
}

impl Guess {
    fn new(value: i32) -> Self {
        if value < 1 {
            panic!("Value should be greater than 0");
        }
        if value > 100 {
            panic!("Value should be less than or equal to 100");
        }
        Guess { value }
    }
}

#[cfg(test)]
mod test1 {
    use super::*;

    //#[test]
    fn greeting_contains_name() {
        let result = greeting("Carol");
        assert!(result.contains("Carol"), "{}", result);
    }

    #[test]
    #[should_panic(expected = "less than or equal to 100")]
    fn greater_than_100() {
        Guess::new(200);
    }
}
