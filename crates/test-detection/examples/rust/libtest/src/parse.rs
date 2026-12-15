//! A module in a file of its own, whose tests are detected when this file is passed.

pub fn parse_number(text: &str) -> Option<u32> {
    text.trim().parse().ok()
}

#[cfg(test)]
mod tests {
    use super::parse_number;

    #[test]
    fn parses_a_number() {
        assert_eq!(parse_number(" 42 "), Some(42));
    }

    #[test]
    fn rejects_text() {
        assert_eq!(parse_number("forty-two"), None);
    }
}
