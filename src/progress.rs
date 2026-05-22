/// Abstraction over progress reporting so the searcher
/// stays decoupled from any specific UI library.
pub trait ProgressReporter: Send {
    fn tick(&self, scanned: u64);
    fn finish(&self, scanned: u64, found: usize);
}

// ── Indicatif implementation ─────────────────────────────────────────────────

use indicatif::{ProgressBar, ProgressStyle};

pub struct SpinnerReporter {
    pb: ProgressBar,
}

impl SpinnerReporter {
    pub fn new() -> Self {
        let pb = ProgressBar::new_spinner();
        pb.set_style(
            ProgressStyle::with_template("{spinner:.cyan} [{elapsed_precise}] {msg}")
                .unwrap()
                .tick_strings(&["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"]),
        );
        pb.set_message("Scanning files...");
        Self { pb }
    }
}

impl Default for SpinnerReporter {
    fn default() -> Self {
        Self::new()
    }
}

impl ProgressReporter for SpinnerReporter {
    fn tick(&self, scanned: u64) {
        self.pb.set_message(format!("Scanned {} files...", scanned));
        self.pb.tick();
    }

    fn finish(&self, scanned: u64, found: usize) {
        self.pb.finish_with_message(format!(
            "Done! Scanned {} files, found {} match(es).",
            scanned, found
        ));
    }
}

// ── No-op implementation (useful for tests) ──────────────────────────────────

pub struct NoopReporter;

impl ProgressReporter for NoopReporter {
    fn tick(&self, _scanned: u64) {}
    fn finish(&self, _scanned: u64, _found: usize) {}
}
