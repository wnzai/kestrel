use std::{
    error::Error,
    fmt, fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

/// Writes a single line to stderr without panicking on `ENOSPC`, `EPIPE`, or other I/O errors.
#[allow(dead_code)]
pub(crate) fn write_stderr_line(msg: impl fmt::Display) {
    let _ = writeln!(io::stderr(), "{msg}");
}

/// Extracts the underlying OS error from `tempfile`'s `PathError`-wrapped `io::Error`
/// so user-facing errors report only the target path and OS error, never `.tmp*` paths.
#[allow(dead_code)]
pub(crate) fn strip_temp_path(err: &io::Error) -> io::Error {
    if let Some(code) = err.raw_os_error() {
        return io::Error::from_raw_os_error(code);
    }
    let mut cur = err.get_ref().map(|e| e as &(dyn Error + 'static));
    while let Some(src) = cur {
        if let Some(io_err) = src.downcast_ref::<io::Error>()
            && let Some(code) = io_err.raw_os_error()
        {
            return io::Error::from_raw_os_error(code);
        }
        cur = src.source();
    }
    let msg = err.to_string();
    if let Some((head, _)) = msg.rsplit_once(" at path \"") {
        return io::Error::new(err.kind(), head.to_owned());
    }
    io::Error::new(err.kind(), msg)
}

pub(crate) struct ResolvedFile {
    pub(crate) write_path: PathBuf,
    // The desktop crate only needs this flag when preserving Unix mode bits.
    #[cfg_attr(not(unix), allow(dead_code))]
    pub(crate) is_symlink: bool,
    pub(crate) exists: bool,
}

pub(crate) fn resolve_file(path: &Path) -> io::Result<ResolvedFile> {
    match path.symlink_metadata() {
        Ok(meta) if meta.is_file() => Ok(ResolvedFile {
            write_path: path.to_path_buf(),
            is_symlink: false,
            exists: true,
        }),
        Ok(meta) if meta.file_type().is_symlink() => match fs::metadata(path) {
            Ok(target_meta) if target_meta.is_file() => {
                let canonical = fs::canonicalize(path)?;
                Ok(ResolvedFile {
                    write_path: canonical,
                    is_symlink: true,
                    exists: true,
                })
            }
            Ok(_) => Err(io::Error::other(format!(
                "symlink {} points to a non-file",
                path.display()
            ))),
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                let target_desc = fs::read_link(path)
                    .map(|t| format!(" -> {}", t.display()))
                    .unwrap_or_default();
                Err(io::Error::new(
                    io::ErrorKind::NotFound,
                    format!(
                        "dangling symlink {}{} (target does not exist)",
                        path.display(),
                        target_desc
                    ),
                ))
            }
            Err(e) => Err(io::Error::new(
                e.kind(),
                format!("cannot resolve symlink {}: {e}", path.display()),
            )),
        },
        Ok(_) => Err(io::Error::other("refusing a non-file")),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(ResolvedFile {
            write_path: path.to_path_buf(),
            is_symlink: false,
            exists: false,
        }),
        Err(e) => Err(e),
    }
}

pub(crate) fn ensure_writable(path: &Path) -> io::Result<()> {
    let meta = path.symlink_metadata()?;
    if !meta.is_file() {
        return Err(io::Error::other("refusing a symlink or non-file"));
    }
    if meta.permissions().readonly() {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            format!("{} is read-only", path.display()),
        ));
    }
    // A rename only checks the directory. Probe the file itself without truncating it.
    fs::OpenOptions::new()
        .write(true)
        .open(path)
        .map_err(|err| {
            io::Error::new(
                err.kind(),
                format!("{} is not writable: {err}", path.display()),
            )
        })?;
    Ok(())
}

pub(crate) fn resolve_for_write(path: &Path) -> io::Result<ResolvedFile> {
    let resolved = resolve_file(path)?;
    if resolved.exists {
        ensure_writable(&resolved.write_path)?;
    }
    Ok(resolved)
}

