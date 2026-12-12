//! Copies back what the app writes into a local copy of a picked folder.
//!
//! Android answers a folder pick with an address, not a path, so the app
//! works in a local copy. A file in it that is new or changed, and has held
//! its size and time for one tick, is handed to `place` with its path
//! relative to the copy. Watching ends after [`WATCH`].

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

const TICK: Duration = Duration::from_secs(2);
/// How long a picked folder is watched after it is chosen.
const WATCH: Duration = Duration::from_secs(30 * 60);

type Stamp = (u64, Option<SystemTime>);

/// Watches `dir` for [`WATCH`], handing each settled new or changed file to
/// `place(relative, local)`. A file `place` refuses is offered again when it
/// next changes.
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
pub(crate) fn copy_back(dir: &Path, place: &dyn Fn(&Path, &Path) -> bool) {
    let mut placed = stamps(dir);
    let mut seen = placed.clone();
    let ticks = WATCH.as_secs() / TICK.as_secs();
    for _ in 0..ticks {
        std::thread::sleep(TICK);
        let now = stamps(dir);
        settle(dir, &now, &seen, &mut placed, place);
        seen = now;
    }
}

/// Places every file whose stamp differs from `placed` and matches `seen`
/// (unchanged since the last tick).
fn settle(
    dir: &Path,
    now: &HashMap<PathBuf, Stamp>,
    seen: &HashMap<PathBuf, Stamp>,
    placed: &mut HashMap<PathBuf, Stamp>,
    place: &dyn Fn(&Path, &Path) -> bool,
) {
    for (path, stamp) in now {
        if placed.get(path) == Some(stamp) || seen.get(path) != Some(stamp) {
            continue;
        }
        let Ok(relative) = path.strip_prefix(dir) else {
            continue;
        };
        placed.insert(path.clone(), *stamp);
        if !place(relative, path) {
            placed.remove(path);
        }
    }
}

/// Every file under `dir` with its size and modification time.
fn stamps(dir: &Path) -> HashMap<PathBuf, Stamp> {
    let mut out = HashMap::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(at) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&at) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let Ok(meta) = entry.metadata() else { continue };
            if meta.is_dir() {
                stack.push(path);
            } else {
                out.insert(path, (meta.len(), meta.modified().ok()));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn a_new_file_is_placed_once_it_settles_and_an_old_one_never() {
        let dir = std::env::temp_dir().join(format!("pdfcer-mirror-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("sub")).unwrap();
        std::fs::write(dir.join("old.txt"), b"old").unwrap();
        let mut placed = stamps(&dir);
        std::fs::write(dir.join("sub").join("new.txt"), b"new").unwrap();
        let got = RefCell::new(Vec::new());
        let place = |rel: &Path, _: &Path| {
            got.borrow_mut().push(rel.to_path_buf());
            true
        };
        let first = stamps(&dir);
        settle(&dir, &first, &HashMap::new(), &mut placed, &place);
        assert!(got.borrow().is_empty(), "not yet settled");
        settle(&dir, &first, &first, &mut placed, &place);
        assert_eq!(*got.borrow(), vec![Path::new("sub").join("new.txt")]);
        settle(&dir, &first, &first, &mut placed, &place);
        assert_eq!(got.borrow().len(), 1, "placed once");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
