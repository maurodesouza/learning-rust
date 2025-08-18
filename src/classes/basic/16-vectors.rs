pub fn exec() {
    let _vector: Vec<u32> = Vec::new();
    let _vector: Vec<u32> = vec![];

    let mut int_vector = vec![1, 2, 3, 4, 5];

    for int in &mut int_vector {
        *int += 10;
    }

    assert_eq!(int_vector, vec![11, 12, 13, 14, 15]);


    let mut string_vector = vec![];

    string_vector.push(String::from("hello"));
    string_vector.push(String::from("world"));

    for string in &mut string_vector {
        let new_string = format!("{string} edited");

        *string = new_string;
    }

    assert_eq!(string_vector, vec![String::from("hello edited"), String::from("world edited")]);


    let mut string_vector = vec![];

    string_vector.push(String::from("hello"));
    string_vector.push(String::from("world"));

    let _first_el = &string_vector[0];                   // Access directly, throw an error if index is out of range
    let _first_el = string_vector.get(0); // Safe access

    let first_el = string_vector.first();
    let last_el = string_vector.last();

    assert_eq!(first_el.unwrap(), &String::from("hello"));
    assert_eq!(last_el.unwrap(), &String::from("world"));

    // Last/First - Both works in the same way!

    let mut int_vector = vec![1, 2, 3, 4, 5];

    let last_chunk = int_vector.last_chunk::<2>();
    assert_eq!(last_chunk, Some(&[4, 5]));

    let last_chunk = int_vector.last_chunk::<4>();
    assert_eq!(last_chunk, Some(&[2, 3, 4, 5]));

    let last_chunk = int_vector.last_chunk::<0>();
    assert_eq!(last_chunk, Some(&[]));

    let last_chunk = int_vector.last_chunk::<10>();
    assert_eq!(last_chunk, None);

    let last_chunk = int_vector.last_chunk_mut::<2>();

    if let Some(chunk) = last_chunk {
        for x in chunk.iter_mut() {
            *x += 10;
        }
    }

    assert_eq!(int_vector, vec![1, 2, 3, 14, 15]);

    /*
        Remove - pop | remove | swap_remove | retain | drain | truncate | split_off | clear
        * All methods change the original vector
    */

    // Pop

    let mut int_vector = vec![1, 2, 3, 4, 5];
    let last_element = int_vector.pop();

    assert_eq!(last_element, Some(5));
    assert_eq!(int_vector.len(), 4);

    // Remove

    let mut int_vector = vec![1, 2, 3, 4, 5];
    let first_el = int_vector.remove(0);

    assert_eq!(first_el, 1);
    assert_eq!(int_vector.len(), 4);

    // Swap Remove

    let mut int_vector = vec![1, 2, 3, 4, 5];
    let first_el = int_vector.swap_remove(0);

    assert_eq!(first_el, 1);
    assert_eq!(int_vector, vec![5, 2, 3, 4]);

    // Retain

    let mut int_vector = vec![1, 2, 3, 4, 5];
    let els = int_vector.retain(|int| *int < 3); // Filter

    assert_eq!(els, ());
    assert_eq!(int_vector, vec![1, 2]);

    // Drain

    let mut int_vector = vec![1, 2, 3, 4, 5];
    let els: Vec<i32> = int_vector.drain(0..=2).collect();

    assert_eq!(els, vec![1, 2, 3]);
    assert_eq!(int_vector, vec![4, 5]);

    // Truncate

    let mut int_vector = vec![1, 2, 3, 4, 5];
    let els = int_vector.truncate(2);

    assert_eq!(els, ());
    assert_eq!(int_vector, vec![1, 2]);

    // Split Off = Truncate, but it returns the splitted part

    let mut int_vector = vec![1, 2, 3, 4, 5];
    let els = int_vector.split_off(2);

    assert_eq!(els, vec![3, 4, 5]);
    assert_eq!(int_vector, vec![1, 2]);

    // Clear

    let mut int_vector = vec![1, 2, 3, 4, 5];
    let els = int_vector.clear();

    assert_eq!(els, ());
    assert_eq!(int_vector, vec![]);

    // =====================================================================

    // Add - push | insert | append | extend | splice | resize
    // Push

    let mut int_vector = vec![1, 2, 3, 4, 5];
    int_vector.push(10);

    assert_eq!(int_vector, vec![1, 2, 3, 4, 5, 10]);

    // Insert

    let mut int_vector = vec![1, 2, 3, 4, 5];
    int_vector.insert(5, 10);

    assert_eq!(int_vector, vec![1, 2, 3, 4, 5, 10]);

    // Append

    let mut int_vector = vec![1, 2, 3, 4, 5];
    let mut other_int_vector = vec![1, 2, 3, 4, 5];

    int_vector.append(&mut other_int_vector);

    assert_eq!(int_vector, vec![1, 2, 3, 4, 5, 1, 2, 3, 4, 5]);
    assert_eq!(other_int_vector, vec![]);

    // Extend

    let mut int_vector = vec![1, 2, 3, 4, 5];
    let other_int_vector = vec![1, 2, 3, 4, 5];

    int_vector.extend(&other_int_vector);

    assert_eq!(int_vector, vec![1, 2, 3, 4, 5, 1, 2, 3, 4, 5]);
    assert_eq!(other_int_vector, vec![1, 2, 3, 4, 5]);

    // Splice

    let mut int_vector = vec![1, 2, 3, 4, 5];

    let replaced: Vec<i32> = int_vector.splice(0..=3, [10, 20, 30, 40]).collect();

    assert_eq!(replaced, vec![1, 2, 3, 4]);
    assert_eq!(int_vector, vec![10, 20, 30, 40, 5]);

    // Resize

    let mut int_vector = vec![1, 2, 3, 4, 5];
    let mut int_vector_2 = vec![1, 2];

    int_vector.resize(2, 0);
    int_vector_2.resize(4, 0);

    assert_eq!(int_vector, vec![1, 2]);
    assert_eq!(int_vector_2, vec![1, 2, 0, 0]);

    let mut int_vector = vec![1, 2];

    int_vector.resize_with(4, || 1);

    assert_eq!(int_vector, vec![1, 2, 1, 1]);
}
