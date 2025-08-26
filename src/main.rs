mod exercises;
mod modules;
mod classes;

const CURRENT_CLASS: u8 = 37;

fn main() {
    match CURRENT_CLASS {
        1 => classes::basic::class1::exec(),
        2 => classes::basic::class2::exec(),
        3 => classes::basic::class3::exec(),
        4 => classes::basic::class4::exec(),
        5 => classes::basic::class5::exec(),
        6 => classes::basic::class6::exec(),
        7 => classes::basic::class7::exec(),
        8 => classes::basic::class8::exec(),
        9 => classes::basic::class9::exec(),
        10 => classes::basic::class10::exec(),
        11 => classes::basic::class11::exec(),
        12 => classes::basic::class12::exec(),
        13 => classes::basic::class13::exec(),
        14 => classes::basic::class14::exec(),
        15 => classes::basic::class15::exec(),
        16 => classes::basic::class16::exec(),
        17 => classes::basic::class17::exec(),
        18 => classes::basic::class18::exec(),
        19 => classes::basic::class19::exec(),
        20 => classes::basic::class20::exec(),

        21 => classes::smart_pointers::pointer_box::exec(),
        22 => classes::smart_pointers::pointer_rc::exec(),
        23 => classes::smart_pointers::pointer_ref_cell::exec(),
        24 => classes::smart_pointers::pointer_arc::exec(),

        25 => classes::closures::defining_closure::exec(),
        26 => classes::closures::immutable_reference::exec(),
        27 => classes::closures::mutable_reference::exec(),
        28 => classes::closures::move_ownership::exec(),

        29 => classes::threads::creating_threads::exec(),
        30 => classes::threads::finishing_threads::exec(),
        31 => classes::threads::passing_data_to_threads::exec(),
        32 => classes::threads::channels::exec(),
        33 => classes::threads::mutex::exec(),
        34 => classes::threads::arc_with_mutex::exec(),
        35 => classes::threads::barrier::exec(),
        36 => classes::threads::rw_lock::exec(),
        37 => classes::threads::condvar::exec(),

        _ => exercises::index::exec(),
    }
}
