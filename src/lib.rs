pub mod calc1;
pub mod calc2;

#[cfg(test)]
mod tests {
    use crate::calc1::add;

    #[test]
    fn test_add() {
        assert_eq!(add(2, 3), 5);
        assert_eq!(add(u32::MAX, 0), u32::MAX); // Test overflow
    }
}
