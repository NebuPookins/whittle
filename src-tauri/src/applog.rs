//! Diagnostic log to a file.
//!
//! The webview's console is not reachable from a normal run, and the failure
//! being chased lives in the seam between the two: whether the media element
//! ever asks for the file, and what it does with what it gets. Both sides write
//! here so the sequence can be read in one place.
//!
//! Recreated on every launch, so a file holds exactly one run.
//!
//! The log is private to the user who ran Whittle: it records the paths of the
//! files opened and the preview server's URLs, whose token is all that keeps
//! other local users from streaming the open video (see `preview`).

use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

/// `$WHITTLE_LOG`, or `whittle.log` in the per-user runtime directory
/// (`$XDG_RUNTIME_DIR`), falling back to the temp directory.
pub fn path() -> PathBuf {
    std::env::var_os("WHITTLE_LOG")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            std::env::var_os("XDG_RUNTIME_DIR")
                .filter(|d| !d.is_empty())
                .map(PathBuf::from)
                .unwrap_or_else(std::env::temp_dir)
                .join("whittle.log")
        })
}

/// Create the log afresh, readable by its owner alone.
///
/// The previous run's file is removed and a new one created exclusively rather
/// than truncated in place: in a shared directory like `/tmp`, another user
/// could have planted a world-readable file or a symlink at the path first, and
/// opening that would hand them the log (or let them aim our writes at a file
/// of ours). If such a file cannot be removed, the exclusive create fails and
/// the run goes unlogged rather than leaking.
fn create_private(path: &Path) -> std::io::Result<File> {
    let _ = std::fs::remove_file(path);
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options.open(path)
}

fn started() -> &'static Instant {
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now)
}

fn sink() -> Option<&'static Mutex<File>> {
    static SINK: OnceLock<Option<Mutex<File>>> = OnceLock::new();
    SINK.get_or_init(|| {
        create_private(&path()).ok().map(Mutex::new)
    })
    .as_ref()
}

/// Open the log for this run and announce where it is.
pub fn init() {
    let _ = started();
    let epoch_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);

    match sink() {
        Some(_) => {
            line("app", &format!("log opened, unix_ms={epoch_ms}"));
            eprintln!("Whittle log: {}", path().display());
        }
        None => eprintln!(
            "Whittle could not open a log at {} — set $WHITTLE_LOG to a writable path.",
            path().display()
        ),
    }
}

/// Append one line, tagged with `scope` and milliseconds since launch.
pub fn line(scope: &str, message: &str) {
    let Some(sink) = sink() else { return };
    let ms = started().elapsed().as_millis();
    let mut file = sink.lock().unwrap_or_else(|e| e.into_inner());
    let _ = writeln!(file, "[{ms:>8}ms] {scope:<8} {message}");
    // Flushed per line: the run this log exists to explain may end in a crash,
    // and a buffered tail would lose exactly the part that mattered.
    let _ = file.flush();
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The whole point of this module is that a line survives to disk, so that
    /// is what gets asserted — through the real file, not a fake sink.
    ///
    /// Sole test in this module by necessity: the sink binds once per process.
    #[test]
    fn lines_reach_the_file_and_carry_their_scope() {
        let target = std::env::temp_dir().join(format!(
            "whittle-applog-test-{}.log",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&target);
        std::env::set_var("WHITTLE_LOG", &target);

        init();
        line("probe", "opened /v/clip.mkv");
        line("preview", "-> 206 bytes 0-4194303/900000000");

        let written = std::fs::read_to_string(&target).expect("log file should exist");
        assert!(written.contains("opened /v/clip.mkv"), "{written}");
        assert!(written.contains("probe"), "{written}");
        assert!(written.contains("-> 206"), "{written}");
        assert_eq!(written.lines().count(), 3, "header plus two lines: {written}");

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&target).unwrap().permissions().mode();
            assert_eq!(mode & 0o077, 0, "only the owner may read the log: {mode:o}");
        }

        let _ = std::fs::remove_file(&target);
    }
}
