// lib.rs
use bytes::{BytesMut, BufMut};

#[cfg(kani)]
#[kani::proof]
fn harness_bytes_overflow_kani() {
    // 1. Setup: Create a split buffer to trigger the specific offset logic
    let mut a = BytesMut::from(&b"hello world"[..]);
    let mut b = a.split_off(5);
    drop(a);

    // 2. Symbolic Input: 
    // This is the core of your "Developer Knowledge" argument.
    // Instead of hardcoding 'usize::MAX - 6', we let Kani find it.
    let additional: usize = kani::any();
    
    // 3. Trigger:
    // S2RUSTSEC-2026-0007 happens inside this call.
    // Kani will check if (current_offset + additional) overflows.
    b.reserve(additional);

    // 4. Verification:
    // If the overflow logic is bugged, b.capacity() might return 
    // a small value despite a massive 'additional' request.
    if additional > 0 && additional < (usize::MAX / 2) {
        assert!(b.capacity() >= additional);
        b.put_u8(b'h');
    }
}