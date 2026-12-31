//! Managed in-place upgrade with staged payload, file-by-file backup and explicit recovery.
use super::{check_path, install_files, prune_dirs, safe_path, unsafe_node, Lang, MARKER};
use std::{
    collections::BTreeSet,
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    process,
    time::{SystemTime, UNIX_EPOCH},
};

pub const LOCK: &str = ".infinite-transaction";
pub const PREFIX: &str = ".infinite-update-";
const MAX_MANIFEST: u64 = 2_500_000;

pub fn reserved(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    matches!(lower.as_str(), MARKER | LOCK | ".infinite-path-added")
}

fn file_exists(path: &Path) -> Result<bool, String> {
    match fs::symlink_metadata(path) {
        Ok(meta) if meta.is_file() && !unsafe_node(path) => Ok(true),
        Ok(_) => Err(format!("Not a regular unlinked file: {}", path.display())),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error.to_string()),
    }
}

fn read_small(path: &Path) -> Result<String, String> {
    if !file_exists(path)? || fs::metadata(path).map_err(|e| e.to_string())?.len() > MAX_MANIFEST {
        return Err(format!("Invalid or missing manifest: {}", path.display()));
    }
    fs::read_to_string(path).map_err(|e| e.to_string())
}

fn parse(text: &str) -> Result<Vec<String>, String> {
    let mut lines = text.lines();
    if lines.next() != Some("INFINITE setup 1") {
        return Err("Unrecognized INFINITE installation manifest".into());
    }
    let names: Vec<String> = lines.map(str::to_owned).collect();
    let mut seen = BTreeSet::new();
    let cli = if cfg!(windows) { "inf.exe" } else { "inf" };
    let uninstaller = if cfg!(windows) {
        "uninstall.exe"
    } else {
        "uninstall"
    };
    if names.len() > 10000
        || !names.iter().any(|name| name == cli)
        || !names.iter().any(|name| name == uninstaller)
        || names.iter().any(|name| {
            !safe_path(name) || reserved(name) || !seen.insert(name.to_ascii_lowercase())
        })
    {
        return Err("Invalid managed installation manifest".into());
    }
    Ok(names)
}

pub fn managed_names(root: &Path) -> Result<Vec<String>, String> {
    parse(&read_small(&check_path(root, MARKER)?)?)
}

pub fn existing_language(root: &Path) -> Option<Lang> {
    let names = managed_names(root).ok()?;
    let mut found = names.iter().filter_map(|name| {
        let language = name.strip_prefix("docs/")?.strip_suffix("/START.md")?;
        super::locale_index(language)
    });
    let first = found.next()?;
    if found.next().is_none() {
        Some(first)
    } else {
        None
    }
}

pub fn has_lock(root: &Path) -> bool {
    fs::symlink_metadata(root.join(LOCK)).is_ok()
}

fn write_new(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let mut f = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|e| e.to_string())?;
    let result = f.write_all(bytes).and_then(|()| f.sync_all());
    drop(f);
    if result.is_err() {
        let _ = fs::remove_file(path);
    }
    result.map_err(|e| e.to_string())
}

fn make_parent(path: &Path) -> Result<(), String> {
    fs::create_dir_all(path.parent().ok_or("Missing parent directory")?).map_err(|e| e.to_string())
}

fn move_file(from: &Path, to: &Path) -> Result<(), String> {
    if file_exists(to)? {
        return Err(format!("Refusing to overwrite {}", to.display()));
    }
    make_parent(to)?;
    fs::rename(from, to).map_err(|e| format!("{}: {e}", from.display()))
}

fn link_file(from: &Path, to: &Path) -> Result<(), String> {
    make_parent(to)?;
    fs::hard_link(from, to).map_err(|e| format!("{}: {e}", to.display()))
}

fn validate_installation(root: &Path, old: &[String], next: &[String]) -> Result<(), String> {
    for name in old {
        file_exists(&check_path(root, name)?)?;
    }
    let managed: BTreeSet<_> = old.iter().map(String::as_str).collect();
    for name in next {
        let path = check_path(root, name)?;
        if file_exists(&path)? && !managed.contains(name.as_str()) {
            return Err(format!("Unmanaged file collision: {}", path.display()));
        }
    }
    Ok(())
}

fn create_transaction(root: &Path) -> Result<PathBuf, String> {
    let parent = root.parent().ok_or("Missing installation parent")?;
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_nanos();
    let path = parent.join(format!("{PREFIX}{}-{now}", process::id()));
    fs::create_dir(&path).map_err(|e| e.to_string())?;
    Ok(path)
}

fn transaction_path(root: &Path) -> Result<PathBuf, String> {
    let lock = check_path(root, LOCK)?;
    let text = read_small(&lock)?;
    let name = text.trim();
    if !name.starts_with(PREFIX)
        || name.len() > 100
        || !name[PREFIX.len()..]
            .bytes()
            .all(|b| b.is_ascii_digit() || b == b'-')
        || name[PREFIX.len()..].is_empty()
    {
        return Err("Invalid recovery transaction name".into());
    }
    let path = root
        .parent()
        .ok_or("Missing installation parent")?
        .join(name);
    if unsafe_node(&path) || !path.is_dir() {
        return Err(format!("Recovery directory is missing: {}", path.display()));
    }
    Ok(path)
}

