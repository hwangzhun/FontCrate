#![cfg_attr(windows, windows_subsystem = "windows")]
extern crate gpui_kit as gpui;
use gpui::component::{
    Sizable as _, Theme, ThemeMode,
    button::{Button, ButtonVariants as _},
    h_flex,
    input::{Input, InputEvent, InputState},
    v_flex,
};
use gpui::{prelude::FluentBuilder as _, *};
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    sync::{Arc, atomic::Ordering, mpsc},
    time::Duration,
};
#[path = "../../FontCrate.Slint/src/db.rs"]
mod db;
#[path = "../../FontCrate.Slint/src/library.rs"]
mod library;
#[path = "../../FontCrate.Slint/src/log.rs"]
mod log;
#[path = "../../FontCrate.Slint/src/render.rs"]
mod render;
#[path = "../../FontCrate.Slint/src/transfer.rs"]
mod transfer;
#[cfg(windows)]
mod tray;
#[cfg(windows)]
#[path = "../../FontCrate.Slint/src/windows.rs"]
mod windows;
mod worker;
use worker::*;
mod view;
const FILTERS: [&str; 6] = [
    "全部字体",
    "我的收藏",
    "临时启用",
    "已安装",
    "来源不可用",
    "重复文件",
];
const SAMPLE: &str = "字体之美 Aa 123";
fn strv(v: &Value) -> String {
    v.as_str().unwrap_or_default().into()
}
fn array(v: &Value) -> &[Value] {
    v.as_array().map(Vec::as_slice).unwrap_or_default()
}
enum Confirmation {
    Exit,
    Tag(&'static str),
    Worker(mpsc::Sender<bool>),
}
struct Prompt {
    title: String,
    body: String,
    action: Confirmation,
}
const FADE_OUT: Duration = Duration::from_millis(135);
#[derive(Clone, Copy, PartialEq)]
enum Layer {
    Panel,
    Prompt,
    Progress,
}
struct Studio {
    closing: Option<(Layer, std::time::Instant)>,
    started: std::time::Instant,
    #[cfg(windows)]
    tray: Option<tray_icon::TrayIcon>,
    app_icon: Option<Picture>,
    favorites: std::collections::HashSet<String>,
    worker: Worker,
    page: Value,
    serial: u64,
    busy: bool,
    operation: String,
    meter: Option<(usize, usize)>,
    states: HashMap<String, &'static str>,
    note: String,
    menu: Option<Point<Pixels>>,
    tag_menu: Option<&'static str>,
    prompt: Option<Prompt>,
    search: Entity<InputState>,
    sample: Entity<InputState>,
    edit: Entity<InputState>,
    filter: usize,
    tag: String,
    source: String,
    target: String,
    selected: Vec<String>,
    focus: String,
    anchor: usize,
    panel: String,
    group: usize,
    zoom: i32,
    paper: i32,
    grid: bool,
    inspect: bool,
    dark: bool,
    cache: HashMap<String, Option<Picture>>,
    preview: Option<Picture>,
    tiles: Vec<Option<Picture>>,
    scroll: UniformListScrollHandle,
    timer: Option<Task<()>>,
    exit: bool,
}
impl Studio {
    fn ask_exit(&mut self, cx: &mut Context<Self>) {
        if self.closing.is_none() && !self.busy && self.prompt.is_none() {
            self.menu = None;
            self.prompt = Some(Prompt {
                title: "退出 FontCrate？".into(),
                body: "退出会停用临时字体，保留已安装的字体。".into(),
                action: Confirmation::Exit,
            });
            cx.notify()
        }
    }
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        window.set_window_title("FontCrate");

