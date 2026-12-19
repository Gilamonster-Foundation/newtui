use crate::MarkdownEditor;
use content_addressable::RawContentId;
use newtui::Key;
use ratatui::{layout::Rect, text::Text, Frame};
use scrybe_ratatui::{render_source, view::wrapped_height, MarkdownView, MarkdownViewState};

/// The editor is the only source of truth in both modes.
pub struct MarkdownDoc {
    pub(crate) editor: MarkdownEditor,
    pub(crate) saved: RawContentId,
    pub(crate) current: RawContentId,
    cache: Option<(RawContentId, Text<'static>)>,
    view: MarkdownViewState,
    width: Option<u16>,
}

impl MarkdownDoc {
    pub fn new(source: &str) -> Self {
        let current = RawContentId::from_content(source.as_bytes());
        Self {
            editor: MarkdownEditor::new(source),
            saved: current,
            current,
            cache: None,
            view: MarkdownViewState::new(0),
            width: None,
        }
    }

    pub fn source(&self) -> &str {
        self.editor.source()
    }
    pub fn cursor(&self) -> usize {
        self.editor.cursor()
    }
    pub fn scroll(&self) -> u16 {
        self.view.scroll()
    }

    fn prepare(&mut self) {
        if self
            .cache
            .as_ref()
            .is_none_or(|(id, _)| *id != self.current)
        {
            let text = render_source(self.source());
            let rows = self
                .width
                .map_or(text.lines.len(), |w| wrapped_height(&text, w));
            self.view.set_line_count(rows);
            self.cache = Some((self.current, text));
        }
    }

    /// Parse on demand. Repeated calls for the same bytes reuse the styled text.
    pub fn rendered(&mut self) -> &Text<'static> {
        self.prepare();
        &self.cache.as_ref().unwrap().1
    }

    pub(crate) fn reload(&mut self, source: &str) {
        self.editor = MarkdownEditor::new(source);
        self.current = RawContentId::from_content(source.as_bytes());
        self.saved = self.current;
        self.prepare();
    }

    pub(crate) fn navigate(&mut self, key: Key) {
        match key {
            Key::Home => self.view.scroll_to_top(),
            Key::End => self.view.scroll_to_bottom(),
            Key::PageUp | Key::PageDown => self.view.page(key == Key::PageDown),
            Key::Up => self.view.scroll_by(-1),
            Key::Down => self.view.scroll_by(1),
            _ => {}
        }
    }

    pub(crate) fn view(&mut self, frame: &mut Frame<'_>, area: Rect) {
        if area.is_empty() {
            return;
        }
        self.width = Some(area.width);
        self.prepare();
        frame.render_stateful_widget(
            MarkdownView::new(&self.cache.as_ref().unwrap().1),
            area,
            &mut self.view,
        );
    }
}
