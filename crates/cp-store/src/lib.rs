pub mod backup;
pub mod blobs;
pub mod carry;
pub mod enrich;
pub mod homing;
mod inside;
pub mod legacy;
pub mod query;
pub mod recover;
pub mod regroup;
mod ruled;
pub mod schema;
mod seek;
pub mod store;

pub use backup::{Brought, Made, Taken};
pub use blobs::Blobs;
pub use enrich::{MetaByItem, OCR_ROUND, RETHUMB, THUMB_SIDE};
pub use query::{Clock, parse};
pub use recover::{Opened, open_or_set_aside};
pub use ruled::{Matched, TagRule};
pub use schema::SCHEMA_VERSION;
pub use store::restrict;
pub use store::{
    A_DAY, AppCount, Broken, Cursor, Facet, Filter, Found, FoundIn, Glance, Held, Listed, More,
    Order, PREVIEW_CHARS, PREVIEW_UP_TO, PRIVATE, PRIVATE_FOR, PRIVATE_WINDOW, Page, Policy,
    REHASH, Restricted, Seen, Snippet, Store, Swept, TAG, TAG_ROOM, TagCount, Usage, key_of,
    same_tag, tag_of, tag_refused, tags_from, tags_in,
};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("the database: {0}")]
    Db(#[from] rusqlite::Error),
    #[error("«{format}» takes up {size} bytes and the blob store does not exist yet")]
    NeedsBlobStore { format: String, size: usize },
    #[error("the file: {0}")]
    Io(#[from] std::io::Error),
    #[error("the database is at version {found} and this copy understands up to {supported}")]
    FromTheFuture { found: u32, supported: u32 },
    #[error("{size} bytes is more than an item can hold")]
    TooBig { size: usize },
    #[error("there is no item {id}")]
    NoSuchItem { id: i64 },
    #[error("the file is not a CoPanda backup")]
    NotABackup,
    #[error("a copy cannot be written over the history it is copying")]
    OntoItself,
    #[error("{path} already holds other files: choose an empty folder")]
    FolderInUse { path: String },
    #[error("the data cannot be moved into the folder it is in, nor around it")]
    IntoItself,
    #[error("the file is not CopyPaste 2's history")]
    NotTheFormerOne,
    #[error("the backup is at format {found} and this version understands up to {supported}")]
    BackupFromTheFuture { found: u32, supported: u32 },
    #[error("the backup is locked with a password")]
    Sealed,
    #[error("the password does not open this backup")]
    WrongPassword,
    #[error("the backup is damaged or was changed after it was made")]
    Damaged,
    #[error("a password needs at least {shortest} characters")]
    ShortPassword { shortest: usize },
    #[error("the backup asks for scrypt work {required} and this version stops at {most}")]
    TooMuchWork { required: u8, most: u8 },
    #[error("the cursor is for one order ({cursor}) and the list for another ({order})")]
    WrongCursor {
        cursor: &'static str,
        order: &'static str,
    },
}

impl Error {
    pub fn is_busy(&self) -> bool {
        matches!(self, Self::Db(why) if why.sqlite_error_code() == Some(rusqlite::ErrorCode::DatabaseBusy))
    }
}

pub type Result<T> = std::result::Result<T, Error>;
