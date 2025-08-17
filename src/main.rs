mod exercises;
mod modules;

#[path = "classes/1-variables-and-mutability.rs"]
mod class1;

#[path = "classes/2-scopes-and-shadowing.rs"]
mod class2;

#[path = "classes/3-scalar-types.rs"]
mod class3;

#[path = "classes/4-compound-types.rs"]
mod class4;

#[path = "classes/5-functions.rs"]
mod class5;

#[path = "classes/6-flow-control.rs"]
mod class6;

#[path = "classes/7-copy-and-move.rs"]
mod class7;

#[path = "classes/8-ref-and-borrowing.rs"]
mod class8;

#[path = "classes/9-slice.rs"]
mod class9;

#[path = "classes/10-structs.rs"]
mod class10;

#[path = "classes/11-enums.rs"]
mod class11;

#[path = "classes/12-match.rs"]
mod class12;


#[path = "classes/13-option.rs"]
mod class13;

#[path = "classes/14-if-let.rs"]
mod class14;

#[path = "classes/15-modules.rs"]
mod class15;

#[path = "classes/16-vectors.rs"]
mod class16;

#[path = "classes/17-hash-map.rs"]
mod class17;

#[path = "classes/18-generics.rs"]
mod class18;

#[path = "classes/19-traits.rs"]
mod class19;

#[path = "classes/20-lifetime.rs"]
mod class20;

const CURRENT_CLASS: u8 = 20;

fn main() {
    match CURRENT_CLASS {
        1 => class1::exec(),
        2 => class2::exec(),
        3 => class3::exec(),
        4 => class4::exec(),
        5 => class5::exec(),
        6 => class6::exec(),
        7 => class7::exec(),
        8 => class8::exec(),
        9 => class9::exec(),
        10 => class10::exec(),
        11 => class11::exec(),
        12 => class12::exec(),
        13 => class13::exec(),
        14 => class14::exec(),
        15 => class15::exec(),
        16 => class16::exec(),
        17 => class17::exec(),
        18 => class18::exec(),
        19 => class19::exec(),
        20 => class20::exec(),
        _ => exercises::index::exec(),
    }
}
