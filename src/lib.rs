pub mod calc1;
pub mod calc2;
pub mod calc3;

#[cfg(test)]
mod tests {
    use crate::calc1::add;
    use crate::calc3::{power, logarithm};

    #[test]
    fn test_add() {
        assert_eq!(add(2, 3), 5);
        assert_eq!(add(u32::MAX, 0), u32::MAX); // Test overflow
    }

    #[test]
    fn test_power() {
        assert_eq!(power(2, 3), 8);
    }

    #[test]
    fn test_log() {
        assert_eq!(logarithm(2, 100), 6);
    }
}
