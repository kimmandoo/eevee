//! Human-only, in-memory navigation. Nothing in this panel enters the composer or a store.
use std::{
    cell::{Cell, RefCell},
    collections::VecDeque,
    ops::Range,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, TryRecvError},
    },
    thread,
};

use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::text::Span;
use unicode_segmentation::UnicodeSegmentation;

use crate::platform::browser::{self, MAX_URL, Page};

const HISTORY_PAGES: usize = 6;

struct Pending {
    result: Receiver<Result<Page, String>>,
    cancel: Arc<AtomicBool>,
    worker: Option<thread::JoinHandle<()>>,
    reload: bool,
}
impl Drop for Pending {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Release);
        // The transport checks cancellation while loading. Reap it before Ctrl+C
        // can exit the process and strand the isolated profile or its children.
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

#[derive(Default)]
struct Rows {
    width: u16,
    ranges: Vec<Range<usize>>,
}

pub(crate) struct Document {
    pub(crate) page: Page,
    pub(crate) selected: usize,
    scroll: Cell<usize>,
    height: Cell<usize>,
    rows: RefCell<Rows>,
}

impl Document {
    fn new(page: Page) -> Self {
        Self {
            page,
            selected: 0,
            scroll: Cell::new(0),
            height: Cell::new(1),
            rows: RefCell::default(),
        }
    }

    // Re-index once after a resize, not on every animation tick. Keep original text
    // intact, including whitespace in code blocks. Never split a displayed grapheme.
    pub(crate) fn visible_rows(&self, width: u16, height: u16, mut visit: impl FnMut(u16, &str)) {
        if width == 0 || height == 0 {
            return;
        }
        let mut rows = self.rows.borrow_mut();
        if rows.width != width {
            rows.width = width;
            rows.ranges.clear();
            let (mut start, mut cells, mut word_break) = (0, 0usize, None);
            for (offset, glyph) in self.page.text.grapheme_indices(true) {
                if matches!(glyph, "\n" | "\r\n") {
                    rows.ranges.push(start..offset);
                    (start, cells, word_break) = (offset + glyph.len(), 0, None);
                    continue;
                }
                let advance = Span::raw(glyph).width();
                if cells > 0 && cells + advance > usize::from(width) {
                    let (end, consumed) = word_break.take().unwrap_or((offset, cells));
                    rows.ranges.push(start..end);
                    start = end;
                    cells -= consumed;
                    // A full-width grapheme after a long unbroken word may need its own row.
                    if cells > 0 && cells + advance > usize::from(width) {
                        rows.ranges.push(start..offset);
                        start = offset;
                        cells = 0;
                    }
                }
                cells += advance;
                if glyph == " " {
                    word_break = Some((offset + glyph.len(), cells));
                }
            }
            rows.ranges.push(start..self.page.text.len());
        }
        self.height.set(height.into());
        let offset = self
            .scroll
            .get()
            .min(rows.ranges.len().saturating_sub(height.into()));
        self.scroll.set(offset);
        for (i, range) in rows
            .ranges
            .iter()
            .skip(offset)
            .take(height.into())
            .enumerate()
        {
            visit(i as u16, &self.page.text[range.clone()]);
        }
    }

    fn scroll(&self, key: KeyCode) {
        let max = self
            .rows
            .borrow()
            .ranges
            .len()
            .saturating_sub(self.height.get());
        let step = self.height.get().saturating_sub(1).max(1);
        let old = self.scroll.get();
        self.scroll.set(
            match key {
                KeyCode::Down => old.saturating_add(1),
                KeyCode::Up => old.saturating_sub(1),
                KeyCode::PageDown => old.saturating_add(step),
                KeyCode::PageUp => old.saturating_sub(step),
                KeyCode::Home => 0,
                KeyCode::End => max,
                _ => old,
            }
            .min(max),
        );
    }
}

pub struct Panel {
    pub(crate) address: String,
    pub(crate) cursor: usize,
    pub(crate) editing: bool,
    pub(crate) select_all: bool,
    pub(crate) document: Option<Document>,
    pub(crate) preview: bool,
    pub(crate) status: String,
    history: VecDeque<Document>,
    pending: Option<Pending>,
}

impl Panel {
    pub fn new(address: &str) -> Self {
        let mut panel = Self {
            address: String::new(),
            cursor: 0,
            editing: true,
            select_all: false,
            document: None,
            preview: true,
            status: String::new(),
            history: VecDeque::new(),
            pending: None,
        };
        panel.paste(address);
        panel
    }

