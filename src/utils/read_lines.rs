pub fn as_lines(input: &str) -> Vec<&str> {
    input.lines().collect()
}

pub fn parse_lines<T>(input: &str) -> Vec<T>
where
    T: std::str::FromStr,
    <T as std::str::FromStr>::Err: std::fmt::Debug
{
    input.lines()
        .map(|line| line.parse::<T>().unwrap())
        .collect()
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
        let parsed: Vec<i32> = parse_lines("1\n2\n-3");
        assert_eq!(parsed, vec![1, 2, -3]);
    }

    #[test]
    #[should_panic]
    fn test_parse_lines_panics_on_invalid_input() {
        let _: Vec<i32> = parse_lines("1\nnot a number");
    }
}