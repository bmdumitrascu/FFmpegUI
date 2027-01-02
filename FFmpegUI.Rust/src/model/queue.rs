//! The list of files and what is selected in it.

use std::path::PathBuf;

use super::item::{ItemId, WorkItem};

#[derive(Default)]
pub struct Queue {
    items: Vec<WorkItem>,
    /// In the order the files were selected; the first is the focused one.
    selection: Vec<ItemId>,
    last_id: ItemId,
}

impl Queue {
    pub fn items(&self) -> &[WorkItem] {
        &self.items
    }

    pub fn selection(&self) -> &[ItemId] {
        &self.selection
    }

    /// The file whose settings are shown.
    pub fn focused_id(&self) -> Option<ItemId> {
        self.selection.first().copied()
    }

    pub fn focused(&self) -> Option<&WorkItem> {
        self.get(self.focused_id()?)
    }

    pub fn focused_mut(&mut self) -> Option<&mut WorkItem> {
        self.get_mut(self.focused_id()?)
    }

    pub fn get(&self, id: ItemId) -> Option<&WorkItem> {
        self.items.iter().find(|item| item.id() == id)
    }

    pub fn get_mut(&mut self, id: ItemId) -> Option<&mut WorkItem> {
        self.items.iter_mut().find(|item| item.id() == id)
    }

    /// Lists the files that are not listed yet.
    pub fn add(&mut self, files: Vec<PathBuf>) {
        for file in files {
            if self.items.iter().all(|item| item.input() != file) {
                self.last_id += 1;
                self.items.push(WorkItem::new(self.last_id, file));
            }
        }
    }

    /// Takes the selected files off the list and selects the one before them.
    pub fn remove_selected(&mut self) {
        let Some(first) = self.items.iter().position(|item| self.selection.contains(&item.id()))
        else {
            return;
        };
        let selection = std::mem::take(&mut self.selection);
        self.items.retain(|item| !selection.contains(&item.id()));
        if let Some(previous) = self.items.get(first.saturating_sub(1)) {
            self.selection.push(previous.id());
        }
    }

    pub fn clear(&mut self) {
        self.items.clear();
        self.selection.clear();
    }

    /// Keeps only these files, and a selection if any file is left.
    pub fn retain(&mut self, ids: &[ItemId]) {
        self.items.retain(|item| ids.contains(&item.id()));
        self.selection.retain(|id| ids.contains(id));
        if self.selection.is_empty() {
            self.select_index(0);
        }
    }

    /// Takes what is now selected, keeping the order in which files joined the selection.
    pub fn select(&mut self, indices: &[usize]) {
        let now: Vec<ItemId> =
            indices.iter().filter_map(|&index| self.items.get(index)).map(WorkItem::id).collect();
        self.selection.retain(|id| now.contains(id));
        for id in now {
            if !self.selection.contains(&id) {
                self.selection.push(id);
            }
        }
    }

    pub fn select_only(&mut self, id: ItemId) {
        self.selection = vec![id];
    }

    pub fn select_index(&mut self, index: usize) {
        self.selection = self.items.get(index).map(WorkItem::id).into_iter().collect();
    }

    pub fn select_last(&mut self) {
        self.select_index(self.items.len().saturating_sub(1));
    }

    pub fn select_all(&mut self) {
        let indices: Vec<usize> = (0..self.items.len()).collect();
        self.select(&indices);
    }

    /// Selects the first file whose name starts with a character.
    pub fn select_starting_with(&mut self, character: char) {
        let wanted = character.to_lowercase().to_string();
        let found = self
            .items
            .iter()
            .find(|item| item.input_name().to_lowercase().starts_with(&wanted))
            .map(WorkItem::id);
        if let Some(id) = found {
            self.select_only(id);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn queue(names: &[&str]) -> Queue {
        let mut queue = Queue::default();
        queue.add(names.iter().map(PathBuf::from).collect());
        queue
    }

    #[test]
    fn a_file_is_listed_once() {
        assert_eq!(queue(&["a.mkv", "a.mkv", "b.mkv"]).items().len(), 2);
    }

    #[test]
    fn the_first_file_selected_stays_focused() {
        let mut queue = queue(&["a.mkv", "b.mkv", "c.mkv"]);
        queue.select(&[2]);
        queue.select(&[0, 2]);
        assert_eq!(queue.focused().unwrap().input_name(), "c.mkv");
    }

    #[test]
    fn removing_selects_the_file_before() {
        let mut queue = queue(&["a.mkv", "b.mkv", "c.mkv"]);
        queue.select(&[1, 2]);
        queue.remove_selected();
        assert_eq!(queue.focused().unwrap().input_name(), "a.mkv");
    }
}
