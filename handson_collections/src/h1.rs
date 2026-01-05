use std::collections::HashMap;

pub fn median(v: &mut Vec<u32>) -> f64 {
    let vector_length = v.len();
    v.sort();

    if vector_length % 2 == 0 {
        return (v[vector_length / 2] + v[vector_length / 2 - 1]) as f64 / 2.0;
    }
    return v[vector_length / 2] as f64;
}

pub fn mode(v: &Vec<u32>) -> Option<u32> {
    let mut map: HashMap<u32, u32> = HashMap::new();

    let mut max = 0;
    let mut mode = u64::MIN;
    for value in v {
        let count = map.entry(*value).or_insert(0);
        *count += 1;
        if max < *count {
            max = *count;
            mode = (*value) as u64;
        }
    }
    if mode == u64::MIN {
        return Option::None;
    }
    return Option::Some(mode as u32);
}
