#![cfg_attr(windows, windows_subsystem = "windows")]
mod db;
mod library;
mod log;
mod render;
mod transfer;
#[cfg(windows)]
mod windows;
use std::sync::{OnceLock, atomic::Ordering, mpsc};
static GENERATION: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
fn current_generation(g: u64) -> bool {
    GENERATION.load(Ordering::Relaxed) == g
}
static WORK: OnceLock<mpsc::Sender<Value>> = OnceLock::new();
thread_local! {static WINDOW:RefCell<Option<slint::Weak<Studio>>>=Default::default();}
fn post(f: impl FnOnce(Studio) + Send + 'static) {
    let _ = slint::invoke_from_event_loop(move || {
        WINDOW.with(|v| {
            if let Some(u) = v.borrow().as_ref().and_then(|w| w.upgrade()) {
                f(u)
            }
        })
    });
}
fn progress(msg: String) {
    post(move |u| u.set_message(msg.into()))
}
fn confirm(title: &str, body: &str) -> anyhow::Result<()> {
    let (tx, rx) = mpsc::channel();
    let title = title.to_owned();
    let body = body.to_owned();
    post(move |u| {
        if u.get_shutting_down() || db::CANCEL.load(Ordering::Relaxed) {
            return;
        }
        u.on_answer(move |ok| {
            let _ = tx.send(ok);
        });
        u.set_prompt_body(body.into());
        u.set_prompt(title.into());
    });
    loop {
        match rx.recv_timeout(Duration::from_millis(100)) {
            Ok(true) => return Ok(()),
            Err(mpsc::RecvTimeoutError::Timeout) if !db::CANCEL.load(Ordering::Relaxed) => continue,
            _ => anyhow::bail!("已取消"),
        }
    }
}
fn notice(msg: &str) {
    rfd::MessageDialog::new()
        .set_title("FontCrate")
        .set_description(msg)
        .show();
}

mod ui;
use base64::{Engine, engine::general_purpose::STANDARD};
use serde_json::{Value, json};
use slint::{
    ComponentHandle, Image, Model, ModelRc, Rgba8Pixel, SharedPixelBuffer, SharedString, VecModel,
};
use std::{cell::RefCell, rc::Rc, time::Duration};
use ui::{Choice, Face, Palette, Studio, Tile};

fn model<T: 'static + Clone>(v: Vec<T>) -> ModelRc<T> {
    Rc::new(VecModel::from(v)).into()
}
fn labels(v: &Value) -> ModelRc<SharedString> {
    model(
        v.as_array()
            .into_iter()
            .flatten()
            .map(|x| x.as_str().unwrap_or_default().into())
            .collect(),
    )
}
fn image(v: &Value) -> Image {
    let Some(s) = v["data"].as_str() else {
        return Image::default();
    };
    let w = v["w"].as_u64().unwrap_or_default() as u32;
    let h = v["h"].as_u64().unwrap_or_default() as u32;
    if !(1..=4096).contains(&w) || !(1..=4096).contains(&h) {
        return Image::default();
    }
    let Ok(mut buf) = STANDARD.decode(s) else {
        return Image::default();
    };
    if buf.len() != w as usize * h as usize * 4 {
        return Image::default();
    }
    for pixel in buf.chunks_exact_mut(4) {
        pixel.swap(0, 2)
    }
    Image::from_rgba8_premultiplied(SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(
        &buf, w, h,
    ))
}

