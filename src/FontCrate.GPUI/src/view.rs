use super::*;
#[derive(Clone, Copy)]
struct Colors {
    dark: bool,
    bg: u32,
    pane: u32,
    ink: u32,
    muted: u32,
    edge: u32,
    tint: u32,
    blue: u32,
}
impl Studio {
    fn colors(&self) -> Colors {
        if self.dark {
            Colors {
                dark: self.dark,
                bg: 0x181c25,
                pane: 0x232832,
                ink: 0xeaf0ff,
                muted: 0xa5b0c6,
                edge: 0x353e50,
                tint: 0x273958,
                blue: 0x85b3ff,
            }
        } else {
            Colors {
                dark: self.dark,
                bg: 0xf5f7fb,
                pane: 0xffffff,
                ink: 0x182438,
                muted: 0x67768e,
                edge: 0xe1e6ef,
                tint: 0xe5eeff,
                blue: 0x235edb,
            }
        }
    }
    pub(super) fn action(&mut self, cmd: &str, w: &mut Window, cx: &mut Context<Self>) {
        if self.closing.is_some() {
            return;
        }
        let layer = if self.prompt.is_some() && matches!(cmd, "yes" | "no" | "tray") {
            Some(Layer::Prompt)
        } else if !self.busy
            && self.prompt.is_none()
            && !self.panel.is_empty()
            && matches!(
                cmd,
                "close"
                    | "browse"
                    | "settings"
                    | "license"
                    | "sources"
                    | "tasks"
                    | "compare"
                    | "grid"
            )
        {
            Some(Layer::Panel)
        } else {
            None
        };
        if let Some(layer) = layer.filter(|_| !cx.reduce_motion()) {
            self.closing = Some((layer, std::time::Instant::now()));
            let command = cmd.to_owned();
            cx.notify();
            cx.spawn_in(w, async move |this, cx| {
                cx.background_executor().timer(FADE_OUT).await;
                let _ = cx.update(|w, cx| {
                    this.update(cx, |s, cx| {
                        s.closing = None;
                        s.finish_action(&command, w, cx);
                        cx.notify();
                    })
                });
            })
            .detach();
            return;
        }
        self.finish_action(cmd, w, cx)
    }
    fn finish_action(&mut self, cmd: &str, w: &mut Window, cx: &mut Context<Self>) {
        #[cfg(windows)]
        if cmd == "tray" && self.tray.is_some() {
            if let Err(e) = tray::visible(w, false) {
                self.note = e.to_string()
            }
            self.prompt = None;
            cx.notify();
            return;
        }
        if matches!(cmd, "yes" | "no") {
            if let Some(p) = self.prompt.take() {
                match p.action {
                    Confirmation::Worker(tx) => {
                        let _ = tx.send(cmd == "yes");
                    }
                    Confirmation::Exit if cmd == "yes" => {
                        if self.exit {
                            cx.quit();
                            return;
                        }
                        self.send("shutdown", cx)
                    }
                    Confirmation::Tag(action) if cmd == "yes" => self.send(action, cx),
                    _ => {}
                }
            }
            cx.notify();
            return;
        }
        if self.prompt.is_some() {
            return;
        }
        if cmd == "cancel" {
            db::CANCEL.store(true, Ordering::Relaxed);
            return;
        }
        if self.busy {
            return;
        }
        match cmd {
            "repository" => {
                cx.open_url("https://github.com/hwangzhun/FontCrate");
                return;
            }
            "close" => {
                self.panel.clear();
                self.group = 0;
            }
            "more" | "tags" | "sources" | "tasks" | "settings" | "grid" | "compare" | "license" => {
                self.group = 0;
                self.panel = cmd.into();
                self.target = self.tag.clone();
                for old in self.tiles.drain(..).flatten() {
                    cx.drop_image(old, None)
                }
            }
            "activate-tag" | "deactivate-tag" => {
                let (action, title, key) = if cmd == "deactivate-tag" {
                    ("deactivate-tag", "全部停用", "stopSummary")
                } else {
                    ("activate-tag", "全部临时启用", "tagSummary")
                };
                let summary = strv(&self.page[key]);
                if self.page["summaryTag"] != self.tag || self.tag.is_empty() || summary.is_empty()
                {
                    self.note = "请等待标签加载完成，或选择非空标签".into()
                } else {
                    self.prompt = Some(Prompt {
                        title: title.into(),
                        body: format!(
                            "标签「{}」内符合条件的字体，忽略搜索和其他筛选。\n\n{summary}",
                            self.tag
                        ),
                        action: Confirmation::Tag(action),
                    })
                }
                cx.notify();
                return;
            }
            "cards" | "rows" => {
                self.grid = cmd == "cards";
                self.scroll.scroll_to_item(0, ScrollStrategy::Top);
                cx.notify();
                return;
            }
            "inspect" => {
                self.inspect = !self.inspect;
                cx.notify();
                return;
            }
            "smaller" => self.zoom = (self.zoom - 4).max(12),
            "larger" => self.zoom = (self.zoom + 4).min(120),
            "prev" => self.group = self.group.saturating_sub(1),
            "next" => self.group = (self.group + 1).min(self.pages() - 1),
            "clear" => {
                self.selected.clear();
                cx.notify();
                return;
            }
            "all" => {
                self.selected = array(&self.page["order"]).iter().map(strv).collect();
                cx.notify();
                return;
            }
            "reset" => {
                self.tag.clear();
                self.source.clear();
                self.filter = 0;
                self.reset();
                self.search.update(cx, |s, cx| s.set_value("", w, cx));
            }
            "sample" | "zh" | "latin" | "digits" => {
                let text = match cmd {
                    "zh" => "明月松间照，清泉石上流。",
                    "latin" => "The quick brown fox jumps over the lazy dog.",
                    "digits" => "0123456789 + − × ÷",
                    _ => SAMPLE,
                };
                self.sample.update(cx, |s, cx| s.set_value(text, w, cx));
            }
            "browse" => {
                self.panel.clear();
                self.reset();
            }
            _ => {
                self.send(cmd, cx);
                return;
            }
        }
        self.send("page", cx)
    }
    fn pages(&self) -> usize {
        if self.panel == "grid" {
            (self.page["glyphTotal"].as_u64().unwrap_or(0) as usize).div_ceil(64)
        } else {
            self.selected.len().div_ceil(3)
        }
        .max(1)
    }
    fn button(&self, id: &'static str, label: &'static str, cx: &Context<Self>) -> Button {
        Button::new(id)
            .label(label)
            .on_click(cx.listener(move |s, _, w, cx| s.action(id, w, cx)))
    }
    fn sidebar(&self, cx: &Context<Self>) -> Div {
        let c = self.colors();
        let mut nav = v_flex()
            .w(px(196.))
            .h_full()
            .flex_shrink_0()
            .bg(rgb(c.pane))
            .border_r_1()
            .border_color(rgb(c.edge))
            .p_3()
            .gap_1()
            .child(
                v_flex()
                    .h(px(56.))
                    .px_2()
                    .justify_center()
                    .child(
                        div()
                            .text_xl()
                            .font_weight(FontWeight::BOLD)
                            .child("FontCrate"),
                    )
                    .child(c.hint(env!("CARGO_PKG_VERSION").into())),
            )
            .child(c.caption("字体库"));
        for (i, name) in FILTERS.iter().enumerate() {
            let active = self.filter == i && self.tag.is_empty() && self.source.is_empty();
            nav = nav.child(
                h_flex()
                    .id(("filter", i))
                    .h_9()
                    .px_3()
                    .gap_2()
                    .cursor_pointer()
                    .rounded_md()
                    .hover(|d| d.bg(rgb(c.bg)))
                    .when(active, |d| {
                        d.bg(rgb(c.tint))
                            .text_color(rgb(c.blue))
                            .font_weight(FontWeight::SEMIBOLD)
                    })
                    .child(icon(
                        [
                            "gallery-vertical-end",
                            "star",
                            "battery-charging",
                            "circle-check",
                            "circle-alert",
                            "copy",
                        ][i],
                    ))
                    .child(div().flex_1().child(*name))
                    .child(c.hint(strv(&self.page["counts"][i])))
                    .on_click(cx.listener(move |s, _, w, cx| {
                        s.filter = i;
                        s.tag.clear();
                        s.source.clear();
                        s.reset();
                        s.search.update(cx, |t, cx| t.set_value("", w, cx));
                        s.send("page", cx)
                    })),
            );
        }
        let mut tags = v_flex()
            .id("tag-list")
            .overflow_y_scroll()
            .min_h_0()
            .flex_1()
            .gap_1();
        for (i, t) in array(&self.page["tags"]).iter().enumerate().skip(1) {
            let name = strv(t);
            tags = tags.child(
                h_flex()
                    .id(("tag", i))
                    .h_9()
                    .flex_shrink_0()
                    .gap_3()
                    .px_3()
                    .cursor_pointer()
                    .rounded_md()
                    .hover(|d| d.bg(rgb(c.bg)))
                    .when(name == self.tag, |d| {
                        d.bg(rgb(c.tint)).text_color(rgb(c.blue))
                    })
                    .child(
                        div()
                            .size_2()
                            .rounded_full()
                            .bg(rgb([0x477ae8, 0xf6a84a, 0x26af98, 0x9a80df][i % 4])),
                    )
                    .child(div().truncate().child(name.clone()))
                    .on_click(cx.listener(move |s, _, w, cx| {
                        s.filter = 0;
                        s.source.clear();
                        s.tag = if s.tag == name {
                            String::new()
                        } else {
                            name.clone()
                        };
                        s.reset();
                        s.search.update(cx, |t, cx| t.set_value("", w, cx));
                        s.send("page", cx)
                    })),
            );
        }
        nav = nav
            .child(
                h_flex()
                    .mt_3()
                    .justify_between()
                    .child(c.caption("标签"))
                    .child(self.button("tags", "管理", cx).ghost()),
            )
            .child(tags);
        for (id, label, path) in [
            ("sources", "字体来源", "folder"),
            ("tasks", "任务与结果", "inbox"),
            ("settings", "设置与关于", "settings"),
        ] {
            nav = nav.child(
                h_flex()
                    .id(id)
                    .rounded_md()
                    .px_3()
                    .h_9()
                    .gap_2()
                    .cursor_pointer()
                    .hover(|d| d.bg(rgb(c.bg)))
                    .child(icon(path))
                    .child(label)
                    .on_click(cx.listener(move |s, _, w, cx| s.action(id, w, cx))),
            );
        }
        nav
    }
    fn select(&mut self, i: usize, m: Modifiers, cx: &mut Context<Self>) {
        let rows = array(&self.page["rows"]);
        let Some(f) = rows.get(i) else { return };
        let id = strv(&f["id"]);
        if m.shift && self.anchor < rows.len() {
            self.selected = rows[self.anchor.min(i)..=self.anchor.max(i)]
                .iter()
                .map(|f| strv(&f["id"]))
                .collect();
        } else {
            self.anchor = i;
            if m.control || m.platform {
                if self.selected.contains(&id) {
                    self.selected.retain(|x| x != &id)
                } else {
                    self.selected.push(id.clone())
                }
            } else {
                self.selected = vec![id.clone()]
            }
        }
        self.focus = id;
        if let Some(old) = self.preview.take() {
            cx.drop_image(old, None)
        }
        self.send("page", cx)
    }
    fn cards(
        &self,
        range: std::ops::Range<usize>,
        cols: usize,
        width: i32,
        cx: &Context<Self>,
    ) -> Vec<Div> {
        let c = self.colors();
        let mut jobs = vec![];
        let rows = array(&self.page["rows"]);
        let mut views = vec![];
        let text = self.sample.read(cx).value().to_string();
        let text = if text.is_empty() {
            SAMPLE.to_string()
        } else {
            text
        };
        let paper = if self.dark { 4 } else { 0 };
        for line in range {
            let mut row = h_flex()
                .h(px(if self.grid { 158. } else { 116. }))
                .pb_3()
                .gap_3()
                .w_full();
            for i in line * cols..(line + 1) * cols {
                let Some(f) = rows.get(i) else {
                    row = row.child(div().flex_1());
                    continue;
                };
                let id = strv(&f["id"]);
                let selected = self.selected.contains(&id);
                let size = self.zoom.min(60);
                let key = format!("{id}/{width}/{paper}/{size}/{text}");
                let mut sample = div()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .overflow_hidden()
                    .flex()
                    .items_center();
                if f["available"] != true {
                    sample = sample.child(c.hint("文件不可用".into()))
                } else if let Some(pic) = self.cache.get(&key) {
                    sample = if let Some(pic) = pic {
                        sample.child(img(pic.clone()).size_full().object_fit(ObjectFit::Contain))
                    } else {
                        sample.child(c.hint("无法预览".into()))
                    }
                } else {
                    jobs.push(Job {
                        key,
                        id: id.clone(),
                        text: text.clone(),
                        size,
                        width,
                        paper,
                    });
                    sample = sample.child(div().bg(rgb(c.bg)).w_2_3().h_4().rounded_md())
                }
                row = row.child(
                    v_flex()
                        .id(("face", i))
                        .flex_1()
                        .min_w_0()
                        .h_full()
                        .rounded_lg()
                        .bg(rgb(c.pane))
                        .border_1()
                        .border_color(rgb(if selected { c.blue } else { c.edge }))
                        .hover(|d| d.border_color(rgb(c.blue)))
                        .cursor_pointer()
                        .overflow_hidden()
                        .child(
                            h_flex()
                                .w_full()
                                .px_3()
                                .pt_3()
                                .gap_2()
                                .when(selected, |d| {
                                    d.text_color(rgb(c.blue)).child(icon("circle-check"))
                                })
                                .child(
                                    div()
                                        .flex_1()
                                        .truncate()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .child(strv(&f["name"])),
                                )
                                .when(f["favorite"] == true, |d| d.child(icon("star")))
                                .child(c.hint(strv(&f["format"])))
                                .when(!self.grid, |d| d.child(c.status(strv(&f["status"])))),
                        )
                        .child(sample)
                        .when(self.grid, |d| {
                            d.child(
                                h_flex()
                                    .px_3()
                                    .pb_2()
                                    .gap_2()
                                    .child(
                                        div()
                                            .truncate()
                                            .flex_1()
                                            .text_xs()
                                            .text_color(rgb(c.muted))
                                            .child(strv(&f["subtitle"])),
                                    )
                                    .child(c.status(strv(&f["status"]))),
                            )
                        })
                        .on_mouse_down(
                            MouseButton::Right,
                            cx.listener(move |s, e: &MouseDownEvent, _, cx| {
                                if s.busy || s.prompt.is_some() || !s.panel.is_empty() {
                                    return;
                                }
                                if selected {
                                    s.focus = id.clone();
                                    s.send("page", cx);
                                } else {
                                    s.select(i, Modifiers::default(), cx);
                                }
                                s.tag_menu = None;
                                s.menu = Some(e.position);
                                cx.stop_propagation();
                                cx.notify();
                            }),
                        )
                        .on_click(cx.listener(move |s, e: &ClickEvent, _, cx| {
                            s.select(i, e.modifiers(), cx);
                            if e.click_count() == 2 {
                                s.panel = "compare".into();
                                s.group = 0;
                                s.send("page", cx)
                            }
                        })),
                );
            }
            views.push(row)
        }
        jobs.reverse();
        self.worker.thumbnails(jobs);
        views
    }
}
fn icon(path: &'static str) -> impl IntoElement {
    svg()
        .size_4()
        .path(format!("icons/{path}.svg"))
        .text_color(rgb(0x7485a1))
}
impl Colors {
    fn status(self, label: String) -> Div {
        let (dot, light_text, dark_text) = match label.as_str() {
            "临时启用" => (0x10b981, 0x047857, 0x6ee7b7),
            "已安装" => (0x4387ff, 0x205bc2, 0x93bdff),
            "来源不可用" => (0xf59e0b, 0x995007, 0xfcd34d),
            _ => (0x94a3b8, 0x52647a, 0xb5c1d5),
        };
        h_flex()
            .gap_1p5()
            .flex_shrink_0()
            .text_xs()
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(rgb(if self.dark { dark_text } else { light_text }))
            .child(div().size(px(8.)).rounded_full().bg(rgb(dot)))
            .child(label)
    }
    fn heading(self, path: &'static str, title: impl Into<SharedString>) -> Div {
        h_flex()
            .gap_2()
            .child(
                div()
                    .rounded_md()
                    .bg(rgb(self.tint))
                    .p_2()
                    .child(icon(path)),
            )
            .child(div().font_weight(FontWeight::SEMIBOLD).child(title.into()))
    }
    fn metric(self, label: &'static str, value: String) -> Div {
        self.boxy()
            .flex_1()
            .gap_1()
            .child(self.hint(label.into()))
            .child(
                div()
                    .text_2xl()
                    .text_color(rgb(self.blue))
                    .font_weight(FontWeight::BOLD)
                    .child(value),
            )
    }
    fn hint(self, s: String) -> Div {
        div().text_xs().text_color(rgb(self.muted)).child(s)
    }
    fn caption(self, s: &'static str) -> Div {
        self.hint(s.into())
            .px_3()
            .py_2()
            .font_weight(FontWeight::SEMIBOLD)
    }
    fn boxy(self) -> Div {
        v_flex()
            .rounded_lg()
            .border_1()
            .border_color(rgb(self.edge))
            .bg(rgb(self.bg))
            .p_4()
            .gap_3()
    }
}
impl Studio {
    fn state_actions(&self) -> Vec<(&'static str, String)> {
        let mut actions = Vec::new();
        for (cmd, label) in [
            ("activate", "临时启用"),
            ("deactivate", "停用"),
            ("uninstall", "卸载"),
        ] {
            let n = self
                .selected
                .iter()
                .filter(|id| self.states.get(*id).copied() == Some(cmd))
                .count();
            if n > 0 && (cmd != "uninstall" || actions.is_empty()) {
                actions.push((
                    cmd,
                    if n == self.selected.len() {
                        label.to_owned()
                    } else {
                        format!("{label} ({n})")
                    },
                ));
            }
        }
        actions
    }
    fn state_button(&self, cx: &Context<Self>) -> Div {
        h_flex()
            .gap_2()
            .children(self.state_actions().into_iter().map(|(cmd, text)| {
                self.button(cmd, "", cx).label(text).when_else(
                    cmd == "activate",
                    |b| b.primary(),
                    |b| b.danger(),
                )
            }))
    }
    fn can_install(&self) -> bool {
        self.selected
            .iter()
            .any(|id| matches!(self.states.get(id), Some(&"activate") | Some(&"deactivate")))
    }
    fn font_menu(&self, cx: &Context<Self>) -> Div {
        let c = self.colors();
        let item = |cmd: &'static str, path, label: String| {
            h_flex()
                .id(SharedString::from(format!("font-menu-{cmd}")))
                .w_full()
                .h(px(33.))
                .px_3()
                .gap_3()
                .rounded_md()
                .cursor_pointer()
                .hover(move |d| d.bg(rgb(c.tint)).text_color(rgb(c.blue)))
                .child(icon(path))
                .child(label)
                .on_click(cx.listener(move |s, _, w, cx| {
                    match cmd {
                        "assign" | "detach" => s.tag_menu = Some(cmd),
                        "back" => s.tag_menu = None,
                        _ => {
                            s.menu = None;
                            s.action(cmd, w, cx);
                        }
                    }
                    cx.notify();
                }))
        };
        let line = || div().h_px().my_1().mx_2().bg(rgb(c.edge));
        let name = if self.selected.len() > 1 {
            format!("已选 {} 款字体", self.selected.len())
        } else {
            array(&self.page["rows"])
                .iter()
                .find(|r| r["id"] == self.focus)
                .map(|r| strv(&r["name"]))
                .unwrap_or_default()
        };
        let menu = v_flex()
            .w(px(230.))
            .p_1()
            .bg(rgb(c.pane))
            .rounded_lg()
            .border_1()
            .border_color(rgb(c.edge))
            .shadow_lg()
            .occlude()
            .on_mouse_down_out(cx.listener(|s, _, _, cx| {
                s.menu = None;
                cx.notify()
            }))
            .child(c.hint(name).truncate().px_3().py_2());
        let tags = array(&self.page["tags"]);
        if let Some(cmd) = self.tag_menu {
            let label = if cmd == "assign" {
                "添加到标签"
            } else {
                "从标签移除"
            };
            return menu
                .child(item("back", "chevron-left", label.into()))
                .child(line())
                .child(
                    v_flex()
                        .id("context-tags")
                        .max_h(px(240.))
                        .overflow_y_scroll()
                        .children(tags.iter().enumerate().skip(1).map(|(i, t)| {
                            let tag = strv(t);
                            h_flex()
                                .id(("context-tag", i))
                                .px_3()
                                .gap_3()
                                .rounded_md()
                                .h(px(33.))
                                .flex_shrink_0()
                                .cursor_pointer()
                                .hover(move |d| d.bg(rgb(c.tint)).text_color(rgb(c.blue)))
                                .child(icon("tag"))
                                .child(div().truncate().flex_1().child(tag.clone()))
                                .on_click(cx.listener(move |s, _, w, cx| {
                                    s.menu = None;
                                    s.target = tag.clone();
                                    s.action(cmd, w, cx);
                                }))
                        })),
                );
        }
        menu.children(self.state_actions().into_iter().map(|(cmd, label)| {
            item(
                cmd,
                match cmd {
                    "activate" => "power",
                    "deactivate" => "circle-stop",
                    _ => "trash-2",
                },
                label,
            )
        }))
        .when(self.can_install(), |d| {
            d.child(item("install", "download", "安装到当前用户".into()))
        })
        .child(line())
        .child(item("export", "folder-output", "导出原文件".into()))
        .child(item("zip", "file-archive", "导出 ZIP".into()))
        .child(item("locate", "folder-open", "定位文件".into()))
        .child(line())
        .when(tags.len() > 1, |d| {
            d.child(
                item("assign", "list-plus", "添加到标签".into())
                    .child(div().flex_1())
                    .child(icon("chevron-right")),
            )
            .child(
                item("detach", "list-minus", "从标签移除".into())
                    .child(div().flex_1())
                    .child(icon("chevron-right")),
            )
        })
        .child(item("more", "tags", "新建与管理标签…".into()))
    }
    fn controls(&self, cx: &Context<Self>) -> Div {
        h_flex()
            .gap_2()
            .child(self.button("smaller", "−", cx))
            .child(format!("{} px", self.zoom))
            .child(self.button("larger", "＋", cx))
    }
    fn inspector(&self, cx: &Context<Self>) -> Div {
        let c = self.colors();
        let current = array(&self.page["rows"])
            .iter()
            .find(|f| f["id"] == self.focus);
        let mut side = v_flex()
            .h_full()
            .w(px(322.))
            .bg(rgb(c.pane))
            .border_l_1()
            .border_color(rgb(c.edge))
            .p_4()
            .gap_4()
            .flex_shrink_0()
            .child(
                h_flex()
                    .justify_between()
                    .child(div().font_weight(FontWeight::SEMIBOLD).child("样张预览"))
                    .child(self.button("grid", "字符网格", cx).ghost()),
            );
        if let Some(f) = current {
            side = side
                .child(
                    div()
                        .text_lg()
                        .font_weight(FontWeight::BOLD)
                        .truncate()
                        .child(strv(&f["name"])),
                )
                .child(
                    div()
                        .id("sample-scroll")
                        .overflow_y_scroll()
                        .max_h(px(300.))
                        .rounded_lg()
                        .bg(rgb(
                            [0xffffff, 0xf8f1df, 0xe4e8ed, 0x191b21][self.paper as usize]
                        ))
                        .border_1()
                        .border_color(rgb(c.edge))
                        .when_some(self.preview.clone(), |d, p| {
                            d.child(enter(
                                img(p.clone())
                                    .w_full()
                                    .h(px(((u32::from(p.size(0).height) as f32) * 0.91).max(84.)))
                                    .object_fit(ObjectFit::Contain),
                                SharedString::from(format!("sample-{}", self.focus)),
                                140,
                                4.,
                            ))
                        }),
                )
                .child(
                    h_flex().gap_2().child(c.hint("底色".into())).children(
                        [0xffffff, 0xf8f1df, 0xe4e8ed, 0x191b21]
                            .into_iter()
                            .enumerate()
                            .map(|(i, col)| {
                                div()
                                    .id(("paper", i))
                                    .size_6()
                                    .cursor_pointer()
                                    .rounded_full()
                                    .bg(rgb(col))
                                    .border_2()
                                    .border_color(rgb(if self.paper == i as i32 {
                                        c.blue
                                    } else {
                                        c.edge
                                    }))
                                    .on_click(cx.listener(move |s, _, _, cx| {
                                        s.paper = i as i32;
                                        s.send("page", cx)
                                    }))
                            }),
                    ),
                )
                .child(
                    h_flex()
                        .justify_between()
                        .child("字体信息")
                        .child(self.button("locate", "定位文件", cx).ghost()),
                )
                .child(
                    div()
                        .id("info")
                        .overflow_y_scroll()
                        .flex_1()
                        .min_h_0()
                        .child(self.metadata(f)),
                );
        } else {
            side = side.child(c.hint("选择字体查看样张和详细信息".into()))
        }
        side
    }
    fn metadata(&self, f: &Value) -> Div {
        let c = self.colors();
        let info = strv(&self.page["detailInfo"]);
        let lines: Vec<_> = info.lines().collect();
        let mut details = c.boxy().gap_2().p_3().child(
            h_flex()
                .gap_2()
                .child(c.hint("状态".into()).w(px(58.)))
                .child(c.status(strv(&f["status"]))),
        );
        for (label, value) in [
            ("字族", strv(&f["family"])),
            ("样式", strv(&f["style"])),
            ("格式", strv(&f["format"])),
            ("字重", strv(&f["weight"])),
            ("版本", strv(&f["version"])),
            ("PS 名称", strv(&f["ps"])),
        ] {
            if !value.is_empty() {
                details = details.child(
                    h_flex()
                        .items_start()
                        .gap_2()
                        .child(c.hint(label.into()).w(px(58.)))
                        .child(div().flex_1().min_w_0().text_sm().child(value)),
                )
            }
        }
        let mut out = v_flex().gap_3().child(details);
        for line in lines
            .iter()
            .skip(5)
            .filter(|l| !matches!(**l, "临时启用" | "已安装") && !l.is_empty())
        {
            if let Some(tags) = line.strip_prefix("标签  ") {
                out = out.child(h_flex().flex_wrap().gap_1().children(tags.split(" · ").map(
                    |tag| {
                        div()
                            .rounded_md()
                            .px_2()
                            .py_1()
                            .bg(rgb(c.tint))
                            .text_color(rgb(c.blue))
                            .text_xs()
                            .child(tag.to_owned())
                    },
                )))
            } else {
                out = out.child(
                    v_flex()
                        .gap_1()
                        .child(c.heading("folder", "文件位置"))
                        .child(c.hint(line.to_string())),
                )
            }
        }
        out
    }
    fn panel_view(&self, height: f32, cx: &Context<Self>) -> Div {
        let c = self.colors();
        let b = |id, label| self.button(id, label, cx);
        let mut body = v_flex().gap_4().w_full();
        let title = match self.panel.as_str() {
            "settings" => {
                body = body
                    .child(
                        h_flex()
                            .gap_4()
                            .p_4()
                            .rounded_lg()
                            .bg(rgb(c.tint))
                            .when_some(self.app_icon.clone(), |d, icon| {
                                d.child(img(icon).size(px(60.)))
                            })
                            .child(
                                v_flex()
                                    .flex_1()
                                    .gap_1()
                                    .child(
                                        div()
                                            .text_2xl()
                                            .font_weight(FontWeight::BOLD)
                                            .child("FontCrate"),
                                    )
                                    .child(c.hint(format!(
                                        "{}   ·   GPUI Kit   ·   GPL-3.0",
                                        env!("CARGO_PKG_VERSION")
                                    ))),
                            )
                            .child(b("repository", "项目主页")),
                    )
                    .child(
                        c.boxy().child(c.heading("palette", "界面外观")).child(
                            h_flex().gap_3().children(
                                [
                                    ("System", "跟随系统", c.bg, c.ink),
                                    ("Light", "浅色", 0xffffff, 0x182438),
                                    ("Dark", "深色", 0x1b2231, 0xeaf0ff),
                                ]
                                .map(|(id, label, bg, fg)| {
                                    let chosen = self.page["theme"] == id;
                                    v_flex()
                                        .id(id)
                                        .cursor_pointer()
                                        .flex_1()
                                        .p_2()
                                        .rounded_lg()
                                        .border_2()
                                        .border_color(rgb(if chosen { c.blue } else { c.edge }))
                                        .gap_2()
                                        .hover(|d| d.border_color(rgb(c.blue)))
                                        .child(
                                            h_flex()
                                                .bg(rgb(bg))
                                                .rounded_md()
                                                .p_3()
                                                .gap_3()
                                                .child(
                                                    div()
                                                        .w_2()
                                                        .h_9()
                                                        .rounded_md()
                                                        .bg(rgb(0x4578ee)),
                                                )
                                                .child(
                                                    div()
                                                        .text_2xl()
                                                        .text_color(rgb(fg))
                                                        .child("Aa 字"),
                                                ),
                                        )
                                        .child(
                                            h_flex()
                                                .justify_between()
                                                .child(label)
                                                .when(chosen, |d| d.child(icon("circle-check"))),
                                        )
                                        .on_click(
                                            cx.listener(move |s, _, w, cx| s.action(id, w, cx)),
                                        )
                                }),
                            ),
                        ),
                    )
                    .child(
                        c.boxy()
                            .child(c.heading("hard-drive", "字体库数据"))
                            .child(
                                c.hint(
                                    library::data_dir()
                                        .unwrap_or_default()
                                        .display()
                                        .to_string(),
                                ),
                            )
                            .child(
                                h_flex()
                                    .gap_2()
                                    .child(b("sources", "管理来源"))
                                    .child(b("tasks", "查看任务")),
                            ),
                    )
                    .child(
                        h_flex()
                            .gap_2()
                            .child(c.hint("Hwangzhun   ·   FontCrate".into()).flex_1())
                            .child(b("license", "许可信息")),
                    );
                "设置与关于"
            }
            "license" => {
                body = body.child(
                    c.boxy().child(
                        h_flex()
                            .gap_3()
                            .when_some(self.app_icon.clone(), |d, p| d.child(img(p).size(px(44.))))
                            .child(
                                v_flex()
                                    .flex_1()
                                    .gap_1()
                                    .child(
                                        div()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .child("hwangzhun / FontCrate"),
                                    )
                                    .child(c.hint("GNU GPL v3  ·  GPL-3.0-only".into())),
                            )
                            .child(b("repository", "打开主仓库").primary()),
                    ),
                );
                "许可信息"
            }
            "tasks" => {
                let logs = strv(&self.page["details"]);
                let errors = strv(&self.page["errors"]);
                body = body
                    .child(
                        h_flex()
                            .gap_3()
                            .child(c.metric("字体总数", strv(&self.page["counts"][0])))
                            .child(c.metric("临时启用", strv(&self.page["counts"][2])))
                            .child(c.metric(
                                "扫描错误",
                                self.page["errorCount"].as_u64().unwrap_or(0).to_string(),
                            )),
                    )
                    .child(
                        c.boxy()
                            .child(
                                h_flex()
                                    .justify_between()
                                    .child(c.heading("circle-check", "字体状态"))
                                    .child(b("recover", "核对与恢复")),
                            )
                            .child(c.hint("核对安装与临时启用记录，尝试恢复未完成的操作。".into())),
                    );
                for (path, name, cmd, label, items, empty) in [
                    (
                        "inbox",
                        "本次运行",
                        "report",
                        "导出任务记录",
                        logs,
                        "暂无任务，扫描或操作字体后会在这里显示结果。",
                    ),
                    (
                        "circle-alert",
                        "扫描错误",
                        "errors",
                        "导出扫描错误",
                        errors,
                        "未发现扫描错误。",
                    ),
                ] {
                    let mut section = c.boxy().child(
                        h_flex()
                            .justify_between()
                            .child(c.heading(path, name))
                            .child(b(cmd, label)),
                    );
                    if items.is_empty() {
                        section = section.child(c.hint(empty.into()).py_2())
                    } else {
                        let mut list = v_flex()
                            .id(cmd.to_string())
                            .max_h(px(185.))
                            .overflow_y_scroll();
                        for entry in items
                            .split(if cmd == "report" { "\n\n" } else { "\n" })
                            .filter(|v| !v.is_empty())
                        {
                            list = list.child(
                                div()
                                    .flex_shrink_0()
                                    .border_t_1()
                                    .border_color(rgb(c.edge))
                                    .py_2()
                                    .text_sm()
                                    .child(entry.to_owned()),
                            );
                        }
                        section = section.child(list)
                    }
                    body = body.child(section);
                }
                "任务与结果"
            }
            "sources" => {
                body = body.child(
                    h_flex()
                        .gap_2()
                        .child(b("add", "添加目录").primary())
                        .child(b("all-scan", "全部扫描"))
                        .child(b("verify", "完整校验")),
                );
                for (i, path) in array(&self.page["sources"]).iter().enumerate() {
                    let name = if i == 0 { String::new() } else { strv(path) };
                    body = body.child(
                        c.boxy()
                            .id(("dir", i))
                            .cursor_pointer()
                            .when(name == self.source, |d| d.border_color(rgb(c.blue)))
                            .child(strv(path))
                            .on_click(cx.listener(move |s, _, _, cx| {
                                s.source = name.clone();
                                s.filter = 0;
                                s.tag.clear();
                                s.reset();
                                s.send("page", cx)
                            })),
                    );
                }
                body = body.child(h_flex().gap_2().child(b("browse", "查看字体")).when(
                    !self.source.is_empty(),
                    |d| {
                        d.child(b("scan", "扫描当前"))
                            .child(b("open-dir", "打开目录"))
                            .child(b("remove-source", "移除来源"))
                    },
                ));
                "字体来源"
            }
            "more" | "tags" => {
                if self.panel == "more" {
                    body = body
                        .child(
                            c.boxy()
                                .child(format!("字体状态   ·   已选 {} 款", self.selected.len()))
                                .child(
                                    h_flex()
                                        .gap_2()
                                        .child(self.state_button(cx))
                                        .when(self.can_install(), |d| {
                                            d.child(b("install", "安装到当前用户"))
                                        }),
                                )
                                .child(c.hint("仅卸载由 FontCrate 安装的字体。".into())),
                        )
                        .child(
                            c.boxy().child("字体文件").child(
                                h_flex()
                                    .gap_2()
                                    .child(b("export", "导出原文件"))
                                    .child(b("zip", "导出 ZIP"))
                                    .child(b("locate", "定位文件")),
                            ),
                        );
                }
                body =
                    body.child(
                        c.boxy()
                            .child("标签与关联")
                            .child(
                                h_flex()
                                    .gap_2()
                                    .child(div().flex_1().child(Input::new(&self.edit)))
                                    .child(b("new-tag", "新建"))
                                    .child(b("new-assign", "新建并关联")),
                            )
                            .child(h_flex().flex_wrap().gap_2().children(
                                array(&self.page["tags"]).iter().enumerate().skip(1).map(
                                    |(i, t)| {
                                        let name = strv(t);
                                        Button::new(("pick", i))
                                            .small()
                                            .label(name.clone())
                                            .when(name == self.target, |d| d.primary())
                                            .on_click(cx.listener(move |s, _, _, cx| {
                                                s.target = name.clone();
                                                cx.notify()
                                            }))
                                    },
                                ),
                            ))
                            .when(!self.target.is_empty(), |d| {
                                d.child(
                                    h_flex()
                                        .gap_2()
                                        .flex_wrap()
                                        .child(b("assign", "添加所选"))
                                        .child(b("detach", "移除所选"))
                                        .child(b("rename", "改名"))
                                        .child(b("delete-tag", "删除标签"))
                                        .child(b("tag-zip", "导出标签 ZIP")),
                                )
                            }),
                    );
                if self.panel == "more" {
                    "管理所选字体"
                } else {
                    "管理标签"
                }
            }
            "grid" | "compare" => {
                let grid = self.panel == "grid";
                let cell_height = ((height * 0.91 - 298.) / 8.).floor().clamp(40., 95.);
                if grid {
                    let name = array(&self.page["rows"])
                        .iter()
                        .find(|f| f["id"] == self.focus)
                        .map(|f| strv(&f["name"]))
                        .unwrap_or_default();
                    let total = self.page["glyphTotal"].as_u64().unwrap_or(0);
                    body = body.child(
                        h_flex()
                            .bg(rgb(c.tint))
                            .rounded_lg()
                            .px_4()
                            .py_3()
                            .gap_3()
                            .child(c.heading("case-sensitive", name))
                            .child(div().flex_1())
                            .child(c.hint(format!("共 {total} 个字符   ·   点击字符放入样张"))),
                    )
                }
                body = body.child(
                    h_flex()
                        .gap_3()
                        .when(grid, |d| d.child(c.hint("Unicode 码位".into()).flex_1()))
                        .when(!grid, |d| {
                            d.child(div().flex_1().child(Input::new(&self.sample)))
                                .child(self.controls(cx))
                        })
                        .child(b("prev", "上一组"))
                        .child(format!("{} / {}", self.group + 1, self.pages()))
                        .child(b("next", "下一组")),
                );
                let data = array(&self.page[if grid { "chars" } else { "comparisons" }]);
                let mut table = if grid {
                    h_flex().flex_wrap()
                } else {
                    div().flex().gap_3()
                };
                for (i, pic) in self.tiles.iter().enumerate() {
                    let mut card = c
                        .boxy()
                        .p_2()
                        .gap_1()
                        .min_w_0()
                        .child(c.hint(strv(&data[i]["label"])));
                    card = if grid {
                        card.h(px(cell_height))
                            .items_center()
                            .when(cell_height < 58., |d| d.flex_row())
                            .justify_center()
                            .gap_1()
                            .p_1()
                            .bg(rgb(if self.dark { 0x232832 } else { 0xffffff }))
                    } else {
                        card.flex_1()
                    };
                    if let Some(pic) = pic {
                        card =
                            card.child(img(pic.clone()).object_fit(ObjectFit::Contain).w_full().h(
                                px(if grid {
                                    if cell_height < 58. {
                                        cell_height - 10.
                                    } else {
                                        cell_height - 30.
                                    }
                                } else {
                                    (u32::from(pic.size(0).height) as f32).max(200.)
                                }),
                            ))
                    }
                    if grid {
                        let glyph = strv(&data[i]["text"]);
                        table = table.child(
                            div().w(relative(0.125)).px_1().py(px(2.)).child(
                                card.id(("glyph", i))
                                    .cursor_pointer()
                                    .hover(|d| d.border_color(rgb(c.blue)).bg(rgb(c.tint)))
                                    .on_click(cx.listener(move |s, _, w, cx| {
                                        s.sample
                                            .update(cx, |t, cx| t.set_value(glyph.clone(), w, cx));
                                        s.action("close", w, cx)
                                    })),
                            ),
                        )
                    } else {
                        table = table.child(card);
                    }
                }
                if !grid {
                    body = body.child(
                        h_flex()
                            .gap_2()
                            .child(b("zh", "中文"))
                            .child(b("latin", "英文"))
                            .child(b("digits", "数字"))
                            .child(b("sample", "重置")),
                    )
                }
                body = body.child(table);
                if grid { "字符网格" } else { "字体样张" }
            }
            _ => "FontCrate",
        };
        v_flex()
            .bg(rgb(c.pane))
            .rounded_xl()
            .shadow_xl()
            .when_else(
                matches!(self.panel.as_str(), "compare" | "grid"),
                |d| d.w(relative(0.92)),
                |d| d.w(px(if self.panel == "license" { 490. } else { 710. })),
            )
            .max_h(relative(0.91))
            .p_6()
            .gap_4()
            .child(
                h_flex()
                    .justify_between()
                    .child(div().text_xl().font_weight(FontWeight::BOLD).child(title))
                    .child(if self.panel == "license" {
                        b("settings", "返回设置")
                    } else {
                        b("close", "返回字体库")
                    }),
            )
            .child(
                div()
                    .id("modal-scroll")
                    .min_h_0()
                    .overflow_y_scroll()
                    .child(body),
            )
            .when(self.panel != "license" && !self.note.is_empty(), |d| {
                d.child(c.hint(self.note.clone()))
            })
    }
}
fn enter<E: IntoElement + Styled + 'static>(
    view: E,
    id: impl Into<ElementId>,
    ms: u64,
    offset: f32,
) -> impl IntoElement {
    view.with_animation(
        id,
        Animation::new(Duration::from_millis(ms)),
        move |d, t| {
            let remaining = (1. - t).powi(3);
            d.opacity(1. - remaining).top(px(offset * remaining))
        },
    )
}
impl Render for Studio {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = self.colors();
        let b = |id, label| self.button(id, label, cx);
        let toggle = |cmd: &'static str, path: &'static str, label: &'static str, active: bool| {
            Button::new(cmd)
                .icon(gpui::component::Icon::default().path(path))
                .tooltip(label)
                .when(active, |d| d.primary())
                .on_click(cx.listener(move |s, _, w, cx| s.action(cmd, w, cx)))
        };
        let screen = f32::from(w.viewport_size().width);
        let show = self.inspect && screen >= 1140.;
        let available = screen - 236. - if show { 322. } else { 0. };
        let cols = if self.grid {
            (available / 260.).floor().max(1.) as usize
        } else {
            1
        };
        let width = (available / cols as f32 - 14.) as i32;
        let count = array(&self.page["rows"]).len();
        let title = if !self.tag.is_empty() {
            self.tag.clone()
        } else if !self.source.is_empty() {
            self.source.clone()
        } else {
            FILTERS[self.filter].into()
        };
        let mut center = v_flex()
            .flex_1()
            .min_w_0()
            .h_full()
            .gap_3()
            .px_5()
            .py_4()
            .child(
                h_flex()
                    .gap_2()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(Input::new(&self.search).cleanable(true)),
                    )
                    .child(b("refresh", "刷新"))
                    .child(b("import", "导入字体"))
                    .child(b("add", "＋ 添加目录").primary()),
            )
            .child(
                h_flex()
                    .gap_3()
                    .mt_2()
                    .child(
                        div()
                            .min_w_0()
                            .truncate()
                            .text_2xl()
                            .font_weight(FontWeight::BOLD)
                            .child(title),
                    )
                    .child(c.hint(format!("{count} 款")))
                    .child(div().flex_1())
                    .when(
                        !self.tag.is_empty() && self.page["summaryTag"] == self.tag,
                        |d| {
                            d.when(
                                self.page["tagSummary"]
                                    .as_str()
                                    .is_some_and(|s| !s.is_empty()),
                                |d| d.child(b("activate-tag", "全部临时启用").primary()),
                            )
                            .when(
                                self.page["stopSummary"]
                                    .as_str()
                                    .is_some_and(|s| !s.is_empty()),
                                |d| d.child(b("deactivate-tag", "全部停用").outline()),
                            )
                        },
                    )
                    .child(
                        h_flex()
                            .gap_1()
                            .child(toggle("cards", "icons/grid-2x2.svg", "卡片视图", self.grid))
                            .child(toggle("rows", "icons/list.svg", "列表视图", !self.grid)),
                    )
                    .when(screen >= 1140., |d| {
                        d.child(b("inspect", if show { "收起预览" } else { "展开预览" }))
                    }),
            )
            .child(
                h_flex()
                    .gap_2()
                    .child(div().flex_1().min_w_0().child(Input::new(&self.sample)))
                    .child(b("sample", "重置").ghost())
                    .child(self.controls(cx)),
            );
        if count == 0 {
            center = center.child(
                v_flex()
                    .flex_1()
                    .items_center()
                    .justify_center()
                    .gap_3()
                    .child(div().text_3xl().text_color(rgb(c.blue)).child("Aa"))
                    .child(if self.busy {
                        "正在加载字体库…"
                    } else if self.page["counts"][0] == "0" {
                        "添加一个字体目录开始浏览"
                    } else {
                        "没有匹配的字体"
                    })
                    .child(b("reset", "清除筛选")),
            )
        } else {
            center = center.child(enter(
                uniform_list(
                    "fonts",
                    count.div_ceil(cols),
                    cx.processor(move |s, range, _, cx| s.cards(range, cols, width, cx)),
                )
                .track_scroll(&self.scroll)
                .flex_1()
                .w_full()
                .min_h_0(),
                SharedString::from(format!(
                    "catalog-{}-{}-{}-{}",
                    self.grid, self.filter, self.tag, self.source
                )),
                155,
                5.,
            ));
        }
        let selected = self.selected.len();
        let favorite = selected > 0 && self.selected.iter().all(|id| self.favorites.contains(id));
        center = center
            .child(
                h_flex()
                    .gap_2()
                    .border_t_1()
                    .border_color(rgb(c.edge))
                    .pt_3()
                    .child(
                        h_flex()
                            .gap_1()
                            .rounded_lg()
                            .bg(rgb(c.tint))
                            .p_1()
                            .when(count > selected, |d| d.child(b("all", "全选").primary()))
                            .when(selected > 0, |d| d.child(b("clear", "取消选择").outline()))
                            .child(
                                div()
                                    .px_1()
                                    .text_color(rgb(c.blue))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(format!("{selected} / {count}")),
                            ),
                    )
                    .child(div().flex_1())
                    .child(b(
                        "compare",
                        if selected > 1 {
                            "并排比较"
                        } else {
                            "放大预览"
                        },
                    ))
                    .when(selected > 0, |d| {
                        d.child(b("favorite", if favorite { "取消收藏" } else { "收藏" }))
                            .child(self.state_button(cx))
                            .child(b("more", "更多"))
                    }),
            )
            .child(div().truncate().text_xs().text_color(rgb(c.muted)).child(
                if self.note.is_empty() {
                    "Ctrl + K 搜索    ·    Ctrl 多选    ·    Shift 连选    ·    双击放大".into()
                } else {
                    self.note.clone()
                },
            ));
        let mut root = h_flex()
            .relative()
            .size_full()
            .text_sm()
            .bg(rgb(c.bg))
            .text_color(rgb(c.ink))
            .child(self.sidebar(cx))
            .child(center)
            .when(show, |d| {
                d.child(enter(self.inspector(cx), "inspector-in", 180, 6.))
            });
        if let Some(pos) = self.menu {
            root = root.child(
                anchored()
                    .position(pos)
                    .snap_to_window_with_margin(px(8.))
                    .child(enter(
                        self.font_menu(cx),
                        self.tag_menu.unwrap_or("font-popup"),
                        120,
                        4.,
                    )),
            );
        }
        let overlay = |layer: Layer| {
            div()
                .absolute()
                .inset_0()
                .occlude()
                .flex()
                .justify_center()
                .items_center()
                .bg(rgba(0x0a173658))
                .when_some(
                    self.closing.filter(|(target, _)| *target == layer),
                    |d, (_, start)| {
                        let t = (start.elapsed().as_secs_f32() / FADE_OUT.as_secs_f32()).min(1.);
                        if t < 1. {
                            w.request_animation_frame();
                        }
                        d.opacity(1. - t * t)
                    },
                )
        };
        if !self.panel.is_empty() {
            root = root.child(overlay(Layer::Panel).child(enter(
                self.panel_view(f32::from(w.viewport_size().height), cx),
                SharedString::from(format!("panel-{}", self.panel)),
                170,
                12.,
            )))
        }
        if let Some(p) = &self.prompt {
            #[cfg(windows)]
            let can_hide = self.tray.is_some() && matches!(p.action, Confirmation::Exit);
            #[cfg(not(windows))]
            let can_hide = false;
            root = root.child(
                overlay(Layer::Prompt).child(enter(
                    v_flex()
                        .w(px(500.))
                        .max_h(relative(0.8))
                        .bg(rgb(c.pane))
                        .rounded_xl()
                        .shadow_xl()
                        .p_6()
                        .gap_4()
                        .child(
                            div()
                                .text_xl()
                                .font_weight(FontWeight::BOLD)
                                .child(p.title.clone()),
                        )
                        .child(
                            div()
                                .id("prompt-body")
                                .min_h_0()
                                .overflow_y_scroll()
                                .child(p.body.clone()),
                        )
                        .child(
                            h_flex()
                                .justify_end()
                                .gap_2()
                                .child(b("no", "取消"))
                                .when(can_hide, |d| d.child(b("tray", "隐藏到托盘")))
                                .child(
                                    b(
                                        "yes",
                                        if matches!(p.action, Confirmation::Exit) {
                                            "退出并停用"
                                        } else {
                                            "确认"
                                        },
                                    )
                                    .primary(),
                                ),
                        ),
                    "confirm-in",
                    150,
                    8.,
                )),
            );
        } else if self.busy {
            root = root.child(
                overlay(Layer::Progress).child(enter(
                    c.boxy()
                        .w(px(460.))
                        .p_6()
                        .gap_4()
                        .shadow_lg()
                        .child(
                            h_flex()
                                .justify_between()
                                .child(
                                    div()
                                        .text_lg()
                                        .font_weight(FontWeight::BOLD)
                                        .child(self.operation.clone()),
                                )
                                .when_some(self.meter, |d, (n, _)| d.child(n.to_string())),
                        )
                        .child(
                            gpui::component::progress::Progress::new("job-progress")
                                .color(rgb(c.blue))
                                .loading(self.meter.is_none())
                                .value(self.meter.map_or(0., |(n, total)| {
                                    100. * n as f32 / total.max(1) as f32
                                })),
                        )
                        .child(c.hint(self.note.clone()))
                        .child(b("cancel", "取消剩余任务")),
                    "task-in",
                    135,
                    6.,
                )),
            )
        }
        root.when(self.closing.is_some(), |d| {
            d.child(div().absolute().inset_0().occlude())
        })
    }
}
