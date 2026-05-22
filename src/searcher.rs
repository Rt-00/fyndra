use std::path::{Path, PathBuf};

use crate::{error::SearchError, progress::ProgressReporter};

pub struct SearchConfig {
    pub root: PathBuf,
    pub pattern: String,
}

impl SearchConfig {
    pub fn new(root: impl AsRef<Path>, pattern: impl Into<String>) -> Result<Self, SearchError> {
        let root = root.as_ref().to_path_buf();
        let pattern = pattern.into();

        if !root.exists() {
            return Err(SearchError::DirectoryNotFound(root.display().to_string()));
        }

        if pattern.trim().is_empty() {
            return Err(SearchError::EmptyPattern);
        }

        Ok(Self { root, pattern })
    }
}

pub struct FileSearcher<R: ProgressReporter> {
    config: SearchConfig,
    reporter: R,
}

impl<R: ProgressReporter> FileSearcher<R> {
    pub fn new(config: SearchConfig, reporter: R) -> Self {
        Self { config, reporter }
    }
}

// --- Tests
#[cfg(test)]
mod tests {
    use super::*;
    use crate::progress::NoopReporter;

    fn make_searcher(dir: &Path, pattern: &str) -> FileSearcher<NoopReporter> {
        let config = SearchConfig::new(dir, pattern).unwrap();
        FileSearcher::new(config, NoopReporter)
    }
}