    pub fn loading(&self) -> bool {
        self.pending.is_some()
    }

    pub fn poll(&mut self) -> bool {
        let Some(pending) = &self.pending else {
            return false;
        };
        let result = match pending.result.try_recv() {
            Ok(result) => result,
            Err(TryRecvError::Empty) => return false,
            Err(TryRecvError::Disconnected) => {
                Err("Chromium worker stopped before returning a page.".into())
            }
        };
        let reload = pending.reload;
        self.pending = None;
        match result {
            Ok(page) => self.loaded(page, reload),
            Err(error) => {
                self.status = error;
                self.editing = self.document.is_none();
            }
        }
        true
    }

    fn loaded(&mut self, page: Page, reload: bool) {
        self.address.clone_from(&page.url);
        self.cursor = self.address.len();
        if let Some(previous) = self.document.replace(Document::new(page))
            && !reload
        {
            if self.history.len() == HISTORY_PAGES {
                self.history.pop_front();
            }
            self.history.push_back(previous);
        }
        self.editing = false;
        self.select_all = false;
        self.status.clear();
    }

    fn load(&mut self, address: Result<String, String>, reload: bool) {
        if self.loading() {
            return;
        }
        let url = match address {
            Ok(url) => url,
            Err(error) => {
                self.status = error;
                return;
            }
        };
        let (tx, result) = mpsc::sync_channel(1);
        let cancel = Arc::new(AtomicBool::new(false));
        let flag = Arc::clone(&cancel);
        self.address.clone_from(&url);
        self.cursor = self.address.len();
        self.select_all = false;
        match thread::Builder::new()
            .name("browser-capture".into())
            .spawn(move || {
                let result = browser::capture(&url, &flag);
                let _ = tx.send(result);
            }) {
            Ok(worker) => {
                self.pending = Some(Pending {
                    result,
                    cancel,
                    worker: Some(worker),
                    reload,
                });
                self.editing = false;
                self.status = "Loading in Chromium...".into();
            }
            Err(_) => self.status = "Could not start the Chromium worker.".into(),
        }
    }

    pub fn paste(&mut self, text: &str) {
        if !self.editing || self.loading() || text.is_empty() {
            return;
        }
        let kept = if self.select_all {
            0
        } else {
            self.address.len()
        };
        if text.len() > MAX_URL.saturating_sub(kept) {
            self.status = format!("Address too long ({MAX_URL} bytes maximum); input unchanged.");
            return;
        }
        if text.chars().any(|c| c == '\n' || !super::safe_character(c)) {
            self.status = "Use a single address without hidden controls; input unchanged.".into();
            return;
        }
        if self.select_all {
            self.address.clear();
            self.cursor = 0;
            self.select_all = false;
        }
        self.address.insert_str(self.cursor, text);
        self.cursor += text.len();
        self.snap_cursor();
        self.status.clear();
    }

    fn snap_cursor(&mut self) {
        if self.cursor < self.address.len() {
            self.cursor = self
                .address
                .grapheme_indices(true)
                .map(|(i, _)| i)
                .find(|&i| i >= self.cursor)
                .unwrap_or(self.address.len());
        }
    }

    fn edit(&mut self, key: KeyCode) {
        if self.select_all && matches!(key, KeyCode::Delete | KeyCode::Backspace) {
            self.select_all = false;
            self.address.clear();
            self.cursor = 0;
            return;
        }
        let previous = || {
            self.address[..self.cursor]
                .grapheme_indices(true)
                .next_back()
                .map_or(0, |(i, _)| i)
        };
        let next = || {
            self.cursor
                + self.address[self.cursor..]
                    .graphemes(true)
                    .next()
                    .map_or(0, str::len)
        };
        match key {
            KeyCode::Char(c) => {
                self.paste(c.encode_utf8(&mut [0; 4]));
                return;
            }
            KeyCode::Home => self.cursor = 0,
            KeyCode::End => self.cursor = self.address.len(),
            KeyCode::Left => self.cursor = if self.select_all { 0 } else { previous() },
            KeyCode::Right => {
                self.cursor = if self.select_all {
                    self.address.len()
                } else {
                    next()
                }
            }
            KeyCode::Backspace => {
                let i = previous();
                self.address.replace_range(i..self.cursor, "");
                self.cursor = i;
                self.snap_cursor();
            }
            KeyCode::Delete => {
                let end = next();
                self.address.replace_range(self.cursor..end, "");
                self.snap_cursor();
            }
            _ => return,
        }
        self.select_all = false;
        self.status.clear();
    }

