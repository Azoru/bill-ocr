use std::fs;
use std::path::{Path, PathBuf};

use ocr::{OcrJobState, OcrResult};
use rusqlite::{Connection, OptionalExtension, params};

use crate::model::{Bill, BillId, BillWorkspace, Session, SessionId};
use crate::note::{ListKind, NoteDecorations};

#[derive(Debug)]
pub enum PersistenceError {
    Sql(rusqlite::Error),
    Io(std::io::Error),
    InvalidData(String),
}

impl From<rusqlite::Error> for PersistenceError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Sql(error)
    }
}

impl From<std::io::Error> for PersistenceError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}

#[derive(Debug)]
pub struct WorkspaceStore {
    connection: Connection,
}

impl WorkspaceStore {
    pub fn open(path: &Path) -> Result<Self, PersistenceError> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let connection = Connection::open(path)?;
        let store = Self { connection };
        store.initialize()?;
        Ok(store)
    }

    pub fn in_memory() -> Result<Self, PersistenceError> {
        let connection = Connection::open_in_memory()?;
        let store = Self { connection };
        store.initialize()?;
        Ok(store)
    }

    pub fn default_path() -> PathBuf {
        let base = if cfg!(debug_assertions) {
            std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
        } else {
            std::env::current_exe()
                .ok()
                .and_then(|path| path.parent().map(Path::to_path_buf))
                .unwrap_or_else(|| PathBuf::from("."))
        };
        base.join("data").join("workspace.sqlite")
    }

    pub fn open_default() -> Result<Self, PersistenceError> {
        Self::open(&Self::default_path())
    }

    fn initialize(&self) -> Result<(), PersistenceError> {
        self.connection.execute_batch(
            "PRAGMA foreign_keys = ON;
             CREATE TABLE IF NOT EXISTS workspace_meta (
                 key TEXT PRIMARY KEY NOT NULL,
                 value TEXT NOT NULL
             );
             CREATE TABLE IF NOT EXISTS sessions (
                 id INTEGER PRIMARY KEY NOT NULL,
                 next_bill_id INTEGER,
                 selected_bill_id INTEGER
             );
             CREATE TABLE IF NOT EXISTS bills (
                 session_id INTEGER NOT NULL REFERENCES sessions(id) ON DELETE CASCADE,
                 id INTEGER NOT NULL,
                 path TEXT,
                 display_name TEXT,
                 note TEXT NOT NULL,
                 decorations TEXT NOT NULL,
                 ocr_source TEXT NOT NULL,
                 ocr_state INTEGER NOT NULL,
                 ocr_result TEXT,
                 ocr_error TEXT,
                 PRIMARY KEY (session_id, id)
             );
             CREATE TABLE IF NOT EXISTS recent_items (
                 position INTEGER PRIMARY KEY NOT NULL,
                 path TEXT NOT NULL
             );",
        )?;
        Ok(())
    }

    pub fn save(&self, workspace: &BillWorkspace) -> Result<(), PersistenceError> {
        let transaction = self.connection.unchecked_transaction()?;
        transaction.execute_batch(
            "DELETE FROM bills;
             DELETE FROM sessions;
             DELETE FROM workspace_meta;
             DELETE FROM recent_items;",
        )?;
        transaction.execute(
            "INSERT INTO workspace_meta(key, value) VALUES ('next_session_id', ?1), ('current_session_id', ?2)",
            params![to_sql_id(workspace.next_session_id())?, to_sql_id(workspace.current_session_id().raw())?],
        )?;
        for session in workspace.sessions() {
            transaction.execute(
                "INSERT INTO sessions(id, next_bill_id, selected_bill_id) VALUES (?1, ?2, ?3)",
                params![
                    to_sql_id(session.id().raw())?,
                    session.next_bill_id().map(to_sql_id).transpose()?,
                    session
                        .selected_bill_id()
                        .map(BillId::raw)
                        .map(to_sql_id)
                        .transpose()?,
                ],
            )?;
            for bill in session.bills() {
                let (state, result, error) = ocr_columns(bill);
                transaction.execute(
                    "INSERT INTO bills(session_id, id, path, display_name, note, decorations, ocr_source, ocr_state, ocr_result, ocr_error)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                    params![
                        to_sql_id(session.id().raw())?,
                        to_sql_id(bill.id().raw())?,
                        bill.path(),
                        bill.display_name(),
                        bill.note(),
                        encode_decorations(bill.note_decorations()),
                        bill.ocr().source_path(),
                        state,
                        result,
                        error,
                    ],
                )?;
            }
        }
        for (position, item) in workspace.recent().iter().enumerate() {
            transaction.execute(
                "INSERT INTO recent_items(position, path) VALUES (?1, ?2)",
                params![position as i64, item.path],
            )?;
        }
        transaction.commit()?;
        Ok(())
    }

    pub fn load(&self) -> Result<BillWorkspace, PersistenceError> {
        let mut workspace = BillWorkspace::new();
        let session_count: i64 =
            self.connection
                .query_row("SELECT COUNT(*) FROM sessions", [], |row| row.get(0))?;
        if session_count == 0 {
            return Ok(workspace);
        }
        let next_session_id = self.meta_u64("next_session_id")?.unwrap_or(1);
        let current_session_id = self.meta_u64("current_session_id")?.unwrap_or(1);
        let mut sessions = Vec::new();
        let mut statement = self
            .connection
            .prepare("SELECT id, next_bill_id, selected_bill_id FROM sessions ORDER BY id")?;
        let rows = statement.query_map([], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, Option<i64>>(1)?,
                row.get::<_, Option<i64>>(2)?,
            ))
        })?;
        for row in rows {
            let (raw_id, raw_next_bill_id, raw_selected_bill_id) = row?;
            let id = from_sql_id(raw_id)?;
            let next_bill_id = raw_next_bill_id.map(from_sql_id).transpose()?;
            let selected_bill_id = raw_selected_bill_id.map(from_sql_id).transpose()?;
            let mut session = Session::from_parts(
                SessionId::new(id),
                next_bill_id,
                selected_bill_id.map(BillId::new),
            );
            let mut bills = self.connection.prepare(
                "SELECT id, path, display_name, note, decorations, ocr_source, ocr_state, ocr_result, ocr_error
                 FROM bills WHERE session_id = ?1 ORDER BY id",
            )?;
            let bill_rows = bills.query_map(params![to_sql_id(id)?], |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, Option<String>>(1)?,
                    row.get::<_, Option<String>>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, String>(5)?,
                    row.get::<_, i64>(6)?,
                    row.get::<_, Option<String>>(7)?,
                    row.get::<_, Option<String>>(8)?,
                ))
            })?;
            for bill_row in bill_rows {
                let (
                    raw_bill_id,
                    path,
                    display_name,
                    note,
                    decorations,
                    source,
                    state,
                    result,
                    error,
                ) = bill_row?;
                let bill_id = from_sql_id(raw_bill_id)?;
                let mut bill = Bill::from_parts(
                    BillId::new(bill_id),
                    path,
                    display_name,
                    note,
                    decode_decorations(&decorations)?,
                );
                restore_ocr(&mut bill, source, state, result, error)?;
                session.push_bill(bill);
            }
            sessions.push(session);
        }
        workspace.replace_sessions(sessions);
        workspace.set_counters(next_session_id, SessionId::new(current_session_id));
        let mut recent = self
            .connection
            .prepare("SELECT path FROM recent_items ORDER BY position")?;
        let paths = recent.query_map([], |row| row.get::<_, String>(0))?;
        for path in paths {
            workspace.recent_mut().push(path?);
        }
        Ok(workspace)
    }

    fn meta_u64(&self, key: &str) -> Result<Option<u64>, PersistenceError> {
        self.connection
            .query_row(
                "SELECT value FROM workspace_meta WHERE key = ?1",
                params![key],
                |row| row.get::<_, String>(0),
            )
            .optional()?
            .map(|value| {
                value
                    .parse()
                    .map_err(|_| PersistenceError::InvalidData(key.into()))
            })
            .transpose()
    }
}

