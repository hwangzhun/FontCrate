slint::slint! {
import { Palette as WidgetPalette, TextEdit, LineEdit, Slider, ComboBox, ScrollView } from "std-widgets.slint";
export struct Choice {idx:int,title:string,caption:string}
export struct Tile { label:string,text:string,picture:image }
export global Palette {
    in-out property<bool> dark;
    changed dark => {WidgetPalette.color-scheme = self.dark ? ColorScheme.dark : ColorScheme.light;}
    out property<color> panel:dark ? #232832 : #ffffff;
    out property<color> ink:dark ? #eef2ff : #1c2535;
    out property<color> edge:dark ? #394251 : #dce2eb;
    out property<color> accent:dark ? #88baff : #135fea;
    out property<color> muted:dark ? #b6c3d9 : #61718a;
}
export struct Face { id:string, name:string, subtitle:string, info:string, status:string, format:string, favorite:bool, selected:bool, sample:image, available:bool }
component Label inherits Text {
    font-size:14px; color:Palette.ink; vertical-alignment:center; overflow:elide;
}
component Icon inherits Image {
    in property<color> ink:Palette.ink;
    colorize:root.ink;image-fit:contain;
}
component SelectionMark inherits Rectangle {
    width:16px;height:16px;border-radius:4px;background:#1765f5;
    Icon {width:14px;height:14px;source:@image-url("../assets/icons/check.svg");ink:white;}
}
// Paint hints at window level so a narrow sidebar or ScrollView cannot clip them.
global Hint {
    in-out property<string> text;
    in-out property<length> left;
    in-out property<length> top;
    in-out property<length> w;
    in-out property<length> h;
    in-out property<bool> side;
    in-out property<int> owner;
    public function clear() { self.owner += 1; self.text=""; }
}
component HintArea inherits TouchArea {
    in property<string> tip;
    in property<bool> side;
    private property<int> ticket:-1;
    mouse-cursor:pointer;
    function dismiss() {
        delay.running=false;
        if self.ticket==Hint.owner {Hint.clear();}
    }
    changed has-hover => {
        self.dismiss();
        if self.has-hover && self.tip!="" && !self.pressed {
            Hint.clear();
            self.ticket=Hint.owner;
            delay.running=true;
        }
    }
    changed tip=>{self.dismiss();}
    changed pressed=>{if self.pressed { self.dismiss(); }}
    delay:=Timer {
        interval:360ms;running:false;
        triggered=>{
            self.running=false;
            if root.has-hover && !root.pressed && root.ticket==Hint.owner {
                Hint.left=root.absolute-position.x;
                Hint.top=root.absolute-position.y;
                Hint.w=root.width;
                Hint.h=root.height;
                Hint.side=root.side;
                Hint.text=root.tip;
            }
        }
    }
}
component HintBubble inherits Rectangle {
    visible:Hint.text!="";
    width:min(352px,caption.preferred-width + 22px);height:32px;
    background:Palette.dark ? #e5edfc : #202c40;
    border-radius:7px;
    drop-shadow-color:#00000030;drop-shadow-blur:9px;drop-shadow-offset-y:3px;
    caption:=Label {x:11px;width:parent.width - 22px;text:Hint.text;font-size:13px;
        color:Palette.dark ? #152136 : #fff;horizontal-alignment:center;}
}
component Action inherits Rectangle {
    in property<string> title;
    in property<image> icon;
    in property<string> description:root.title;
    in property<bool> active;
    in property<bool> filled;
    private property<color> ink:root.filled ? white : root.active ? Palette.accent : Palette.ink;
    private property<length> icon-size:root.icon.width>0 ? (root.title=="" ? 18px : 16px) : 0px;
    private property<length> leading:root.icon-size>0px && root.title!="" ? root.icon-size + 6px : 0px;
    accessible-role:button; accessible-label:root.description;
    accessible-action-default=>{root.run();}
    callback run;
    min-width:34px;min-height:34px;horizontal-stretch:0;
    preferred-width:root.title=="" ? 34px : caption.preferred-width + root.leading + 24px;
    border-radius:6px; border-width:1px;
    border-color:root.filled ? #1765f5 : root.active ? (Palette.dark ? #466a9e : #accbff) : Palette.edge;
    background:root.filled ? (hit.has-hover ? #104fce : #1765f5) : hit.has-hover || root.active ? (Palette.dark ? #283854 : #e7efff) : Palette.panel;
    Icon {
        source:root.icon;ink:root.ink;width:root.icon-size;height:self.width;
        x:root.title=="" ? (root.width - self.width)/2 : max(6px,(root.width - root.leading - caption.preferred-width)/2);
    }
    caption:=Label {x:root.leading;width:parent.width - root.leading;text:root.title;horizontal-alignment:center;color:root.ink;}
    hit:=HintArea {tip:root.title=="" ? root.description : "";clicked=>{root.run();}}
}
component Nav inherits Rectangle {
    in property<string> title;
    in property<image> icon;
    in property<string> count;
    in property<color> dot:transparent;
    in property<bool> active;
    in property<bool> add;
    private property<bool> compact:root.width<=70px;
    private property<color> ink:root.active ? Palette.accent : Palette.ink;
    accessible-role:button;accessible-label:root.title;
    accessible-action-default=>{root.run();}
    callback run;
    height:42px; border-radius:7px; background:root.active ? (Palette.dark ? #224171 : #dce9ff) : click.has-hover ? (Palette.dark ? #303949 : #e7ecf6) : transparent;
    Icon {x:root.compact ? (parent.width - self.width)/2 : 14px;width:20px;height:20px;source:root.icon;ink:root.ink;}
    Rectangle {x:root.compact ? (parent.width - self.width)/2 : 19px;width:10px;height:10px;border-radius:5px;background:root.dot;}
    Label {visible:!root.compact;x:46px;width:max(0px,parent.width - 60px - (root.add ? 20px : amount.preferred-width));text:root.title;color:root.ink;font-weight:root.active ? 700 : 400;}
    amount:=Label {visible:!root.compact;x:parent.width - self.width - 10px;width:self.preferred-width;text:root.count;color:root.active ? Palette.accent : Palette.muted;font-size:13px;}
    Icon {visible:root.add && !root.compact;x:parent.width - 28px;width:18px;height:18px;source:@image-url("../assets/icons/plus.svg");}
    click:=HintArea {side:true;tip:root.compact ? (root.add ? "标签管理" : root.title) : "";clicked=>{root.run();}}
}
component Rule inherits Rectangle {height:1px;background:Palette.edge;}
component SettingsGroup inherits Rectangle {
    background:Palette.dark ? #1c222c : #f7f9fc;
    border-radius:10px;border-width:1px;border-color:Palette.edge;
    VerticalLayout {padding:16px;spacing:10px;@children}
}
component SettingsTitle inherits Rectangle {
    in property<image> icon;
    in property<string> title;
    height:24px;
    Icon {source:root.icon;width:18px;height:18px;x:0px;ink:Palette.accent;}
    Label {x:26px;text:root.title;font-weight:650;font-size:15px;}
}
component Preferences inherits Rectangle {
    in property<string> theme;
    in property<string> version;
    in property<string> directory;
    callback command(string);
    VerticalLayout {spacing:14px;
        HorizontalLayout {height:52px;spacing:12px;
            Image {source:@image-url("../assets/FontCrate.png");width:50px;image-fit:contain;}
            VerticalLayout {horizontal-stretch:1;
                Label {text:"FontCrate  "+root.version;font-weight:700;font-size:17px;}
                Label {text:"Hwangzhun  ·  Rust + Slint + DirectWrite  ·  GPL-3.0-only";color:Palette.muted;font-size:13px;}
            }
            VerticalLayout {alignment:center;
                Action {title:"项目主页";icon:@image-url("../assets/icons/external-link.svg");run=>{root.command("repository");}}
            }
        }
        SettingsGroup {height:70px;
            HorizontalLayout {spacing:6px;
                VerticalLayout {alignment:center;horizontal-stretch:1;
                    SettingsTitle {title:"应用外观";icon:@image-url("../assets/icons/paint-bucket.svg");}
                }
                for style[i] in ["System","Light","Dark"]:Action {
                    title:["跟随系统","浅色","深色"][i];active:root.theme==style;
                    icon:[@image-url("../assets/icons/monitor.svg"),@image-url("../assets/icons/sun.svg"),@image-url("../assets/icons/moon.svg")][i];
                    run=>{if root.theme!=style {root.command(style);}}
                }
            }
        }
        SettingsGroup {height:116px;
            HorizontalLayout {height:36px;
                VerticalLayout {alignment:center;horizontal-stretch:1;
                    SettingsTitle {title:"字体库维护";icon:@image-url("../assets/icons/shield-check.svg");}
                }
                Action {title:"检查与恢复";run=>{root.command("recover");}}
            }
            Label {text:"数据目录    "+root.directory;wrap:char-wrap;color:Palette.muted;font-size:13px;}
        }
        SettingsGroup {height:102px;
            SettingsTitle {title:"开源许可";icon:@image-url("../assets/icons/file-text.svg");}
            HorizontalLayout {height:36px;spacing:8px;alignment:start;
                Action {title:"许可证";run=>{root.command("license");}}
                Action {title:"第三方声明";run=>{root.command("notices");}}
                Action {title:"打开许可文件夹";icon:@image-url("../assets/icons/folder.svg");run=>{root.command("licenses");}}
            }
        }
        Rule {}
        HorizontalLayout {height:36px;spacing:10px;
            Label {text:"退出会停用临时字体，已安装的字体不受影响。";font-size:13px;color:Palette.muted;horizontal-stretch:1;}
            Action {title:"退出 FontCrate";icon:@image-url("../assets/icons/power.svg");run=>{root.command("exit");}}
        }
    }
}
component ConfirmDialog inherits FocusScope {
    in property<bool> compact-prompt;
    in property<string> operation;
    in property<string> body;
    in property<bool> tray;
    in property<bool> working;
    in property<string> failure;
    callback cancel;
    callback hide-to-tray;
    callback quit;
    private property<int> choice:0;
    private property<int> options:root.tray ? 3 : 2;
    changed visible=>{if self.visible {self.choice=0;content.viewport-y=0px;self.focus();}}
    key-pressed(e)=>{
        if e.text==Key.Escape {root.cancel();}
        else if e.text==Key.LeftArrow || (e.text==Key.Tab && e.modifiers.shift) {
            root.choice=mod(root.choice + root.options - 1,root.options);
        } else if e.text==Key.RightArrow || e.text==Key.Tab {
            root.choice=mod(root.choice + 1,root.options);
        } else if e.text==Key.Return || e.text==" " {
            if root.choice==0 {root.cancel();}
            else if root.tray && root.choice==1 {root.hide-to-tray();}
            else {root.quit();}
        }
        return accept;
    }
    Rectangle {background:#10182966;
        TouchArea {clicked=>{root.cancel();}scroll-event(e)=>{return accept;}}
        Rectangle {
            width:494px;height:root.operation!="" ? (root.compact-prompt || root.operation=="删除标签" || root.operation=="移除来源" ? 260px : 422px) : root.failure!="" ? 308px : 224px;
            background:Palette.panel;border-radius:14px;
            drop-shadow-blur:30px;drop-shadow-color:#00000040;drop-shadow-offset-y:8px;
            TouchArea {scroll-event(e)=>{return accept;}}
            VerticalLayout {padding:24px;spacing:14px;
                HorizontalLayout {height:42px;spacing:14px;
                    Rectangle {width:42px;border-radius:12px;background:Palette.dark ? #283854 : #e7efff;
                        Icon {source:root.operation!="" ? @image-url("../assets/icons/circle-alert.svg") : @image-url("../assets/icons/power.svg");width:22px;height:22px;ink:Palette.accent;}
                    }
                    Label {font-size:20px;font-weight:700;horizontal-stretch:1;text:root.operation!="" ? "确认"+root.operation : root.failure!="" ? "临时字体未完全停用" : "关闭 FontCrate？";}
                }
                // Keep the item tree stable while the software renderer updates its cache.
                Rectangle {vertical-stretch:1;clip:true;
                    content:=ScrollView {visible:root.operation!="";width:parent.width;height:parent.height;
                        horizontal-scrollbar-policy:always-off;viewport-width:self.width;viewport-height:message-text.preferred-height;
                        message-text:=Text {width:content.width - 20px;y:0px;height:self.preferred-height;text:root.body;wrap:word-wrap;color:Palette.ink;font-size:14px;}
                    }
                    Label {visible:root.operation=="";width:parent.width;height:parent.height;wrap:word-wrap;color:Palette.muted;
                        text:root.failure!="" ? "程序仍在运行。请关闭占用字体的软件后重试。" :
                            (root.working ? "退出时将取消剩余任务并停用临时字体。" : "退出会停用临时字体，已安装的字体不受影响。")+
                            (root.tray ? "\n隐藏到托盘可继续使用临时字体，双击托盘图标即可返回。" : "");
                    }
                }
                Rectangle {height:root.failure!="" ? 70px : 0px;clip:true;
                    TextEdit {visible:root.failure!="";text:root.failure;read-only:true;}
                }
                Rule {}
                HorizontalLayout {height:38px;spacing:10px;alignment:end;
                    Action {title:"取消";active:root.choice==0;run=>{root.cancel();}}
                    Rectangle {width:root.tray ? 102px : 0px;
                        Action {visible:root.tray;title:"隐藏到托盘";active:root.choice==1;run=>{root.hide-to-tray();}}
                    }
                    Action {title:root.operation!="" ? root.operation : root.failure!="" ? "重试并退出" : "退出并停用";active:root.choice==root.options - 1;run=>{root.quit();}}
                }
            }
        }
    }
}
export component Studio inherits Window {
    init=>{WidgetPalette.color-scheme=Palette.dark ? ColorScheme.dark : ColorScheme.light;}
    title:"FontCrate  |  字体库"; preferred-width:1400px; preferred-height:900px;
    min-width:1040px;min-height:700px;background:Palette.dark ? #171b22 : #f7f9fc;
    in property<string> version;
    in property<string> directory;
    in property<string> theme;
    in property<bool> tray-available;
    in property<string> summary-tag;
    in property<string> tag-summary;
    in-out property<string> confirmed-tag;
    in property<string> prompt-body;
    in-out property<string> prompt;
    callback answer(bool);
    changed prompt=>{Hint.clear();if root.prompt=="" {keys.focus();}}
    in-out property<bool> confirm-exit;
    in property<bool> shutting-down;
    in property<string> exit-error;
    callback quit;
    callback to-tray;
    changed panel=>{Hint.clear();}
    changed busy=>{Hint.clear();}
    changed confirm-exit=>{Hint.clear();if !root.confirm-exit {keys.focus();}}
    changed width=>{Hint.clear();}
    changed height=>{Hint.clear();}
    in property<[Face]> faces;
    in property<[Tile]> tiles;
    in property<[Face]> browser;
    in property<[Choice]> choices;
    in-out property<length> choices-y;
    changed tag-search=>{root.choices-y=0px;}
    callback target-changed;
    target-changed=>{root.picker=false;root.browser-text="";root.reset-browser();}
    in property<int> browser-count;
    in property<int> browser-offset;
    in-out property<length> browser-y;
    out property<int> browser-first:max(0,floor(-root.browser-y/70px));
    out property<int> browser-capacity:ceil(min(root.height - 48px,780px)/70px);
    changed browser-first=>{root.populate();}
    changed browser-capacity=>{root.populate();}
    in-out property<int> browser-selected;
    in-out property<bool> picker;
    in-out property<string> browser-text;
    callback pick(int,bool,bool);
    callback reset-browser;

    in property<int> glyph-total;
    in property<string> report;
    in property<string> scan-errors;
    in property<int> error-count;
    in-out property<string> panel;
    private property<bool> legal:root.panel=="license" || root.panel=="notices";
    in-out property<string> edit;
    in-out property<int> target-tag;
    in-out property<int> manage-source;
    in-out property<string> tag-search;
    property<string> saved-text;
    property<float> saved-size;
    property<int> saved-paper;
    callback save-text;
    callback restore-text;
    save-text=>{root.saved-text=detail.text;root.saved-size=magnify.value;root.saved-paper=root.paper;}
    restore-text=>{if root.panel=="compare"{detail.text=root.saved-text;magnify.value=root.saved-size;root.paper=root.saved-paper;}}
    in-out property<bool> busy;
    in-out property<bool> hide-tools;
    in-out property<bool> inspect;
    property<int> comparison-count:root.inspect ? 1 : root.selected;
    callback set-tag-filter(int);
    callback set-source-filter(int);
    set-tag-filter(i)=>{tag.current-index=i;}
    set-source-filter(i)=>{source.current-index=i;}
    in-out property<int> group;
    out property<string> tag-name:tag.current-index>0 ? tag.current-value : "";
    out property<string> source-name:source.current-index>0 ? source.current-value : "";
    out property<int> compare-width:round((root.width / 1px - 150)/max(1,min(3,root.comparison-count - 3*root.group)));
    changed compare-width=>{if panel=="compare" {root.render();}}
    in-out property<int> pane-width:385;
    in-out property<bool> collapsed;
    callback cancel;
    callback close-panel;
    icon:@image-url("../assets/FontCrate.png");

    in property<[string]> tags;
    in property<[string]> sources;
    in property<[string]> counts;
    in property<int> total;
    in property<int> selected;in property<bool> all-favorite;
    in property<Face> current-face;
    in property<int> offset;
    in property<image> specimen;
    in property<string> message;
    in-out property<int> filter;
    in-out property<int> paper:1;
    in-out property<bool> list;
    in-out property<int> tab;
    out property<string> search:search.text;
    out property<string> detail:detail.text;
    out property<string> sample:sample.text;
    out property<int> size:round(size.value);
    out property<int> zoom:round(magnify.value);
    out property<int> tag:tag.current-index;
    out property<int> source:source.current-index;
    // Logical pixel coordinates are independent of the number of rendered cards.
    out property<int> columns:root.list ? 1 : max(1,floor((grid.width - 4px)/285px));
    property<length> card-width:(grid.width - 16px - (root.columns - 1)*12px)/root.columns;
    out property<int> cell-width:round(root.card-width/1px) - 32;
    property<length> stride:root.list ? max(84px,60px + root.size*1.35px) : max(154px,116px + root.size*1.35px);
    out property<int> first:max(0,floor(-grid.viewport-y/root.stride))*root.columns;
    out property<int> capacity:(ceil(grid.height/root.stride)+1)*root.columns;
    property<length> limit:max(0px,grid.viewport-height - grid.height);
    property<int> anchor-index;
    property<float> anchor-fraction;
    callback remember-scroll;
    remember-scroll=>{
        root.anchor-index=root.first;
        root.anchor-fraction=-grid.viewport-y/root.stride - floor(-grid.viewport-y/root.stride);
    }
    callback populate;
    callback scroll-to(length);
    scroll-to(pos)=>{grid.viewport-y=-clamp(pos,0px,root.limit);root.remember-scroll();}
    callback reflow;
    reflow=>{
        grid.viewport-y=-clamp((floor(root.anchor-index/root.columns)+root.anchor-fraction)*root.stride,0px,root.limit);
        root.populate();
    }
    changed first=>{root.populate();}
    changed columns=>{root.reflow();}
    changed stride=>{root.reflow();}
    changed capacity=>{root.populate();}
    changed limit=>{root.reflow();}
    changed sample=>{root.populate();}
    changed size=>{root.populate();}
    out property<int> preview-width:round(inspector.width / 1px) - 42;
    callback query;
    callback render;
    callback choose(int,bool,bool);

    callback command(string,int);
    changed cell-width=>{root.populate();}
    changed preview-width=>{root.render();}
    forward-focus:keys;
    keys:=FocusScope {
        key-pressed(e)=>{
            if root.prompt!="" || root.confirm-exit || root.shutting-down {return accept;}
            if root.panel=="" && !root.busy && e.modifiers.control && (e.text=="k" || e.text=="K"){search.focus();return accept;}
            if !root.busy && e.text==Key.Escape {root.close-panel();return accept;}
            if e.text==Key.F11 && root.panel=="compare"{root.hide-tools=!root.hide-tools;return accept;}
            if root.panel=="" && !root.busy && e.text==Key.PageDown {root.scroll-to(-grid.viewport-y+grid.height);return accept;}
            if root.panel=="" && !root.busy && e.text==Key.PageUp {root.scroll-to(-grid.viewport-y - grid.height);return accept;}
            reject
        }
    VerticalLayout {x:0px;y:0px;width:root.width;height:root.height;
        HorizontalLayout {height:56px;padding-left:20px;padding-right:20px; spacing:12px;alignment:space-between;
            HorizontalLayout {spacing:8px;
                Image {width:38px;source:@image-url("../assets/FontCrate.png");image-fit:contain;}
                Label {text:"FontCrate";font-size:21px;font-weight:800;}
            }
            VerticalLayout {alignment:center;
                HorizontalLayout {spacing:6px;
                    Rectangle {width:18px;Icon {source:@image-url("../assets/icons/search.svg");width:18px;height:18px;ink:Palette.muted;}}
                    search:=LineEdit {width:root.width<1200px ? 250px : 324px;placeholder-text:"搜索字体、家族或风格    Ctrl+K";edited=>{root.query();}}
                    Action {visible:root.search!="";icon:@image-url("../assets/icons/x.svg");description:"清空搜索";run=>{search.text="";root.query();}}
                }
            }
            VerticalLayout {alignment:center; HorizontalLayout {spacing:8px;
                Action {icon:@image-url("../assets/icons/refresh-cw.svg");title:"刷新";run=>{root.command("refresh",-1);}}
                Action {icon:@image-url("../assets/icons/import.svg");title:"导入字体";run=>{root.command("import",-1);}}
                Action {icon:root.collapsed ? @image-url("../assets/icons/panel-right-open.svg") : @image-url("../assets/icons/panel-right-close.svg");title: root.collapsed ? "展开预览" : "收起预览";run=>{root.collapsed=!root.collapsed;}}
                Action {icon:@image-url("../assets/icons/info.svg");title:"关于";run=>{root.command("settings",-1);}}
            }}
        }
        Rule {}
        HorizontalLayout {
            Rectangle {width:root.width<1200px ? 68px : 210px;clip:true; background:Palette.dark ? #1c222c : #f0f4fa;
                VerticalLayout {padding:12px;spacing:6px;
                    for item[i] in ["全部字体","我的收藏","临时启用","已安装","来源不可用","完全重复"]:Nav {
                        title:item;icon:[
                            @image-url("../assets/icons/type.svg"),
                            @image-url("../assets/icons/star.svg"),
                            @image-url("../assets/icons/zap.svg"),
                            @image-url("../assets/icons/monitor.svg"),
                            @image-url("../assets/icons/circle-alert.svg"),
                            @image-url("../assets/icons/copy.svg")
                        ][i];count:root.counts[i];active:root.filter==i && (i!=0 || root.tag==0);
                        run=>{root.filter=i;tag.current-index=0;source.current-index=0;search.text="";root.query();}
                    }
                    Rectangle {height:12px;} Rule {}
                    Nav {title:"来源管理";icon:@image-url("../assets/icons/folder.svg");run=>{root.command("sources",-1);}}
                    Nav {title:"标签";add:true;icon:@image-url("../assets/icons/tag.svg");run=>{root.command("tags",-1);}}
                    tag-list:=ScrollView {vertical-stretch:1;scrolled=>{Hint.clear();}
                        viewport-width:self.width;viewport-height:max(self.height,(root.tags.length - 1)*42px);
                        horizontal-scrollbar-policy:always-off;
                        for name[i] in root.tags:Nav {
                            x:0px;y:(i - 1)*42px;visible:i>0;width:root.width<1200px ? tag-list.width : tag-list.width - 8px;
                            title:name;dot:[#1465ff,#10a56a,#f29625,#6554d9][mod(i+3,4)];active:root.tag==i;
                            run=>{tag.current-index=root.tag==i ? 0 : i;root.query();}
                        }
                    }
                    Rule {}
                    Nav {title:"任务与结果";icon:@image-url("../assets/icons/list-checks.svg");run=>{root.command("tasks",-1);}}
                    Nav {title:"设置";icon:@image-url("../assets/icons/settings.svg");run=>{root.command("settings",-1);}}
                }
            }
            Rectangle {width:1px;background:Palette.edge;}
            VerticalLayout {padding:18px;spacing:12px;horizontal-stretch:1;
                HorizontalLayout {height:38px;spacing:12px;
                    Label {text:"字体库";font-size:25px;font-weight:750;}
                    Label {text:root.total;color:Palette.muted;font-size:18px;}
                    Rectangle {horizontal-stretch:1;}
                    if root.tag>0:Action {icon:@image-url("../assets/icons/zap.svg");title:"全部临时启用";description:"启用当前标签内的全部字体";run=>{root.command("confirm-tag",-1);}}
                    Action {icon:@image-url("../assets/icons/plus.svg");title:"添加目录";active:true;run=>{root.command("add",-1);}}
                }
                HorizontalLayout {height:34px;spacing:8px;
                    source:=ComboBox {model:root.sources;width:150px;selected(_)=>{root.query();}}
                    tag:=ComboBox {model:root.tags;width:125px;selected(_)=>{root.query();}}
                    Rectangle {horizontal-stretch:1;}
                    Action {icon:@image-url("../assets/icons/layout-grid.svg");description:"卡片视图";active:!root.list;run=>{root.list=false;}}
                    Action {icon:@image-url("../assets/icons/list.svg");description:"列表视图";active:root.list;run=>{root.list=true;}}
                }
                HorizontalLayout {height:34px;spacing:10px;
                    Label {text:"样张文字";}
                    sample:=LineEdit {text:"字体之美 Aa 123";horizontal-stretch:1;}
                    size:=Slider {width:100px;minimum:14;maximum:60;value:40;}
                    Label {text:root.size+" px";width:48px;}
                }
                grid:=ScrollView {vertical-stretch:1;
                    viewport-width:self.width;
                    viewport-height:max(self.height,ceil(root.total/root.columns)*root.stride - 10px);
                    horizontal-scrollbar-policy:always-off;
                    vertical-scrollbar-policy:as-needed;scrolled=>{Hint.clear();root.remember-scroll();}
                    TouchArea {x:0px;y:0px;width:grid.width;height:grid.viewport-height;pointer-event(e)=>{if e.kind==PointerEventKind.down && e.button==PointerEventButton.right {root.command("more",-1);}}}
                    Label {visible:root.total==0;x:0px;y:0px;width:grid.width;height:grid.height;text:"暂无匹配字体，请添加目录或调整筛选";horizontal-alignment:center;color:#718197;}
                    for face[i] in root.faces:Rectangle {
                        x:mod(root.offset+i,root.columns)*(self.width + 12px);
                        y:floor((root.offset+i)/root.columns)*root.stride;
                        width:root.card-width;
                        height:root.stride - 10px;
                        border-radius:9px;border-width:face.selected ? 2px : 1px;
                        border-color:face.selected ? #1765f5 : pick.has-hover ? #87a9df : Palette.edge;background:Palette.panel;
                        VerticalLayout {padding-left:16px;padding-right:16px;padding-top:6px;padding-bottom:6px;
                            HorizontalLayout {height:25px;spacing:6px;
                                Rectangle {horizontal-stretch:1;clip:true;
                                    SelectionMark {visible:face.selected;x:0px;}
                                    Label {x:face.selected ? 22px : 0px;width:max(0px,parent.width - self.x);text:face.name;font-weight:650;}
                                }
                                Label {text:root.list ? face.status+" · "+face.format : "";font-size:12px;color:Palette.muted;}
                                Rectangle {width:24px;}
                            }
                            Rectangle {clip:true;vertical-stretch:1;
                                Image {source:face.sample;width:parent.width;height:self.source.height*1px;y:(parent.height - self.height)/2;image-fit:contain;}
                                Label {visible:!face.available;text:"来源不可用";color:#ac5b11;}
                                Rectangle {visible:face.available && face.sample.width==0;width:parent.width*0.54;height:10px;y:(parent.height - self.height)/2;background:Palette.edge;border-radius:5px;}
                            }
                            Rectangle {height:root.list ? 0px : 1px;background:Palette.edge;}
                            HorizontalLayout {visible:!root.list;height:root.list ? 0px : 24px;spacing:6px;
                                Rectangle {width:8px;
                                    Rectangle {width:8px;height:8px;border-radius:4px;background:face.status=="已安装" ? #26a269 : face.status=="临时启用" ? #ed960b : #8c99ad;}
                                }
                                Label {text:face.status;font-size:12px;horizontal-stretch:1;}
                                Label {text:face.format;font-size:12px;color:Palette.muted;}
                            }
                        }
                        pick:=TouchArea {pointer-event(e)=>{if e.kind==PointerEventKind.down && e.button==PointerEventButton.right {root.command("context",i);} if e.kind==PointerEventKind.down && e.button==PointerEventButton.left {root.choose(i,e.modifiers.control,e.modifiers.shift);}}}
                        Rectangle {x:parent.width - 42px;y:4px;width:32px;height:28px;
                            accessible-role:button;accessible-label:(face.favorite ? "取消收藏 " : "收藏 ")+face.name;
                            accessible-action-default=>{root.command("favorite",i);}
                            Icon {width:18px;height:18px;source:face.favorite ? @image-url("../assets/icons/star-filled.svg") : @image-url("../assets/icons/star.svg");ink:face.favorite ? #e59a13 : star-hit.has-hover ? Palette.accent : Palette.muted;}
                            star-hit:=HintArea {tip:face.favorite ? "取消收藏" : "添加收藏";clicked=>{root.command("favorite",i);}}
                        }
                    }
                }
                Rule {}
                HorizontalLayout {height:36px;spacing:6px;
                    Label {text:"已选 "+root.selected+" 项";font-size:13px;color:Palette.muted;}
                    Label {text:root.message;horizontal-stretch:1;font-size:12px;color:Palette.muted;}
                    Action {icon:root.selected>1 ? @image-url("../assets/icons/columns-2.svg") : @image-url("../assets/icons/maximize-2.svg");title:root.selected>1 ? "并排比较" : "沉浸预览";filled:true;run=>{root.command("compare",-1);}}
                    Action {icon:@image-url("../assets/icons/zap.svg");title:"临时启用";run=>{root.command("activate",-1);}}
                    Action {title:"卸载";description:"仅卸载由 FontCrate 安装的字体";run=>{root.command("uninstall",-1);}}
                    Action {icon:root.all-favorite ? @image-url("../assets/icons/star-filled.svg") : @image-url("../assets/icons/star.svg");description:root.all-favorite ? "取消收藏" : "收藏";title:root.width<1350px ? "" : root.all-favorite ? "取消收藏" : "收藏";run=>{root.command("favorite",-1);}}
                    Action {icon:@image-url("../assets/icons/ellipsis.svg");title:root.width<1350px ? "" : "更多";description:"更多操作";run=>{root.command("more",-1);}}
                }
            }
            Rectangle {width:1px;background:Palette.edge;}
            Rectangle {width:5px;
                drag:=TouchArea {mouse-cursor:ew-resize; moved=>{if self.pressed {root.pane-width=max(290,min(475,root.pane-width + round((self.pressed-x - self.mouse-x)/1px)));}}}
            }
            inspector:=Rectangle {width:root.collapsed ? 0px : min(root.pane-width*1px,root.width - (root.width<1200px ? 615px : 750px));clip:true;background:Palette.panel;
                property<Face> current:root.current-face;
                VerticalLayout {padding:18px;spacing:14px;
                    HorizontalLayout {height:38px;
                        VerticalLayout {horizontal-stretch:1;
                            Label {text:root.current-face.id=="" ? "字体预览" : inspector.current.name;font-size:22px;font-weight:700;}
                            Label {text:inspector.current.subtitle;font-size:12px;color:Palette.muted;}
                        }
                        Action {icon:@image-url("../assets/icons/maximize-2.svg");description:"放大预览";run=>{root.command("inspect",-1);}}
                    }
                    HorizontalLayout {height:36px;spacing:6px;
                        for title[i] in ["预览","字符网格","详情"]:Rectangle {
                            Label {text:title;horizontal-alignment:center;color:root.tab==i ? Palette.accent : Palette.ink;font-weight:600;}
                            Rectangle {height:3px;y:parent.height - 3px;background:root.tab==i ? #1765f5 : transparent;}
                            TouchArea {mouse-cursor:pointer;clicked=>{if i==1 {root.command("grid",-1);} else {root.tab=i;}}}
                        }
                    }
                    Rule {}
                    detail:=LineEdit {text:"明月松间照，清泉石上流。 Aa Bb Cc 0123456789";edited=>{root.render();}}
                    if root.tab==0:Rectangle {background:[#ffffff,#f8f1df,#e4e8ed,#191b21][root.paper];border-width:1px;border-color:Palette.edge;border-radius:8px;vertical-stretch:1;clip:true;
                        ScrollView {viewport-height:root.specimen.height*1px; Image {y:0px;x:0px;source:root.specimen;width:inspector.width - 56px;height:self.source.height * 1px;image-fit:contain;}}
                    }
                    HorizontalLayout {height:32px;spacing:12px;
                        Label {text:"字号";}
                        magnify:=Slider {minimum:8;maximum:192;value:48;changed(_)=>{root.render();}}
                        Label {text:"字号  "+root.zoom+" px";}
                    }
                    if root.tab==0:HorizontalLayout {height:34px;spacing:10px;alignment:start;
                        Rectangle {width:42px;height:32px;
                            Icon {x:4px;width:19px;height:19px;source:@image-url("../assets/icons/paint-bucket.svg");accessible-label:"预览背景";}
                        }
                        for shade[i] in [#ffffff,#f8f1df,#e4e8ed,#191b21]:Rectangle {width:32px;height:32px;border-radius:16px;background:shade;border-width:root.paper==i ? 2px : 1px;border-color:root.paper==i ? #1765f5 : #ced5e1;
                            accessible-role:button;accessible-label:["白色背景","纸色背景","灰色背景","黑色背景"][i];
                            accessible-action-default=>{root.paper=i;root.render();}
                            HintArea {tip:parent.accessible-label;clicked=>{root.paper=i;root.render();}}
                        }
                    }
                    Rule {}
                    Label {text:"字体信息";font-weight:700;font-size:16px;height:26px;}
                    ScrollView {height:root.tab==0 ? 106px : 260px;
                        Label {y:0px;x:0px;width:inspector.width - 58px; text:root.current-face.id=="" ? "选择字体查看详情" : inspector.current.info;wrap:word-wrap;vertical-alignment:top;color:Palette.muted;}
                    }
                    if root.tab==2:Action {title:"定位文件";run=>{root.command("locate",-1);}}
                }
            }
        }
    }
    if root.panel!="":Rectangle {background:#10182949;
        TouchArea {clicked=>{root.close-panel();}}
        box:=Rectangle {x:(parent.width - self.width)/2;y:(parent.height - self.height)/2;
            width:root.panel=="compare" ? parent.width - 32px : root.panel=="settings" ? 710px : 880px;
            height:root.panel=="compare" ? parent.height - 32px : root.panel=="more" ? 610px : root.panel=="settings" ? 594px : min(parent.height - 48px,780px);
            background:Palette.panel;border-radius:12px;clip:true;
            TouchArea {}
            VerticalLayout {padding:22px;spacing:12px;
                HorizontalLayout {height:36px;spacing:8px;
                    Label {text:root.panel=="notices" ? "第三方组件" : root.panel=="license" ? "许可证" : root.panel=="sources" ? "来源管理" : root.panel=="tags" ? "标签管理" : root.panel=="tasks" ? "任务与结果" : root.panel=="settings" ? "设置与关于" : root.panel=="grid" ? "字符网格" : root.panel=="compare" ? "字体样张" : "管理所选字体";font-size:22px;font-weight:700;horizontal-stretch:1;}
                    if root.panel=="compare":Action {title:root.hide-tools ? "显示工具栏" : "隐藏工具栏";run=>{root.hide-tools=!root.hide-tools;}}
                    Action {
                        title:root.panel=="settings" ? "" : root.legal ? "返回设置" : "返回字体库";
                        description:root.panel=="settings" ? "关闭设置" : self.title;
                        icon:root.legal ? @image-url("../assets/icons/arrow-left.svg") : @image-url("../assets/icons/x.svg");
                        run=>{root.close-panel();}
                    }
                }
                Rule {}
                if root.panel=="sources":VerticalLayout {spacing:10px;
                    LineEdit {height:34px;placeholder-text:"搜索下方目录路径";text<=>root.tag-search;edited=>{root.render();}}
                    HorizontalLayout {height:36px;spacing:8px; ComboBox {model:root.sources;current-index<=>root.manage-source;selected(_)=>{root.target-changed();}horizontal-stretch:1;}
                    Action {title:"在字体库查看";run=>{root.filter=0;search.text="";tag.current-index=0;source.current-index=root.manage-source;root.close-panel();root.query();}}}
                    HorizontalLayout {height:36px;spacing:8px;
                        Action {icon:@image-url("../assets/icons/plus.svg");title:"添加目录";filled:true;run=>{root.command("add",-1);}}
                        Action {title:"打开目录";run=>{root.command("open-dir",-1);}} Action {title:"扫描当前";run=>{root.command("scan",-1);}}
                        Action {title:"扫描全部";run=>{root.command("all-scan",-1);}}
                        Action {title:"完整校验";run=>{root.command("verify",-1);}}
                        Action {title:"移除来源";run=>{root.command("remove-source",-1);}}
                    }
                }
                if root.panel=="tags":VerticalLayout {spacing:10px;
                    Label {height:24px;text:"已选 "+root.selected+" 款字体 · 选择目标标签";}
                    HorizontalLayout {height:36px;spacing:8px;
                    LineEdit {text<=>root.tag-search;placeholder-text:"搜索下方标签列表";edited=>{root.render();}}
                    target:=ComboBox {model:root.tags;current-index<=>root.target-tag;selected(_)=>{root.target-changed();}}
                    Action {title:"在字体库查看";run=>{root.filter=0;search.text="";source.current-index=0;tag.current-index=root.target-tag;root.close-panel();root.query();}}}
                    HorizontalLayout {height:36px;spacing:8px;
                        LineEdit {placeholder-text:"标签名称";text<=>root.edit;}
                        Action {title:"新建";run=>{root.command("new-tag",-1);}}
                        Action {title:"新建并关联";run=>{root.command("new-assign",-1);}} Action {title:"改名";run=>{root.command("rename",-1);}}
                        Action {title:"删除";run=>{root.command("delete-tag",-1);}}
                    }
                    HorizontalLayout {height:36px;spacing:8px;
                        Action {title:"添加所选到标签";run=>{root.command("assign",-1);}}
                        Action {title:"从标签移除";run=>{root.command("detach",-1);}}
                        Action {title:"导出标签 ZIP";run=>{root.command("tag-zip",-1);}}
                    }
                }
                if root.panel=="more":VerticalLayout {spacing:14px;alignment:start;
                    SettingsGroup {height:132px;
                        SettingsTitle {title:"字体状态  ·  已选 "+root.selected+" 款";icon:@image-url("../assets/icons/zap.svg");}
                        HorizontalLayout {height:36px;spacing:8px;alignment:start;
                            Action {title:"临时启用";filled:true;run=>{root.command("activate",-1);}}
                            Action {title:"停用临时字体";run=>{root.command("deactivate",-1);}}
                            Action {title:"安装到当前用户";run=>{root.command("install",-1);}}
                            Action {title:"卸载";run=>{root.command("uninstall",-1);}}
                        }
                        Label {text:"退出时自动停用临时字体。仅可卸载由 FontCrate 安装的字体。";font-size:12px;color:Palette.muted;}
                    }
                    SettingsGroup {height:200px;
                        SettingsTitle {title:"标签与关联";icon:@image-url("../assets/icons/tag.svg");}
                        HorizontalLayout {height:36px;spacing:8px;
                            ComboBox {model:root.tags;current-index<=>root.target-tag;selected(_)=>{root.target-changed();}horizontal-stretch:1;}
                            Action {title:"添加所选到标签";run=>{root.command("assign",-1);}}
                            Action {title:"从标签移除";run=>{root.command("detach",-1);}}
                            Action {title:"在字体库查看";run=>{root.filter=0;search.text="";source.current-index=0;tag.current-index=root.target-tag;root.close-panel();root.query();}}
                            Action {title:"导出标签 ZIP";run=>{root.command("tag-zip",-1);}}
                        }
                        Rule {}
                        HorizontalLayout {height:36px;spacing:8px;
                            LineEdit {placeholder-text:"输入新标签名称";text<=>root.edit;}
                            Action {title:"新建";run=>{root.command("new-tag",-1);}}
                            Action {title:"新建并关联";run=>{root.command("new-assign",-1);}}
                            Action {title:"改名";run=>{root.command("rename",-1);}}
                            Action {title:"删除标签";run=>{root.command("delete-tag",-1);}}
                        }
                        Action {height:34px;title:"搜索和管理全部标签";run=>{root.command("tags",-1);}}
                    }
                    SettingsGroup {height:104px;
                        SettingsTitle {title:"字体文件";icon:@image-url("../assets/icons/folder.svg");}
                    HorizontalLayout {height:36px;spacing:8px;
                        Action {title:"导入文件";run=>{root.command("import",-1);}}
                        Action {title:"导出原文件";run=>{root.command("export",-1);}}
                        Action {title:"导出 ZIP";run=>{root.command("zip",-1);}}
                        Action {title:"定位文件";run=>{root.command("locate",-1);}}
                    }
                }
                }
                if root.panel=="settings":Preferences {
                    theme:root.theme;version:root.version;directory:root.directory;vertical-stretch:1;
                    command(cmd)=>{root.command(cmd,-1);}
                }
                if root.panel=="tasks":VerticalLayout {spacing:14px;
                    SettingsGroup {height:84px;
                        HorizontalLayout {spacing:12px;
                            VerticalLayout {horizontal-stretch:1;
                                SettingsTitle {title:"字体状态";icon:@image-url("../assets/icons/shield-check.svg");}
                                Label {text:"检查安装和临时启用记录，尝试恢复未完成的操作。";color:Palette.muted;font-size:13px;}
                            }
                            VerticalLayout {alignment:center;Action {title:"核对与恢复";run=>{root.command("recover",-1);}}}
                        }
                    }
                    SettingsGroup {vertical-stretch:1;
                        HorizontalLayout {height:36px;spacing:8px;
                            VerticalLayout {alignment:center;horizontal-stretch:1;
                                SettingsTitle {title:"最近任务  ·  本次运行";icon:@image-url("../assets/icons/list-checks.svg");}
                            }
                            Action {title:"导出任务记录";run=>{root.command("report",-1);}}

                        }
                        if root.report!="":TextEdit {text:root.report;read-only:true;vertical-stretch:1;}
                        if root.report=="":Label {text:"暂无任务记录";color:Palette.muted;vertical-stretch:1;horizontal-alignment:center;}
                    }
                    SettingsGroup {height:root.error-count==0 ? 76px : 188px;
                        HorizontalLayout {height:36px;spacing:8px;
                            VerticalLayout {alignment:center;horizontal-stretch:1;
                                SettingsTitle {title:"扫描错误  ·  "+root.error-count+" 项"+(root.error-count>1000 ? "（仅显示前 1000 项）" : "");icon:@image-url("../assets/icons/circle-alert.svg");}
                            }
                            Action {title:"导出扫描错误";run=>{root.command("errors",-1);}}
                        }
                        if root.error-count>0:TextEdit {text:root.scan-errors;read-only:true;vertical-stretch:1;}
                    }
                }
                if root.panel=="grid":Rectangle {vertical-stretch:1;
                    for glyph[i] in root.tiles:Rectangle {x:mod(i,8)*self.width;y:floor(i/8)*self.height;width:parent.width/8;height:parent.height/8;border-width:1px;border-color:Palette.edge;background:Palette.panel;
                        Image {source:glyph.picture;width:parent.width;height:parent.height - 17px;image-fit:contain;}
                        Label {text:glyph.label;color:Palette.muted;font-size:11px;y:parent.height - 18px;height:17px;horizontal-alignment:center;}
                        TouchArea {clicked=>{detail.text=glyph.text;root.tab=0;root.close-panel();}}
                    }
                }
                if root.panel=="compare"&&!root.hide-tools:SettingsGroup {height:200px;
                    SettingsTitle {title:"样张文字";icon:@image-url("../assets/icons/type.svg");}
                    TextEdit {height:74px;text<=>detail.text;edited=>{root.render();}}
                    HorizontalLayout {height:36px;spacing:8px;
                        for name[i] in ["中文","英文","数字","列表文字"]:Action {title:name;run=>{detail.text=i==0 ? "明月松间照，清泉石上流。" : i==1 ? "The quick brown fox jumps over the lazy dog." : i==2 ? "0123456789 + − × ÷" : sample.text;root.render();}}
                        Label {text:"字号  "+root.zoom+" px";}
                        Slider {minimum:8;maximum:192;value<=>magnify.value;changed(_)=>{root.render();}}
                        Label {text:"底色";color:Palette.muted;} for name[i] in ["白","纸","灰","黑"]:Action {title:name;active:root.paper==i;run=>{root.paper=i;root.render();}}
                    }
                }
                if root.panel=="compare":ScrollView {vertical-stretch:1;
                    HorizontalLayout {spacing:12px;
                        for entry in root.tiles:Rectangle {border-width:1px;border-color:Palette.edge;background:[#ffffff,#f8f1df,#e4e8ed,#191b21][root.paper];border-radius:8px;clip:true;
                            VerticalLayout {padding:10px;
                                Label {text:entry.label;color:root.paper==3 ? #ffffff : #112233;height:38px;font-weight:700;}
                                Rule {}
                                Image {source:entry.picture;image-fit:contain;height:self.source.height*1px;}
                            }
                        }
                    }
                }
                if root.panel=="tags"||root.panel=="sources":HorizontalLayout {spacing:10px; vertical-stretch:1;
                    ScrollView {width:230px;viewport-width:230px;viewport-height:max(self.height,root.choices.length*56px);viewport-y<=>root.choices-y;horizontal-scrollbar-policy:always-off;
                        for option[i] in root.choices:Rectangle {
                            property<bool> chosen:option.idx==(root.panel=="tags" ? root.target-tag : root.manage-source);
                            x:0px;y:i*56px;height:52px;width:214px;border-radius:7px;
                            background:self.chosen ? (Palette.dark ? #224171 : #e3eeff) : target-hit.has-hover ? Palette.edge : transparent;
                            VerticalLayout {padding-left:10px;padding-right:8px;padding-top:4px;padding-bottom:4px;
                                Label {text:option.title;font-weight:600;}
                                Label {text:option.caption;color:Palette.muted;font-size:12px;}
                            }
                            target-hit:=TouchArea {mouse-cursor:pointer;clicked=>{
                                if root.panel=="tags"{root.target-tag=option.idx;}else{root.manage-source=option.idx;}
                                root.target-changed();
                            }}
                        }
                    }
                    VerticalLayout {spacing:6px;
                        HorizontalLayout {height:34px;spacing:8px;
                            LineEdit {placeholder-text:"搜索字体";text<=>root.browser-text;edited=>{root.reset-browser();}}
                            if root.panel=="tags" && root.target-tag>0:Action {title:root.picker ? "仅看关联" : "添加字体";active:root.picker;run=>{root.picker=!root.picker;root.reset-browser();}}
                            if root.panel=="tags" && root.target-tag>0:Action {title:(root.picker ? "关联 " : "移除 ")+root.browser-selected+" 项";run=>{root.command(root.picker ? "attach-picked" : "remove-picked",-1);}}
                        }
                        manager:=ScrollView {vertical-stretch:1;
                            viewport-width:self.width;
                            viewport-height:max(self.height,root.browser-count*70px);
                            viewport-y<=>root.browser-y;
                            horizontal-scrollbar-policy:always-off;

                            Label {x:0px;y:0px;width:manager.width;height:manager.height;visible:root.browser-count==0;
                                text:root.browser-text!="" ? "没有匹配的字体" : root.panel=="tags" && root.target-tag>0 ? (root.picker ? "没有更多可添加的字体" : "此标签暂无字体，点击“添加字体”进行关联") : "暂无字体";
                                color:Palette.muted;horizontal-alignment:center;
                            }
                            for f[i] in root.browser:Rectangle {x:0px;y:(root.browser-offset+i)*70px;width:manager.width - 16px;height:66px;background:Palette.panel;border-radius:6px;border-width:1px;border-color:f.selected ? #1765f5 : Palette.edge;
                                    HorizontalLayout {padding:6px;spacing:6px;
                                        Rectangle {width:205px;
                                            SelectionMark {visible:f.selected;x:0px;}
                                            Label {x:f.selected ? 22px : 0px;width:parent.width - self.x;text:f.name+"\n"+f.status;font-size:13px;}
                                        }
                                        Image {source:f.sample;image-fit:contain;}
                                    }
                                    TouchArea {pointer-event(e)=>{if e.kind==PointerEventKind.down{root.pick(i,e.modifiers.control,e.modifiers.shift);}}}
                            }
                        }
                        Label {height:24px;text:"共 "+root.browser-count+" 款  ·  已选 "+root.browser-selected+" 项";color:Palette.muted;}
                    }
                }
                if root.legal:TextEdit {text:root.report;read-only:true;vertical-stretch:1;}
                if root.panel=="grid"||root.panel=="compare":HorizontalLayout {height:36px;spacing:12px;alignment:center;
                    Action {title:"上一组";run=>{root.group=max(0,root.group - 1);root.render();}}
                    Label {text:(root.group+1)+" / "+max(1,ceil(root.panel=="grid" ? root.glyph-total/64 : root.comparison-count/3));}
                    Action {title:"下一组";run=>{if root.group+1<ceil(root.panel=="grid" ? root.glyph-total/64 : root.comparison-count/3){root.group+=1;root.render();}}}
                }
                Label {text:root.message;color:Palette.muted;height:24px;}
            }
        }
    }
    Rectangle {visible:root.busy && !root.shutting-down;background:#11213755;TouchArea {}
        Rectangle {width:460px;height:130px;x:(parent.width - self.width)/2;y:(parent.height - self.height)/2;background:Palette.panel;border-radius:12px;
            VerticalLayout {padding:24px;spacing:14px;Label {text:root.message;}Action {title:"取消剩余任务";run=>{root.cancel();}}}
        }
    }
    Rectangle {visible:root.shutting-down;background:#10182966;TouchArea {}
        Rectangle {width:400px;height:94px;border-radius:12px;background:Palette.panel;
            Label {text:"正在结束任务并停用临时字体…";horizontal-alignment:center;}
        }
    }
    ConfirmDialog {
        visible:root.prompt!="" && !root.confirm-exit && !root.shutting-down;
        operation:root.prompt;body:root.prompt-body;compact-prompt:root.confirmed-tag!="";
        cancel=>{root.prompt="";if root.confirmed-tag!="" {root.confirmed-tag="";} else {root.answer(false);}}
        quit=>{root.prompt="";if root.confirmed-tag!="" {root.command("activate-tag",-1);root.confirmed-tag="";} else {root.answer(true);}}
    }
    exit-box:=ConfirmDialog {
        visible:root.confirm-exit;tray:root.tray-available && root.exit-error=="";
        working:root.busy;failure:root.exit-error;
        cancel=>{root.confirm-exit=false;}
        hide-to-tray=>{root.confirm-exit=false;root.to-tray();}
        quit=>{root.quit();}
    }
    HintBubble {
        x:clamp(Hint.side ? Hint.left + Hint.w + 12px : Hint.left + (Hint.w - self.width)/2,8px,root.width - self.width - 8px);
        y:clamp(Hint.side ? Hint.top + (Hint.h - self.height)/2 :
            (Hint.top + Hint.h + self.height + 16px <= root.height ? Hint.top + Hint.h + 8px : Hint.top - self.height - 8px),
            8px,root.height - self.height - 8px);
    }
}
}
}