fn same_content(left: &Path, right: &Path) -> Result<bool, String> {
    // Both files are bounded installer payload members. Never follow a link.
    if !file_exists(left)? || !file_exists(right)? {
        return Ok(false);
    }
    let l = fs::metadata(left).map_err(|e| e.to_string())?.len();
    let r = fs::metadata(right).map_err(|e| e.to_string())?.len();
    if l != r || l > super::LIMIT as u64 {
        return Ok(false);
    }
    Ok(fs::read(left).map_err(|e| e.to_string())? == fs::read(right).map_err(|e| e.to_string())?)
}

fn release_transaction(root: &Path, tx: &Path) -> Result<(), String> {
    fs::remove_file(check_path(root, LOCK)?).map_err(|e| e.to_string())?;
    // The uniquely created sibling belongs only to this transaction.
    let _ = fs::remove_dir_all(tx);
    Ok(())
}

fn recover_transaction(root: &Path, tx: &Path) -> Result<(), String> {
    if unsafe_node(tx) {
        return Err("Unsafe recovery directory".into());
    }
    let old = parse(&read_small(&check_path(tx, "old-list")?)?)?;
    let next = parse(&read_small(&check_path(tx, "new-list")?)?)?;
    let pending = tx.join("new");
    let backup = tx.join("old");
    if unsafe_node(&pending) || unsafe_node(&backup) || !pending.is_dir() || !backup.is_dir() {
        return Err("Unsafe transaction contents".into());
    }
    if file_exists(&check_path(tx, "committed")?)? {
        // Publication was completed; only finalize cleanup.
        prune_dirs(root, &old.iter().map(String::as_str).collect::<Vec<_>>());
        return release_transaction(root, tx);
    }
    let restoring = check_path(tx, "restoring")?;
    if !file_exists(&restoring)? {
        if file_exists(&check_path(tx, "publish")?)? {
            // Publication uses exclusive hard links; remove only known staged bytes.
            for name in next
                .iter()
                .map(String::as_str)
                .chain(std::iter::once(MARKER))
            {
                let destination = check_path(root, name)?;
                let source = check_path(&pending, name)?;
                if file_exists(&destination)? {
                    if !same_content(&destination, &source)? {
                        return Err(format!(
                            "Recovery cannot remove a changed or unmanaged file: {}",
                            destination.display()
                        ));
                    }
                    fs::remove_file(&destination).map_err(|e| e.to_string())?;
                }
            }
            prune_dirs(root, &next.iter().map(String::as_str).collect::<Vec<_>>());
        }
        // After this marker recovery only restores remaining backups; it is idempotent.
        write_new(&restoring, b"restore\n")?;
    }
    for name in old
        .iter()
        .map(String::as_str)
        .chain(std::iter::once(MARKER))
    {
        let source = check_path(&backup, name)?;
        if file_exists(&source)? {
            move_file(&source, &check_path(root, name)?)?;
        }
    }
    // Verify the old managed manifest was restored before releasing the lock.
    if managed_names(root)? != old {
        return Err("Failed to restore the previous installation manifest".into());
    }
    release_transaction(root, tx)
}

pub fn recover(root: &Path) -> Result<(), String> {
    let path = transaction_path(root)?;
    recover_transaction(root, &path).map_err(|error| format!("{error}; backup: {}", path.display()))
}

