use crate::db::*;
use anyhow::{Context, Result, ensure};
use rfd::FileDialog;
use rusqlite::Connection;
use std::{collections::HashSet, fs, io::Write, path::Path};

pub fn save(path: &Path, bytes: &[u8]) -> Result<()> {
    let mut f = tempfile::NamedTempFile::new_in(path.parent().context("目标目录")?)?;
    f.write_all(bytes)?;
    f.as_file().sync_all()?;
    f.persist_noclobber(path)?;
    Ok(())
}
pub fn import(db: &Connection, root: &Path) -> Result<String> {
    let paths = FileDialog::new()
        .add_filter("字体", &["ttf", "ttc", "otc", "otf"])
        .pick_files()
        .context("已取消")?;
    import_paths(db, root, paths)
}
fn import_paths(db: &Connection, root: &Path, paths: Vec<std::path::PathBuf>) -> Result<String> {
    let dst = root.join("ImportedFonts");
    let mut notes = vec![];
    let total = paths.len();
    for (i, p) in paths.into_iter().enumerate() {
        #[cfg(fontcrate_gpui)]
        {
            crate::meter(i, total);
            crate::progress(p.display().to_string());
        }
        #[cfg(not(fontcrate_gpui))]
        crate::progress(format!("导入 {}/{} · {}", i + 1, total, p.display()));
        if check().is_err() {
            notes.push("已取消".into());
            break;
        }
        let result = (|| -> Result<()> {
            ensure!(supported(&p), "格式不支持");
            let b = fs::read(&p)?;
            parse(&b)?;
            let dir = dst.join(hash(&b));
            fs::create_dir_all(&dir)?;
            if !fs::read_dir(&dir)?
                .flatten()
                .any(|e| supported(&e.path()) && fs::read(e.path()).is_ok_and(|v| v == b))
            {
                save(&dir.join(unique(&p, Some(&dir), &mut HashSet::new())), &b)?;
            }
            Ok(())
        })();
        notes.push(format!(
            "{} · {}",
            p.display(),
            result
                .map(|_| "导入成功".to_string())
                .unwrap_or_else(|e| e.to_string())
        ));
    }
    #[cfg(fontcrate_gpui)]
    if !CANCEL.load(std::sync::atomic::Ordering::Relaxed) {
        crate::meter(total, total);
    }
    if dst.exists() {
        let id = add(db, &dst)?;
        CANCEL.store(false, std::sync::atomic::Ordering::Relaxed);
        notes.push(scan(db, id, false)?);
    }
    Ok(notes.join("\n"))
}
fn unique(p: &Path, dir: Option<&Path>, names: &mut HashSet<String>) -> String {
    let mut stem: String = p
        .file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .trim()
        .trim_end_matches(['.', ' '])
        .chars()
        .take(128)
        .map(|c| {
            if c.is_control() || r#"<>:"/\|?*"#.contains(c) {
                '_'
            } else {
                c
            }
        })
        .collect();
    if stem.is_empty() {
        stem = "字体".to_string();
    }
    let base = stem.split('.').next().unwrap_or_default().to_uppercase();
    if matches!(base.as_str(), "CON" | "NUL" | "PRN" | "AUX")
        || (1..=9).any(|n| base == format!("LPT{n}") || base == format!("COM{n}"))
    {
        stem.insert(0, '_');
    }
    let ext = p.extension().unwrap_or_default().to_string_lossy();
    for i in 1.. {
        let name = if i == 1 {
            format!("{stem}.{ext}")
        } else {
            format!("{stem} ({i}).{ext}")
        };
        if !dir.is_some_and(|d| d.join(&name).exists()) && names.insert(name.to_lowercase()) {
            return name;
        }
    }
    unreachable!()
}
pub fn export(db: &Connection, rows: &[Row], zip_mode: bool) -> Result<String> {
    ensure!(!rows.is_empty(), "没有要导出的字体");
    let single = rows.iter().all(|r| r.hash == rows[0].hash);
    let dest = if zip_mode {
        FileDialog::new().set_file_name("FontCrate.zip").save_file()
    } else if single {
        let (p, _) = verified(db, &rows[0].hash)?;
        FileDialog::new()
            .set_file_name(p.file_name().unwrap_or_default().to_string_lossy())
            .save_file()
    } else {
        FileDialog::new().pick_folder()
    }
    .context("已取消")?;
    write_export(db, rows, zip_mode, single, dest)
}
fn write_export(
    db: &Connection,
    rows: &[Row],
    zip_mode: bool,
    single: bool,
    dest: std::path::PathBuf,
) -> Result<String> {
    if zip_mode {
        ensure!(
            dest.extension()
                .is_some_and(|s| s.eq_ignore_ascii_case("zip")),
            "压缩包扩展名必须为 .zip"
        );
    }
    if single || zip_mode {
        ensure!(!db.query_row("SELECT EXISTS(SELECT 1 FROM locations WHERE path=? UNION SELECT 1 FROM operations WHERE path=? COLLATE NOCASE)",[dest.to_string_lossy(),dest.to_string_lossy()],|r|r.get::<_,bool>(0))?,"拒绝覆盖字体来源或托管副本");
        if dest.try_exists()? {
            ensure!(dest.is_file() && !dest.is_symlink(), "目标文件不可替换");
            let real = dest.canonicalize()?;
            for path in strings(
                db,
                "SELECT path FROM locations UNION SELECT path FROM operations",
            )? {
                ensure!(
                    !Path::new(&path).canonicalize().is_ok_and(|p| p == real),
                    "拒绝覆盖字体来源或托管副本"
                );
            }
        }
    }
    let mut archive = if zip_mode {
        Some(zip::ZipWriter::new(tempfile::NamedTempFile::new_in(
            dest.parent().context("导出目录")?,
        )?))
    } else {
        None
    };
    let mut hashes = HashSet::new();
    let mut names = HashSet::new();
    let mut log = vec![];
    for (i, r) in rows.iter().enumerate() {
        #[cfg(fontcrate_gpui)]
        {
            crate::meter(i, rows.len());
            crate::progress(r.name.to_string());
        }
        #[cfg(not(fontcrate_gpui))]
        crate::progress(format!("导出 {}/{} · {}", i + 1, rows.len(), r.name));
        check()?;
        if !hashes.insert(&r.hash) {
            continue;
        }
        let (p, b) = match verified(db, &r.hash) {
            Ok(v) => v,
            Err(e) => {
                log.push(format!("{} · {e}", r.name));
                continue;
            }
        };
        ensure!(supported(&p), "非法扩展名");
        let name = unique(&p, (!zip_mode).then_some(dest.as_path()), &mut names);
        if let Some(z) = archive.as_mut() {
            z.start_file(&name, zip::write::SimpleFileOptions::default())?;
            z.write_all(&b)?;
        } else {
            let target = if single {
                dest.clone()
            } else {
                dest.join(&name)
            };
            ensure!(supported(&target), "请保留字体扩展名");
            if single {
                let mut t = tempfile::NamedTempFile::new_in(target.parent().context("目录")?)?;
                t.write_all(&b)?;
                check()?;
                t.persist(&target)?;
            } else if let Err(e) = save(&target, &b) {
                log.push(format!("{name} · {e}"));
                continue;
            }
        }
        log.push(format!("已导出 {name}"));
    }
    #[cfg(fontcrate_gpui)]
    crate::meter(rows.len(), rows.len());
    if let Some(z) = archive {
        ensure!(!names.is_empty(), "没有可导出的字体");
        let file = z.finish()?;
        check()?;
        file.persist(&dest)?;
    }
    Ok(log.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn safe_names() {
        let mut seen = HashSet::new();
        for (name, safe) in [
            ("CON.ttf", "_CON.ttf"),
            ("con.ttf", "_con (2).ttf"),
            ("a:b.ttf", "a_b.ttf"),
            ("LPT4.otf", "_LPT4.otf"),
        ] {
            assert_eq!(unique(Path::new(name), None, &mut seen), safe)
        }
    }
    #[test]
    fn import_and_zip() -> Result<()> {
        let d = tempfile::tempdir()?;
        let db = open(&d.path().join("db"))?;
        let path = if cfg!(windows) {
            r"C:\Windows\Fonts\arial.ttf"
        } else {
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
        };
        let p = Path::new(path).to_owned();
        import_paths(&db, d.path(), vec![p.clone(), p])?;
        let list = rows(&db)?;
        assert_eq!(list.len(), 1);
        let a = &list[0];
        let dest = d.path().join("out.zip");
        assert!(write_export(&db, &list, false, true, a.path.clone().unwrap()).is_err());
        assert!(write_export(&db, &list, true, true, d.path().join("bogus.ttf")).is_err());
        write_export(&db, &[a.clone(), a.clone()], true, true, dest.clone())?;
        let bytes = fs::read(&dest)?;
        let zip = zip::ZipArchive::new(std::io::Cursor::new(&bytes))?;
        assert_eq!(zip.len(), 1);
        fs::remove_file(a.path.as_ref().unwrap())?;
        assert!(write_export(&db, &list, true, true, dest.clone()).is_err());
        assert_eq!(bytes, fs::read(dest)?);
        Ok(())
    }
}
