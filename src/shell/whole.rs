//! The one writer of a file of the working tree whole, which `nuc blobs`, `nuc budget --lower`,
//! and `nuc setup --close` share: it makes a file beside the file anew, writes the bytes into it,
//! and renames it over the file (Q-8, API-setup-close-names-side-effects §9).

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

/// The file beside `target` that [`write`] makes before it renames it over `target`.
pub(super) fn beside(target: &Path) -> PathBuf {
    let mut beside = target.as_os_str().to_owned();
    beside.push(".nuc-tmp");
    PathBuf::from(beside)
}

/// Whether a path stands beside `target` where [`write`] makes its file, whatever it is: a file,
/// a directory, or a symbolic link, dangling or not. A test of existence, which reads nothing.
pub(super) fn stands_beside(target: &Path) -> bool {
    fs::symlink_metadata(beside(target)).is_ok()
}

/// The file `target` written whole with `bytes`: into the file beside it, made anew, then renamed
/// over it, so that a write that fails leaves the file as it was and a hard link to it from outside
/// the tree carries no byte out (Q-8). The file beside takes `mode` where the caller gives one.
/// Where a path already stands beside the file, a link, a file, or a directory, the write fails
/// and that path is neither written through nor removed (Q-8, Q-12). Where a later step fails, the
/// file beside is removed.
pub(super) fn write(target: &Path, bytes: &[u8], mode: Option<fs::Permissions>) -> io::Result<()> {
    let beside = beside(target);
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&beside)?;
    let written = file
        .write_all(bytes)
        .and_then(|()| file.sync_all())
        .and_then(|()| match mode {
            Some(mode) => fs::set_permissions(&beside, mode),
            None => Ok(()),
        })
        .and_then(|()| fs::rename(&beside, target));
    drop(file);
    if written.is_err() {
        // Windows removes no file that is read-only, as the mode just set may make it.
        if let Ok(meta) = fs::symlink_metadata(&beside) {
            let mut writable = meta.permissions();
            #[allow(clippy::permissions_set_readonly_false)]
            writable.set_readonly(false);
            let _ = fs::set_permissions(&beside, writable);
        }
        let _ = fs::remove_file(&beside);
    }
    written
}
