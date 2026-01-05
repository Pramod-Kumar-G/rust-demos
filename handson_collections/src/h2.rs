pub fn pig_latin(s: String) -> String {
    //let vowels = vec!["a", "e", "i", "o", "u"];
    //for vowel in vowels {
    //    if &s[0..1] == vowel {
    //        return s + "-hay";
    //    }
    //}
    //return String::from(&s[1..]) + "-" + &s[0..1] + "ay";

    if "aeiouAeiou".contains(&s[..1]) {
        return format!("{}-hay", s);
    }
    return format!("{}-{}ay", &s[1..], &s[..1]);
}
