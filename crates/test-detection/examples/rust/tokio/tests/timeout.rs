//! An integration test with Tokio's attribute by its full path.

use std::time::Duration;

use example_tokio::countdown;

#[::tokio::test]
async fn finishes_within_a_second() {
    let result = tokio::time::timeout(Duration::from_secs(1), countdown(5)).await;
    assert_eq!(result.map(|values| values.len()), Ok(6));
}
