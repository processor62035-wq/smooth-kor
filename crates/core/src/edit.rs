//! A single-line text field without the drawing. Positions count characters, not bytes.

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TextBox {
    pub text: String,
    pub caret: usize,
    /// The other end of the selection.
    pub anchor: usize,
    // Original text and selection, restored on each preedit update or cancellation.
    composition: Option<(String, usize, usize)>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Move {
    Left,
    Right,
    WordLeft,
    WordRight,
    Start,
    End,
}

impl TextBox {
    pub fn new(text: &str) -> Self {
        let n = text.chars().count();
        Self { text: text.into(), caret: n, anchor: n, composition: None }
    }
    /// Replace the current IME preedit without appending successive Hangul syllable states.
    pub fn compose(&mut self, text: &str, cursor: usize) {
        self.cancel_composition();
        let original = (self.text.clone(), self.caret, self.anchor);
        let start = self.selection().0;
        self.insert(text);
        self.caret = start + cursor.min(self.caret - start);
        self.anchor = self.caret;
        self.composition = Some(original);
    }
    pub fn composition_range(&self) -> Option<(usize, usize)> {
        let (text, caret, anchor) = self.composition.as_ref()?;
        let start = (*caret).min(*anchor);
        let removed = caret.abs_diff(*anchor);
        Some((start, start + self.len() - (text.chars().count() - removed)))
    }
    pub fn cancel_composition(&mut self) {
        if let Some((text, caret, anchor)) = self.composition.take() {
            (self.text, self.caret, self.anchor) = (text, caret, anchor);
        }
    }
    pub fn commit_composition(&mut self, text: &str) {
        self.cancel_composition();
        self.insert(text);
    }
    /// Keep the visible preedit when leaving the field or moving its caret.
    pub fn finish_composition(&mut self) {
        self.composition = None;
    }
    pub fn len(&self) -> usize {
        self.text.chars().count()
    }
    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
    }
    pub fn set(&mut self, text: &str) {
        *self = Self::new(text);
    }
    pub fn selection(&self) -> (usize, usize) {
        (self.caret.min(self.anchor), self.caret.max(self.anchor))
    }
    pub fn selected(&self) -> String {
        let (a, b) = self.selection();
        self.text.chars().skip(a).take(b - a).collect()
    }
    /// The text before a position, for measuring.
    pub fn before(&self, at: usize) -> String {
        self.text.chars().take(at).collect()
    }
    fn replace(&mut self, a: usize, b: usize, with: &str) {
        let tail: String = self.text.chars().skip(b).collect();
        self.text = self.before(a) + with + &tail;
        self.caret = a + with.chars().count();
        self.anchor = self.caret;
    }
    pub fn insert(&mut self, s: &str) {
        // One line only: pasted line breaks become spaces.
        let clean: String = s.trim_end_matches(['\r', '\n']).replace("\r\n", " ").chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
        let (a, b) = self.selection();
        // Nothing that is typed here is longer; a whole log pasted by mistake is.
        const MOST: usize = 2000;
        let clean: String = clean.chars().take(MOST.saturating_sub(self.len() - (b - a))).collect();
        self.replace(a, b, &clean);
    }
    fn to(&self, m: Move) -> usize {
        let c: Vec<char> = self.text.chars().collect();
        let mut i = self.caret;
        match m {
            Move::Left => i.saturating_sub(1),
            Move::Right => (i + 1).min(c.len()),
            Move::Start => 0,
            Move::End => c.len(),
            Move::WordLeft => {
                while i > 0 && c[i - 1].is_whitespace() {
                    i -= 1;
                }
                while i > 0 && !c[i - 1].is_whitespace() {
                    i -= 1;
                }
                i
            }
            Move::WordRight => {
                while i < c.len() && !c[i].is_whitespace() {
                    i += 1;
                }
                while i < c.len() && c[i].is_whitespace() {
                    i += 1;
                }
                i
            }
        }
    }
    pub fn go(&mut self, m: Move, select: bool) {
        let (a, b) = self.selection();
        self.caret = match m {
            // Arrow keys drop a selection at its edge.
            Move::Left if !select && a != b => a,
            Move::Right if !select && a != b => b,
            _ => self.to(m),
        };
        if !select {
            self.anchor = self.caret;
        }
    }
    pub fn place(&mut self, at: usize, select: bool) {
        self.caret = at.min(self.len());
        if !select {
            self.anchor = self.caret;
        }
    }
    pub fn select_all(&mut self) {
        (self.anchor, self.caret) = (0, self.len());
    }
    /// Delete the selection, or what `m` jumps over.
    pub fn delete(&mut self, m: Move) {
        let (a, b) = self.selection();
        if a != b {
            return self.replace(a, b, "");
        }
        let t = self.to(m);
        self.replace(t.min(self.caret), t.max(self.caret), "");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hangul_composition_replaces_preedit_and_commits_once() {
        let mut t = TextBox::new("앱 검색");
        t.place(1, false);
        for text in ["ㅎ", "하", "한"] {
            t.compose(text, 1);
        }
        assert_eq!(t.text, "앱한 검색");
        assert_eq!(t.composition_range(), Some((1, 2)));
        t.commit_composition("한");
        t.cancel_composition(); // WM_IME_ENDCOMPOSITION after a result must keep it.
        assert_eq!(t.text, "앱한 검색");
        t.compose("ㄱ", 1);
        t.compose("글", 1);
        t.commit_composition("글");
        assert_eq!(t.text, "앱한글 검색");
        t.delete(Move::Left);
        assert_eq!(t.text, "앱한 검색");
    }
    #[test]
    fn cancelled_composition_restores_selection_and_unicode() {
        let mut t = TextBox::new("한글🙂");
        t.select_all();
        t.compose("가", 1);
        t.compose("각", 1);
        assert_eq!(t.text, "각");
        t.cancel_composition();
        assert_eq!(t.selected(), "한글🙂");
        t.commit_composition("검색");
        assert_eq!(t.text, "검색");
    }
    #[test]
    fn typing_and_deleting_polish() {
        let mut t = TextBox::default();
        for s in ["ż", "ó", "ł", "w", "\n"] {
            t.insert(s);
        }
        assert_eq!((t.text.as_str(), t.caret), ("żółw", 4));
        t.delete(Move::Left);
        t.go(Move::Start, false);
        t.delete(Move::Right);
        assert_eq!((t.text.as_str(), t.caret), ("ół", 0));
    }
    #[test]
    fn selections() {
        let mut t = TextBox::new("one two three");
        t.go(Move::WordLeft, true);
        assert_eq!(t.selected(), "three");
        t.insert("3");
        assert_eq!(t.text, "one two 3");
        t.select_all();
        t.go(Move::Left, false);
        assert_eq!((t.caret, t.selected().as_str()), (0, ""));
        t.go(Move::WordRight, false);
        assert_eq!(t.caret, 4);
        t.delete(Move::WordRight);
        assert_eq!(t.text, "one 3");
        t.insert("a\r\nb");
        assert_eq!(t.text, "one a b3");
    }
}
