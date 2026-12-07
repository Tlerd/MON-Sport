#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, unsafe_code)]

#[derive(Debug)]
pub struct HealthStatus {
    pub ok: bool,
    pub url: &'static str,
    pub raw: &'static str,
    pub quote: char,
}

#[allow(dead_code)]
pub fn sample() -> HealthStatus {
    HealthStatus {
        ok: true,
        url: "https://example.com/a//b",
        raw: r#"/* not a comment */"#,
        quote: '"',
    }
}
