fn main() {
    let v = vec![10u8, 20, 30];

    unsafe {
        let ptr = v.as_ptr();
        let value = *ptr.add(10); // out-of-bounds read: undefined behavior
        println!("Read value: {}", value);
    }
}