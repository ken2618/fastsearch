mod engine;
mod error;
mod model;
mod text;

pub use engine::Engine;
pub use error::{Error, Result};
pub use model::{
    BatchOperation, Commit, Config, Document, DocumentVersion, Field, FieldHighlight,
    HighlightOptions, Hit, OpenStatus, SearchOptions, SearchResults, StoredBlob, TextRange,
    TypoTolerance,
};
pub use text::{Token, analyze, normalize};

pub const INTERFACE_VERSION: u32 = 1;
