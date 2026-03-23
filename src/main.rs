use std::collections::BTreeMap;
use zellij_tile::prelude::*;

#[derive(Default)]
struct SimpleTabBar {
    tabs: Vec<TabInfo>,
}

impl ZellijPlugin for SimpleTabBar {
    fn load(&mut self, _config: BTreeMap<String, String>) {
        request_permission(&[PermissionType::ReadApplicationState]);
        subscribe(&[EventType::TabUpdate]);
    }

    fn update(&mut self, event: Event) -> bool {
        match event {
            Event::TabUpdate(tabs) => {
                self.tabs = tabs;
                true
            }
            _ => false,
        }
    }

    fn render(&mut self, _rows: usize, cols: usize) {
        let mut tabs_str = String::new();
        for tab in &self.tabs {
            let num = tab.position + 1;
            if tab.active {
                // Dark blue matching focused border (#3d59a1)
                tabs_str.push_str(&format!("\u{1b}[1;38;2;61;89;161m {} \u{1b}[0m", num));
            } else {
                // Dim gray for inactive tabs
                tabs_str.push_str(&format!("\u{1b}[38;5;243m {} \u{1b}[0m", num));
            }
        }

        print!("{}", tabs_str);
    }
}

register_plugin!(SimpleTabBar);
