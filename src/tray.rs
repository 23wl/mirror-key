//! System tray icon and menu. Windows only; a stub is used elsewhere.

pub enum TrayAction {
    Open,
    ToggleMirror,
    Quit,
}

#[cfg(windows)]
mod imp {
    use super::TrayAction;
    use crate::icon;
    use tray_icon::menu::{Menu, MenuEvent, MenuId, MenuItem, PredefinedMenuItem};
    use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

    const ID_OPEN: &str = "mirror-key-open";
    const ID_TOGGLE: &str = "mirror-key-toggle";
    const ID_QUIT: &str = "mirror-key-quit";

    pub struct Tray {
        icon: TrayIcon,
    }

    pub fn create() -> Option<Tray> {
        let menu = Menu::new();
        let open = MenuItem::with_id(MenuId::new(ID_OPEN), "Open Mirror Key", true, None);
        let toggle = MenuItem::with_id(
            MenuId::new(ID_TOGGLE),
            "Pause or resume mirror (Ctrl+Alt+M)",
            true,
            None,
        );
        let quit = MenuItem::with_id(MenuId::new(ID_QUIT), "Quit Mirror Key", true, None);
        menu.append(&open).ok()?;
        menu.append(&toggle).ok()?;
        menu.append(&PredefinedMenuItem::separator()).ok()?;
        menu.append(&quit).ok()?;

        let icon_rgba = icon::rgba(32);
        let tray_icon = Icon::from_rgba(icon_rgba, 32, 32).ok()?;
        let icon = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip("Mirror Key")
            .with_icon(tray_icon)
            // Left click opens the window; right click opens the menu.
            .with_menu_on_left_click(false)
            .with_menu_on_right_click(true)
            .build()
            .ok()?;
        Some(Tray { icon })
    }

    impl Tray {
        pub fn set_tooltip(&self, text: &str) {
            let _ = self.icon.set_tooltip(Some(text));
        }

        pub fn poll(&self) -> Vec<TrayAction> {
            let mut actions = Vec::new();
            while let Ok(event) = MenuEvent::receiver().try_recv() {
                let id = event.id.0.as_str();
                if id == ID_OPEN {
                    actions.push(TrayAction::Open);
                } else if id == ID_TOGGLE {
                    actions.push(TrayAction::ToggleMirror);
                } else if id == ID_QUIT {
                    actions.push(TrayAction::Quit);
                }
            }
            while let Ok(event) = tray_icon::TrayIconEvent::receiver().try_recv() {
                if let tray_icon::TrayIconEvent::Click {
                    button: tray_icon::MouseButton::Left,
                    button_state: tray_icon::MouseButtonState::Up,
                    ..
                } = event
                {
                    actions.push(TrayAction::Open);
                }
            }
            actions
        }
    }
}

#[cfg(not(windows))]
mod imp {
    use super::TrayAction;

    pub struct Tray;

    pub fn create() -> Option<Tray> {
        None
    }

    impl Tray {
        pub fn set_tooltip(&self, _text: &str) {}

        pub fn poll(&self) -> Vec<TrayAction> {
            Vec::new()
        }
    }
}

pub use imp::{create, Tray};
