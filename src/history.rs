use crate::store::Note;

// Bound the amount of text egui has to shape and cache in one frame,
// including when each note is the full 2,000 characters long.
const MAX_NOTES: usize = 32;
const MAX_TEXT_BYTES: usize = 16 * 1024;

#[derive(Default)]
pub struct History {
    query: String,
    pinned: bool,
    matches: Vec<usize>,
    // End positions in the filtered result, newest page first.
    page_ends: Vec<usize>,
    note_count: usize,
    pub page: usize,
}

impl History {
    pub fn refresh(&mut self, notes: &[Note], query: &str, pinned: bool) {
        if self.query == query && self.pinned == pinned && self.note_count == notes.len() {
            return;
        }
        if self.query != query || self.pinned != pinned {
            self.page = 0;
        }
        query.clone_into(&mut self.query);
        self.pinned = pinned;
        self.note_count = notes.len();
        self.matches.clear();
        if pinned || !query.is_empty() {
            let needle = query.to_lowercase();
            self.matches.extend(
                notes
                    .iter()
                    .enumerate()
                    .filter(|(_, n)| {
                        (!pinned || n.pinned)
                            && (needle.is_empty() || n.body.to_lowercase().contains(&needle))
                    })
                    .map(|(i, _)| i),
            );
        }
        self.page_ends.clear();
        let mut end = self.count();
        let mut bytes = 0;
        self.page_ends.push(end);
        for i in (0..end).rev() {
            let len = notes[self.index(i)].body.len();
            if end - i > MAX_NOTES || (i + 1 < end && bytes + len > MAX_TEXT_BYTES) {
                end = i + 1;
                self.page_ends.push(end);
                bytes = 0;
            }
            bytes += len;
        }
        self.page = self.page.min(self.last_page());
    }

    pub fn count(&self) -> usize {
        if self.pinned || !self.query.is_empty() {
            self.matches.len()
        } else {
            self.note_count
        }
    }

    pub fn last_page(&self) -> usize {
        self.page_ends.len().saturating_sub(1)
    }

    pub fn range(&self) -> std::ops::Range<usize> {
        let end = self.page_ends.get(self.page).copied().unwrap_or_default();
        let start = self
            .page_ends
            .get(self.page + 1)
            .copied()
            .unwrap_or_default();
        start..end
    }

    fn index(&self, i: usize) -> usize {
        self.matches.get(i).copied().unwrap_or(i)
    }

    pub fn indices(&self) -> impl Iterator<Item = usize> + '_ {
        self.range().map(|i| self.index(i))
    }

    pub fn invalidate(&mut self) {
        self.note_count = usize::MAX;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_notes_fit_the_text_budget_and_keep_exact_order() {
        let notes: Vec<_> = (0..300)
            .map(|n| Note {
                body: if n % 3 == 0 {
                    "é".repeat(2000)
                } else {
                    "x".repeat(2000)
                },
                pinned: n % 2 == 0,
                time: String::new(),
            })
            .collect();
        let mut view = History::default();
        for pinned in [false, true] {
            view.refresh(&notes, "", pinned);
            let mut seen = Vec::new();
            for page in (0..=view.last_page()).rev() {
                view.page = page;
                assert!(view.range().len() <= MAX_NOTES);
                assert!(
                    view.indices().map(|i| notes[i].body.len()).sum::<usize>() <= MAX_TEXT_BYTES
                );
                seen.extend(view.indices());
            }
            assert!(
                seen.into_iter()
                    .eq((0..notes.len()).filter(|&i| !pinned || notes[i].pinned))
            );
        }
    }

    #[test]
    fn paging_keeps_original_indices_for_pins_and_deletes() {
        let mut notes: Vec<_> = (0..100)
            .map(|n| Note {
                body: format!("Item {n}"),
                pinned: n % 2 == 0,
                time: String::new(),
            })
            .collect();
        let mut view = History::default();
        view.refresh(&notes, "", false);
        assert_eq!(view.count(), 100);
        assert!(view.indices().eq(68..100));
        view.page = view.last_page();
        assert!(view.indices().eq(0..4));
        view.refresh(&notes, "ITEM", true);
        assert_eq!(view.page, 0);
        assert_eq!(view.count(), 50);
        assert!(view.indices().eq((36..100).step_by(2)));
        view.page = 1;
        assert!(view.indices().eq((0..36).step_by(2)));
        notes[0].pinned = false;
        view.invalidate();
        view.refresh(&notes, "ITEM", true);
        assert_eq!(view.indices().next(), Some(2));
        notes.truncate(20);
        view.refresh(&notes, "ITEM", true);
        assert_eq!(view.page, 0);
        assert!(view.indices().eq((2..20).step_by(2)));
        view.refresh(&notes, "no results", false);
        assert_eq!(view.indices().next(), None);
    }
}