pub fn upgrade(root: &Path, records: &[(&str, &[u8])], language: Lang) -> Result<(), String> {
    let old = managed_names(root)?;
    if has_lock(root) {
        return Err("An update transaction already exists".into());
    }
    let tx = create_transaction(root)?;
    let pending = tx.join("new");
    let backup = tx.join("old");
    let mut locked = false;
    let prepare = (|| {
        install_files(&pending, records, language)?;
        fs::create_dir(&backup).map_err(|e| e.to_string())?;
        let next = managed_names(&pending)?;
        validate_installation(root, &old, &next)?;
        write_new(
            &tx.join("old-list"),
            read_small(&root.join(MARKER))?.as_bytes(),
        )?;
        write_new(
            &tx.join("new-list"),
            read_small(&pending.join(MARKER))?.as_bytes(),
        )?;
        let lock = check_path(root, LOCK)?;
        write_new(
            &lock,
            tx.file_name()
                .and_then(|n| n.to_str())
                .ok_or("Invalid transaction name")?
                .as_bytes(),
        )?;
        locked = true;
        if managed_names(root)? != old {
            return Err("Installation changed during staging; retry update".into());
        }
        validate_installation(root, &old, &next)?;
        Ok::<Vec<String>, String>(next)
    })();
    let next = match prepare {
        Ok(next) => next,
        Err(error) => {
            if !locked || fs::remove_file(root.join(LOCK)).is_ok() {
                let _ = fs::remove_dir_all(&tx);
            }
            return Err(error);
        }
    };
    let publish = (|| {
        for name in old
            .iter()
            .map(String::as_str)
            .chain(std::iter::once(MARKER))
        {
            let source = check_path(root, name)?;
            if file_exists(&source)? {
                move_file(&source, &check_path(&backup, name)?)?;
            }
        }
        write_new(&tx.join("publish"), b"publish\n")?;
        for name in next
            .iter()
            .map(String::as_str)
            .chain(std::iter::once(MARKER))
        {
            link_file(&check_path(&pending, name)?, &check_path(root, name)?)?;
        }
        write_new(&tx.join("committed"), b"commit\n")
    })();
    if let Err(error) = publish {
        return match recover_transaction(root, &tx) {
            Ok(()) => Err(format!("{error}; previous installation restored")),
            Err(rollback) => Err(format!(
                "{error}; recovery required: {rollback}; backup: {}",
                tx.display()
            )),
        };
    }
    prune_dirs(root, &old.iter().map(String::as_str).collect::<Vec<_>>());
    release_transaction(root, &tx)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn root() -> PathBuf {
        use std::sync::atomic::{AtomicU64, Ordering};

        // Wall-clock precision can be coarser than parallel test startup.
        // Allocate a distinct directory even if timestamps are identical.
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        loop {
            let serial = NEXT.fetch_add(1, Ordering::Relaxed);
            let name = format!("inf-upgrade-{}-{time}-{serial}", process::id());
            let base = std::env::temp_dir().join(name);
            match fs::create_dir(&base) {
                Ok(()) => return base.join("infinite"),
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => panic!("cannot create test directory: {error}"),
            }
        }
    }

    fn records(data: &[u8]) -> Vec<(&'static str, &[u8])> {
        let cli = if cfg!(windows) { "inf.exe" } else { "inf" };
        let uninstaller = if cfg!(windows) {
            "uninstall.exe"
        } else {
            "uninstall"
        };
        vec![
            (cli, data),
            (uninstaller, b"remove"),
            ("docs/uz/START.md", b"uz"),
            ("docs/ru/START.md", b"ru"),
            ("scripts/test.txt", data),
        ]
    }

    #[test]
    fn update_preserves_unmanaged_files_and_switches_locale() {
        let root = root();
        install_files(&root, &records(b"old"), 1).unwrap();
        fs::write(root.join("project.infy"), b"user").unwrap();
        upgrade(&root, &records(b"new"), 2).unwrap();
        assert_eq!(existing_language(&root), Some(2));
        assert!(!root.join("docs/uz/START.md").exists());
        assert_eq!(fs::read(root.join("project.infy")).unwrap(), b"user");
        assert_eq!(fs::read(root.join("scripts/test.txt")).unwrap(), b"new");
        assert!(!has_lock(&root));
        fs::remove_dir_all(root.parent().unwrap()).unwrap();
    }

    #[test]
    fn unmanaged_collision_is_rejected_without_changes() {
        let root = root();
        install_files(&root, &records(b"old"), 1).unwrap();
        fs::create_dir_all(root.join("docs/ru")).unwrap();
        fs::write(root.join("docs/ru/START.md"), b"unmanaged").unwrap();
        assert!(upgrade(&root, &records(b"new"), 2).is_err());
        assert_eq!(existing_language(&root), Some(1));
        assert_eq!(
            fs::read(root.join("docs/ru/START.md")).unwrap(),
            b"unmanaged"
        );
        assert_eq!(fs::read(root.join("scripts/test.txt")).unwrap(), b"old");
        assert!(!has_lock(&root));
        fs::remove_dir_all(root.parent().unwrap()).unwrap();
    }

    #[test]
    fn recover_interrupted_publication_restores_previous_payload() {
        let root = root();
        install_files(&root, &records(b"old"), 1).unwrap();
        let tx = create_transaction(&root).unwrap();
        let pending = tx.join("new");
        let backup = tx.join("old");
        install_files(&pending, &records(b"new"), 2).unwrap();
        fs::create_dir(&backup).unwrap();
        write_new(
            &tx.join("old-list"),
            read_small(&root.join(MARKER)).unwrap().as_bytes(),
        )
        .unwrap();
        write_new(
            &tx.join("new-list"),
            read_small(&pending.join(MARKER)).unwrap().as_bytes(),
        )
        .unwrap();
        write_new(
            &root.join(LOCK),
            tx.file_name().unwrap().to_str().unwrap().as_bytes(),
        )
        .unwrap();
        for name in managed_names(&root)
            .unwrap()
            .iter()
            .map(String::as_str)
            .chain(std::iter::once(MARKER))
        {
            move_file(&root.join(name), &backup.join(name)).unwrap();
        }
        write_new(&tx.join("publish"), b"publish\n").unwrap();
        link_file(
            &pending.join("scripts/test.txt"),
            &root.join("scripts/test.txt"),
        )
        .unwrap();
        recover(&root).unwrap();
        assert_eq!(existing_language(&root), Some(1));
        assert_eq!(fs::read(root.join("scripts/test.txt")).unwrap(), b"old");
        assert!(!has_lock(&root));
        assert!(!tx.exists());
        fs::remove_dir_all(root.parent().unwrap()).unwrap();
    }
}
