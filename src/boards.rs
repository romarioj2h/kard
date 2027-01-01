use crate::app::KardApp;
use crate::model::*;

impl KardApp {
    pub(crate) fn board_index(&self, id: BoardId) -> Option<usize> {
        self.boards.iter().position(|board| board.id == id)
    }

    pub(crate) fn current_board_index(&self) -> Option<usize> {
        self.current_board_id.and_then(|id| self.board_index(id))
    }

    pub(crate) fn current_board(&self) -> Option<&Board> {
        self.current_board_index().map(|index| &self.boards[index])
    }

    pub(crate) fn current_board_mut(&mut self) -> Option<&mut Board> {
        let index = self.current_board_index()?;
        self.boards.get_mut(index)
    }

    pub(crate) fn current_lists(&self) -> &[List] {
        self.current_board()
            .map(|board| board.lists.as_slice())
            .unwrap_or(&[])
    }

    pub(crate) fn current_lists_mut(&mut self) -> Option<&mut Vec<List>> {
        self.current_board_mut().map(|board| &mut board.lists)
    }

    pub(crate) fn archived_count_for_current_board(&self) -> usize {
        let Some(board_id) = self.current_board_id else {
            return 0;
        };
        self.archive
            .iter()
            .filter(|card| card.board_id == Some(board_id) || card.board_id.is_none())
            .count()
    }

    pub(crate) fn archived_for_current_board(&self) -> Vec<ArchivedCard> {
        let Some(board_id) = self.current_board_id else {
            return Vec::new();
        };
        self.archive
            .iter()
            .filter(|card| card.board_id == Some(board_id) || card.board_id.is_none())
            .cloned()
            .collect()
    }

    pub(crate) fn focus_first_in_current_board(&mut self) {
        self.focus = self
            .current_board()
            .and_then(|board| board.lists.first())
            .map(|list| Focus {
                list: Some(list.id),
                card: list.cards.first().map(|card| card.id),
            })
            .unwrap_or_default();
    }

    pub(crate) fn list_index(&self, id: ListId) -> Option<usize> {
        self.current_lists().iter().position(|list| list.id == id)
    }

    pub(crate) fn locate_card(&self, card_id: CardId) -> Option<(ListId, &Card)> {
        for list in self.current_lists() {
            if let Some(card) = list.cards.iter().find(|card| card.id == card_id) {
                return Some((list.id, card));
            }
        }
        None
    }

    pub(crate) fn normalize_focus(&mut self) {
        if self.boards.is_empty() {
            self.current_board_id = None;
            self.focus = Focus::default();
            return;
        }
        if self.current_board_index().is_none() {
            self.current_board_id = Some(self.boards[0].id);
        }
        let Some(board_index) = self.current_board_index() else {
            return;
        };
        let lists = &self.boards[board_index].lists;
        if lists.is_empty() {
            self.focus = Focus::default();
            return;
        }
        let Some(list_index) = self
            .focus
            .list
            .and_then(|id| lists.iter().position(|list| list.id == id))
        else {
            self.focus = Focus {
                list: Some(lists[0].id),
                card: None,
            };
            return;
        };
        if let Some(card_id) = self.focus.card {
            if !lists[list_index]
                .cards
                .iter()
                .any(|card| card.id == card_id)
            {
                self.focus.card = None;
            }
        }
    }

    pub(crate) fn create_board(&mut self, title: &str) {
        let id = BoardId(self.next_id);
        self.next_id += 1;
        let title = normalize_title(title, &default_board_title());
        self.boards.push(Board {
            id,
            title,
            background: None,
            lists: Vec::new(),
        });
        self.current_board_id = Some(id);
        self.focus = Focus::default();
        self.inline_edit = None;
        self.dialog = None;
        self.archive_open = false;
        self.background_open = false;
        self.help_open = false;
        self.creating_board = None;
        self.new_board_focus = false;
        self.dirty = true;
    }

    pub(crate) fn select_board(&mut self, id: BoardId) {
        if self.board_index(id).is_none() || self.current_board_id == Some(id) {
            return;
        }
        self.current_board_id = Some(id);
        self.inline_edit = None;
        self.dialog = None;
        self.archive_open = false;
        self.background_open = false;
        self.help_open = false;
        self.creating_board = None;
        self.new_board_focus = false;
        self.focus_first_in_current_board();
        self.scroll_to_focus = true;
        self.dirty = true;
    }

    pub(crate) fn delete_board(&mut self, id: BoardId) {
        let Some(pos) = self.board_index(id) else {
            return;
        };
        let was_current = self.current_board_id == Some(id);
        self.boards.remove(pos);
        let before = self.archive.len();
        self.archive.retain(|card| card.board_id != Some(id));
        if self.archive.len() != before {
            self.archive_dirty = true;
        }
        if was_current {
            let next = self
                .boards
                .get(pos.min(self.boards.len().saturating_sub(1)))
                .map(|board| board.id);
            self.current_board_id = next;
            self.focus_first_in_current_board();
            self.inline_edit = None;
            self.dialog = None;
            self.archive_open = false;
            self.background_open = false;
            self.help_open = false;
        }
        self.creating_board = None;
        self.new_board_focus = false;
        self.dirty = true;
    }

    pub(crate) fn switch_board(&mut self, delta: isize) {
        if self.boards.len() < 2 {
            return;
        }
        let current = self.current_board_index().unwrap_or(0) as isize;
        let len = self.boards.len() as isize;
        let next = ((current + delta) % len + len) % len;
        let id = self.boards[next as usize].id;
        self.select_board(id);
    }
}
