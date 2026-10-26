use gpui_kit::component::highlighter::LanguageRegistry;
use gpui_kit::{
    Context, IntoElement, ParentElement as _, Render, Styled as _, TestAppContext, Window, div, px,
};
use kilat_syntax::LanguageId;

use crate::{CodeEditorBackend, CursorPosition, EditorBackend, EditorOptions};

struct Host {
    backend: CodeEditorBackend,
}

impl Render for Host {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .child(self.backend.element("Menlo".into(), px(13.), cx))
    }
}

#[gpui_kit::test]
fn backend_roundtrip_text_cursor_and_read_only(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let (host, cx) = cx.add_window_view(|window, cx| Host {
        backend: CodeEditorBackend::new(&EditorOptions::default(), window, cx),
    });
    let backend = host.read_with(cx, |host, _| host.backend.clone());

    cx.update(|window, cx| {
        backend.set_text(
            "fn main() {\n    let x = 1;\n}\n",
            LanguageId::Rust,
            window,
            cx,
        );
    });
    cx.run_until_parked();
    cx.update(|window, cx| {
        assert_eq!(backend.text(cx), "fn main() {\n    let x = 1;\n}\n");
        assert_eq!(backend.state().read(cx).language_name().as_ref(), "rust");

        backend.set_cursor(CursorPosition { line: 1, column: 4 }, window, cx);
        assert_eq!(backend.cursor(cx), CursorPosition { line: 1, column: 4 });

        assert!(!backend.is_read_only(cx));
        backend.set_read_only(true, cx);
        assert!(backend.is_read_only(cx));
    });
}

#[gpui_kit::test]
fn kilat_queries_are_registered(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    crate::register_languages();
    for language in kilat_syntax::all_languages() {
        if !language.has_grammar() {
            continue;
        }
        let config = LanguageRegistry::singleton()
            .language(language.name)
            .unwrap_or_else(|| panic!("{} tidak terdaftar", language.name));
        assert_eq!(
            config.highlights.as_ref(),
            language.highlights,
            "{}",
            language.name
        );
        assert_eq!(
            config.injections.as_ref(),
            language.injections,
            "{}",
            language.name
        );
    }
}
