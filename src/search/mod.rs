// Search indexing and query modules using Tantivy

pub mod cli;
pub mod index_builder;
pub mod metadata;
pub mod query_executor;
pub mod schema;

// Re-exports
pub use cli::handle_search;
pub use index_builder::IndexBuilder;
pub use metadata::{IndexMetadata, LocationMetadata};
pub use query_executor::QueryExecutor;
pub use schema::{build_schema, LogEntryDocument};