fn to_sql_id(id: u64) -> Result<i64, PersistenceError> {
    i64::try_from(id).map_err(|_| PersistenceError::InvalidData("ID exceeds SQLite range".into()))
}

fn from_sql_id(id: i64) -> Result<u64, PersistenceError> {
    u64::try_from(id).map_err(|_| PersistenceError::InvalidData("negative ID in SQLite".into()))
}

fn ocr_columns(bill: &Bill) -> (i64, Option<&str>, Option<&str>) {
    let job = bill.ocr();
    let state = match job.state() {
        OcrJobState::Idle => 0,
        OcrJobState::Loading => 1,
        OcrJobState::Loaded => 2,
        OcrJobState::Failed => 3,
    };
    (
        state,
        job.result().map(|result| result.text.as_str()),
        job.error(),
    )
}

fn restore_ocr(
    bill: &mut Bill,
    source: String,
    state: i64,
    result: Option<String>,
    error: Option<String>,
) -> Result<(), PersistenceError> {
    match state {
        0 => Ok(()),
        1 => {
            bill.ocr_mut().start_loading(source).map_err(|error| {
                PersistenceError::InvalidData(format!("OCR loading: {error:?}"))
            })?;
            bill.ocr_mut().fail("interrupted").map_err(|error| {
                PersistenceError::InvalidData(format!("OCR interrupted: {error:?}"))
            })
        }
        2 => {
            bill.ocr_mut()
                .start_loading(source)
                .map_err(|error| PersistenceError::InvalidData(format!("OCR loaded: {error:?}")))?;
            bill.ocr_mut()
                .complete_loaded(OcrResult {
                    text: result.unwrap_or_default(),
                })
                .map_err(|error| PersistenceError::InvalidData(format!("OCR result: {error:?}")))
        }
        3 => {
            bill.ocr_mut()
                .start_loading(source)
                .map_err(|error| PersistenceError::InvalidData(format!("OCR failed: {error:?}")))?;
            bill.ocr_mut()
                .fail(error.unwrap_or_else(|| "unknown error".into()))
                .map_err(|error| PersistenceError::InvalidData(format!("OCR error: {error:?}")))
        }
        _ => Err(PersistenceError::InvalidData("unknown OCR state".into())),
    }
}

