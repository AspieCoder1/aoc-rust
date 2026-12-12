pub fn as_lines(input: &str) -> Vec<&str> {
    input.lines().collect()
}

pub fn parse_lines<T>(input: &str) -> Result<Vec<T>, T::Err>
where
    T: std::str::FromStr,
{
    input.lines().map(str::parse).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_as_lines() {
        assert_eq!(as_lines("a\nb\nc"), vec!["a", "b", "c"]);
        assert_eq!(as_lines(""), Vec::<&str>::new());
    }

    #[test]
    fn test_parse_lines() {
        let parsed: Vec<i32> = parse_lines("1\n2\n-3").unwrap();
        assert_eq!(parsed, vec![1, 2, -3]);
    }

    #[test]
    fn test_parse_lines_returns_err_on_invalid_input() {
        let result: Result<Vec<i32>, _> = parse_lines("1\nnot a number");
        assert!(result.is_err());
    }
}