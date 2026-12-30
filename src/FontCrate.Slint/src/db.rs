use anyhow::{Context, Result, ensure};
use rusqlite::{Connection, params};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
};
pub static CANCEL: AtomicBool = AtomicBool::new(false);
pub fn check() -> Result<()> {
    ensure!(!CANCEL.load(Ordering::Relaxed), "已取消");
    Ok(())
}
pub fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
pub fn open(path: &Path) -> Result<Connection> {
    let mut db = Connection::open(path)?;
    db.busy_timeout(std::time::Duration::from_secs(5))?;
    let v: i32 = db.query_row("pragma user_version", [], |r| r.get(0))?;
    ensure!((0..=2).contains(&v), "数据库版本不兼容 {v}");
    db.execute_batch("PRAGMA foreign_keys=ON; PRAGMA journal_mode=WAL;")?;
    let tx = db.transaction()?;
    if v < 2 {
        tx.execute_batch(if v == 0 {
            include_str!("schema.sql")
        } else {
            include_str!("upgrade.sql")
        })?
    }
    tx.execute_batch(
        "CREATE INDEX IF NOT EXISTS locations_lookup ON locations(hash,available DESC,path);",
    )?;
    tx.commit()?;
    Ok(db)
}
#[derive(Clone, Debug)]
pub struct Row {
    pub id: String,
    pub hash: String,
    pub index: u32,
    pub name: String,
    pub family: String,
    pub style: String,
    pub ps: String,
    pub info: String,
    pub favorite: bool,
    pub installed: bool,
    pub active: bool,
    pub path: Option<PathBuf>,
    pub count: usize,
    pub format: String,
}
pub fn rows(db: &Connection) -> Result<Vec<Row>> {
    let mut stmt=db.prepare("SELECT f.id,f.hash,face_index,full_name,family,style,postscript,version,weight,favorite,installed,active,
 (SELECT path FROM locations WHERE hash=f.hash AND available=1 ORDER BY path LIMIT 1),
 (SELECT count(distinct path) FROM locations WHERE hash=f.hash AND available=1),
 (SELECT path FROM locations WHERE hash=f.hash ORDER BY available DESC,path LIMIT 1)
 FROM faces f JOIN files x ON x.hash=f.hash ORDER BY family COLLATE NOCASE,style COLLATE NOCASE,f.id")?;
    Ok(stmt
        .query_map([], |r| {
            let path = r.get::<_, Option<String>>(12)?.map(PathBuf::from);
            let known = r.get::<_, Option<String>>(14)?.unwrap_or_default();
            let format = Path::new(&known)
                .extension()
                .unwrap_or_default()
                .to_string_lossy()
                .to_uppercase();
            let count = r.get(13)?;
            let info = format!(
                "格式       {format}\n字重       {}\n版本       {}\n{}\n{count} 个位置\n{known}",
                r.get::<_, i32>(8)?,
                r.get::<_, String>(7)?,
                r.get::<_, String>(6)?
            );
            Ok(Row {
                id: r.get(0)?,
                hash: r.get(1)?,
                index: r.get(2)?,
                name: r.get(3)?,
                family: r.get(4)?,
                style: r.get(5)?,
                ps: r.get(6)?,
                favorite: r.get(9)?,
                installed: r.get(10)?,
                active: r.get(11)?,
                path,
                count,
                format,
                info,
            })
        })?
        .collect::<rusqlite::Result<_>>()?)
}
pub fn ranges(f: &ttf_parser::Face) -> Vec<(u32, u32)> {
    let mut set = BTreeSet::new();
    if let Some(map) = f.tables().cmap {
        for table in map.subtables.into_iter().filter(|t| t.is_unicode()) {
            table.codepoints(|n| {
                if char::from_u32(n).is_some() && table.glyph_index(n).is_some() {
                    set.insert(n);
                }
            })
        }
    }
    let mut out: Vec<(u32, u32)> = vec![];
    for n in set {
        if let Some(r) = out.last_mut() {
            if r.1 + 1 == n {
                r.1 = n;
                continue;
            }
        }
        out.push((n, n))
    }
    out
}
pub fn parse(bytes: &[u8]) -> Result<Vec<ttf_parser::Face<'_>>> {
    let n = ttf_parser::fonts_in_collection(bytes).unwrap_or(1);
    ensure!((1..=4096).contains(&n), "无效字体集合");
    (0..n)
        .map(|i| {
            Ok(
                ttf_parser::Face::parse(bytes, i)
                    .map_err(|_| anyhow::anyhow!("损坏的字体 #{i}"))?,
            )
        })
        .collect()
}
pub fn names(f: &ttf_parser::Face) -> [String; 5] {
    let name = |k| {
        f.names()
            .into_iter()
            .filter(|n| n.name_id == k)
            .filter_map(|n| Some((n.language_id == 0x804, n.to_string()?)))
            .max_by_key(|s| s.0)
            .map(|s| s.1)
            .unwrap_or_default()
    };
    let family = name(1);
    let style = name(2);
    let mut full = name(4);
    if full.is_empty() {
        full = format!("{family} {style}")
    }
    [family, style, full, name(6), name(5)]
}
pub fn supported(p: &Path) -> bool {
    matches!(
        p.extension()
            .unwrap_or_default()
            .to_string_lossy()
            .to_lowercase()
            .as_str(),
        "ttf" | "otf" | "ttc" | "otc"
    )
}
fn index(db: &Connection, id: i64, path: &Path, verify: bool) -> Result<()> {
    let m = path.metadata()?;
    let ticks = (m
        .modified()?
        .duration_since(std::time::UNIX_EPOCH)?
        .as_nanos()
        / 100) as i64
        + 621355968000000000;
    let p = path.to_str().context("无效路径")?;
    if !verify && db.execute("UPDATE locations SET seen='ok',available=1 WHERE source_id=? AND path=? AND size=? AND modified=? AND available=1 AND hash IS NOT NULL",params![id,p,m.len(),ticks])?>0{return Ok(())}
    let bytes = fs::read(path)?;
    let h = hash(&bytes);
    ensure!(
        m.len() == bytes.len() as u64 && m.modified()? == path.metadata()?.modified()?,
        "扫描时文件已改变"
    );
    let faces = parse(&bytes)?;
    crate::log::write("scan", &format!("{h} {p}"), 0);
    let tx = db.unchecked_transaction()?;
    tx.execute(
        "INSERT OR IGNORE INTO files(hash,size) VALUES (?,?)",
        params![h, m.len()],
    )?;
    for (i, f) in faces.iter().enumerate() {
        check()?;
        let [family, style, full, ps, version] = names(f);
        let coverage: Vec<_> = ranges(f)
            .into_iter()
            .map(|(a, b)| json!({"First":a,"Last":b}))
            .collect();
        tx.execute("INSERT OR IGNORE INTO faces(id,hash,face_index,family,style,full_name,postscript,version,weight,width,italic,variable,coverage) VALUES(?,?,?,?,?,?,?,?,?,?,?,?,?)",params![format!("{h}:{i}"),h,i,family,style,full,ps,version,f.weight().to_number(),f.width().to_number(),f.is_italic(),f.is_variable(),json!(coverage).to_string()])?;
    }
    tx.execute("INSERT OR REPLACE INTO locations(source_id,path,hash,size,modified,available,seen) VALUES (?,?,?,?,?,1,'ok')",params![id,p,h,m.len(),ticks])?;
    tx.commit()?;
    Ok(())
}
pub fn add(db: &Connection, p: &Path) -> Result<i64> {
    let s = p.to_str().context("无效路径")?;
    db.execute("INSERT OR IGNORE INTO sources(path) VALUES(?)", [s])?;
    Ok(db.query_row("SELECT id FROM sources WHERE path=?", [s], |r| r.get(0))?)
}
pub fn scan(db: &Connection, id: i64, verify: bool) -> Result<String> {
    let path: String = db.query_row("SELECT path FROM sources WHERE id=?", [id], |r| r.get(0))?;
    let ok = Path::new(&path).is_dir();
    db.execute("UPDATE sources SET available=? WHERE id=?", params![ok, id])?;
    if !ok {
        db.execute("UPDATE locations SET available=0 WHERE source_id=?", [id])?;
        anyhow::bail!("来源离线 {path}")
    }
    let mut unresolved = std::collections::HashSet::new();
    db.execute("UPDATE locations SET seen='' WHERE source_id=?", [id])?;
    let (mut n, mut errors, mut complete) = (0, 0, true);
    let entries = walkdir::WalkDir::new(&path).follow_links(false);
    #[cfg(fontcrate_gpui)]
    let (entries, total) = {
        crate::meter(0, 0);
        crate::progress(format!("正在读取目录 · {path}"));
        let mut pending = Vec::new();
        let mut total = 0usize;
        for ent in entries {
            check()?;
            match &ent {
                Ok(e) if e.file_type().is_file() && supported(e.path()) => total += 1,
                Ok(_) => continue,
                Err(_) => (),
            }
            pending.push(ent);
        }
        crate::meter(0, total);
        (pending, total)
    };
    for ent in entries {
        check()?;
        let (p, msg) = match ent {
            Ok(e) if e.file_type().is_file() && supported(e.path()) => {
                n += 1;
                if n % 25 == 1 {
                    #[cfg(fontcrate_gpui)]
                    crate::progress(e.file_name().to_string_lossy().into_owned());
                    #[cfg(not(fontcrate_gpui))]
                    crate::progress(format!(
                        "{} {n} · {}",
                        if verify { "校验" } else { "扫描" },
                        e.file_name().to_string_lossy()
                    ))
                }
                let result = index(db, id, e.path(), verify);
                #[cfg(fontcrate_gpui)]
                if n == total || n % ((total / 200).max(1)) == 0 {
                    crate::meter(n, total);
                }
                match result {
                    Ok(()) => continue,
                    Err(err) => {
                        check()?;
                        db.execute(
                            "UPDATE locations SET available=0 WHERE source_id=? AND path=?",
                            params![id, e.path().to_string_lossy()],
                        )?;
                        (e.into_path(), err.to_string())
                    }
                }
            }
            Ok(_) => continue,
            Err(e) => {
                complete = false;
                (
                    e.path().unwrap_or(Path::new(&path)).to_owned(),
                    e.to_string(),
                )
            }
        };
        unresolved.insert(p.to_string_lossy().into_owned());
        errors += 1;
        db.execute(
            "INSERT OR REPLACE INTO scan_errors VALUES(?,?,?)",
            params![id, p.to_string_lossy(), msg],
        )?;
    }
    check()?;
    if complete {
        let mut stmt = db.prepare("SELECT path FROM scan_errors WHERE source_id=?")?;
        let old = stmt
            .query_map([id], |r| r.get::<_, String>(0))?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        for p in old {
            if !unresolved.contains(&p) {
                db.execute(
                    "DELETE FROM scan_errors WHERE source_id=? AND path=?",
                    params![id, p],
                )?;
            }
        }
        db.execute(
            "UPDATE locations SET available=0 WHERE source_id=? AND seen='' ",
            [id],
        )?;
    }
    Ok(format!("{path} · {n} 文件 · {errors} 错误"))
}
pub fn strings(db: &Connection, sql: &str) -> Result<Vec<String>> {
    Ok(db
        .prepare(sql)?
        .query_map([], |r| r.get(0))?
        .collect::<rusqlite::Result<_>>()?)
}
pub fn verified(db: &Connection, h: &str) -> Result<(PathBuf, Vec<u8>)> {
    let mut q =
        db.prepare("SELECT path FROM locations WHERE hash=? AND available=1 ORDER BY path")?;
    for path in q.query_map([h], |r| r.get::<_, String>(0))? {
        let p = PathBuf::from(path?);
        if let Ok(b) = fs::read(&p) {
            if hash(&b) == h {
                return Ok((p, b));
            }
        }
    }
    anyhow::bail!("来源不可用或文件已变化，请重新扫描")
}
