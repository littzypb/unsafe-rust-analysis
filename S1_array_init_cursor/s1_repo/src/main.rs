use std::{mem::MaybeUninit, rc::Rc};

use array_init_cursor::Cursor;

fn main() {
    let mut data: [MaybeUninit<Rc<u32>>; 1] = [MaybeUninit::uninit(); 1];

    {
        let cursor = Cursor::new(&mut data);
        cursor.finish([Rc::new(42); 1]);
    }

    // This re-uses the same memory location as the previous Rc on my machine.
    let _ = Rc::new(2);

    let n = unsafe { data[0].assume_init_ref() };

    assert_eq!(**n, 42);
    assert_eq!(Rc::strong_count(&n), 1);
}
