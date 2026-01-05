pub fn add(left: u64, right: u64) -> u64 {
    left + right
}
//#[test]
//fn simba() {
//    let result = add(2, 2);
//    assert_eq!(result, 4);
//}

#[cfg(test)]
mod testsss {
    use super::*;

    #[test]
    fn simba() {
        let result = add(2, 2);
        assert_eq!(result, 4);
        //assert!(false);
        //assert_eq!(result, 8);
    }

    //#[test]
    //fn another_one() {
    //    panic!("just panic bro");
    //}
    fn bb() -> Result<(), String> {
        let result = add(2, 3);
        if result == 5 {
            Ok(())
        } else {
            Err(format!("Expected: 5   Actual: {result}"))
        }
    }
    #[test]
    fn boom_baka() -> Result<(), String> {
        bb()?;
        return Ok(());
    }
}
