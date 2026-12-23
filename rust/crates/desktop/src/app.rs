use gpui::{
    App, Context, DragMoveEvent, Entity, ExternalPaths, FocusHandle, KeyBinding, PlatformInput,
    Window, actions, div, prelude::*, px,
};
use syncbridge_core::{Phone, user};

use crate::screens::{ClipboardScreen, ConnectScreen, FilesScreen, Screen};
use crate::theme;

actions!(syncbridge, [ToggleSidebar]);

pub fn bind_keys(cx: &mut App) {
    let shortcuts = if cfg!(target_os = "macos") {
        ["cmd-s", "cmd-b"]
    } else {
        ["ctrl-shift-s", "ctrl-b"]
    };
    cx.bind_keys(shortcuts.map(|keys| KeyBinding::new(keys, ToggleSidebar, None)));
}

/// The whole window: what's open, and how the sidebar looks.
pub struct SyncBridge {
    pub screen: Screen,
    pub connect: Entity<ConnectScreen>,
    pub files: Entity<FilesScreen>,
    pub clipboard: Entity<ClipboardScreen>,
    /// `None` until pairing is built.
    pub phone: Option<Phone>,
    pub collapsed: bool,
    /// Counts sidebar toggles, so each one starts a fresh animation.
    pub toggles: usize,
    focus: FocusHandle,
}

impl SyncBridge {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        let first_name = user::first_name();
        let first_name = first_name.as_deref();
        Self {
            screen: Screen::Connect,
            connect: cx.new(|_| ConnectScreen::new(first_name)),
            files: cx.new(|cx| FilesScreen::new(first_name, cx)),
            clipboard: cx.new(|cx| ClipboardScreen::new(first_name, cx)),
            phone: None,
            collapsed: false,
            toggles: 0,
            focus,
        }
    }

    pub fn open(&mut self, screen: Screen, cx: &mut Context<Self>) {
        self.screen = screen;
        cx.notify();
    }

    fn drop_files(&mut self, paths: &ExternalPaths, cx: &mut Context<Self>) {
        self.files
            .update(cx, |files, cx| files.add(paths.paths(), cx));
        self.open(Screen::Files, cx);
    }

    pub fn toggle_sidebar(&mut self, cx: &mut Context<Self>) {
        self.collapsed = !self.collapsed;
        self.toggles += 1;
        cx.notify();
    }
}

impl Render for SyncBridge {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = theme::light();

        div()
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, _: &ToggleSidebar, _, cx| this.toggle_sidebar(cx)))
            .size_full()
            .flex()
            .bg(theme.frame)
            .text_color(theme.text)
            .text_size(px(13.))
            .child(self.sidebar(cx))
            .child(self.pane())
            // Covers the whole window, so files can be dropped anywhere. Clicks pass through it.
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .drag_over::<ExternalPaths>(move |area, _, _, _| {
                        area.bg(theme.accent.opacity(0.12))
                    })
                    .on_drag_move(wake_pointer)
                    .on_drop(cx.listener(|this, paths, _, cx| this.drop_files(paths, cx))),
            )
    }
}

/// After a key press, GPUI treats nothing as hovered until the pointer moves, and files dragged in
/// from another app don't count as movement. Without this, dropping them would do nothing.
fn wake_pointer(event: &DragMoveEvent<ExternalPaths>, window: &mut Window, cx: &mut App) {
    if window.last_input_was_keyboard() {
        let moved = PlatformInput::MouseMove(event.event.clone());
        window.defer(cx, move |window, cx| {
            window.dispatch_event(moved, cx);
        });
    }
}
