//! A countdown on Tokio's timer, tested with `#[tokio::test]` in its variants.

use std::time::Duration;

pub async fn countdown(from: u32) -> Vec<u32> {
    let mut seen = Vec::new();
    for value in (0..=from).rev() {
        tokio::time::sleep(Duration::from_millis(1)).await;
        seen.push(value);
    }
    seen
}

#[cfg(test)]
mod tests {
    use super::countdown;

    #[tokio::test]
    async fn counts_down_to_zero() {
        assert_eq!(countdown(2).await, [2, 1, 0]);
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn runs_on_several_threads() {
        let handle = tokio::spawn(countdown(1));
        assert_eq!(handle.await.unwrap(), [1, 0]);
    }

    #[tokio::test(flavor = "current_thread")]
    #[ignore = "listed and skipped unless asked for"]
    async fn ignored_test() {}

    /// Async, but without a test attribute: a helper.
    async fn test_helper() -> usize {
        countdown(3).await.len()
    }

    #[tokio::test]
    async fn uses_a_helper() {
        assert_eq!(test_helper().await, 4);
    }

    mod blocking {
        #[test]
        fn a_plain_test_with_its_own_runtime() {
            let runtime = tokio::runtime::Runtime::new().unwrap();
            assert_eq!(runtime.block_on(super::countdown(0)), [0]);
        }
    }
}
