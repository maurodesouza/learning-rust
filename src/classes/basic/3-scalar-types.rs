// 1 byte = 8 bits

pub fn exec() {
    // Numbers

    // Integers (signed)

    let _value_i8: i8 = 1;       // -128 to 127 (1 byte)
    let _value_i16: i16 = 1;     // -32,768 to 32,767 (2 bytes)
    let _value_i32: i32 = 1;     // -2,147,483,648 to 2,147,483,647 (4 bytes) — default
    let _value_i64: i64 = 1;     // -2^63 to 2^63 - 1 (8 bytes)
    let _value_i128: i128 = 1;   // Very large numbers (16 bytes)
    let _value_isize: isize = 1; // Architecture-dependent (32 or 64 bits)

    // Integers (unsigned)

    let _value_u8: u8 = 1;       // 0 to 255 (1 byte)
    let _value_u16: u16 = 1;     // 0 to 65,535 (2 bytes)
    let _value_u32: u32 = 1;     // 0 to 4,294,967,295 (4 bytes)
    let _value_u64: u64 = 1;     // 0 to 2^64 - 1 (8 bytes)
    let _value_u128: u128 = 1;   // Very large numbers (16 bytes)
    let _value_usize: usize = 1; // Architecture-dependent (32 or 64 bits)

    // Floating-point numbers

    let _value_f32: f32 = 3.14;  // 32-bit floating point (4 bytes)
    let _value_f64: f64 = 3.14;  // 64-bit floating point (8 bytes) — default

    // ==========================================

    // Boolean

    let _t = true;
    let _f = false;

    // ==========================================

    // Character (4 bytes)

    let _c: char = 'c';
    let _emoji: char = '✨';
}
