use chrono::{Local, NaiveDate};
use serde_json::json;
use std::{fs, io::Write, path::PathBuf, sync::OnceLock};
static LOG: OnceLock<Option<PathBuf>> = OnceLock::new();
pub fn write(kind: &str, msg: &str, elapsed_ms: u128) {
    let now = Local::now();
    let Some(dir) = LOG.get_or_init(|| {
        let dir = std::env::current_exe().ok()?.parent()?.join("logs");
        fs::create_dir_all(&dir).ok()?;
        for f in fs::read_dir(&dir).ok()?.flatten() {
            let path = f.path();
            if let Some(s) = path
                .file_name()
                .and_then(|s| s.to_str())
                .and_then(|s| s.strip_prefix("fontcrate-"))
                .and_then(|s| s.strip_suffix(".jsonl"))
            {
                if NaiveDate::parse_from_str(s, "%Y-%m-%d")
                    .is_ok_and(|d| (now.date_naive() - d).num_days() >= 14)
                {
                    let _ = fs::remove_file(path);
                }
            }
        }
        Some(dir)
    }) else {
        return;
    };
    let name = now.format("fontcrate-%Y-%m-%d.jsonl").to_string();
    if let Ok(mut file) = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(dir.join(name))
    {
        let _ = writeln!(
            file,
            "{}",
            json!({"time":now.to_rfc3339(),"event":kind,"detail":msg,"elapsedMs":elapsed_ms,"thread":format!("{:?}",std::thread::current().id())})
        );
    }
}
