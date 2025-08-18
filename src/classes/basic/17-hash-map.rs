use std::collections::HashMap;

pub fn exec() {
    let key_1 = "test";
    let key_2 = "test-2";
    let key_3 = "test-3";

    let mut scores = HashMap::new();

    scores.insert(key_1, 20);
    scores.insert(key_2, 10);
    scores.insert(key_3, 50);

    assert_eq!(scores.get(key_1), Some(&20));
    assert_eq!(scores.get(key_2), Some(&10));
    assert_eq!(scores.get(key_3), Some(&50));

    for val in scores.values_mut() {
        *val *= 2
    }

    for (key, value) in scores.iter() {
        println!("{key} = {value}")
    }

    scores.remove(key_2);

    assert_eq!(scores.contains_key(key_2), false);

    let value = scores.entry(key_2).or_insert(0);

    *value = 90;

    println!("\n");

    for (key, value) in scores.iter() {
        println!("{key} = {value}")
    }
}
