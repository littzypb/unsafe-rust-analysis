use std::mem::MaybeUninit;

fn main() {
    // Create uninitialized memory
    let x: MaybeUninit<u32> = MaybeUninit::uninit();

    unsafe {
        // ❗ Undefined Behavior: reading uninitialized memory
        let value = x.assume_init();
        println!("Read value: {}", value);
    }
}