#[derive(Default)]
struct State {
    serial: u64,
    catalog: Vec<Face>,
    sample_style: Option<(String, i32, i32, bool)>,
    selection: Vec<String>,
    focus: String,
    anchor: Option<usize>,
    picker: Option<Box<State>>,
    order: Vec<String>,
}
fn window_range(total: usize, first: i32, capacity: i32, columns: i32) -> std::ops::Range<usize> {
    let start = (first.max(0) as usize).min(total);
    let padding = columns.max(1) as usize;
    start.saturating_sub(padding)..total.min(start + capacity.max(1) as usize + padding)
}
impl State {
    // Slint moves the viewport in pixels. Only instantiate the visible rows and
    // one row of padding on either side. Reuse images where the windows overlap.
    fn populate(&mut self, u: &Studio, managed: bool) {
        let (first, capacity, cols, previous, width, size) = if managed {
            (
                u.get_browser_first(),
                u.get_browser_capacity(),
                1,
                u.get_browser(),
                260,
                22,
            )
        } else {
            (
                u.get_first(),
                u.get_capacity(),
                u.get_columns(),
                u.get_faces(),
                u.get_cell_width(),
                u.get_size(),
            )
        };
        let range = window_range(self.catalog.len(), first, capacity, cols);
        let dark = u.global::<Palette>().get_dark();
        let style = (u.get_sample().to_string(), width, size, dark);
        let reuse = self.sample_style.as_ref() == Some(&style);
        let existing = if reuse {
            previous
                .iter()
                .map(|f| (f.id.to_string(), f.sample))
                .collect::<std::collections::HashMap<_, _>>()
        } else {
            Default::default()
        };
        let mut jobs = vec![];
        let mut padding = vec![];
        let mut window = self.catalog[range.clone()].to_vec();
        for (index, f) in window.iter_mut().enumerate() {
            if let Some(sample) = existing.get(f.id.as_str()) {
                f.sample = sample.clone();
            }
            if f.available && f.sample.size().width == 0 {
                if range.start + index < first.max(0) as usize {
                    padding.push(f.id.to_string());
                } else {
                    jobs.push(f.id.to_string());
                }
            }
        }
        jobs.extend(padding);
        self.sample_style = Some(style);
        if managed {
            u.set_browser_offset(range.start as i32);
            u.set_browser(model(window));
        } else {
            u.set_offset(range.start as i32);
            u.set_faces(model(window));
        }
        let generation = GENERATION.fetch_add(1, Ordering::Relaxed) + 1;
        if jobs.is_empty() && !cfg!(debug_assertions) {
            return;
        }
        let _=WORK.get().unwrap().send(json!({"cmd":"thumbs","generation":generation,"ids":jobs,"managed":managed,"text":u.get_sample().as_str(),"width":width,"size":size,"paper":if dark{4}else{0}}));
    }
    fn mark_selection(&mut self) -> bool {
        let selected: std::collections::HashSet<_> =
            self.selection.iter().map(String::as_str).collect();
        let mut favorite = !selected.is_empty();
        for f in &mut self.catalog {
            f.selected = selected.contains(f.id.as_str());
            if f.selected && !f.favorite {
                favorite = false;
            }
        }
        favorite
    }
    fn select(&mut self, ids: &[String], i: usize, ctrl: bool, shift: bool) {
        if i >= ids.len() {
            return;
        }
        if !ctrl {
            self.selection.clear()
        }
        let a = self.anchor.filter(|&n| n < ids.len()).unwrap_or(i);
        if shift {
            let mut known: std::collections::HashSet<_> = self.selection.iter().cloned().collect();
            for id in &ids[a.min(i)..=a.max(i)] {
                if known.insert(id.clone()) {
                    self.selection.push(id.clone())
                }
            }
        } else {
            self.anchor = Some(i);
            if let Some(pos) = self.selection.iter().position(|id| id == &ids[i]) {
                self.selection.remove(pos);
            } else {
                self.selection.push(ids[i].clone())
            }
        }
        self.focus = if ctrl && !self.selection.contains(&ids[i]) {
            self.selection
                .last()
                .cloned()
                .unwrap_or_else(|| ids[i].clone())
        } else {
            ids[i].clone()
        };
    }
    fn send(&mut self, u: &Studio, cmd: &str, i: i32) {
        self.serial += 1;
        GENERATION.fetch_add(1, Ordering::Relaxed);
        let managed = matches!(cmd, "attach-picked" | "remove-picked");
        let ids = if managed {
            self.picker.take().unwrap_or_default().selection
        } else if i >= 0 {
            u.get_faces()
                .row_data(i as usize)
                .map(|f| vec![f.id.to_string()])
                .unwrap_or_default()
        } else {
            self.selection.clone()
        };
        let cmd = match cmd {
            "attach-picked" => "assign",
            "remove-picked" => "detach",
            s => s,
        };
        let command_tag = matches!(
            cmd,
            "assign" | "detach" | "rename" | "delete-tag" | "tag-zip"
        );
        let target = if (command_tag || u.get_panel() == "tags") && u.get_target_tag() > 0 {
            u.get_tags()
                .row_data(u.get_target_tag() as usize)
                .unwrap_or_default()
        } else if command_tag || u.get_panel() == "tags" {
            "".into()
        } else {
            u.get_tag_name()
        };
        if cmd != "page" {
            u.set_busy(true);
            u.set_message("正在处理，请稍候…".into());
            db::CANCEL.store(false, Ordering::Relaxed);
        }
        let _=WORK.get().unwrap().send(
            json!({"cmd":cmd,"confirmedTag":u.get_confirmed_tag().as_str(),"tagSummary":u.get_tag_summary().as_str(),"inspect":u.get_inspect(),"list":u.get_list(),"picker":u.get_picker(),"browserText":u.get_browser_text().as_str(),"tagSearch":u.get_tag_search().as_str(),"manageSource":u.get_sources().row_data(u.get_manage_source() as usize).filter(|_|u.get_manage_source()>0).unwrap_or_default().as_str(),"edit":u.get_edit().as_str(),"panel":u.get_panel().as_str(),"group":u.get_group(),"compareWidth":u.get_compare_width(),"sourceName":u.get_source_name().as_str(),"tagName":u.get_tag_name().as_str(),"targetTag":target.as_str(),"serial":self.serial,"focus":self.focus,"ids":ids,"selection":self.selection,
   "filter":u.get_filter(),"tag":u.get_tag().max(0),"source":u.get_source().max(0),"search":u.get_search().as_str(),
   "detail":u.get_detail().as_str(),"text":u.get_sample().as_str(),"width":u.get_cell_width(),"preview":u.get_preview_width(),"size":u.get_size(),"zoom":u.get_zoom(),"paper":u.get_paper()})
        );
    }
    fn receive(&mut self, u: &Studio, v: Value) {
        if v["done"] == true {
            u.set_busy(false);
        }
        if let Some(msg) = v["error"].as_str() {
            u.set_message(msg.into());
            return;
        }
        if v["serial"].as_u64() != Some(self.serial) {
            return;
        }
        u.set_theme(v["theme"].as_str().unwrap_or("System").into());
        u.global::<Palette>().set_dark(v["dark"] == true);
        u.set_choices(model(
            v["choices"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|c| Choice {
                    idx: c["idx"].as_i64().unwrap_or_default() as i32,
                    title: c["title"].as_str().unwrap_or_default().into(),
                    caption: c["caption"].as_str().unwrap_or_default().into(),
                })
                .collect(),
        ));
        u.set_summary_tag(v["summaryTag"].as_str().unwrap_or_default().into());
        u.set_tag_summary(v["tagSummary"].as_str().unwrap_or_default().into());
        u.set_scan_errors(v["errors"].as_str().unwrap_or_default().into());
        u.set_error_count(v["errorCount"].as_i64().unwrap_or_default() as i32);
        u.set_report(v["details"].as_str().unwrap_or_default().into());
        u.set_glyph_total(v["glyphTotal"].as_i64().unwrap_or_default() as i32);
        let tiles = if u.get_panel() == "grid" {
            &v["chars"]
        } else {
            &v["comparisons"]
        };
        u.set_tiles(model(
            tiles
                .as_array()
                .into_iter()
                .flatten()
                .map(|v| Tile {
                    label: v["label"].as_str().unwrap_or_default().into(),
                    text: v["text"].as_str().unwrap_or_default().into(),
                    picture: image(&v["image"]),
                })
                .collect(),
        ));
        if !v["tags"].is_null() {
            let old_tag = u.get_tag_name();
            let old_source = u.get_source_name();
            let old_target = u
                .get_tags()
                .row_data(u.get_target_tag() as usize)
                .unwrap_or_default();
            let old_manage = u
                .get_sources()
                .row_data(u.get_manage_source() as usize)
                .unwrap_or_default();
            let index = |m: ModelRc<SharedString>, x: &str| {
                m.iter().position(|a| a.as_str() == x).unwrap_or(0) as i32
            };
            if !u.get_tags().iter().eq(labels(&v["tags"]).iter()) {
                u.set_tags(labels(&v["tags"]));
                let new = v["newTag"].as_str().unwrap_or("");
                let rename = v["renamed"].as_str().unwrap_or("");
                let filter = if !rename.is_empty() && old_tag == rename {
                    new
                } else {
                    old_tag.as_str()
                };
                u.invoke_set_tag_filter(index(u.get_tags(), filter));
                u.set_target_tag(index(
                    u.get_tags(),
                    if !new.is_empty() {
                        new
                    } else {
                        old_target.as_str()
                    },
                ));
                self.picker = None;
                u.set_browser_y(0.);
            }
            if !u.get_sources().iter().eq(labels(&v["sources"]).iter()) {
                u.set_sources(labels(&v["sources"]));
                u.invoke_set_source_filter(index(u.get_sources(), old_source.as_str()));
                u.set_manage_source(index(u.get_sources(), old_manage.as_str()));
            }
            u.set_counts(labels(&v["counts"]));
        }
        let order = |k: &str| {
            v[k].as_array()
                .into_iter()
                .flatten()
                .filter_map(|v| v.as_str().map(str::to_owned))
                .collect::<Vec<_>>()
        };
        let next = order("order");
        if self.order != next {
            self.anchor = None;
            self.order = next;
        }
        if let Some(ok) = v["valid"].as_array() {
            let set: std::collections::HashSet<_> = ok.iter().filter_map(Value::as_str).collect();
            self.selection.retain(|s| set.contains(s.as_str()));
            u.set_selected(self.selection.len() as i32);
        }
        u.set_total(v["total"].as_i64().unwrap_or_default() as i32);
        let rows: Vec<Face> = v["rows"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|r| {
                let text = |k: &str| SharedString::from(r[k].as_str().unwrap_or_default());
                let id = text("id");
                Face {
                    selected: false,
                    id,
                    name: text("name"),
                    subtitle: text("subtitle"),
                    info: text("info"),
                    format: text("format"),
                    status: text("status"),
                    available: r["available"] == true,
                    favorite: r["favorite"] == true,
                    sample: image(&r["sample"]),
                }
            })
            .collect();
        let picked = self.picker.get_or_insert_with(Default::default);
        let next = order("browserOrder");
        if picked.order != next {
            picked.anchor = None;
            picked.order = next;
            picked.selection.retain(|s| picked.order.contains(s));
        }
        picked.catalog = v["browser"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|f| {
                let id = f["id"].as_str().unwrap_or_default();
                Face {
                    id: id.into(),
                    name: f["name"].as_str().unwrap_or_default().into(),
                    status: f["status"].as_str().unwrap_or_default().into(),
                    sample: image(&f["sample"]),
                    available: f["available"] == true,
                    ..Default::default()
                }
            })
            .collect();
        picked.mark_selection();
        if picked.catalog.len() as i32 <= u.get_browser_first() {
            u.set_browser_y(0.);
        }
        u.set_browser_count(v["browserCount"].as_i64().unwrap_or(0) as i32);
        u.set_browser_selected(picked.selection.len() as i32);
        self.focus = v["focus"].as_str().unwrap_or_default().to_owned();
        self.catalog = rows;
        let mut focused = self
            .catalog
            .iter()
            .find(|f| f.id.as_str() == self.focus)
            .cloned()
            .unwrap_or_default();
        focused.info = v["detailInfo"].as_str().unwrap_or_default().into();
        u.set_current_face(focused);
        u.set_all_favorite(self.mark_selection());
        u.set_specimen(image(&v["specimen"]));
        if v["done"] == true {
            self.sample_style = None;
            if let Some(p) = self.picker.as_mut() {
                p.sample_style = None;
            }
        }
        u.invoke_populate();
        u.set_message(v["note"].as_str().unwrap_or_default().into());
    }
}
fn confirm_exit(u: &Studio) {
    if !u.get_prompt().is_empty() {
        if u.get_confirmed_tag().is_empty() {
            u.invoke_answer(false);
        } else {
            u.set_confirmed_tag(Default::default());
        }
        u.set_prompt(Default::default());
        return;
    }
    if !u.get_shutting_down() && !u.get_confirm_exit() {
        u.set_exit_error(Default::default());
        u.set_confirm_exit(true);
    }
}

