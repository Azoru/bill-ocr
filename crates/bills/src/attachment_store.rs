use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use object_store::ObjectStoreExt;
use object_store::local::LocalFileSystem;
use object_store::path::Path as ObjectPath;

use crate::commands::accepts_image_path;

#[derive(Debug)]
pub enum AttachmentError {
    InvalidPath,
    UnsupportedImage,
    Read(io::Error),
    Store(object_store::Error),
    Runtime(io::Error),
}

impl From<io::Error> for AttachmentError {
    fn from(error: io::Error) -> Self {
        Self::Read(error)
    }
}

impl From<object_store::Error> for AttachmentError {
    fn from(error: object_store::Error) -> Self {
        Self::Store(error)
    }
}

#[derive(Debug)]
pub struct AttachmentStore {
    root: PathBuf,
    store: LocalFileSystem,
}

impl AttachmentStore {
    pub fn new(root: PathBuf) -> Result<Self, AttachmentError> {
        fs::create_dir_all(&root).map_err(AttachmentError::Read)?;
        let store = LocalFileSystem::new_with_prefix(&root)
            .map_err(|error| AttachmentError::Runtime(io::Error::other(error.to_string())))?;
        Ok(Self { root, store })
    }

    pub fn managed_root() -> PathBuf {
        let base = if cfg!(debug_assertions) {
            std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
        } else {
            std::env::current_exe()
                .ok()
                .and_then(|path| path.parent().map(Path::to_path_buf))
                .unwrap_or_else(|| PathBuf::from("."))
        };
        base.join("data").join("images")
    }

    pub fn default_store() -> Result<Self, AttachmentError> {
        Self::new(Self::managed_root())
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn stored_path(&self, key: &str) -> PathBuf {
        self.root.join(key)
    }

    pub fn store_file(&self, source: &Path) -> Result<String, AttachmentError> {
        if !source.is_file() {
            return Err(AttachmentError::InvalidPath);
        }
        let source_name = source
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or(AttachmentError::InvalidPath)?;
        if !accepts_image_path(source_name) {
            return Err(AttachmentError::UnsupportedImage);
        }
        let bytes = fs::read(source).map_err(AttachmentError::Read)?;
        let extension = source
            .extension()
            .and_then(|ext| ext.to_str())
            .unwrap_or("img")
            .to_ascii_lowercase();
        let key = format!("attachment-{:016x}.{extension}", stable_hash(&bytes));
        let location = ObjectPath::from(key.as_str());
        let payload = object_store::PutPayload::from(bytes);
        run_async(self.store.put(&location, payload))?.map_err(AttachmentError::from)?;
        Ok(key)
    }

    pub fn remove(&self, key: &str) -> Result<(), AttachmentError> {
        if key.is_empty() {
            return Ok(());
        }
        run_async(self.store.delete(&ObjectPath::from(key)))?
            .map(|_| ())
            .map_err(AttachmentError::from)
    }
}

fn stable_hash(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf29ce484222325u64;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

fn run_async<F, T>(future: F) -> Result<T, io::Error>
where
    F: std::future::Future<Output = T>,
{
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(io::Error::other)
        .map(|runtime| runtime.block_on(future))
}
