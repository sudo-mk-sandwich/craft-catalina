//! The menu bar on macOS. The standard one quits with a plain "terminate" that cannot be
//! intercepted, so Cmd+Q would stop a running build without asking. This menu sends Cmd+Q to the
//! app instead, which then asks first.

use crate::i18n::Lang;
use eframe::egui;
use std::sync::mpsc::{channel, Receiver};

#[cfg(target_os = "macos")]
pub fn install(ctx: &egui::Context, lang: Lang) -> Option<Receiver<()>> {
    use muda::accelerator::{Accelerator, Code, Modifiers};
    use muda::{Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};

    let (tx, rx) = channel();
    let repaint = ctx.clone();
    let quit = MenuItem::with_id(
        "craftalina-quit",
        match lang {
            Lang::En => "Quit Craftalina",
            Lang::De => "Craftalina beenden",
            Lang::Es => "Salir de Craftalina",
        },
        true,
        Some(Accelerator::new(Some(Modifiers::SUPER), Code::KeyQ)),
    );
    let quit_id = quit.id().clone();
    MenuEvent::set_event_handler(Some(move |event: MenuEvent| {
        if event.id == quit_id {
            let _ = tx.send(());
            repaint.request_repaint();
        }
    }));

    let menu = Menu::new();
    let app = Submenu::new("Craftalina", true);
    let window = Submenu::new(
        match lang {
            Lang::En => "Window",
            Lang::De => "Fenster",
            Lang::Es => "Ventana",
        },
        true,
    );
    let ok = app
        .append_items(&[
            &PredefinedMenuItem::about(None, None),
            &PredefinedMenuItem::separator(),
            &PredefinedMenuItem::hide(None),
            &PredefinedMenuItem::hide_others(None),
            &PredefinedMenuItem::show_all(None),
            &PredefinedMenuItem::separator(),
            &quit,
        ])
        .is_ok()
        && window.append(&PredefinedMenuItem::minimize(None)).is_ok()
        && menu.append_items(&[&app, &window]).is_ok();
    if !ok {
        return None;
    }
    menu.init_for_nsapp();
    // The menu has to live as long as the app.
    std::mem::forget(menu);
    std::mem::forget(app);
    std::mem::forget(window);
    std::mem::forget(quit);
    Some(rx)
}

#[cfg(not(target_os = "macos"))]
pub fn install(_ctx: &egui::Context, _lang: Lang) -> Option<Receiver<()>> {
    let _ = channel::<()>;
    None
}

/// Sets (Some) or removes (None) the badge on the Dock icon. Does nothing outside macOS.
#[cfg(target_os = "macos")]
pub fn dock_badge(text: Option<&str>) {
    use objc2::MainThreadMarker;
    use objc2_app_kit::NSApplication;
    use objc2_foundation::NSString;

    // Only the main thread may touch the Dock icon; the window code runs there.
    let Some(mtm) = MainThreadMarker::new() else { return };
    let tile = NSApplication::sharedApplication(mtm).dockTile();
    match text {
        Some(t) => tile.setBadgeLabel(Some(&NSString::from_str(t))),
        None => tile.setBadgeLabel(None),
    }
}

#[cfg(not(target_os = "macos"))]
pub fn dock_badge(_text: Option<&str>) {}
