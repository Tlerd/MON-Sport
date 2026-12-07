pub fn is_retryable(code: &str) -> bool {
    code == "40P01"
}

pub fn is_exclusion(code: &str) -> bool {
    code == "23P01"
}
