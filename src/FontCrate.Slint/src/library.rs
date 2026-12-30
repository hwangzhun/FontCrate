use crate::{db::*, render, transfer};
use anyhow::{Context, Result, ensure};
use rusqlite::{Connection, params};
use serde_json::{Value, json};
use std::{
    collections::HashSet,
    fs,
    io::Write,
    path::{Path, PathBuf},
    sync::Arc,
};

pub fn data_dir() -> Result<PathBuf> {
    #[cfg(windows)]
    let base = PathBuf::from(std::env::var_os("LOCALAPPDATA").context("找不到用户目录")?);
    #[cfg(not(windows))]
    let base = PathBuf::from(std::env::var_os("XDG_DATA_HOME").unwrap_or_else(|| {
        format!("{}/.local/share", std::env::var("HOME").unwrap_or_default()).into()
    }));
    let dir = base.join("FontCrate");
    Ok(if !dir.exists() && base.join("FontLite").is_dir() {
        base.join("FontLite")
    } else {
        dir
    })
}
fn tag_summary(all: &[Row], members: &HashSet<String>) -> String {
    let hashes: HashSet<_> = all
        .iter()
        .filter(|f| members.contains(&f.id))
        .map(|f| f.hash.as_str())
        .collect();
    if hashes.is_empty() {
        return String::new();
    }
    let affected = all
        .iter()
        .filter(|f| hashes.contains(f.hash.as_str()))
        .count();
    format!(
        "{} 个文件，共影响 {} 款字体。集合字体按整个文件启用。",
        hashes.len(),
        affected
    )
}
#[cfg(fontcrate_gpui)]
fn tag_plan(all: &[Row], members: &HashSet<String>, remove: bool) -> (Vec<String>, String) {
    let ids: Vec<_> = all
        .iter()
        .filter(|f| {
            members.contains(&f.id)
                && if remove {
                    f.active
                } else {
                    !f.active && f.path.is_some() && !f.installed
                }
        })
        .map(|f| f.id.clone())
        .collect();
    let mut summary = tag_summary(all, &ids.iter().cloned().collect());
    if remove {
        summary = summary.replace("按整个文件启用", "按整个文件停用")
    }
    (ids, summary)
}
#[cfg(any(windows, test))]
fn tag_faces(db: &Connection, r: &Value) -> Result<Vec<String>> {
    let id = selected(db, r, "tagName")?.context("请先选择具体标签")?;
    let ids = db
        .prepare("SELECT face_id FROM face_tags WHERE tag_id=? ORDER BY face_id")?
        .query_map([id], |row| row.get(0))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    ensure!(!ids.is_empty(), "此标签暂无字体");
    Ok(ids)
}
fn string<'a>(r: &'a Value, k: &str) -> &'a str {
    r[k].as_str().unwrap_or_default()
}
fn num(r: &Value, k: &str) -> i32 {
    r[k].as_i64().unwrap_or_default() as i32
}
fn ids(r: &Value, k: &str) -> Vec<String> {
    r[k].as_array()
        .into_iter()
        .flatten()
        .filter_map(|v| v.as_str().map(String::from))
        .collect()
}
fn selected(db: &Connection, r: &Value, k: &str) -> Result<Option<i64>> {
    let name = string(r, k);
    if name.is_empty() {
        return Ok(None);
    }
    Ok(Some(
        db.query_row(
            if k == "sourceName" || k == "manageSource" {
                "SELECT id FROM sources WHERE path=?"
            } else {
                "SELECT id FROM tags WHERE name=?"
            },
            [name],
            |r| r.get(0),
        )
        .context("筛选项已变化，请重新选择")?,
    ))
}
fn members(db: &Connection, sql: &str, id: Option<i64>) -> Result<Option<HashSet<String>>> {
    if let Some(id) = id {
        Ok(Some(
            db.prepare(sql)?
                .query_map([id], |r| r.get(0))?
                .collect::<rusqlite::Result<_>>()?,
        ))
    } else {
        Ok(None)
    }
}
fn status(f: &Row) -> &'static str {
    if f.path.is_none() {
        "来源不可用"
    } else if f.active {
        "临时启用"
    } else if f.installed {
        "已安装"
    } else {
        "未启用"
    }
}
pub struct Library {
    db: Connection,
    dir: PathBuf,
    all: Vec<Row>,
    by_face: std::collections::HashMap<String, usize>,
    notes: Vec<String>,
    theme: String,
    cache: std::collections::VecDeque<(String, Value)>,
    #[cfg(windows)]
    installed: crate::windows::Installed,
    _lock: fs::File,
}
impl Library {
    pub fn new(dir: PathBuf) -> Result<Self> {
        fs::create_dir_all(&dir)?;
        let lock = fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(false)
            .open(dir.join("studio.lock"))?;
        fs2::FileExt::try_lock_exclusive(&lock).context("字体库正在使用")?;
        let db = open(&dir.join("library.db"))?;
        let settings: Value =
            serde_json::from_slice(&fs::read(dir.join("settings.json")).unwrap_or_default())
                .unwrap_or_default();
        let theme = settings["Theme"]
            .as_str()
            .filter(|t| matches!(*t, "System" | "Dark" | "Light"))
            .unwrap_or("System")
            .to_string();
        let all = rows(&db)?;
        Ok(Self {
            db,
            dir,
            by_face: Self::index_rows(&all),
            all,
            notes: vec![],
            theme,
            cache: Default::default(),
            _lock: lock,
            #[cfg(windows)]
            installed: Default::default(),
        })
    }
    pub fn note(&mut self, text: String) {
        self.notes.insert(0, text);
        self.notes.truncate(100)
    }
    pub fn shutdown(&self) -> Result<()> {
        #[cfg(windows)]
        crate::windows::recover(&self.db, &self.dir, true, false)?;
        Ok(())
    }
    fn actions(&mut self, r: &Value) -> Result<String> {
        let db = &self.db;
        let cmd = string(r, "cmd");
        let by_id: std::collections::HashMap<_, _> =
            self.all.iter().map(|f| (f.id.as_str(), f)).collect();
        #[cfg(windows)]
        let (cmd, picked) = if matches!(cmd, "activate-tag" | "deactivate-tag") {
            let ids = tag_faces(db, r)?;
            #[cfg(fontcrate_gpui)]
            let remove = cmd == "deactivate-tag";
            #[cfg(fontcrate_gpui)]
            let (ids, summary) = tag_plan(&self.all, &ids.into_iter().collect(), remove);
            #[cfg(not(fontcrate_gpui))]
            let (remove, summary) = (
                false,
                tag_summary(&self.all, &ids.iter().cloned().collect()),
            );
            ensure!(
                remove == (cmd == "deactivate-tag"),
                "字体状态已变化，请重新确认"
            );
            ensure!(
                !summary.is_empty()
                    && summary == string(r, "tagSummary")
                    && string(r, "confirmedTag") == string(r, "tagName"),
                "标签已变化，请重新确认"
            );
            crate::log::write("activate-tag", "已核对标签范围", 0);
            (if remove { "deactivate" } else { "activate" }, ids)
        } else {
            (cmd, ids(r, "ids"))
        };
        #[cfg(not(windows))]
        let picked = ids(r, "ids");
        let faces: Vec<_> = picked
            .iter()
            .map(|id| {
                by_id
                    .get(id.as_str())
                    .cloned()
                    .cloned()
                    .context("选择已失效")
            })
            .collect::<Result<_>>()?;
        let tag = || selected(db, r, "targetTag")?.context("请先选择具体标签");
        let source = || selected(db, r, "manageSource")?.context("请先选择具体来源");
        let edit = string(r, "edit").trim();
        match cmd {
            "repository" => {
                #[cfg(windows)]
                std::process::Command::new("explorer.exe")
                    .arg("https://github.com/hwangzhun/FontCrate")
                    .spawn()?;
                #[cfg(not(windows))]
                std::process::Command::new("xdg-open")
                    .arg("https://github.com/hwangzhun/FontCrate")
                    .spawn()?;
            }
            "licenses" => {
                let d = self.dir.join("licenses");
                fs::create_dir_all(&d)?;
                for (name, value) in [
                    ("GPL-3.txt", include_str!("../../../LICENSE")),
                    (
                        concat!("Rust-", env!("CARGO_PKG_VERSION"), ".txt"),
                        include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/NOTICE.txt")),
                    ),
                ] {
                    if !d.join(name).try_exists()? {
                        transfer::save(&d.join(name), value.as_bytes())?;
                    }
                }
                #[cfg(windows)]
                std::process::Command::new("explorer.exe").arg(&d).spawn()?;
                #[cfg(not(windows))]
                std::process::Command::new("xdg-open").arg(&d).spawn()?;
            }
            "add" => {
                let p = rfd::FileDialog::new().pick_folder().context("已取消")?;
                return scan(db, add(db, &p)?, false);
            }
            "scan" | "verify" | "all-scan" => {
                let mut notes = vec![];
                let paths = strings(db, "SELECT path FROM sources ORDER BY path")?;
                for p in paths {
                    if cmd != "all-scan"
                        && !string(r, "manageSource").is_empty()
                        && string(r, "manageSource") != p
                    {
                        continue;
                    }
                    check()?;
                    notes.push(
                        scan(db, add(db, Path::new(&p))?, cmd == "verify")
                            .unwrap_or_else(|e| e.to_string()),
                    )
                }
                return Ok(notes.join("\n"));
            }
            "open-dir" => {
                let dir = Path::new(string(r, "manageSource"));
                ensure!(dir.is_absolute() && dir.is_dir(), "请选择有效目录");
                #[cfg(windows)]
                std::process::Command::new("explorer.exe")
                    .arg(dir)
                    .spawn()?;
                #[cfg(not(windows))]
                std::process::Command::new("xdg-open").arg(dir).spawn()?;
            }
            "remove-source" => {
                let id = source()?;
                crate::confirm(
                    "移除来源",
                    &format!(
                        "从库中移除来源 {}？磁盘文件会保留。",
                        string(r, "manageSource")
                    ),
                )?;
                db.execute("DELETE FROM sources WHERE id=?", [id])?;
            }
            "favorite" | "assign" | "detach" => {
                ensure!(!faces.is_empty(), "请选择字体");
                let tx = db.unchecked_transaction()?;
                let fav = !faces.iter().all(|f| f.favorite);
                for f in faces {
                    match cmd {
                        "favorite" => tx.execute(
                            "UPDATE faces SET favorite=? WHERE id=?",
                            params![fav, f.id],
                        )?,
                        "assign" => tx.execute(
                            "INSERT OR IGNORE INTO face_tags(face_id,tag_id) VALUES(?,?)",
                            params![f.id, tag()?],
                        )?,
                        _ => tx.execute(
                            "DELETE FROM face_tags WHERE face_id=? AND tag_id=?",
                            params![f.id, tag()?],
                        )?,
                    };
                }
                tx.commit()?;
            }
            "new-tag" | "new-assign" | "rename" => {
                ensure!(
                    !edit.is_empty() && edit.chars().count() <= 100,
                    "标签名为 1–100 个字符"
                );
                if cmd != "rename" {
                    let tx = db.unchecked_transaction()?;
                    tx.execute("INSERT INTO tags(name) VALUES(?)", [edit])?;
                    let id = tx.last_insert_rowid();
                    if cmd == "new-assign" {
                        ensure!(!faces.is_empty(), "请先选择字体");
                        for f in faces {
                            tx.execute(
                                "INSERT INTO face_tags(face_id,tag_id) VALUES(?,?)",
                                params![f.id, id],
                            )?;
                        }
                    }
                    tx.commit()?;
                } else {
                    db.execute("UPDATE tags SET name=? WHERE id=?", params![edit, tag()?])?;
                }
            }
            "delete-tag" => {
                let id = tag()?;
                crate::confirm(
                    "删除标签",
                    &format!(
                        "删除标签 {} 和全部关联？字体文件会保留。",
                        string(r, "targetTag")
                    ),
                )?;
                db.execute("DELETE FROM tags WHERE id=?", [id])?;
            }
            "import" => return transfer::import(db, &self.dir),
            "zip" | "export" => return transfer::export(db, &faces, cmd == "zip"),
            "tag-zip" => {
                let keys = members(
                    db,
                    "SELECT face_id FROM face_tags WHERE tag_id=?",
                    Some(tag()?),
                )?
                .unwrap();
                return transfer::export(
                    db,
                    &self
                        .all
                        .iter()
                        .filter(|f| keys.contains(&f.id))
                        .cloned()
                        .collect::<Vec<_>>(),
                    true,
                );
            }
            "locate" => {
                let path = by_id
                    .get(string(r, "focus"))
                    .and_then(|f| f.path.as_ref())
                    .context("来源不可用")?;
                #[cfg(windows)]
                std::process::Command::new("explorer.exe")
                    .arg("/select,")
                    .arg(path)
                    .spawn()?;
                #[cfg(not(windows))]
                std::process::Command::new("xdg-open")
                    .arg(path.parent().context("目录")?)
                    .spawn()?;
            }
            "errors" | "report" => {
                let s = if cmd == "errors" {
                    strings(db, "SELECT path||'  '||message FROM scan_errors")?.join("\n")
                } else {
                    self.notes.join("\n\n")
                };
                let p = rfd::FileDialog::new()
                    .set_file_name("FontCrate-report.txt")
                    .save_file()
                    .context("已取消")?;
                transfer::save(&p, s.as_bytes())?;
            }
            "Light" | "Dark" | "System" => {
                let mut t = tempfile::NamedTempFile::new_in(&self.dir)?;
                write!(t, "{}", json!({"Theme":cmd}))?;
                t.persist(self.dir.join("settings.json"))?;
                self.theme = cmd.into();
            }
            #[cfg(windows)]
            "startup" | "recover" | "refresh" => {
                let recovery = if cmd == "refresh" {
                    Ok(())
                } else {
                    crate::windows::recover(db, &self.dir, false, cmd == "recover")
                };
                self.installed.refresh(db)?;
                recovery?;
            }
            #[cfg(windows)]
            "activate" | "deactivate" | "install" | "uninstall" => {
                ensure!(!faces.is_empty(), "请选择字体");
                let mut hashes = HashSet::new();
                let mut jobs = vec![];
                for f in &faces {
                    if hashes.insert(&f.hash) {
                        jobs.push(f)
                    }
                }
                let title = match cmd {
                    "activate" => "临时启用",
                    "deactivate" => "停用",
                    "install" => "安装到当前用户",
                    _ => "卸载本工具安装的字体",
                };
                if !matches!(string(r, "cmd"), "activate-tag" | "deactivate-tag") {
                    let affected: Vec<_> = self
                        .all
                        .iter()
                        .filter(|f| hashes.contains(&f.hash))
                        .map(|f| f.name.as_str())
                        .collect();
                    crate::confirm(
                        title,
                        &format!(
                            "{} 个文件，共 {} 款字体。集合字体按整个文件处理。\n{}",
                            jobs.len(),
                            affected.len(),
                            affected
                                .iter()
                                .take(20)
                                .copied()
                                .collect::<Vec<_>>()
                                .join("\n")
                        ),
                    )?;
                }
                #[cfg(fontcrate_gpui)]
                crate::meter(0, jobs.len());
                if cmd == "activate" || cmd == "install" {
                    self.installed.refresh(db)?;
                }
                let results = if matches!(cmd, "activate" | "deactivate") {
                    crate::windows::temporary_batch(
                        &self.dir,
                        &self.installed,
                        &jobs,
                        &self.all,
                        cmd == "activate",
                    )
                } else {
                    let mut results = vec![];
                    for (i, f) in jobs.iter().enumerate() {
                        if check().is_err() {
                            results.push("剩余任务已取消".into());
                            break;
                        }
                        #[cfg(fontcrate_gpui)]
                        crate::progress(f.name.clone());
                        #[cfg(not(fontcrate_gpui))]
                        crate::progress(format!("{title}  {}/{} · {}", i + 1, jobs.len(), f.name));
                        let action = (|| -> Result<()> {
                            if cmd == "install" {
                                self.installed.apply(db, &self.dir, &f.hash, true)
                            } else {
                                let id=db.query_row("SELECT id FROM operations WHERE hash=? AND kind='install' AND stage='installed' ORDER BY id DESC LIMIT 1",[&f.hash],|r|r.get(0)).context("无可用安装记录")?;
                                crate::windows::remove(db, &self.dir, id, true)
                            }
                        })();
                        #[cfg(fontcrate_gpui)]
                        crate::meter(i + 1, jobs.len());
                        crate::log::write(cmd, &format!("{} {} {:?}", f.hash, f.name, action), 0);
                        results.push(format!(
                            "{title} · {} · {}",
                            f.name,
                            action
                                .map(|_| "成功".to_string())
                                .unwrap_or_else(|e| e.to_string())
                        ));
                    }
                    if cmd == "uninstall" {
                        self.installed
                            .refresh(db)
                            .unwrap_or_else(|e| results.push(format!("状态刷新未完成 · {e}")));
                    }
                    results
                };
                crate::windows::notify();
                return Ok(results.join("\n"));
            }
            #[cfg(not(windows))]
            "startup" | "refresh" => {}
            _ => anyhow::bail!("当前平台无法执行该操作"),
        }
        Ok(match cmd {
            "Light" | "Dark" | "System" => "已保存外观设置".into(),
            "recover" => "已完成字体状态检查与恢复".into(),
            "licenses" => "已打开许可文件夹".into(),
            "repository" => "已打开项目主页".into(),
            _ => format!("{} · 已完成", cmd),
        })
    }
    fn draw(
        &mut self,
        row: &Row,
        text: &str,
        size: i32,
        width: i32,
        paper: i32,
        lines: usize,
    ) -> Result<Value> {
        let key = format!("{}:{size}:{width}:{paper}:{lines}:{text}", row.id);
        if let Some((_, v)) = self.cache.iter().find(|(k, _)| k == &key) {
            return Ok(v.clone());
        }
        let (_, b) = verified(&self.db, &row.hash)?;
        let lacks_cjk =
            ttf_parser::Face::parse(&b, row.index).is_ok_and(|f| f.glyph_index('字').is_none());
        let text = match text {
            "字体之美 Aa 123" if lacks_cjk => "Ag 0123",
            "明月松间照，清泉石上流。 Aa Bb Cc 0123456789" if lacks_cjk => {
                if cfg!(fontcrate_gpui) {
                    "Aa Bb Cc\n0123456789\nThe quick\nbrown fox\njumps over\nthe lazy dog."
                } else {
                    "Aa Bb Cc\n0123456789\nThe quick brown fox jumps over the lazy dog."
                }
            }
            "明月松间照，清泉石上流。 Aa Bb Cc 0123456789" => {
                "明月松间照\n清泉石上流\nAa Bb Cc\n0123456789"
            }
            _ => text,
        };
        let v = render::render(Arc::new(b), row.index, text, size, width, paper, lines)?;
        if lines == 1 || lines == 20 {
            self.cache.push_front((key, v.clone()));
            let mut n = 0usize;
            self.cache.retain(|(_, img)| {
                n += img["data"].as_str().map_or(0, str::len);
                n <= 64 * 1024 * 1024
            });
            self.cache.truncate(40);
        }
        Ok(v)
    }
    fn index_rows(rows: &[Row]) -> std::collections::HashMap<String, usize> {
        rows.iter()
            .enumerate()
            .map(|(i, f)| (f.id.clone(), i))
            .collect()
    }
    #[cfg(fontcrate_gpui)]
    pub fn thumbnail(
        &mut self,
        id: &str,
        text: &str,
        size: i32,
        width: i32,
        paper: i32,
    ) -> Result<Value> {
        let index = *self.by_face.get(id).context("字体不可用")?;
        let row = self.all[index].clone();
        self.draw(&row, text, size, width, paper, 1)
    }
    #[cfg(not(fontcrate_gpui))]
    pub fn thumbnails(&mut self, r: &Value) {
        let generation = r["generation"].as_u64().unwrap();
        let managed = r["managed"] == true;
        for id in ids(r, "ids") {
            let Some(&index) = self.by_face.get(&id) else {
                continue;
            };
            if !crate::current_generation(generation) {
                return;
            }
            let row = self.all[index].clone();
            let sample = self.draw(
                &row,
                string(r, "text"),
                num(r, "size"),
                num(r, "width"),
                num(r, "paper"),
                1,
            );
            crate::post(move |u| {
                if !crate::current_generation(generation) {
                    return;
                }
                let model = if managed {
                    u.get_browser()
                } else {
                    u.get_faces()
                };
                use slint::Model;
                if let Some((i, mut face)) = model
                    .iter()
                    .enumerate()
                    .find(|(_, f)| f.id.as_str() == row.id)
                {
                    match sample {
                        Ok(v) => face.sample = crate::image(&v),
                        Err(e) => face.status = format!("预览失败 · {e}").into(),
                    }
                    model.set_row_data(i, face);
                }
            });
        }
    }
    pub fn handle(&mut self, r: &Value) -> Result<Value> {
        let cmd = string(r, "cmd");
        let mut note = String::new();
        let mut new_tag = "";
        let mut renamed = "";
        if cmd != "page" {
            let start = std::time::Instant::now();
            let result = self.actions(r);
            if result.is_ok() && matches!(cmd, "new-tag" | "new-assign" | "rename") {
                new_tag = string(r, "edit").trim();
                if cmd == "rename" {
                    renamed = string(r, "targetTag");
                }
            }
            self.cache.clear();
            #[cfg(windows)]
            if matches!(cmd, "add" | "scan" | "verify" | "all-scan" | "import") {
                self.installed.sync(&self.db)?;
            }
            self.all = rows(&self.db)?;
            self.by_face = Self::index_rows(&self.all);
            let msg = result.unwrap_or_else(|e| format!("未完成 · {e:#}"));
            crate::log::write(cmd, &msg, start.elapsed().as_millis());
            note = msg.lines().next().unwrap_or_default().to_string();
            if cmd == "startup" && note.ends_with("已完成") {
                note.clear()
            } else {
                self.note(msg);
            }
        }
        let sources = strings(
            &self.db,
            "SELECT path FROM sources ORDER BY path COLLATE NOCASE",
        )?;
        let tags = strings(
            &self.db,
            "SELECT name FROM tags ORDER BY name COLLATE NOCASE",
        )?;
        let source = if sources.iter().any(|p| p == string(r, "sourceName")) {
            selected(&self.db, r, "sourceName")?
        } else {
            None
        };
        let tag = if !renamed.is_empty() && renamed == string(r, "tagName") {
            selected(&self.db, &json!({"tagName":new_tag}), "tagName")?
        } else if tags.iter().any(|p| p == string(r, "tagName")) {
            selected(&self.db, r, "tagName")?
        } else {
            None
        };
        let files = members(
            &self.db,
            "SELECT hash FROM locations WHERE source_id=? AND hash IS NOT NULL",
            source,
        )?;
        let tagged = members(
            &self.db,
            "SELECT face_id FROM face_tags WHERE tag_id=?",
            tag,
        )?;
        #[cfg(fontcrate_gpui)]
        let (summary, stop_summary) = tagged
            .as_ref()
            .map(|ids| {
                (
                    tag_plan(&self.all, ids, false).1,
                    tag_plan(&self.all, ids, true).1,
                )
            })
            .unwrap_or_default();
        #[cfg(not(fontcrate_gpui))]
        let stop_summary = "";
        #[cfg(not(fontcrate_gpui))]
        let summary = tagged
            .as_ref()
            .map(|ids| tag_summary(&self.all, ids))
            .unwrap_or_default();
        let summary_tag = if tag.is_some() && !renamed.is_empty() && renamed == string(r, "tagName")
        {
            new_tag
        } else {
            string(r, "tagName")
        };
        let term = string(r, "search").trim().to_lowercase();
        let rows: Vec<_> = self
            .all
            .iter()
            .filter(|f| {
                let state = match num(r, "filter") {
                    1 => f.favorite,
                    2 => f.active,
                    3 => f.installed,
                    4 => f.path.is_none(),
                    5 => f.count > 1,
                    _ => true,
                };
                state
                    && files.as_ref().is_none_or(|s| s.contains(&f.hash))
                    && tagged.as_ref().is_none_or(|s| s.contains(&f.id))
                    && (term.is_empty()
                        || [&f.name, &f.family, &f.style, &f.ps]
                            .iter()
                            .any(|s| s.to_lowercase().contains(&term)))
            })
            .collect();
        let total = rows.len();
        let order = rows.iter().map(|r| r.id.clone()).collect::<Vec<_>>();
        let mut valid = ids(r, "selection");
        let keys: HashSet<_> = rows.iter().map(|f| f.id.as_str()).collect();
        valid.retain(|s| keys.contains(s.as_str()));
        let current = rows
            .iter()
            .copied()
            .find(|f| f.id == string(r, "focus"))
            .or_else(|| rows.first().copied())
            .cloned();
        let current = current.as_ref();
        let managed: HashSet<_> = if cfg!(fontcrate_gpui) {
            strings(
                &self.db,
                "SELECT hash FROM operations WHERE kind='install' AND stage='installed'",
            )?
            .into_iter()
            .collect()
        } else {
            HashSet::new()
        };
        let cards:Vec<_>=rows.into_iter().map(|f|json!({
            "family":f.family,"style":f.style,"ps":f.ps,"weight":f.info.lines().nth(1).unwrap_or_default().trim_start_matches("字重").trim(),"version":f.info.lines().nth(2).unwrap_or_default().trim_start_matches("版本").trim(),"active":f.active,"installed":f.installed,"managed":managed.contains(&f.hash),"id":f.id,"name":f.name,"subtitle":format!("{} · {}",f.family,f.style),
            "format":f.format,"status":status(f),"available":f.path.is_some(),"favorite":f.favorite
        })).collect();
        let mut detail_info = String::new();
        let mut specimen = Value::Null;
        let mut chars = vec![];
        let mut comparisons = vec![];
        let mut glyph_total = 0;
        let mode = string(r, "panel");
        let dark = match self.theme.as_str() {
            "Dark" => true,
            "Light" => false,
            _ => {
                #[cfg(windows)]
                {
                    crate::windows::dark()
                }
                #[cfg(not(windows))]
                {
                    false
                }
            }
        };
        let paper = num(r, "paper");
        if let Some(f) = current {
            let mut info = f.info.clone();
            if f.active {
                info.push_str("\n临时启用");
            }
            if f.installed {
                info.push_str("\n已安装");
            }
            let mut tag_stmt=self.db.prepare("SELECT tags.name FROM tags JOIN face_tags ON id=tag_id WHERE face_id=? ORDER BY tags.name")?;
            let labels = tag_stmt
                .query_map([&f.id], |r| r.get::<_, String>(0))?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            if !labels.is_empty() {
                info.push_str(&format!("\n标签  {}", labels.join(" · ")))
            }
            drop(tag_stmt);
            {
                let mut q = self
                    .db
                    .prepare("SELECT path FROM locations WHERE hash=? ORDER BY available DESC")?;
                for path in q.query_map([&f.hash], |r| r.get::<_, String>(0))? {
                    let p = path?;
                    if !info.contains(&p) {
                        info.push_str(&format!("\n{p}"))
                    }
                }
                drop(q);
                if f.path.is_some() {
                    specimen = self
                        .draw(
                            f,
                            string(r, "detail"),
                            num(r, "zoom"),
                            num(r, "preview"),
                            paper,
                            20,
                        )
                        .unwrap_or_else(|e| {
                            note = e.to_string();
                            Value::Null
                        });
                    if mode != "settings"
                        && note.is_empty()
                        && specimen["missing"].as_u64().unwrap_or(0) > 0
                    {
                        note = format!("缺字 {} 个", specimen["missing"])
                    }
                    if mode == "grid" {
                        let (_, b) = verified(&self.db, &f.hash)?;
                        let font = ttf_parser::Face::parse(&b, f.index)
                            .map_err(|_| anyhow::anyhow!("字体无效"))?;
                        let ranges = ranges(&font);
                        glyph_total = ranges.iter().map(|(a, b)| b - a + 1).sum::<u32>();
                        let bytes = Arc::new(b);
                        for code in ranges
                            .into_iter()
                            .flat_map(|(a, b)| a..=b)
                            .skip(num(r, "group") as usize * 64)
                            .take(64)
                        {
                            let s = char::from_u32(code).unwrap_or_default().to_string();
                            let img = render::render(
                                bytes.clone(),
                                f.index,
                                &s,
                                28,
                                64,
                                if dark { 4 } else { 0 },
                                1,
                            )?;
                            chars.push(
                                json!({"label":format!("U+{code:04X}"),"text":s,"image":img}),
                            );
                        }
                    }
                }
            }
            detail_info = info;
        }
        if mode == "compare" {
            let group = if r["inspect"] == true || valid.is_empty() {
                current.map(|s| vec![s.id.clone()]).unwrap_or_default()
            } else {
                valid.clone()
            };
            for id in group.iter().skip(num(r, "group") as usize * 3).take(3) {
                if let Some(f) = self.all.iter().find(|f| &f.id == id).cloned() {
                    let v = self.draw(
                        &f,
                        string(r, "detail"),
                        num(r, "zoom"),
                        num(r, "compareWidth"),
                        paper,
                        40,
                    );
                    let label = match &v {
                        Ok(v) => {
                            format!("{}   ·   {}   ·   缺字 {}", f.name, f.format, v["missing"])
                        }
                        Err(e) => format!("{} · {e}", f.name),
                    };
                    comparisons.push(json!({"label":label,"image":v.unwrap_or_default()}));
                }
            }
        }
        let mut browser = vec![];
        let mut browser_count = 0;
        let mut browser_order = vec![];

        if matches!(mode, "sources" | "tags") {
            let source = mode == "sources";
            let keys = if source {
                members(
                    &self.db,
                    "SELECT hash FROM locations WHERE source_id=? AND hash IS NOT NULL",
                    selected(&self.db, r, "manageSource").ok().flatten(),
                )?
            } else {
                members(
                    &self.db,
                    "SELECT face_id FROM face_tags WHERE tag_id=?",
                    if new_tag.is_empty() {
                        selected(&self.db, r, "targetTag").ok().flatten()
                    } else {
                        selected(&self.db, &json!({"targetTag":new_tag}), "targetTag")?
                    },
                )?
            };
            let text = string(r, "browserText").to_lowercase();
            let items: Vec<_> = self
                .all
                .iter()
                .filter(|f| {
                    let included = keys
                        .as_ref()
                        .is_none_or(|k| k.contains(if source { &f.hash } else { &f.id }));
                    let show = if !source && r["picker"] == true {
                        keys.is_none() || !included
                    } else {
                        included
                    };
                    show && [&f.name, &f.family, &f.style, &f.ps]
                        .iter()
                        .any(|s| s.to_lowercase().contains(&text))
                })
                .collect();
            browser_count = items.len();
            browser_order = items.iter().map(|r| r.id.clone()).collect();
            for f in items {
                browser.push(json!({"id":f.id,"name":f.name,"available":f.path.is_some(),"status":format!("{} · {}",f.format,status(f))}));
            }
        }
        let mut choices = vec![];
        if matches!(mode, "tags" | "sources" | "more") {
            let source = mode == "sources";
            let names = if source { &sources } else { &tags };
            let captions = strings(
                &self.db,
                if source {
                    "SELECT CASE WHEN s.available=0 THEN '离线' ELSE '在线' END||'   ·   '||COUNT(DISTINCT l.hash)||' 个文件' FROM sources s LEFT JOIN locations l ON s.id=l.source_id GROUP BY s.id ORDER BY s.path COLLATE NOCASE"
                } else {
                    "SELECT count(ft.face_id)||' 款字体' FROM tags t LEFT JOIN face_tags ft ON t.id=ft.tag_id GROUP BY t.id ORDER BY t.name COLLATE NOCASE"
                },
            )?;
            let term = string(r, "tagSearch").trim().to_lowercase();
            choices.push(json!({"idx":0,"title":if source{"全部来源"}else{"全部标签"},"caption":format!("{} 款字体",self.all.len())}));
            for (i, (name, caption)) in names.iter().zip(captions).enumerate() {
                if name.to_lowercase().contains(&term) {
                    choices.push(json!({"idx":i+1,"title":name,"caption":caption}));
                }
            }
        }
        let mut errors = String::new();
        let mut error_count = 0_i64;
        let details = match mode {
            "tasks" => {
                error_count = self
                    .db
                    .query_row("SELECT count(*) FROM scan_errors", [], |r| r.get(0))?;
                errors = strings(
                    &self.db,
                    "SELECT path||' · '||message FROM scan_errors LIMIT 1000",
                )?
                .join("\n");
                self.notes.join("\n\n")
            }
            #[cfg(not(fontcrate_gpui))]
            "notices" => {
                include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/NOTICE.txt")).to_string()
            }
            #[cfg(not(fontcrate_gpui))]
            "license" => include_str!("../../../LICENSE").to_string(),
            _ => String::new(),
        };
        let count = |i: usize| {
            self.all
                .iter()
                .filter(|f| {
                    [
                        true,
                        f.favorite,
                        f.active,
                        f.installed,
                        f.path.is_none(),
                        f.count > 1,
                    ][i]
                })
                .count()
                .to_string()
        };
        Ok(
            json!({"stopSummary":stop_summary,"summaryTag":summary_tag,"tagSummary":summary,"choices":choices,"newTag":new_tag,"renamed":renamed,"order":order,"browserOrder":browser_order,"browser":browser,"browserCount":browser_count,"serial":r["serial"],"rows":cards,"valid":valid,"detailInfo":detail_info,"total":total,"focus":current.map(|s|&s.id),"specimen":specimen,"note":note,"tags":std::iter::once("全部标签".to_string()).chain(tags).collect::<Vec<_>>(),"sources":std::iter::once("全部来源".to_string()).chain(sources).collect::<Vec<_>>(),"counts":(0..6).map(count).collect::<Vec<_>>(),"dark":dark,"theme":self.theme,"errors":errors,"errorCount":error_count,"details":details,"chars":chars,"comparisons":comparisons,"glyphTotal":glyph_total}),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn selected_theme_survives_restart_and_invalid_values_fall_back() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let open_library = || Library::new(dir.path().to_owned());
        fs::write(dir.path().join("settings.json"), r#"{"Theme":"unknown"}"#)?;
        let read = json!({"cmd":"page","panel":"settings"});
        assert_eq!(open_library()?.handle(&read)?["theme"], "System");
        for theme in ["Dark", "Light", "System"] {
            let result = open_library()?.handle(&json!({"cmd":theme,"panel":"settings"}))?;
            assert_eq!(result["theme"], theme);
            let saved = open_library()?.handle(&read)?;
            assert_eq!(saved["theme"], theme);
            if theme != "System" {
                assert_eq!(saved["dark"], theme == "Dark");
            }
        }
        Ok(())
    }
    #[test]
    fn upgrade_and_reopen() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let p = dir.path().join("test.db");
        let db = open(&p)?;
        db.execute_batch("CREATE TABLE collections(id INTEGER PRIMARY KEY,name TEXT);CREATE TABLE collection_faces(collection_id INTEGER,face_id TEXT);INSERT INTO collections VALUES(1,'Brand');INSERT INTO files(hash,size) VALUES('f',1);INSERT INTO faces VALUES('f:0','f',0,'F','Regular','F','PS','1',400,5,0,0,'[]',1);INSERT INTO collection_faces VALUES(1,'f:0');INSERT INTO tags(name) VALUES('brand');PRAGMA user_version=1;")?;
        drop(db);
        let db = open(&p)?;
        assert_eq!(strings(&db, "SELECT name FROM tags")?, ["brand"]);
        assert_eq!(
            strings(
                &db,
                "SELECT face_id FROM face_tags JOIN tags ON tag_id=id WHERE name='brand'"
            )?,
            ["f:0"]
        );
        db.execute_batch("PRAGMA user_version=3")?;
        drop(db);
        assert!(open(&p).is_err());
        Ok(())
    }
    #[test]
    fn full_catalog_keeps_offscreen_focus_and_filter_targets() -> Result<()> {
        let d = tempfile::tempdir()?;
        let mut lib = Library::new(d.path().to_owned())?;
        lib.db.execute_batch("INSERT INTO files(hash,size) VALUES('sample',1);
        INSERT INTO tags(name) VALUES('Alpha'),('Beta'),('Gamma');
        WITH RECURSIVE n(i) AS (VALUES(0) UNION ALL SELECT i+1 FROM n WHERE i<136)
        INSERT INTO faces SELECT 'sample:'||i,'sample',i,'Family',printf('%03d',i),'Face '||i,'PS','1',400,5,0,0,'[]',0 FROM n;")?;
        let req = json!({"cmd":"Light","panel":"tags","tagSearch":"bet","selection":["sample:2","sample:131"],"focus":"sample:131"});
        let v = lib.handle(&req)?;
        assert_eq!(v["rows"].as_array().unwrap().len(), 137);
        assert_eq!(v["browser"].as_array().unwrap().len(), 137);
        assert_eq!(v["choices"][1]["idx"], 2);
        assert_eq!(v["choices"][1]["title"], "Beta");
        assert_eq!(v["valid"], req["selection"]);
        assert_eq!(v["focus"], req["focus"]);
        assert_eq!(lib.by_face["sample:131"], 131);
        lib.db.execute_batch("INSERT INTO face_tags(face_id,tag_id) SELECT 'sample:130',id FROM tags WHERE name='Beta';")?;
        assert_eq!(
            tag_faces(
                &lib.db,
                &json!({"tagName":"Beta","search":"missing","ids":["sample:2"]})
            )?,
            ["sample:130"]
        );
        let page = lib.handle(&json!({"cmd":"page","tagName":"Beta","search":"missing"}))?;
        assert_eq!(page["total"], 0);
        assert_eq!(page["summaryTag"], "Beta");
        #[cfg(fontcrate_gpui)]
        {
            let mut rows = lib.all.clone();
            rows[0].path = Some("example.ttf".into());
            rows[1].active = true;
            let ids = [rows[0].id.clone(), rows[1].id.clone()]
                .into_iter()
                .collect();
            let (plan, enable_summary) = tag_plan(&rows, &ids, false);
            assert_eq!(plan, vec![rows[0].id.clone()]);
            let (plan, stop_summary) = tag_plan(&rows, &ids, true);
            assert_eq!(plan, vec![rows[1].id.clone()]);
            assert!(enable_summary.contains("文件启用"));
            assert!(stop_summary.contains("文件停用"));
            rows[0].installed = true;
            assert!(tag_plan(&rows, &ids, false).1.is_empty());
            rows[0].active = true;
            let (plan, _) = tag_plan(&rows, &ids, true);
            assert_eq!(plan.len(), 2);
        }
        #[cfg(not(fontcrate_gpui))]
        assert_eq!(
            page["tagSummary"],
            "1 个文件，共影响 137 款字体。集合字体按整个文件启用。"
        );
        for name in ["", "Alpha", "missing"] {
            assert!(tag_faces(&lib.db, &json!({"tagName":name})).is_err());
        }
        Ok(())
    }
    #[test]
    fn invalid_and_offline() -> Result<()> {
        let d = tempfile::tempdir()?;
        let db = open(&d.path().join("test.db"))?;
        let path = d.path().join("fonts");
        fs::create_dir(&path)?;
        fs::write(path.join("bad.ttf"), b"bad")?;
        let id = add(&db, &path)?;
        scan(&db, id, true)?;
        assert_eq!(strings(&db, "SELECT path FROM scan_errors")?.len(), 1);
        fs::remove_dir_all(&path)?;
        assert!(scan(&db, id, true).is_err());
        Ok(())
    }
    #[test]
    fn real_library() -> Result<()> {
        let d = tempfile::tempdir()?;
        let mut lib = Library::new(d.path().to_owned())?;
        let source = d.path().join("sample");
        fs::create_dir(&source)?;
        let path = if cfg!(windows) {
            r"C:\Windows\Fonts\arial.ttf"
        } else {
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
        };
        for p in ["a.ttf", "b.ttf"] {
            fs::copy(path, source.join(p))?;
        }
        let id = add(&lib.db, &source)?;
        scan(&lib.db, id, true)?;
        scan(&lib.db, id, false)?;
        let rows = rows(&lib.db)?;
        assert_eq!(rows.len(), 1);
        let row = &rows[0];
        assert_eq!(row.count, 2);
        let mut r = json!({"cmd":"refresh","filter":5,"ids":[row.id],"selection":[row.id],"text":"Aa","size":24,"width":320,"detail":"AB","zoom":42,"preview":300,"paper":1,"edit":"西文","targetTag":"西文"});
        let v = lib.handle(&r)?;
        assert_eq!(v["total"], 1);
        assert!(v["specimen"]["data"].is_string());
        for cmd in ["new-tag", "assign", "favorite"] {
            r["cmd"] = json!(cmd);
            lib.actions(&r)?;
        }
        r["cmd"] = json!("refresh");
        r["filter"] = json!(1);
        r["tagName"] = json!("西文");
        assert_eq!(lib.handle(&r)?["total"], 1);
        fs::remove_file(source.join("a.ttf"))?;
        assert!(verified(&lib.db, &row.hash).is_ok());
        fs::write(source.join("b.ttf"), b"changed")?;
        assert!(verified(&lib.db, &row.hash).is_err());
        scan(&lib.db, id, true)?;
        let rows = crate::db::rows(&lib.db)?;
        assert!(rows[0].path.is_none() && rows[0].favorite);
        Ok(())
    }
    #[test]
    fn invalid_scan_is_not_reactivated_by_timestamp() -> Result<()> {
        let d = tempfile::tempdir()?;
        let db = open(&d.path().join("test.db"))?;
        let p = d.path().join("bad.ttf");
        fs::write(&p, b"bad")?;
        let id = add(&db, d.path())?;
        let ticks = (p
            .metadata()?
            .modified()?
            .duration_since(std::time::UNIX_EPOCH)?
            .as_nanos()
            / 100) as i64
            + 621355968000000000;
        db.execute("INSERT INTO files(hash,size) VALUES('old',3)", [])?;
        db.execute(
            "INSERT INTO locations VALUES(?,?,'old',3,?,0,'')",
            params![id, p.to_str(), ticks],
        )?;
        scan(&db, id, false)?;
        assert!(verified(&db, "old").is_err());
        assert_eq!(strings(&db, "SELECT path FROM scan_errors")?.len(), 1);
        Ok(())
    }
    #[test]
    fn tag_rename_and_browser_filter() -> Result<()> {
        let d = tempfile::tempdir()?;
        let mut lib = Library::new(d.path().to_owned())?;
        lib.db.execute_batch("INSERT INTO files(hash,size) VALUES('f',1);INSERT INTO faces VALUES('f:0','f',0,'F','Regular','F','PS','1',400,5,0,0,'[]',1);INSERT INTO tags VALUES(1,'Z');INSERT INTO face_tags VALUES('f:0',1);")?;
        let mut req = json!({"cmd":"rename","targetTag":"Z","tagName":"Z","edit":"A","panel":"tags","selection":["f:0"]});
        let v = lib.handle(&req)?;
        assert_eq!(v["newTag"], "A");
        assert_eq!(v["choices"][1]["idx"], 1);
        assert_eq!(v["choices"][1]["caption"], "1 款字体");
        assert_eq!(v["browserCount"], 1);
        assert_eq!(v["valid"], req["selection"]);
        req["cmd"] = json!("page");
        req["targetTag"] = json!("A");
        req["picker"] = json!(true);
        assert_eq!(lib.handle(&req)?["browserCount"], 0);
        Ok(())
    }
    #[test]
    fn no_overwrite() -> Result<()> {
        let d = tempfile::tempdir()?;
        let p = d.path().join("file");
        transfer::save(&p, b"original")?;
        assert!(transfer::save(&p, b"new").is_err());
        assert_eq!(fs::read(p)?, b"original");
        Ok(())
    }
    #[test]
    #[ignore]
    fn seed_ui() -> Result<()> {
        let root = PathBuf::from(std::env::var("FONTCRATE_FIXTURE")?);
        let mut lib = Library::new(root.clone())?;
        let sample = root.join("sample");
        fs::create_dir_all(&sample)?;
        for name in [
            "DejaVuSans",
            "DejaVuSans-Bold",
            "DejaVuSerif",
            "DejaVuSerif-Italic",
            "DejaVuSansMono",
            "DejaVuSansMono-Bold",
            "DejaVuMathTeXGyre",
        ] {
            fs::copy(
                format!("/usr/share/fonts/truetype/dejavu/{name}.ttf"),
                sample.join(format!("{name}.ttf")),
            )?;
        }
        scan(&lib.db, add(&lib.db, &sample)?, true)?;
        for name in ["品牌设计", "西文", "海报标题"] {
            lib.db
                .execute("INSERT OR IGNORE INTO tags(name) VALUES(?)", [name])?;
        }
        lib.actions(&json!({"cmd":"Light"}))?;
        Ok(())
    }
}
