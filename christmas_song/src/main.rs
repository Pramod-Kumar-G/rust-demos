fn main() {
    let days = [
        "first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth",
        "tenth", "eleventh", "twelfth",
    ];

    let gifts = [
        "a Partridge in a Pear Tree",
        "two Turtle Doves",
        "three French Hens",
        "four Calling Birds",
        "five Gold Rings",
        "six Geese a-Laying",
        "seven Swans a-Swimming",
        "eight Maids a-Milking",
        "nine Ladies Dancing",
        "ten Lords a-Leaping",
        "eleven Pipers Piping",
        "twelve Drummers Drumming",
    ];
    for i in 0..12 {
        println!(
            "On the {} day of Christmas,
my true love gave to me ",
            days[i]
        );
        for j in (0..(i + 1)).rev() {
            println!("{}", gifts[j]);
            if (j != 0) {
                print!(",");
            }
        }
        println!("");
    }
}
