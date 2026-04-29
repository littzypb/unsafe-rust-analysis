#[cfg(kani)]
mod tests {
    #[kani::proof]
    fn check_basic_behavior() {
        let x = [1u8, 2, 3];
        assert!(x.len() == 3);
    }
}