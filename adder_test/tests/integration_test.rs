use adder1::add;

mod common;

#[test]
fn adds_two() {
    common::setup();
    let result = add(1, 2);
    assert_eq!(3, result)
}
