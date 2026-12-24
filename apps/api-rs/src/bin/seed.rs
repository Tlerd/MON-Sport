#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, unsafe_code)]

use std::collections::HashMap;
use std::path::Path;

use monsport_api::seed::seed_database;
use time::OffsetDateTime;

fn read_dotenv_file(path: &Path) -> HashMap<String, String> {
    let mut vars = HashMap::new();
    let Ok(contents) = std::fs::read_to_string(path) else {
        return vars;
    };
    for raw_line in contents.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let line = line.strip_prefix("export ").unwrap_or(line).trim();
        let Some((key, raw_value)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim();
        if key.is_empty() {
            continue;
        }
        let trimmed = raw_value.trim();
        let value = if (trimmed.starts_with('"') && trimmed.ends_with('"') && trimmed.len() >= 2)
            || (trimmed.starts_with('\'') && trimmed.ends_with('\'') && trimmed.len() >= 2)
        {
            &trimmed[1..trimmed.len() - 1]
        } else {
            trimmed
        };
        vars.entry(key.to_owned())
            .or_insert_with(|| value.to_owned());
    }
    vars
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dotenv = read_dotenv_file(Path::new(".env"));
    let env_or_dotenv = |key: &str| std::env::var(key).ok().or_else(|| dotenv.get(key).cloned());
    let url = env_or_dotenv("DATABASE_URL").unwrap_or_default();
    let password = env_or_dotenv("SEED_PASSWORD").unwrap_or_else(|| "monsport123".to_owned());
    let done = seed_database(&url, &password, OffsetDateTime::now_utc()).await?;
    println!(
        "Seeded {} accounts, {} venues, and {} open matches.",
        done.accounts, done.venues, done.matches
    );
    Ok(())
}