/// Stage the replacement beside the final target. Keep the caller's mode policy
/// for ordinary files and preserve the target's permissions for linked files.
pub(crate) fn prepare_write(
    path: &Path,
    data: &[u8],
    mode: Option<u32>,
) -> io::Result<(tempfile::NamedTempFile, PathBuf)> {
    let resolved = resolve_for_write(path)?;
    let target = resolved.write_path;
    let dir = target.parent().unwrap_or(Path::new("."));
    fs::create_dir_all(dir)?;
    let mut tmp = tempfile::NamedTempFile::new_in(dir).map_err(|e| strip_temp_path(&e))?;
    tmp.write_all(data)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let permissions = if resolved.is_symlink || (mode.is_none() && resolved.exists) {
            Some(fs::metadata(&target)?.permissions())
        } else {
            mode.map(|bits| fs::Permissions::from_mode(bits & 0o777))
        };
        if let Some(permissions) = permissions {
            tmp.as_file().set_permissions(permissions)?;
        }
    }
    #[cfg(not(unix))]
    let _ = mode;
    tmp.as_file().sync_all()?;
    Ok((tmp, target))
}

pub(crate) fn write_atomic(
    path: &Path,
    data: &[u8],
    new: bool,
    mode: Option<u32>,
) -> io::Result<()> {
    let (tmp, target) = prepare_write(path, data, mode)?;
    let result = if new {
        tmp.persist_noclobber(path)
    } else {
        tmp.persist(target)
    };
    result.map(|_| ()).map_err(|e| strip_temp_path(&e.error))
}

pub fn config_path() -> Option<PathBuf> {
    resolve(|key| {
        std::env::var_os(key)
            .filter(|s| !s.is_empty())
            .map(PathBuf::from)
    })
}

#[allow(dead_code)]
pub fn config_path_in_config_dir(base: &Path) -> PathBuf {
    base.join("magpie-rust").join("magpie-rust.env")
}

fn resolve(get: impl Fn(&str) -> Option<PathBuf>) -> Option<PathBuf> {
    get("MAGPIE_RUST_CONFIG").or_else(|| {
        get("XDG_CONFIG_HOME")
            .or_else(|| get("HOME").map(|p| p.join(".config")))
            .or_else(|| if cfg!(windows) { get("APPDATA") } else { None })
            .or_else(|| get("USERPROFILE").map(|p| p.join(".config")))
            .map(|p| config_path_in_config_dir(&p))
    })
}

#[cfg(unix)]
#[test]
fn create_only_never_replaces_a_link_or_its_target() {
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join("original");
    let path = dir.path().join("backup");
    fs::write(&target, b"original").unwrap();
    std::os::unix::fs::symlink("original", &path).unwrap();
    let err = write_atomic(&path, b"replacement", true, None).unwrap_err();
    assert_eq!(err.kind(), io::ErrorKind::AlreadyExists);
    assert!(path.is_symlink());
    assert_eq!(fs::read(&target).unwrap(), b"original");
}

#[test]
fn explicit_home_beats_roaming_profile() {
    let vars = [
        ("MAGPIE_RUST_CONFIG", "magpie-override"),
        ("XDG_CONFIG_HOME", "xdg"),
        ("HOME", "sandbox"),
        ("APPDATA", "roaming"),
        ("USERPROFILE", "other"),
    ];
    for (n, expected) in [
        "magpie-override",
        "xdg/magpie-rust/magpie-rust.env",
        "sandbox/.config/magpie-rust/magpie-rust.env",
    ]
    .iter()
    .enumerate()
    {
        assert_eq!(
            resolve(|k| vars[n..]
                .iter()
                .find(|(name, _)| k == *name)
                .map(|(_, v)| PathBuf::from(v))),
            Some(PathBuf::from(expected))
        );
    }
}
