#[derive(Clone, Debug, Default)]
pub struct RecentItem {
    pub path: String,
}

#[derive(Clone, Debug, Default)]
pub struct RecentItems {
    items: Vec<RecentItem>,
}

impl RecentItems {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push(&mut self, path: impl Into<String>) {
        self.items.push(RecentItem { path: path.into() });
    }

    pub fn iter(&self) -> impl Iterator<Item = &RecentItem> {
        self.items.iter()
    }
}
