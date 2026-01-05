fn add(a: i32, b: i32) -> i32 {
    added(a, b)
}

fn added(a: i32, b: i32) -> i32 {
    a + b
}

#[cfg(test)]
mod test4 {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }

    #[test]
    #[ignore]
    fn expensive_test() {
        // code that takes an hour to run
    }
}
