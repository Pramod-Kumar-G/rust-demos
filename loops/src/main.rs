fn main() {
    use_for();
}

fn use_loop() {
    let mut i = 0;
    'outer_loop: loop {
        let mut j = 10;
        loop {
            if i == 2 {
                break 'outer_loop;
            }
            if j == 8 {
                break;
            }
            println!("i = {i} j = {j} ");
            j = j - 1;
        }
        i = i + 1;
    }
}

fn use_while() {
    let arr = [5, 4, 3, 2, 1];
    let mut index = 0;
    while index < 5 {
        println!("{}", arr[index]);
        index += 1;
    }
}

fn use_for() {
    //let arr = [10, 20, 30, 40, 50];
    //
    //for element in arr {
    //    print!("{} ", element);
    //}

    for number in (1..5).rev() {
        print!("{number} ");
    }
}