    pub(super) fn scroll_lines(&self, lines: i32) -> bool {
        let Some(doc) = &self.document else {
            return false;
        };
        let old = doc.scroll.get();
        let max = doc
            .rows
            .borrow()
            .ranges
            .len()
            .saturating_sub(doc.height.get());
        let next = old.saturating_add_signed(lines as isize).min(max);
        doc.scroll.set(next);
        old != next
    }

    pub fn key(&mut self, key: KeyEvent) -> bool {
        if key.kind == KeyEventKind::Release {
            return false;
        }
        if key.code == KeyCode::Esc {
            self.pending = None;
            return true;
        }
        // VT can encode Backspace as BS (Ctrl+H) rather than DEL.
        let key = if key.code == KeyCode::Char('h') && key.modifiers == KeyModifiers::CONTROL {
            KeyEvent {
                code: KeyCode::Backspace,
                modifiers: KeyModifiers::NONE,
                ..key
            }
        } else {
            key
        };
        if key.modifiers == KeyModifiers::CONTROL {
            if !self.loading()
                && (key.code == KeyCode::Char('l')
                    || (self.editing && key.code == KeyCode::Char('a')))
            {
                self.editing = true;
                self.select_all = true;
                self.cursor = self.address.len();
            }
            return false;
        }
        if !(key.modifiers - KeyModifiers::SHIFT).is_empty() {
            return false;
        }
        if self.editing {
            match key.code {
                KeyCode::Enter if key.kind == KeyEventKind::Press => {
                    self.load(browser::validate_url(&self.address), false)
                }
                KeyCode::Tab | KeyCode::BackTab if self.document.is_some() => {
                    self.editing = false;
                    self.select_all = false;
                }
                code => self.edit(code),
            }
            return false;
        }
        let loading = self.loading();
        let Some(doc) = &mut self.document else {
            return false;
        };
        let count = doc.page.links.len();
        match key.code {
            KeyCode::Down
            | KeyCode::Up
            | KeyCode::PageDown
            | KeyCode::PageUp
            | KeyCode::Home
            | KeyCode::End => doc.scroll(key.code),
            _ if loading || key.kind != KeyEventKind::Press => {}
            KeyCode::BackTab if count > 0 => doc.selected = (doc.selected + count - 1) % count,
            KeyCode::Tab if count > 0 => {
                doc.selected = if key.modifiers.contains(KeyModifiers::SHIFT) {
                    (doc.selected + count - 1) % count
                } else {
                    (doc.selected + 1) % count
                };
            }
            KeyCode::Enter => {
                if let Some((_, target)) = doc.page.links.get(doc.selected) {
                    let url = browser::validate_url(target);
                    self.load(url, false);
                }
            }
            KeyCode::Char('b') | KeyCode::Backspace => {
                if let Some(previous) = self.history.pop_back() {
                    self.address.clone_from(&previous.page.url);
                    self.cursor = self.address.len();
                    self.document = Some(previous);
                    self.status.clear();
                } else {
                    self.status = "No previous document.".into();
                }
            }
            KeyCode::Char('o') => {
                self.status = match browser::open_original(&doc.page.url) {
                    Ok(()) => "Sent the loaded page to your system browser.".into(),
                    Err(error) => error,
                };
            }
            KeyCode::Char('r') => {
                let url = browser::validate_url(&doc.page.url);
                self.load(url, true);
            }
            KeyCode::Char('v') => self.preview = !self.preview,
            _ => {}
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn press(panel: &mut Panel, code: KeyCode) -> bool {
        panel.key(KeyEvent::new(code, KeyModifiers::NONE))
    }

    fn page(n: usize) -> Page {
        Page {
            url: format!("https://example.org/{n}"),
            title: format!("Page {n}"),
            text: "First\nSecond\nThird\nFourth".into(),
            links: vec![
                ("One".into(), "https://example.org/1".into()),
                ("Two".into(), "https://example.org/2".into()),
            ],
            image: image::RgbImage::new(1, 1),
        }
    }

    fn channel(panel: &mut Panel) -> (mpsc::Sender<Result<Page, String>>, Arc<AtomicBool>) {
        let (tx, result) = mpsc::channel();
        let cancel = Arc::new(AtomicBool::new(false));
        panel.pending = Some(Pending {
            result,
            cancel: Arc::clone(&cancel),
            worker: None,
            reload: false,
        });
        (tx, cancel)
    }

    #[test]
    fn address_is_inert_bounded_and_edited_as_graphemes() {
        let mut panel = Panel::new("https://example.org/");
        assert!(!panel.loading());
        panel.key(KeyEvent::new(KeyCode::Char('l'), KeyModifiers::CONTROL));
        panel.paste("aか\u{3099}👩‍💻z");
        press(&mut panel, KeyCode::Left);
        press(&mut panel, KeyCode::Backspace);
        assert_eq!(panel.address, "aか\u{3099}z");
        press(&mut panel, KeyCode::Left);
        press(&mut panel, KeyCode::Delete);
        assert_eq!(panel.address, "az");
        panel.paste("evil\u{202e}url");
        panel.paste("x\nhttps://other.example");
        panel.paste(&"x".repeat(MAX_URL));
        assert_eq!(panel.address, "az");
        assert!(!panel.loading());
        assert!(!panel.poll());
    }

    #[test]
    fn back_restores_link_and_reading_position_without_network() {
        let mut panel = Panel::new("");
        panel.loaded(page(0), false);
        panel
            .document
            .as_ref()
            .unwrap()
            .visible_rows(12, 2, |_, _| {});
        press(&mut panel, KeyCode::Tab);
        press(&mut panel, KeyCode::PageDown);
        panel.loaded(page(1), false);
        panel.loaded(page(1), true);
        press(&mut panel, KeyCode::Char('b'));
        let doc = panel.document.as_ref().unwrap();
        assert_eq!(doc.selected, 1);
        assert_eq!(doc.scroll.get(), 1);
        assert_eq!(doc.page.url, panel.address);
        assert!(panel.history.is_empty() && !panel.loading());
        press(&mut panel, KeyCode::BackTab);
        assert_eq!(panel.document.as_ref().unwrap().selected, 0);
    }
    #[test]
    fn wheel_scrolls_only_the_loaded_document_and_clamps_at_both_ends() {
        let mut panel = Panel::new("");
        assert!(!panel.scroll_lines(3));
        panel.loaded(page(0), false);
        let doc = panel.document.as_ref().unwrap();
        doc.visible_rows(20, 1, |_, _| {});
        assert!(panel.scroll_lines(3));
        let mut visible = String::new();
        doc.visible_rows(20, 1, |_, row| visible.push_str(row));
        assert_eq!(visible, "Fourth");
        assert!(!panel.scroll_lines(3));
        assert!(panel.scroll_lines(-3));
        assert_eq!(doc.selected, 0);
        assert!(!panel.loading());
    }

    #[test]
    fn errors_and_blocked_urls_keep_the_last_readable_page() {
        let mut panel = Panel::new("");
        panel.loaded(page(0), false);
        panel.key(KeyEvent::new(KeyCode::Char('l'), KeyModifiers::CONTROL));
        panel.paste("file:///tmp/test");
        press(&mut panel, KeyCode::Enter);
        assert!(!panel.status.is_empty() && !panel.loading());
        let (tx, _) = channel(&mut panel);
        tx.send(Err("Chromium unavailable".into())).unwrap();
        assert!(panel.poll());
        assert!(!panel.poll());
        assert_eq!(panel.status, "Chromium unavailable");
        assert_eq!(panel.document.as_ref().unwrap().page.title, "Page 0");
        assert!(panel.history.is_empty());
    }

    #[test]
    fn drawer_close_and_drop_cancel_and_disconnect_the_capture() {
        for escape in [true, false] {
            let mut panel = Panel::new("");
            let (tx, cancel) = channel(&mut panel);
            if escape {
                assert!(press(&mut panel, KeyCode::Esc));
            }
            drop(panel);
            assert!(cancel.load(Ordering::Acquire));
            assert!(tx.send(Ok(page(1))).is_err());
            assert!(!Panel::new("").poll());
        }
    }

    #[test]
    fn history_is_bounded_and_resize_clamps_scroll() {
        let mut panel = Panel::new("");
        for n in 0..=HISTORY_PAGES + 3 {
            panel.loaded(page(n), false);
        }
        assert_eq!(panel.history.len(), HISTORY_PAGES);
        let doc = panel.document.as_ref().unwrap();
        doc.visible_rows(3, 1, |_, _| {});
        doc.scroll(KeyCode::End);
        let mut visible = Vec::new();
        doc.visible_rows(16, 6, |_, row| visible.push(row.to_owned()));
        assert_eq!(visible, ["First", "Second", "Third", "Fourth"]);
        assert_eq!(doc.scroll.get(), 0);
    }
}