fn request_exit(u: &Studio) {
    if u.get_shutting_down() {
        return;
    }
    u.set_confirm_exit(false);
    u.set_shutting_down(true);
    db::CANCEL.store(true, Ordering::Relaxed);
    u.set_busy(true);
    u.set_message("正在结束任务并停用临时字体…".into());
    let _ = WORK.get().unwrap().send(json!({"cmd":"shutdown"}));
}
fn main() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        log::write("panic", &info.to_string(), 0);
        previous(info);
    }));
    if let Err(e) = run() {
        notice(&format!("{e:#}"))
    }
}
fn run() -> anyhow::Result<()> {
    #[cfg(windows)]
    windows::instance()?;
    log::write("startup", env!("CARGO_PKG_VERSION"), 0);
    let directory = library::data_dir()?;
    let mut backend = library::Library::new(directory.clone())?;
    let (tx, rx) = mpsc::channel::<Value>();
    WORK.set(tx).unwrap();
    let u = Studio::new()?;
    u.set_version(env!("CARGO_PKG_VERSION").into());
    u.set_directory(directory.display().to_string().into());
    u.set_tray_available(cfg!(windows));
    let state = Rc::new(RefCell::new(State::default()));
    let timer = Rc::new(slint::Timer::default());

    u.set_tags(model(vec!["全部标签".into()]));
    u.set_sources(model(vec!["全部来源".into()]));
    u.on_render({
        let w = u.as_weak();
        let s = state.clone();
        let t = timer.clone();
        move || {
            let s = s.clone();
            let w = w.clone();
            t.start(
                slint::TimerMode::SingleShot,
                Duration::from_millis(120),
                move || {
                    if let Some(u) = w.upgrade() {
                        if !u.get_busy() {
                            s.borrow_mut().send(&u, "page", -1)
                        }
                    }
                },
            );
        }
    });
    u.on_query({
        let w = u.as_weak();
        let s = state.clone();
        move || {
            let u = w.unwrap();
            let mut st = s.borrow_mut();
            u.invoke_scroll_to(0.);
            st.serial += 1;
            st.selection.clear();
            st.focus.clear();
            st.anchor = None;
            u.set_selected(0);
            u.set_all_favorite(false);
            u.invoke_render();
        }
    });
    u.on_populate({
        let w = u.as_weak();
        let state = state.clone();
        let pending = Rc::new(slint::Timer::default());
        move || {
            let w = w.clone();
            let state = state.clone();
            pending.start(slint::TimerMode::SingleShot, Duration::ZERO, move || {
                let Some(u) = w.upgrade() else {
                    return;
                };
                if u.get_busy() {
                    return;
                }
                let mut st = state.borrow_mut();
                if matches!(u.get_panel().as_str(), "tags" | "sources") {
                    if let Some(p) = st.picker.as_mut() {
                        p.populate(&u, true);
                    }
                } else {
                    st.populate(&u, false);
                }
            });
        }
    });
    u.on_choose({
        let w = u.as_weak();
        let s = state.clone();
        move |i, ctrl, shift| {
            let u = w.unwrap();
            let mut st = s.borrow_mut();
            let Some(f) = u.get_faces().row_data(i as usize) else {
                return;
            };
            st.serial += 1;
            let order = std::mem::take(&mut st.order);
            st.select(&order, (u.get_offset() + i) as usize, ctrl, shift);
            st.order = order;
            u.set_all_favorite(st.mark_selection());
            u.set_selected(st.selection.len() as i32);
            u.set_current_face(
                st.catalog
                    .iter()
                    .find(|r| r.id.as_str() == st.focus)
                    .cloned()
                    .unwrap_or(f),
            );
            u.invoke_populate();
            u.set_specimen(Image::default());
            u.invoke_render();
        }
    });
    u.on_command({
        let w = u.as_weak();
        let s = state.clone();
        let t = timer.clone();
        move |cmd, i| {
            let u = w.unwrap();
            let mut st = s.borrow_mut();
            if u.get_busy() {
                return;
            }
            if !u.get_prompt().is_empty() {
                return;
            }
            if cmd == "confirm-tag" {
                let tag = u.get_tag_name();
                if tag.is_empty() || tag != u.get_summary_tag() {
                    u.set_message("标签正在加载，请稍后重试".into());
                    u.invoke_render();
                    return;
                }
                let summary = u.get_tag_summary();
                if summary.is_empty() {
                    u.set_message("此标签暂无字体".into());
                    return;
                }
                log::write("activate-tag", "打开确认框", 0);
                u.set_confirmed_tag(tag.clone());
                u.set_prompt_body(
                    format!("{summary}\n忽略搜索和其他筛选，启用标签「{tag}」内全部字体。").into(),
                );
                u.set_prompt("全部临时启用".into());
                return;
            }
            if cmd == "activate-tag" {
                if u.get_confirmed_tag().is_empty() || u.get_confirmed_tag() != u.get_tag_name() {
                    u.set_message("标签已变化，请重新确认".into());
                    return;
                }
                log::write("activate-tag", "用户已确认", 0);
            }
            if cmd == "exit" {
                confirm_exit(&u);
                return;
            }
            if matches!(cmd.as_str(), "grid" | "compare" | "inspect" | "locate")
                && st.focus.is_empty()
            {
                u.set_message("请先选择可预览的字体".into());
                return;
            }
            if cmd == "context" {
                if let Some(f) = u.get_faces().row_data(i as usize) {
                    if !st.selection.contains(&f.id.to_string()) {
                        drop(st);
                        u.invoke_choose(i, false, false);
                    } else {
                        st.focus = f.id.to_string();
                        drop(st);
                    }
                    u.invoke_command("more".into(), -1);
                }
                return;
            }
            if matches!(
                cmd.as_str(),
                "grid"
                    | "compare"
                    | "inspect"
                    | "more"
                    | "settings"
                    | "tasks"
                    | "license"
                    | "notices"
                    | "sources"
                    | "tags"
            ) {
                u.set_inspect(cmd == "inspect");
                u.set_group(0);
                u.set_hide_tools(false);
                u.set_tiles(ModelRc::default());
                u.set_target_tag(u.get_tag());
                u.set_manage_source(u.get_source());
                st.picker = None;
                u.set_choices_y(0.);
                u.set_browser_text("".into());
                u.set_picker(false);
                u.set_browser_y(0.);
                u.set_browser_selected(0);
                u.set_tag_search("".into());
                u.set_edit("".into());
                if matches!(cmd.as_str(), "inspect" | "compare") {
                    u.invoke_save_text();
                }
                u.set_panel(if cmd == "inspect" {
                    "compare".into()
                } else {
                    cmd
                });
                u.invoke_render();
                return;
            }
            if i < 0
                && st.selection.is_empty()
                && matches!(
                    cmd.as_str(),
                    "favorite" | "activate" | "uninstall" | "compare" | "more"
                )
            {
                u.set_message("请先选择字体".into());
                return;
            }
            t.stop();
            st.send(&u, cmd.as_str(), i);
        }
    });
    u.on_reset_browser({
        let w = u.as_weak();
        let s = state.clone();
        move || {
            let u = w.unwrap();
            let mut st = s.borrow_mut();
            st.serial += 1;
            st.picker = None;
            u.set_browser(ModelRc::default());
            u.set_browser_y(0.);
            u.set_browser_selected(0);
            u.invoke_render();
        }
    });
    u.on_pick({
        let w = u.as_weak();
        let s = state.clone();
        move |i, ctrl, shift| {
            let u = w.unwrap();
            let mut st = s.borrow_mut();
            let picked = st.picker.get_or_insert_with(Default::default);
            let order = std::mem::take(&mut picked.order);
            picked.select(&order, (u.get_browser_offset() + i) as usize, ctrl, shift);
            picked.order = order;
            picked.mark_selection();
            u.invoke_populate();
            u.set_browser_selected(picked.selection.len() as i32);
        }
    });
    u.on_cancel(|| db::CANCEL.store(true, Ordering::Relaxed));
    u.on_close_panel({
        let w = u.as_weak();
        move || {
            let u = w.unwrap();
            if matches!(u.get_panel().as_str(), "license" | "notices") {
                u.invoke_command("settings".into(), -1);
                return;
            }
            u.invoke_restore_text();
            u.set_panel("".into());
            u.set_group(0);
            u.invoke_render();
        }
    });
    STATE.with(|s| *s.borrow_mut() = state.clone());
    WINDOW.with(|s| *s.borrow_mut() = Some(u.as_weak()));
    #[cfg(windows)]
    let _tray = windows::tray()?;
    u.window().on_close_requested({
        let w = u.as_weak();
        move || {
            if let Some(u) = w.upgrade() {
                confirm_exit(&u);
            }
            slint::CloseRequestResponse::KeepWindowShown
        }
    });
    u.on_quit({
        let w = u.as_weak();
        move || request_exit(&w.unwrap())
    });
    #[cfg(windows)]
    u.on_to_tray({
        let w = u.as_weak();
        move || {
            let u = w.unwrap();
            if let Err(e) = u.hide() {
                u.set_message(format!("无法隐藏到托盘，{e}").into());
            }
        }
    });
    let worker = std::thread::spawn(move || {
        while let Ok(request) = rx.recv() {
            if request.is_null() {
                break;
            }
            if request["cmd"] == "thumbs" {
                let generation = request["generation"].as_u64().unwrap_or_default();
                if current_generation(generation) {
                    if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        backend.thumbnails(&request)
                    }))
                    .is_err()
                    {
                        progress("无法绘制部分字体样张".into());
                    }
                    #[cfg(debug_assertions)]
                    if let Ok(path) = std::env::var("FONTCRATE_SNAPSHOT") {
                        post(move |u| {
                            let w = u.as_weak();
                            slint::Timer::single_shot(Duration::from_millis(700), move || {
                                if !current_generation(generation) {
                                    return;
                                }

                                let pix = w.unwrap().window().take_snapshot().unwrap();
                                std::fs::write(path, pix.as_bytes()).unwrap();
                                eprintln!("{} {}", pix.width(), pix.height());
                                let _ = slint::quit_event_loop();
                            });
                        });
                    }
                }
                continue;
            }
            if request["cmd"] == "shutdown" {
                match backend.shutdown() {
                    Ok(()) => {
                        let _ = slint::quit_event_loop();
                        return Ok(());
                    }
                    Err(e) => {
                        db::CANCEL.store(false, Ordering::Relaxed);
                        let msg = format!("{e:#}");
                        post(move |u| {
                            let _ = u.show();
                            u.set_busy(false);
                            u.set_shutting_down(false);
                            u.set_message("临时字体未完全停用，请检查后重试。".into());
                            u.set_exit_error(msg.into());
                            u.set_confirm_exit(true);
                        });
                    }
                }
                continue;
            }
            let done = request["cmd"] != "page";
            let mut reply =
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| backend.handle(&request)))
                    .unwrap_or_else(|_| {
                        Err(anyhow::anyhow!("任务异常中止，请检查任务记录与字体状态"))
                    })
                    .unwrap_or_else(|e| json!({"error":format!("{e:#}")}));
            reply["done"] = json!(done);
            post(move |u| STATE.with(|s| s.borrow().borrow_mut().receive(&u, reply)));
        }
        backend.shutdown()
    });
    u.show()?;
    #[cfg(debug_assertions)]
    if let Ok(panel) = std::env::var("FONTCRATE_TEST_PANEL") {
        u.set_panel(panel.into());
    }
    u.set_busy(true);
    u.set_message("正在加载字体库…".into());
    let weak = u.as_weak();
    slint::Timer::single_shot(Duration::from_millis(150), move || {
        if let Some(u) = weak.upgrade() {
            if !u.get_shutting_down() {
                state.borrow_mut().send(&u, "startup", -1);
            }
        }
    });
    #[cfg(windows)]
    let result = slint::run_event_loop_until_quit();
    #[cfg(not(windows))]
    let result = slint::run_event_loop();
    db::CANCEL.store(true, Ordering::Relaxed);
    let _ = WORK.get().unwrap().send(Value::Null);
    worker
        .join()
        .map_err(|_| anyhow::anyhow!("后台异常退出，重启后请检查恢复记录"))??;
    result?;
    Ok(())
}
thread_local! {static STATE:RefCell<Rc<RefCell<State>>>=Default::default();}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn adaptive_window_covers_partial_rows_and_library_end() {
        for columns in 1..=8 {
            for height in [245, 560, 911, 2090] {
                for total in [0usize, 1, 5, 7, 61, 10001] {
                    let stride = if columns == 1 { 114 } else { 170 };
                    let capacity = ((height + stride - 1) / stride + 1) * columns;
                    let limit =
                        ((total as i32 + columns - 1) / columns * stride - 10 - height).max(0);
                    for scroll in [0, 1, 169, 170, 555, limit / 2, limit] {
                        let scroll = scroll.min(limit);
                        let first = scroll / stride * columns;
                        let end = ((scroll + height + stride - 1) / stride * columns) as usize;
                        let range = window_range(total, first, capacity, columns);
                        assert!(range.start <= first as usize && range.end >= end.min(total));
                        assert!(
                            range.end <= total && range.len() <= (capacity + 2 * columns) as usize
                        );
                        if scroll == limit {
                            assert_eq!(range.end, total);
                        }
                    }
                }
            }
        }
        assert!(window_range(1000, 80, 24, 4).len() > 6);
    }
    #[test]
    fn multi_select_and_range() {
        let mut state = State::default();
        let ids = ["a", "b", "c", "d"].map(String::from);
        state.select(&ids, 1, false, false);
        state.select(&ids, 3, false, true);
        assert_eq!(state.selection, ["b", "c", "d"]);
        state.select(&ids, 2, true, false);
        assert_eq!(state.selection, ["b", "d"]);
        state.select(&ids, 0, false, false);
        assert_eq!(state.selection, ["a"]);
    }
    #[test]
    fn shift_across_windows() {
        let mut state = State::default();
        let ids = (0..32).map(|i| i.to_string()).collect::<Vec<_>>();
        state.select(&ids, 2, false, false);
        state.select(&ids, 24, false, true);
        assert_eq!(state.selection, ids[2..=24]);
        state.select(&ids, 14, true, true);
        assert_eq!(state.selection, ids[2..=24]);
    }
    #[test]
    fn invalid_bitmap_is_discarded() {
        let v = json!({"data":"AAAA","w":1,"h":1});
        assert_eq!(image(&v).size().width, 0);
    }
    #[test]
    fn directwrite_pixel_channels() {
        let v = json!({"data":STANDARD.encode([1,2,3,255]),"w":1,"h":1});
        let img = image(&v);
        assert_eq!(img.to_rgba8().unwrap().as_bytes(), [3, 2, 1, 255]);
    }
}
