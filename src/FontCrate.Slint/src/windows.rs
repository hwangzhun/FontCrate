use super::db::*;
use anyhow::{Context, Result, ensure};
use rusqlite::{Connection, params};
use std::{
    collections::HashSet,
    fs,
    os::windows::ffi::OsStrExt,
    os::windows::fs::MetadataExt,
    path::{Path, PathBuf},
};
use windows_sys::Win32::{
    Foundation::{ERROR_ALREADY_EXISTS, GetLastError},
    Graphics::Gdi::*,
    System::Threading::CreateMutexW,
    UI::WindowsAndMessaging::*,
};
use winreg::{RegKey, enums::*};
const KEY: &str = r"Software\Microsoft\Windows NT\CurrentVersion\Fonts";
fn wide(p: &Path) -> Vec<u16> {
    p.as_os_str().encode_wide().chain([0]).collect()
}
pub fn instance() -> Result<()> {
    let name = std::env::var("USERNAME")?;
    let key = format!(
        "Local\\FontLite-{}",
        hash(name.as_bytes())[..16].to_uppercase()
    );
    unsafe {
        let handle = CreateMutexW(std::ptr::null(), 0, wide(Path::new(&key)).as_ptr());
        ensure!(
            !handle.is_null() && GetLastError() != ERROR_ALREADY_EXISTS,
            "FontCrate 已在运行，请检查托盘"
        );
        CreateMutexW(
            std::ptr::null(),
            0,
            wide(Path::new(r"Local\FontCrate-Running")).as_ptr(),
        );
    }
    Ok(())
}
pub fn dark() -> bool {
    RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize")
        .and_then(|k| k.get_value::<u32, _>("AppsUseLightTheme"))
        .unwrap_or(1)
        == 0
}
fn validate_dir(p: &Path) -> Result<()> {
    if p.try_exists()? {
        ensure!(
            fs::symlink_metadata(p)?.file_attributes() & 0x400 == 0,
            "托管目录为重解析点，拒绝操作"
        );
    }
    Ok(())
}
fn user() -> Result<PathBuf> {
    Ok(
        PathBuf::from(std::env::var_os("LOCALAPPDATA").context("LOCALAPPDATA")?)
            .join(r"Microsoft\Windows\Fonts"),
    )
}
fn registry() -> Result<RegKey> {
    Ok(RegKey::predef(HKEY_CURRENT_USER).create_subkey(KEY)?.0)
}
fn value(k: &RegKey, name: &str) -> Result<Option<String>> {
    match k.get_value(name) {
        Ok(s) => Ok(Some(s)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.into()),
    }
}
pub fn notify() {
    unsafe {
        SendMessageTimeoutW(
            HWND_BROADCAST,
            WM_FONTCHANGE,
            0,
            0,
            SMTO_ABORTIFHUNG,
            1000,
            std::ptr::null_mut(),
        );
    }
}
fn is_loaded(path: &Path) -> Result<bool> {
    for family in dwrote::FontCollection::get_system(true).families_iter() {
        for i in 0..family.get_font_count() {
            let font = family
                .font(i)
                .map_err(|_| anyhow::anyhow!("系统字体状态未知"))?;
            for f in font
                .create_font_face()
                .files()
                .map_err(|_| anyhow::anyhow!("系统字体文件未知"))?
            {
                if f.font_file_path()
                    .map_err(|_| anyhow::anyhow!("无法核对系统字体路径"))?
                    .to_string_lossy()
                    .eq_ignore_ascii_case(&path.to_string_lossy())
                {
                    return Ok(true);
                }
            }
        }
    }
    Ok(false)
}
#[derive(Default, Clone)]
pub struct Installed {
    hashes: HashSet<String>,
    names: HashSet<String>,
}
fn keys(n: &[String; 5]) -> Vec<String> {
    [n[2].clone(), n[3].clone(), format!("{}:{}", n[0], n[1])]
        .into_iter()
        .filter(|k| !k.is_empty())
        .map(|k| k.to_lowercase())
        .collect()
}
impl Installed {
    pub fn refresh(&mut self, db: &Connection) -> Result<()> {
        let mut set = Self::default();
        for (root, dir) in [
            (HKEY_CURRENT_USER, user()?),
            (
                HKEY_LOCAL_MACHINE,
                PathBuf::from(std::env::var("WINDIR")?).join("Fonts"),
            ),
        ] {
            let reg = match RegKey::predef(root).open_subkey(KEY) {
                Ok(k) => k,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
                Err(e) => return Err(e.into()),
            };
            for entry in reg.enum_values() {
                check()?;
                let (key, _) = entry?;
                let Ok(p) = reg.get_value::<String, _>(&key) else {
                    continue;
                };
                let path = dir.join(p);
                set.names
                    .insert(key.split(" (").next().unwrap_or(&key).to_lowercase());
                if let Ok(data) = fs::read(path) {
                    set.hashes.insert(hash(&data));
                    if let Ok(faces) = parse(&data) {
                        for f in faces {
                            set.names.extend(keys(&names(&f)));
                        }
                    }
                }
            }
        }
        set.sync(db)?;
        *self = set;
        Ok(())
    }
    pub fn sync(&self, db: &Connection) -> Result<()> {
        let tx = db.unchecked_transaction()?;
        tx.execute("UPDATE files SET installed=0", [])?;
        for h in &self.hashes {
            tx.execute("UPDATE files SET installed=1 WHERE hash=?", [h])?;
        }
        tx.commit()?;

        Ok(())
    }
    pub fn apply(&mut self, db: &Connection, root: &Path, h: &str, install: bool) -> Result<()> {
        ensure!(!self.hashes.contains(h), "字体已安装");
        let (p, data) = verified(db, h)?;
        let ext = p
            .extension()
            .context("未知格式")?
            .to_string_lossy()
            .to_lowercase();
        ensure!(supported(&p), "不支持的字体格式");
        let active: bool =
            db.query_row("SELECT active FROM files WHERE hash=?", [h], |r| r.get(0))?;
        ensure!(install || !active, "字体已临时启用");
        let pending:bool=db.query_row("SELECT EXISTS(SELECT 1 FROM operations WHERE hash=? AND stage NOT IN ('removed','rolled_back','recovered') AND NOT (? AND kind='temporary' AND stage='active'))",params![h, install && active],|r|r.get(0))?;
        ensure!(!pending, "存在未完成记录，请先恢复");
        let mut stmt=db.prepare("SELECT full_name,postscript,family||':'||style FROM faces JOIN files USING(hash) WHERE active=1 AND hash<>?")?;
        let mut reserved = HashSet::new();
        for entry in stmt.query_map([h], |r| Ok([r.get::<_, String>(0)?, r.get(1)?, r.get(2)?]))? {
            reserved.extend(entry?.into_iter().map(|v| v.to_lowercase()));
        }
        drop(stmt);
        let mut check_names = vec![];
        for f in parse(&data)? {
            let n = names(&f);
            let k = keys(&n);
            ensure!(
                !k.iter().any(|key| self.names.contains(key))
                    && !k.iter().any(|key| reserved.contains(key)),
                "存在同名字体 {}",
                n[2]
            );
            check_names.extend(k);
        }
        let (dir, kind, name, file) = if install {
            (
                user()?,
                "install",
                format!("FontCrate {h} (TrueType)"),
                format!("FontCrate-{h}.{ext}"),
            )
        } else {
            (
                root.join("temporary-fonts"),
                "temporary",
                String::new(),
                format!("{h}.{ext}"),
            )
        };
        fs::create_dir_all(&dir)?;
        validate_dir(&dir)?;
        let path = dir.join(file);
        ensure!(!path.try_exists()?, "目标已存在，拒绝覆盖");
        let text = path.to_str().context("路径编码")?;
        if install {
            ensure!(value(&registry()?, &name)?.is_none(), "注册项已存在");
        }
        let mut tmp = tempfile::NamedTempFile::new_in(&dir)?;
        std::io::Write::write_all(&mut tmp, &data)?;
        tmp.as_file().sync_all()?;
        ensure!(hash(&fs::read(tmp.path())?) == h, "副本校验失败");
        db.execute(
            "INSERT INTO operations(hash,kind,stage,path,registry_name) VALUES(?,?,'prepared',?,?)",
            params![h, kind, text, name],
        )?;
        let id = db.last_insert_rowid();
        if let Err(err) = tmp.persist_noclobber(&path) {
            db.execute("UPDATE operations SET stage='rolled_back' WHERE id=?", [id])?;
            return Err(err.into());
        }
        let result = (|| -> Result<()> {
            db.execute("UPDATE operations SET stage='copied' WHERE id=?", [id])?;
            if install {
                let reg = registry()?;
                db.execute("UPDATE operations SET stage='registering' WHERE id=?", [id])?;
                ensure!(value(&reg, &name)?.is_none(), "注册项被占用");
                reg.set_value(&name, &text)?;
            }
            db.execute("UPDATE operations SET stage='loading' WHERE id=?", [id])?;
            let ok = unsafe { AddFontResourceExW(wide(&path).as_ptr(), 0, std::ptr::null()) } > 0;
            if !ok {
                db.execute("UPDATE operations SET stage='pending' WHERE id=?", [id])?;
                anyhow::bail!("Windows 拒绝加载")
            }
            let tx = db.unchecked_transaction()?;
            tx.execute(
                "UPDATE operations SET stage=?,loaded=1 WHERE id=?",
                params![if install { "installed" } else { "active" }, id],
            )?;
            tx.execute(
                "UPDATE files SET installed=?,active=?,owned=? WHERE hash=?",
                params![install, active || !install, install, h],
            )?;
            tx.commit()?;
            Ok(())
        })();
        if let Err(cause) = result {
            if let Err(cleanup) = remove(db, root, id, false) {
                anyhow::bail!("{cause:#}，需要恢复操作 #{id} · {cleanup:#}");
            }
            return Err(cause);
        }
        if install {
            self.hashes.insert(h.to_owned());
            self.names.extend(check_names);
        }
        Ok(())
    }
}
pub fn remove(db: &Connection, root: &Path, id: i64, explicit: bool) -> Result<()> {
    let (h, kind, stage, text, name, loaded): (String, String, String, String, String, bool) = db
        .query_row(
        "SELECT hash,kind,stage,path,registry_name,loaded FROM operations WHERE id=?",
        [id],
        |r| {
            Ok((
                r.get(0)?,
                r.get(1)?,
                r.get(2)?,
                r.get(3)?,
                r.get(4)?,
                r.get(5)?,
            ))
        },
    )?;
    let install = kind == "install";
    let p = Path::new(&text);
    ensure!(
        h.len() == 64 && h.bytes().all(|b| b.is_ascii_hexdigit()) && supported(p),
        "无效记录"
    );
    ensure!(
        matches!(
            stage.as_str(),
            "prepared" | "copied" | "loading" | "pending" | "removing" | "deleting"
        ) || matches!(
            (kind.as_str(), stage.as_str()),
            ("temporary", "active") | ("install", "installed" | "registering" | "uninstalling")
        ),
        "记录存在冲突，保留文件"
    );
    let dir = if install {
        user()?
    } else {
        root.join("temporary-fonts")
    };
    let stem = if install {
        format!("FontCrate-{h}")
    } else {
        h.clone()
    };
    ensure!(
        (install || kind == "temporary")
            && p.parent() == Some(dir.as_path())
            && p.file_stem() == Some(stem.as_ref()),
        "非托管路径"
    );
    validate_dir(&dir)?;
    let exists = p.try_exists()?;
    if exists {
        ensure!(stage != "prepared", "复制未确认，保留待核对的文件");
        ensure!(
            fs::symlink_metadata(p)?.file_attributes() & 0x400 == 0 && hash(&fs::read(p)?) == h,
            "外部修改，禁止删除"
        );
    }
    if install {
        ensure!(name == format!("FontCrate {h} (TrueType)"), "非托管注册项");
        let v = value(&registry()?, &name)?;
        ensure!(v.is_none() || v.as_deref() == Some(&text), "注册项已改变");
        if matches!(stage.as_str(), "prepared" | "copied") {
            ensure!(v.is_none(), "注册项不属于此操作");
        }
        if stage == "installed" {
            if !exists || v.is_none() {
                db.execute("UPDATE files SET owned=0 WHERE hash=?", [&h])?;
                db.execute(
                    "UPDATE operations SET stage='conflict',message='外部修改' WHERE id=?",
                    [id],
                )?;
                anyhow::bail!("已安装副本或注册项缺失")
            }
            if !explicit {
                db.execute("UPDATE files SET installed=1,owned=1 WHERE hash=?", [&h])?;
                return Ok(());
            }
        }
    }
    if stage == "installed" {
        db.execute(
            "UPDATE operations SET stage='uninstalling',loaded=1 WHERE id=?",
            [id],
        )?;
    }
    if loaded || matches!(stage.as_str(), "loading" | "active" | "installed") {
        let removed = unsafe { RemoveFontResourceExW(wide(p).as_ptr(), 0, std::ptr::null()) } != 0;
        ensure!(removed || !is_loaded(p)?, "Windows 未确认停用");
    }
    db.execute(
        "UPDATE operations SET stage='deleting',loaded=0 WHERE id=?",
        [id],
    )?;
    if install {
        let reg = registry()?;
        if let Some(v) = value(&reg, &name)? {
            ensure!(v == text, "注册项已改变");
            reg.delete_value(name)?;
        }
    }
    if exists {
        ensure!(hash(&fs::read(p)?) == h, "文件已变化");
        fs::remove_file(p)?;
    }
    let tx = db.unchecked_transaction()?;
    tx.execute("UPDATE operations SET stage='removed' WHERE id=?", [id])?;
    tx.execute(
        if install {
            "UPDATE files SET owned=0,installed=0 WHERE hash=?"
        } else {
            "UPDATE files SET active=0 WHERE hash=?"
        },
        [h],
    )?;
    tx.commit()?;
    Ok(())
}
pub fn recover(db: &Connection, root: &Path, exit: bool, keep_active: bool) -> Result<()> {
    let mut errors = vec![];
    let mut q = db.prepare(
        "SELECT id,kind,stage FROM operations WHERE stage NOT IN ('removed','rolled_back','recovered')",
    )?;
    let records = q
        .query_map([], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
            ))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    for (id, k, stage) in records {
        if keep_active && k == "temporary" && stage == "active" {
            continue;
        }
        if exit && k != "temporary" {
            continue;
        }
        if let Err(e) = remove(db, root, id, false) {
            crate::log::write("recovery", &format!("#{id} {e:#}"), 0);
            errors.push(format!("#{id} {e}"))
        }
    }
    if !keep_active {
        db.execute("UPDATE files SET active=0 WHERE active=1 AND NOT EXISTS (SELECT 1 FROM operations WHERE operations.hash=files.hash AND kind='temporary' AND stage NOT IN ('removed','rolled_back'))",[])?;
    }
    notify();
    ensure!(errors.is_empty(), "{}", errors.join("\n"));
    Ok(())
}
// Only independent files may run concurrently. Finish a wave before considering
// another file with a matching family/style, full name, or PostScript name.
pub fn temporary_batch(
    root: &Path,
    installed: &Installed,
    jobs: &[&Row],
    all: &[Row],
    enable: bool,
) -> Vec<String> {
    let width = std::thread::available_parallelism()
        .map_or(2, usize::from)
        .clamp(2, 8);
    let mut names = std::collections::HashMap::<&str, Vec<String>>::new();
    if enable {
        for f in all {
            names.entry(&f.hash).or_default().extend(
                [
                    f.name.to_lowercase(),
                    f.ps.to_lowercase(),
                    format!("{}:{}", f.family, f.style).to_lowercase(),
                ]
                .into_iter()
                .filter(|s| !s.is_empty()),
            );
        }
    }
    let mut results = vec![];
    let mut start = 0;
    let title = if enable { "临时启用" } else { "停用" };
    while start < jobs.len() {
        if check().is_err() {
            results.push("剩余任务已取消".into());
            break;
        }
        let mut reserved = HashSet::new();
        let mut end = start;
        for f in jobs.iter().skip(start).take(width) {
            if let Some(k) = names.get(f.hash.as_str()) {
                if k.iter().any(|s| reserved.contains(s)) {
                    break;
                }
                reserved.extend(k.iter().cloned());
            }
            end += 1;
        }
        #[cfg(not(fontcrate_gpui))]
        crate::progress(format!("{title}  {}–{end}/{}", start + 1, jobs.len()));
        std::thread::scope(|scope| {
            let mut threads = vec![];
            for &f in &jobs[start..end] {
                threads.push((f,scope.spawn(move ||->Result<()>{
                    check()?;
                    let db=Connection::open_with_flags(root.join("library.db"),rusqlite::OpenFlags::SQLITE_OPEN_READ_WRITE)?;
                    db.busy_timeout(std::time::Duration::from_secs(10))?;
                    db.execute_batch("PRAGMA foreign_keys=ON;")?;
                    if enable {
                        installed.clone().apply(&db,root,&f.hash,false)
                    }else{
                        let id=db.query_row("SELECT id FROM operations WHERE hash=? AND kind='temporary' AND stage='active' ORDER BY id DESC LIMIT 1",[&f.hash],|r|r.get(0)).context("无临时启用记录")?;
                        remove(&db,root,id,true)
                    }
                })));
            }
            for (f, worker) in threads {
                #[cfg(fontcrate_gpui)]
                crate::progress(f.name.clone());
                let result = worker
                    .join()
                    .unwrap_or_else(|_| Err(anyhow::anyhow!("任务异常，请核对与恢复状态")));
                #[cfg(fontcrate_gpui)]
                crate::meter(results.len() + 1, jobs.len());
                crate::log::write(title, &format!("{} {} {:?}", f.hash, f.name, result), 0);
                results.push(format!(
                    "{title} · {} · {}",
                    f.name,
                    result
                        .map(|_| "成功".to_string())
                        .unwrap_or_else(|e| e.to_string())
                ));
            }
        });
        start = end;
    }
    results
}
#[cfg(not(fontcrate_gpui))]
pub fn tray() -> Result<tray_icon::TrayIcon> {
    use tray_icon::{Icon, TrayIconBuilder, TrayIconEvent, menu::*};
    let menu = Menu::new();
    let show = MenuItem::new("打开 FontCrate", true, None);
    let exit = MenuItem::new("退出并停用临时字体", true, None);
    menu.append(&show)?;
    menu.append(&exit)?;
    let exit_id = exit.id().clone();
    MenuEvent::set_event_handler(Some(move |event: MenuEvent| {
        if event.id == exit_id {
            crate::post(|u| crate::request_exit(&u));
        } else {
            crate::post(|u| {
                use slint::ComponentHandle;
                let _ = u.show();
            });
        }
    }));
    TrayIconEvent::set_event_handler(Some(|e: TrayIconEvent| {
        if matches!(e, TrayIconEvent::DoubleClick { .. }) {
            crate::post(|u| {
                use slint::ComponentHandle;
                let _ = u.show();
            })
        }
    }));
    let img = image::load_from_memory(include_bytes!("../assets/FontCrate.ico"))?.into_rgba8();
    let icon = Icon::from_rgba(img.to_vec(), img.width(), img.height())?;
    Ok(TrayIconBuilder::new()
        .with_tooltip("FontCrate")
        .with_menu(Box::new(menu))
        .with_icon(icon)
        .build()?)
}
