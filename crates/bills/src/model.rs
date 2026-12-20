use ocr::model::OcrJob;
use shared::recent_items::RecentItems;

use crate::note::NoteDecorations;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct BillId(u64);

impl BillId {
    pub fn raw(self) -> u64 {
        self.0
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct SessionId(u64);

impl SessionId {
    pub fn raw(self) -> u64 {
        self.0
    }
}

#[derive(Debug)]
pub struct Bill {
    id: BillId,
    path: Option<String>,
    note: String,
    note_decorations: NoteDecorations,
    ocr: OcrJob,
}

impl Bill {
    fn new(id: BillId) -> Self {
        Self {
            id,
            path: None,
            note: String::new(),
            note_decorations: NoteDecorations::default(),
            ocr: OcrJob::default(),
        }
    }

    pub fn id(&self) -> BillId {
        self.id
    }

    pub fn path(&self) -> Option<&str> {
        self.path.as_deref()
    }

    pub fn note(&self) -> &str {
        &self.note
    }

    pub fn ocr(&self) -> &OcrJob {
        &self.ocr
    }

    pub fn ocr_mut(&mut self) -> &mut OcrJob {
        &mut self.ocr
    }

    pub fn set_path(&mut self, path: impl Into<String>) {
        self.path = Some(path.into());
    }

    /// Store note text, refusing characters past 1000 (§4.1).
    pub fn set_note(&mut self, note: impl Into<String>) {
        self.note = crate::note::replace_note(&note.into());
    }

    pub fn note_decorations(&self) -> &NoteDecorations {
        &self.note_decorations
    }

    pub fn note_decorations_mut(&mut self) -> &mut NoteDecorations {
        &mut self.note_decorations
    }

    pub fn set_note_decorations(&mut self, decorations: NoteDecorations) {
        self.note_decorations = decorations;
    }

    pub fn insert_note(&mut self, at: usize, chunk: &str) -> bool {
        match crate::note::insert_note(&self.note, at, chunk) {
            Some(next) => {
                self.note = next;
                true
            }
            None => false,
        }
    }
}

#[derive(Debug)]
pub struct Session {
    id: SessionId,
    bills: Vec<Bill>,
    next_bill_id: u64,
}

impl Session {
    fn new(id: SessionId) -> Self {
        Self {
            id,
            bills: Vec::new(),
            next_bill_id: 1,
        }
    }

    pub fn id(&self) -> SessionId {
        self.id
    }

    pub fn bills(&self) -> &[Bill] {
        &self.bills
    }

    pub fn iter_bills(&self) -> impl Iterator<Item = &Bill> {
        self.bills.iter()
    }

    pub fn add_bill(&mut self) -> BillId {
        let id = BillId(self.next_bill_id);
        self.next_bill_id += 1;
        self.bills.push(Bill::new(id));
        id
    }

    pub fn bill(&self, id: BillId) -> Option<&Bill> {
        self.bills.iter().find(|b| b.id == id)
    }

    pub fn bill_mut(&mut self, id: BillId) -> Option<&mut Bill> {
        self.bills.iter_mut().find(|b| b.id == id)
    }

    pub fn len(&self) -> usize {
        self.bills.len()
    }

    pub fn is_empty(&self) -> bool {
        self.bills.is_empty()
    }

    /// Image paths retained by this in-memory OCR session, in insertion order.
    pub fn image_paths(&self) -> impl Iterator<Item = &str> {
        self.bills.iter().filter_map(Bill::path)
    }
}

#[derive(Debug)]
pub struct BillWorkspace {
    next_session_id: u64,
    sessions: Vec<Session>,
    current_session_id: SessionId,
    recent: RecentItems,
}

impl Default for BillWorkspace {
    fn default() -> Self {
        Self::new()
    }
}

impl BillWorkspace {
    pub fn new() -> Self {
        let first = SessionId(1);
        Self {
            next_session_id: 2,
            sessions: vec![Session::new(first)],
            current_session_id: first,
            recent: RecentItems::new(),
        }
    }

    pub fn current_session(&self) -> &Session {
        self.session(self.current_session_id)
            .expect("current session")
    }

    pub fn current_session_mut(&mut self) -> &mut Session {
        let id = self.current_session_id;
        self.session_mut(id).expect("current session")
    }

    pub fn current_session_id(&self) -> SessionId {
        self.current_session_id
    }

    pub fn sessions(&self) -> &[Session] {
        &self.sessions
    }

    pub fn session(&self, id: SessionId) -> Option<&Session> {
        self.sessions.iter().find(|s| s.id == id)
    }

    pub fn session_mut(&mut self, id: SessionId) -> Option<&mut Session> {
        self.sessions.iter_mut().find(|s| s.id == id)
    }

    pub fn add_session(&mut self) -> SessionId {
        let id = SessionId(self.next_session_id);
        self.next_session_id += 1;
        self.sessions.push(Session::new(id));
        id
    }

    pub fn recent(&self) -> &RecentItems {
        &self.recent
    }

    pub fn recent_mut(&mut self) -> &mut RecentItems {
        &mut self.recent
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn session_holds_multiple_bills() {
        let mut session = Session::new(SessionId(1));
        let a = session.add_bill();
        let b = session.add_bill();
        assert_ne!(a, b);
        assert_eq!(session.len(), 2);
        assert_eq!(session.bills()[0].id(), a);
        assert_eq!(session.bills()[1].id(), b);
    }

    #[test]
    fn add_bill_returns_new_id() {
        let mut session = Session::new(SessionId(1));
        assert!(session.is_empty());
        let id = session.add_bill();
        assert_eq!(id.raw(), 1);
        assert_eq!(session.bill(id).map(|b| b.note()), Some(""));
        assert!(session.bill(id).unwrap().path().is_none());
    }

    #[test]
    fn note_is_attached_to_bill() {
        let mut session = Session::new(SessionId(1));
        let a = session.add_bill();
        let b = session.add_bill();
        session.bill_mut(a).unwrap().set_note("ghi chú A");
        session.bill_mut(b).unwrap().set_note("ghi chú B");
        assert_eq!(session.bill(a).unwrap().note(), "ghi chú A");
        assert_eq!(session.bill(b).unwrap().note(), "ghi chú B");
    }

    #[test]
    fn note_cap_on_bill() {
        let mut session = Session::new(SessionId(1));
        let id = session.add_bill();
        let bill = session.bill_mut(id).unwrap();
        bill.set_note("x".repeat(1000));
        assert!(!bill.insert_note(1000, "y"));
        assert_eq!(crate::note::note_char_len(bill.note()), 1000);
    }

    #[test]
    fn decorations_do_not_change_note_text() {
        let mut bill = Bill::new(BillId(1));
        bill.set_note("hello");
        bill.note_decorations_mut()
            .toggle_inline(0..5, crate::note::NoteCommand::Bold, false);
        assert_eq!(bill.note(), "hello");
    }

    #[test]
    fn iterate_bills() {
        let mut session = Session::new(SessionId(1));
        session.add_bill();
        session.add_bill();
        session.add_bill();
        let ids: Vec<u64> = session.iter_bills().map(|b| b.id().raw()).collect();
        assert_eq!(ids, vec![1, 2, 3]);
    }

    #[test]
    fn image_paths_follow_bill_order() {
        let mut session = Session::new(SessionId(1));
        let first = session.add_bill();
        let second = session.add_bill();
        session.bill_mut(first).unwrap().set_path("first.png");
        session.bill_mut(second).unwrap().set_path("second.jpg");
        assert_eq!(
            session.image_paths().collect::<Vec<_>>(),
            ["first.png", "second.jpg"]
        );
    }

    #[test]
    fn image_paths_skip_bills_without_images() {
        let mut session = Session::new(SessionId(1));
        session.add_bill();
        let second = session.add_bill();
        session.bill_mut(second).unwrap().set_path("only.png");
        assert_eq!(session.image_paths().collect::<Vec<_>>(), ["only.png"]);
    }

    #[test]
    fn workspace_history_unit_is_session() {
        let mut workspace = BillWorkspace::new();
        assert_eq!(workspace.sessions().len(), 1);
        workspace.current_session_mut().add_bill();
        workspace.current_session_mut().add_bill();
        assert_eq!(workspace.current_session().len(), 2);
        let other = workspace.add_session();
        assert_ne!(other, workspace.current_session_id());
        assert_eq!(workspace.sessions().len(), 2);
        assert_eq!(workspace.session(other).unwrap().len(), 0);
    }
}
