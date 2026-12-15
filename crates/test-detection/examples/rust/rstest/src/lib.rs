//! Temperatures, tested with rstest's fixtures, cases and values.

pub fn celsius_to_fahrenheit(celsius: i32) -> i32 {
    celsius * 9 / 5 + 32
}

pub fn is_freezing(celsius: i32) -> bool {
    celsius <= 0
}

#[cfg(test)]
mod tests {
    use rstest::{fixture, rstest};

    use super::*;

    /// A fixture, which is no test although rstest provides it.
    #[fixture]
    fn body_temperature() -> i32 {
        37
    }

    #[rstest]
    fn uses_a_fixture(body_temperature: i32) {
        assert_eq!(celsius_to_fahrenheit(body_temperature), 98);
    }

    #[rstest]
    #[case(0, 32)]
    #[case::boiling(100, 212)]
    #[case(-40, -40)]
    fn converts(#[case] celsius: i32, #[case] fahrenheit: i32) {
        assert_eq!(celsius_to_fahrenheit(celsius), fahrenheit);
    }

    #[rstest]
    fn freezes_at_or_below_zero(#[values(-10, 0)] celsius: i32) {
        assert!(is_freezing(celsius));
    }

    #[rstest::rstest]
    #[case(1)]
    fn with_the_path_of_the_attribute(#[case] celsius: i32) {
        assert!(!is_freezing(celsius));
    }

    #[rstest]
    #[ignore = "listed and skipped unless asked for"]
    fn ignored_test() {}

    #[test]
    fn a_plain_libtest_test_beside_them() {
        assert_eq!(celsius_to_fahrenheit(10), 50);
    }
}
