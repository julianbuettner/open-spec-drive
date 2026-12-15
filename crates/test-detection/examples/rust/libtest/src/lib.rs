//! Arithmetic with unit tests in inline modules, a module in a file of its own, a doc
//! test and tests that a macro writes.

pub mod parse;

/// Adds two numbers; the doc test below is run by `cargo test` but has no function name.
///
/// ```
/// assert_eq!(example_libtest::add(2, 3), 5);
/// ```
pub fn add(left: u32, right: u32) -> u32 {
    left + right
}

pub fn checked_divide(dividend: u32, divisor: u32) -> Option<u32> {
    dividend.checked_div(divisor)
}

// #[test]
// fn in_a_comment() {}

/// The text of a test, which is no test: `#[test] fn in_a_doc_comment() {}`.
pub const TEST_IN_A_STRING: &str = "#[test]\nfn in_a_string() {}";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_two_numbers() {
        assert_eq!(add(2, 3), 5);
    }

    #[test]
    #[ignore = "listed and skipped unless asked for"]
    fn ignored_test() {
        assert_eq!(add(0, 0), 0);
    }

    #[test]
    #[should_panic(expected = "overflow")]
    fn panics_on_overflow() {
        add(u32::MAX, 1);
    }

    #[test]
    fn returns_a_result() -> Result<(), String> {
        checked_divide(4, 2)
            .map(|_| ())
            .ok_or("division by zero".into())
    }

    #[test]
    #[rustfmt::skip]
    fn
    name_on_its_own_line() {
        assert_eq!(checked_divide(1, 0), None);
    }

    /// Named like a test, but without a test attribute.
    fn test_helper() -> u32 {
        add(1, 1)
    }

    #[test]
    fn uses_a_helper() {
        assert_eq!(test_helper(), 2);
    }

    mod nested {
        mod deeper {
            #[test]
            fn two_modules_deep() {
                assert_eq!(crate::add(1, 1), 2);
            }
        }
    }

    // The harness does not run a test inside a function body.
    #[allow(dead_code, unnameable_test_items)]
    fn outer() {
        #[test]
        fn inside_a_function_body() {}
    }

    macro_rules! generated_test {
        ($name:ident, $left:expr, $right:expr, $sum:expr) => {
            #[test]
            fn $name() {
                assert_eq!(add($left, $right), $sum);
            }
        };
    }

    generated_test!(generated_by_a_macro, 1, 2, 3);
}
