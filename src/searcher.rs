use std::path::{Path, PathBuf};
use walkdir::WalkDir;

use crate::{error::SearchError, progress::ProgressReporter};

const TICK_INTERVAL: u64 = 100;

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

    pub fn run(&self) -> Vec<PathBuf> {
        let pattern = self.config.pattern.to_lowercase();
        let mut matches = Vec::new();
        let mut scanned: u64 = 0;

        for entry in WalkDir::new(&self.config.root)
            .follow_links(false)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }

            scanned += 1;
            if scanned % TICK_INTERVAL == 0 {
                self.reporter.tick(scanned);
            }

            let name = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or_default()
                .to_lowercase();

            if name.contains(&pattern) {
                matches.push(path.to_path_buf());
            }
        }

        self.reporter.finish(scanned, matches.len());
        matches
    }
}

// --- Tests
#[cfg(test)]
mod tests {
    use super::*;
    use crate::progress::NoopReporter;
    use std::fs;
    use tempfile::tempdir;

    fn make_searcher(dir: &Path, pattern: &str) -> FileSearcher<NoopReporter> {
        let config = SearchConfig::new(dir, pattern).unwrap();
        FileSearcher::new(config, NoopReporter)
    }

    #[test]
    fn finds_matching_files() {
        let dir = tempdir().unwrap();
        fs::write(dir.path().join("README.md"), "").unwrap();
        fs::write(dir.path().join("readme.md"), "").unwrap();

        let results = make_searcher(dir.path(), "readme").run();
        assert_eq!(results.len(), 2);
    }

    #[test]
    fn search_is_case_insensitive() {
        let dir = tempdir().unwrap();
        fs::write(dir.path().join("README.md"), "").unwrap();
        fs::write(dir.path().join("readme.txt"), "").unwrap();

        let results = make_searcher(dir.path(), "readme").run();
        assert_eq!(results.len(), 2);
    }

    #[test]
    fn returns_empty_when_no_match() {
        let dir = tempdir().unwrap();
        fs::write(dir.path().join("main.rs"), "").unwrap();

        let results = make_searcher(dir.path(), ".toml").run();
        assert!(results.is_empty());
    }

    #[test]
    fn searches_subdirectories_recursively() {
        let dir = tempdir().unwrap();
        let sub = dir.path().join("src");
        fs::create_dir(&sub).unwrap();
        fs::write(sub.join("lib.rs"), "").unwrap();

        let results = make_searcher(dir.path(), ".rs").run();
        assert_eq!(results.len(), 1);
    }

    #[test]
    fn rejects_nonexistent_directory() {
        let err = SearchConfig::new("/nonexistent/path/xyz", "pattern");
        assert!(matches!(err, Err(SearchError::DirectoryNotFound(_))));
    }

    #[test]
    fn rejects_empty_pattern() {
        let dir = tempdir().unwrap();
        let err = SearchConfig::new(dir.path(), "   ");
        assert!(matches!(err, Err(SearchError::EmptyPattern)));
    }
}
