use super::*;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use tray_icon::{
    Icon, TrayIcon, TrayIconBuilder, TrayIconEvent,
    menu::{Menu, MenuEvent, MenuItem},
};
use windows_sys::Win32::UI::WindowsAndMessaging::{SW_HIDE, SW_RESTORE, ShowWindow};

pub fn visible(window: &Window, show: bool) -> anyhow::Result<()> {
    let RawWindowHandle::Win32(handle) = HasWindowHandle::window_handle(window)
        .map_err(|e| anyhow::anyhow!("{e}"))?
        .as_raw()
    else {
        anyhow::bail!("无法访问 Windows 窗口")
    };
    // The handle is borrowed from the live window on its owning UI thread.
    unsafe {
        ShowWindow(
            handle.hwnd.get() as _,
            if show { SW_RESTORE } else { SW_HIDE },
        );
    }
    if show {
        window.activate_window()
    }
    Ok(())
}
pub fn create(window: &mut Window, cx: &mut Context<Studio>) -> anyhow::Result<TrayIcon> {
    let menu = Menu::new();
    let open = MenuItem::new("打开 FontCrate", true, None);
    let exit = MenuItem::new("退出并停用临时字体", true, None);
    menu.append(&open)?;
    menu.append(&exit)?;
    let icon =
        image::load_from_memory(include_bytes!("../../FontCrate.Slint/assets/FontCrate.ico"))?
            .into_rgba8();
    let tray = TrayIconBuilder::new()
        .with_tooltip("FontCrate")
        .with_menu(Box::new(menu))
        .with_icon(Icon::from_rgba(icon.to_vec(), icon.width(), icon.height())?)
        .build()?;
    let (tx, rx) = async_channel::unbounded();
    let mouse = tx.clone();
    let exit_id = exit.id().clone();
    MenuEvent::set_event_handler(Some(move |event: MenuEvent| {
        let _ = tx.try_send(event.id == exit_id);
    }));
    TrayIconEvent::set_event_handler(Some(move |event: TrayIconEvent| {
        if matches!(event, TrayIconEvent::DoubleClick { .. }) {
            let _ = mouse.try_send(false);
        }
    }));
    cx.spawn_in(window, async move |this, cx| {
        while let Ok(quit) = rx.recv().await {
            if cx
                .update(|w, cx| {
                    let _ = visible(w, true);
                    if quit {
                        let _ = this.update(cx, |s, cx| s.ask_exit(cx));
                    }
                })
                .is_err()
            {
                break;
            }
        }
    })
    .detach();
    Ok(tray)
}
