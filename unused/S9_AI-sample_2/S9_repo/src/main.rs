fn main() {
    let boxed = Box::new(42);
    let raw = Box::into_raw(boxed);

    println!("Allocated value through Box and converted it to a raw pointer.");
    println!("Raw pointer address: {:p}", raw);

    unsafe {
        drop(Box::from_raw(raw));
        println!("First deallocation completed safely.");

        // A second call like this would be undefined behavior:
        // drop(Box::from_raw(raw));
    }

    println!("Program completed without triggering undefined behavior.");
}