fn encode_decorations(decorations: &NoteDecorations) -> String {
    let ranges = |items: &[std::ops::Range<usize>]| {
        items
            .iter()
            .map(|range| format!("{}-{}", range.start, range.end))
            .collect::<Vec<_>>()
            .join(",")
    };
    let lines = decorations
        .lines
        .iter()
        .map(|line| {
            let kind = match line.list {
                ListKind::None => 'n',
                ListKind::Bullet => 'b',
                ListKind::Numbered => 'o',
            };
            format!("{kind}{}", u8::from(line.indent))
        })
        .collect::<Vec<_>>()
        .join(",");
    format!(
        "{}|{}|{}|{}|{}|{}",
        ranges(&decorations.bold),
        ranges(&decorations.italic),
        ranges(&decorations.strike),
        ranges(&decorations.link),
        lines,
        ""
    )
}

fn decode_decorations(value: &str) -> Result<NoteDecorations, PersistenceError> {
    let mut parts = value.split('|');
    let parse_ranges =
        |part: Option<&str>| -> Result<Vec<std::ops::Range<usize>>, PersistenceError> {
            part.unwrap_or_default()
                .split(',')
                .filter(|item| !item.is_empty())
                .map(|item| {
                    let (start, end) = item.split_once('-').ok_or_else(|| {
                        PersistenceError::InvalidData("invalid decoration range".into())
                    })?;
                    Ok(start.parse().map_err(|_| {
                        PersistenceError::InvalidData("invalid decoration start".into())
                    })?..end.parse().map_err(|_| {
                        PersistenceError::InvalidData("invalid decoration end".into())
                    })?)
                })
                .collect()
        };
    let mut decorations = NoteDecorations {
        bold: parse_ranges(parts.next())?,
        italic: parse_ranges(parts.next())?,
        strike: parse_ranges(parts.next())?,
        link: parse_ranges(parts.next())?,
        lines: Vec::new(),
    };
    for line in parts
        .next()
        .unwrap_or_default()
        .split(',')
        .filter(|item| !item.is_empty())
    {
        let (kind, indent) = line.split_at(1);
        decorations.lines.push(components::BlockMark {
            list: match kind {
                "b" => ListKind::Bullet,
                "o" => ListKind::Numbered,
                _ => ListKind::None,
            },
            indent: indent == "1",
        });
    }
    Ok(decorations)
}
