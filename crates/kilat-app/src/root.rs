//! Window utama: sidebar (dock kiri), area editor, status bar.

use std::{
    path::PathBuf,
    time::{Instant, SystemTime, UNIX_EPOCH},
};

use anyhow::Result;
use gpui_kit::component::{
    ActiveTheme as _, h_resizable, resizable_panel, status_bar::StatusBar, v_flex,
};
use gpui_kit::*;

use crate::ToggleSidebar;

const SIDEBAR_WIDTH: f32 = 240.;

pub struct KilatWindow {
    workspace_root: Option<PathBuf>,
    sidebar_open: bool,
}

pub fn open_main_window(
    workspace_root: Option<PathBuf>,
    started: Instant,
    cx: &mut App,
) -> Result<()> {
    let bounds = Bounds::centered(None, size(px(1280.), px(800.)), cx);
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        window_min_size: Some(size(px(640.), px(400.))),
        titlebar: Some(TitlebarOptions {
            title: Some(window_title(workspace_root.as_ref()).into()),
            ..Default::default()
        }),
        ..Default::default()
    };

    gpui_kit::open_window(options, cx, move |window, cx| {
        cx.new(|cx| KilatWindow::new(workspace_root, started, window, cx))
    })?;
    tracing::debug!(ms = started.elapsed().as_millis(), "window dibuka");
    cx.activate(true);
    Ok(())
}

fn window_title(root: Option<&PathBuf>) -> String {
    root.and_then(|path| path.file_name())
        .map(|name| format!("{} — Kilat", name.to_string_lossy()))
        .unwrap_or_else(|| "Kilat".to_string())
}

impl KilatWindow {
    fn new(
        workspace_root: Option<PathBuf>,
        started: Instant,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.on_next_frame(window, move |_, _, _| log_startup(started));
        Self {
            workspace_root,
            sidebar_open: true,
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
            .workspace_root
            .as_ref()
            .map(|path| path.display().to_string())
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
                                .child(
                                    div()
                                        .id("sidebar")
                                        .size_full()
                                        .bg(theme.sidebar)
                                        .text_color(theme.sidebar_foreground)
                                        .p_2()
                                        .text_sm()
                                        .child("Explorer"),
                                ),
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
    use std::path::PathBuf;

    use super::window_title;

    #[test]
    fn title_uses_folder_name() {
        assert_eq!(window_title(None), "Kilat");
        let path = PathBuf::from("/tmp/proyek");
        assert_eq!(window_title(Some(&path)), "proyek — Kilat");
    }
}