        let (worker, events) = Worker::start();
        let search = cx.new(|cx| InputState::new(window, cx).placeholder("搜索字体、字族或样式"));
        let sample = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("输入文字，实时预览")
                .default_value(SAMPLE)
        });
        let edit = cx.new(|cx| InputState::new(window, cx).placeholder("输入标签名称"));
        for (input, reset) in [(&search, true), (&sample, false)] {
            cx.subscribe(input, move |this, _, ev, cx| {
                if matches!(ev, InputEvent::Change) && !this.busy {
                    if reset {
                        this.reset()
                    }
                    this.timer = Some(cx.spawn(async move |this, cx| {
                        cx.background_executor()
                            .timer(Duration::from_millis(145))
                            .await;
                        let _ = this.update(cx, |s, cx| {
                            if !s.busy {
                                s.send("page", cx)
                            }
                        });
                    }));
                }
            })
            .detach();
        }
        let keys = cx.weak_entity();
        cx.intercept_keystrokes(move |event, w, cx| {
            let key = &event.keystroke;
            let _ = keys.update(cx, |s, cx| {
                if s.menu.take().is_some() {
                    cx.notify();
                    if key.key == "escape" {
                        cx.stop_propagation();
                        return;
                    }
                }
                if key.key == "escape" {
                    if s.prompt.is_some() {
                        s.action("no", w, cx)
                    } else if !s.busy && !s.panel.is_empty() {
                        s.action("close", w, cx)
                    } else {
                        return;
                    }
                } else if key.modifiers.control
                    && key.key == "k"
                    && !s.busy
                    && s.panel.is_empty()
                    && s.prompt.is_none()
                {
                    s.search.read(cx).focus_handle(cx).focus(w, cx);
                } else {
                    return;
                }
                cx.stop_propagation();
            });
        })
        .detach();
        let weak = cx.weak_entity();
        window.on_window_should_close(cx, move |_, cx| {
            let _ = weak.update(cx, |s, cx| s.ask_exit(cx));
            false
        });
        cx.spawn(async move |this, cx| {
            while let Ok(event) = events.recv().await {
                if this.update(cx, |s, cx| s.receive(event, cx)).is_err() {
                    break;
                }
            }
        })
        .detach();
        let mut s = Self {
            closing: None,
            started: std::time::Instant::now(),
            #[cfg(windows)]
            tray: tray::create(window, cx)
                .map_err(|e| log::write("tray", &e.to_string(), 0))
                .ok(),
            app_icon: image::load_from_memory(include_bytes!(
                "../../FontCrate.Slint/assets/FontCrate.ico"
            ))
            .ok()
            .map(|im| {
                // GPUI RenderImage expects BGRA, while the tray API uses RGBA.
                let mut bgra = im.into_rgba8();
                for pixel in bgra.pixels_mut() {
                    pixel.0.swap(0, 2);
                }
                Arc::new(RenderImage::new(vec![image::Frame::new(bgra)]))
            }),
            favorites: Default::default(),
            worker,
            page: Value::Null,
            serial: 0,
            busy: false,
            operation: String::new(),
            meter: None,
            states: Default::default(),
            note: String::new(),
            menu: None,
            tag_menu: None,
            prompt: None,
            search,
            sample,
            edit,
            filter: 0,
            tag: String::new(),
            source: String::new(),
            target: String::new(),
            selected: vec![],
            focus: String::new(),
            anchor: 0,
            panel: String::new(),
            group: 0,
            zoom: 40,
            paper: 0,
            grid: true,
            inspect: true,
            dark: false,
            cache: HashMap::new(),
            preview: None,
            tiles: vec![],
            scroll: Default::default(),
            timer: None,
            exit: false,
        };
        s.send("startup", cx);
        s
    }
    fn reset(&mut self) {
        self.menu = None;
        self.selected.clear();
        self.focus.clear();
        self.group = 0;
        self.anchor = 0;
        self.scroll.scroll_to_item(0, ScrollStrategy::Top);
    }
    fn send(&mut self, cmd: &str, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        if self.exit {
            self.note = "字体库不可用，请关闭其他实例后重新打开".into();
            cx.notify();
            return;
        }
        self.serial += 1;
        if cmd != "page" {
            self.started = std::time::Instant::now();
            self.busy = true;
            self.meter = None;
            self.operation = match cmd {
                "activate" | "activate-tag" => "正在临时启用字体",
                "deactivate" | "deactivate-tag" => "正在停用字体",
                "install" => "正在安装字体",
                "uninstall" => "正在卸载字体",
                "scan" | "all-scan" | "add" => "正在扫描字体",
                "verify" => "正在校验字体",
                "startup" => "正在加载字体库",
                "shutdown" => "正在停用临时字体",
                _ => "正在处理",
            }
            .into();
            db::CANCEL.store(false, Ordering::Relaxed);
            self.note = if cmd == "shutdown" {
                "正在停用临时字体…"
            } else {
                "正在处理…"
            }
            .into();
            self.timer = None;
        }
        let text = self.sample.read(cx).value().to_string();
        let detail = if text == SAMPLE || text.is_empty() {
            "明月松间照，清泉石上流。 Aa Bb Cc 0123456789"
        } else {
            &text
        };
        let ids = if matches!(cmd, "activate" | "deactivate" | "uninstall") {
            self.selected
                .iter()
                .filter(|id| self.states.get(*id).copied() == Some(cmd))
                .cloned()
                .collect()
        } else if cmd == "page" {
            vec![]
        } else if cmd == "locate" {
            vec![self.focus.clone()]
        } else {
            self.selected.clone()
        };
        self.worker.send(json!({"cmd":cmd,"serial":self.serial,"search":self.search.read(cx).value().as_str(),"filter":self.filter,"tagName":self.tag,"sourceName":self.source,"manageSource":self.source,"targetTag":self.target,"edit":self.edit.read(cx).value().as_str(),"selection":self.selected,"ids":ids,"focus":self.focus,"detail":detail,"preview":310,"zoom":self.zoom,"paper":self.paper,"panel":self.panel,"group":self.group,"compareWidth":420,"tagSummary":self.page[if cmd=="deactivate-tag" {"stopSummary"}else{"tagSummary"}],"confirmedTag":self.tag}));
        cx.notify()
    }
    fn clear_cache(&mut self, cx: &mut Context<Self>) {
        for (_, img) in self.cache.drain() {
            if let Some(img) = img {
                cx.drop_image(img, None)
            }
        }
    }
    fn receive(&mut self, event: Event, cx: &mut Context<Self>) {
        // Keep the progress surface alive until its last frame. Fast operations skip the delay.
        if self.busy
            && self.closing.is_none()
            && !cx.reduce_motion()
            && self.started.elapsed() > Duration::from_millis(180)
            && matches!(&event, Event::Page(seq, true, _) if *seq==self.serial)
        {
            self.closing = Some((Layer::Progress, std::time::Instant::now()));
            cx.notify();
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(FADE_OUT).await;
                let _ = this.update(cx, |s, cx| {
                    s.closing = None;
                    s.apply_event(event, cx)
                });
            })
            .detach();
            return;
        }
        self.apply_event(event, cx)
    }
    fn apply_event(&mut self, event: Event, cx: &mut Context<Self>) {
        match event {
            Event::Closed => {
                cx.quit();
                return;
            }
            Event::Failed(e) => {
                self.busy = false;
                self.note = e;
                if self.page.is_null() {
                    self.exit = true;
                }
            }
            Event::Meter(done, total) => self.meter = (total > 0).then_some((done, total)),
            Event::Message(msg) => self.note = msg,
            Event::Ask(title, body, reply) => {
                self.prompt = Some(Prompt {
                    title,
                    body,
                    action: Confirmation::Worker(reply),
                })
            }
            Event::Thumb(key, img) => {
                if self.cache.len() > 160 {
                    self.clear_cache(cx)
                }
                if let Some(Some(old)) = self.cache.insert(key, img) {
                    cx.drop_image(old, None)
                }
            }
            Event::Page(seq, action, v) => {
                if seq != self.serial {
                    return;
                }
                self.busy = false;
                if let Some(err) = v["error"].as_str() {
                    self.note = err.into();
                    cx.notify();
                    return;
                }
                if action {
                    self.clear_cache(cx)
                }
                if self.dark != (v["dark"] == true) || self.page.is_null() {
                    self.dark = v["dark"] == true;
                    Theme::change(
                        if self.dark {
                            ThemeMode::Dark
                        } else {
                            ThemeMode::Light
                        },
                        None,
                        cx,
                    );
                    let theme = Theme::global_mut(cx);
                    theme.primary = rgb(0x235edb).into();
                    theme.primary_hover = rgb(0x1c50c0).into();
                    theme.primary_active = rgb(0x19449c).into();
                    theme.primary_foreground = rgb(0xffffff).into();
                    theme.tokens.button_primary = theme.primary.into();
                    theme.tokens.button_primary_hover = theme.primary_hover.into();
                    theme.tokens.button_primary_active = theme.primary_active.into();
                    theme.button_primary_foreground = theme.primary_foreground;
                }
                self.states = array(&v["rows"])
                    .iter()
                    .map(|f| (strv(&f["id"]), font_action(f)))
                    .collect();
                self.favorites = array(&v["rows"])
                    .iter()
                    .filter(|f| f["favorite"] == true)
                    .map(|f| strv(&f["id"]))
                    .collect();
                self.focus = strv(&v["focus"]);
                self.selected = array(&v["valid"]).iter().map(strv).collect();
                if v["newTag"] != "" {
                    self.target = strv(&v["newTag"]);
                    if v["renamed"] != "" && v["renamed"] == self.tag {
                        self.tag = self.target.clone();
                    }
                }
                if !array(&v["tags"]).contains(&json!(self.target)) {
                    self.target.clear()
                }
                if !array(&v["tags"]).contains(&json!(self.tag)) {
                    self.tag.clear()
                }
                if !array(&v["sources"]).contains(&json!(self.source)) {
                    self.source.clear()
                }
                for image in self
                    .preview
                    .take()
                    .into_iter()
                    .chain(self.tiles.drain(..).flatten())
                {
                    cx.drop_image(image, None)
                }
                self.preview = picture(&v["specimen"]);
                self.tiles = array(
                    &v[if self.panel == "grid" {
                        "chars"
                    } else {
                        "comparisons"
                    }],
                )
                .iter()
                .map(|x| picture(&x["image"]))
                .collect();
                self.note = strv(&v["note"]);
                self.page = v;
            }
        }
        cx.notify()
    }
}
fn main() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        log::write("panic", &info.to_string(), 0);
        previous(info)
    }));
    #[cfg(windows)]
    if let Err(e) = windows::instance() {
        rfd::MessageDialog::new()
            .set_description(e.to_string())
            .show();
        return;
    }
    gpui::application()
        .with_assets(gpui::assets::AllAssets)
        .run(|cx| {
            gpui::init(cx);
            let bounds = Bounds::centered(None, size(px(1370.), px(860.)), cx);
            gpui::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    window_min_size: Some(size(px(1040.), px(680.))),
                    ..Default::default()
                },
                cx,
                |window, cx| cx.new(|cx| Studio::new(window, cx)),
            )
            .detach_and_log_err(cx);
        });
}

fn font_action(f: &Value) -> &'static str {
    if f["active"] == true {
        "deactivate"
    } else if f["managed"] == true {
        "uninstall"
    } else if f["installed"] != true && f["available"] == true {
        "activate"
    } else {
        ""
    }
}
#[cfg(test)]
#[core::prelude::v1::test]
fn font_state_actions() {
    for (row, action) in [
        (json!({"active":true,"installed":true}), "deactivate"),
        (json!({"managed":true}), "uninstall"),
        (json!({"installed":true,"available":true}), ""),
        (json!({"available":true}), "activate"),
        (json!({}), ""),
    ] {
        assert_eq!(font_action(&row), action)
    }
}
