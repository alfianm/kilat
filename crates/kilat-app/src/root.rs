//! Window utama: sidebar (dock kiri), area editor, status bar.

use std::time::{Instant, SystemTime, UNIX_EPOCH};

use anyhow::Result;
use gpui_kit::component::{
    ActiveTheme as _, h_resizable, resizable_panel, status_bar::StatusBar, v_flex,
};
use gpui_kit::*;
use kilat_workspace::Workspace;

use crate::{
    ToggleSidebar,
    file_tree::{FileTreeEvent, FileTreeView},
};

const SIDEBAR_WIDTH: f32 = 240.;

pub struct KilatWindow {
    workspace: Option<Workspace>,
    file_tree: Entity<FileTreeView>,
    sidebar_open: bool,
    _subscriptions: Vec<Subscription>,
}

pub fn open_main_window(
    workspace: Option<Workspace>,
    started: Instant,
    cx: &mut App,
) -> Result<()> {
    let bounds = Bounds::centered(None, size(px(1280.), px(800.)), cx);
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        window_min_size: Some(size(px(640.), px(400.))),
        titlebar: Some(TitlebarOptions {
            title: Some(window_title(workspace.as_ref()).into()),
            ..Default::default()
        }),
        ..Default::default()
    };

    gpui_kit::open_window(options, cx, move |window, cx| {
        cx.new(|cx| KilatWindow::new(workspace, started, window, cx))
    })?;
    tracing::debug!(ms = started.elapsed().as_millis(), "window dibuka");
    cx.activate(true);
    Ok(())
}

fn window_title(workspace: Option<&Workspace>) -> String {
    workspace
        .map(|ws| format!("{} — Kilat", ws.name()))
        .unwrap_or_else(|| "Kilat".to_string())
}

impl KilatWindow {
    fn new(
        workspace: Option<Workspace>,
        started: Instant,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.on_next_frame(window, move |_, _, _| log_startup(started));
        let file_tree = cx.new(|cx| FileTreeView::new(workspace.clone(), cx));
        let subscriptions = vec![cx.subscribe_in(&file_tree, window, Self::on_file_tree_event)];
        Self {
            workspace,
            file_tree,
            sidebar_open: true,
            _subscriptions: subscriptions,
        }
    }

    fn on_file_tree_event(
        &mut self,
        _: &Entity<FileTreeView>,
        event: &FileTreeEvent,
        _: &mut Window,
        _: &mut Context<Self>,
    ) {
        match event {
            FileTreeEvent::Open { path, permanent } => {
                tracing::info!(path = %path.display(), permanent, "buka file");
            }
        }
    }

    fn toggle_sidebar(&mut self, _: &ToggleSidebar, _: &mut Window, cx: &mut Context<Self>) {
        self.sidebar_open = !self.sidebar_open;
        cx.notify();
    }
}

/// Dicetak sekali saat frame pertama selesai dirender. `script/measure.sh`
/// membaca `startup_ms` dan `ready_epoch_ms` dari baris ini.
fn log_startup(started: Instant) {
    let startup_ms = started.elapsed().as_millis();
    let ready_epoch_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or_default();
    tracing::info!(startup_ms, ready_epoch_ms, "first frame ready");
}

impl Render for KilatWindow {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        tracing::trace!("render KilatWindow");
        let theme = cx.theme();
        let root_label: SharedString = self
            .workspace
            .as_ref()
            .map(|ws| ws.root().display().to_string())
            .unwrap_or_else(|| "Tidak ada folder terbuka".to_string())
            .into();

        v_flex()
            .id("kilat-root")
            .key_context("KilatWindow")
            .on_action(cx.listener(Self::toggle_sidebar))
            .size_full()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(
                div().flex_1().min_h_0().w_full().child(
                    h_resizable("kilat-main")
                        .child(
                            resizable_panel()
                                .size(px(SIDEBAR_WIDTH))
                                .size_range(px(160.)..px(600.))
                                .visible(self.sidebar_open)
                                .child(self.file_tree.clone()),
                        )
                        .child(
                            resizable_panel().child(
                                div()
                                    .id("editor-area")
                                    .size_full()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_color(theme.muted_foreground)
                                    .child("Kilat"),
                            ),
                        ),
                ),
            )
            .child(
                StatusBar::new()
                    .left(root_label)
                    .right(concat!("Kilat ", env!("CARGO_PKG_VERSION"))),
            )
    }
}

#[cfg(test)]
mod tests {
    use kilat_workspace::Workspace;

    use super::window_title;

    #[test]
    fn title_uses_folder_name() {
        assert_eq!(window_title(None), "Kilat");
        let dir = std::env::temp_dir().join(format!("proyek-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let ws = Workspace::open(&dir, true).unwrap();
        assert_eq!(window_title(Some(&ws)), format!("{} — Kilat", ws.name()));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
