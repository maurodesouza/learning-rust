pub fn exec() {
    let string  = String::from("I am learning rust!");

    let slice1 = &string[..2];
    let slice2 = &string[2..=5];
    let slice3 = &string[5..9];
    let slice4 = &string[..13];
    let slice5 = &string[14..];
    let slice6 = &string[..];

    assert_eq!(slice1, "I ");
    assert_eq!(slice2, "am l");
    assert_eq!(slice3, "lear");
    assert_eq!(slice4, "I am learning");
    assert_eq!(slice5, "rust!");
    assert_eq!(slice6, "I am learning rust!");

    let arr = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10];

    let slice1 = &arr[..2];
    let slice2 = &arr[2..=5];
    let slice3 = &arr[5..9];
    let slice4 = &arr[8..];
    let slice5 = &arr[..];

    assert_eq!(slice1, &[1, 2]);
    assert_eq!(slice2, &[3, 4, 5, 6]);
    assert_eq!(slice3, &[6, 7, 8, 9]);
    assert_eq!(slice4, &[9, 10]);
    assert_eq!(slice5, &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10]);

}
