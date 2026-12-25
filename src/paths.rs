use std::{
    error::Error,
    fmt,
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
