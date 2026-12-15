//! An integration test: a crate of its own whose tests sit at the top of the file.

use example_libtest::{add, checked_divide};

#[test]
fn adds_from_outside_the_crate() {
    assert_eq!(add(40, 2), 42);
}

#[::core::prelude::v1::test]
fn with_the_full_path_of_the_attribute() {
    assert_eq!(checked_divide(9, 3), Some(3));
}
