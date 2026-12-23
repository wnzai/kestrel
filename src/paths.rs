use std::path::{Path, PathBuf};

pub fn config_path() -> Option<PathBuf> {
    resolve(
        |key| {
            std::env::var_os(key)
                .filter(|s| !s.is_empty())
                .map(PathBuf::from)
        },
        |path| path.exists(),
    )
}

#[allow(dead_code)]
pub fn config_path_in_config_dir(base: &Path) -> PathBuf {
    select_in_config_dir(base, |path| path.exists())
}

fn select_in_config_dir(base: &Path, exists: impl Fn(&Path) -> bool) -> PathBuf {
    let new_dir = base.join("magpie-rust");
    let legacy_dir = base.join("kestrel");
    if !exists(&new_dir) && exists(&legacy_dir) {
        legacy_dir.join("kestrel.env")
    } else {
        new_dir.join("magpie-rust.env")
    }
}

fn resolve(
    get: impl Fn(&str) -> Option<PathBuf>,
    exists: impl Fn(&Path) -> bool,
) -> Option<PathBuf> {
    get("MAGPIE_RUST_CONFIG")
        .or_else(|| get("KESTREL_CONFIG"))
        .or_else(|| {
            get("XDG_CONFIG_HOME")
                .or_else(|| get("HOME").map(|p| p.join(".config")))
                .or_else(|| if cfg!(windows) { get("APPDATA") } else { None })
                .or_else(|| get("USERPROFILE").map(|p| p.join(".config")))
                .map(|p| select_in_config_dir(&p, &exists))
        })
}

#[test]
fn explicit_home_beats_roaming_profile() {
    let vars = [
        ("MAGPIE_RUST_CONFIG", "magpie-override"),
        ("KESTREL_CONFIG", "override"),
        ("XDG_CONFIG_HOME", "xdg"),
        ("HOME", "sandbox"),
        ("APPDATA", "roaming"),
        ("USERPROFILE", "other"),
    ];
    for (n, expected) in [
        "magpie-override",
        "override",
        "xdg/magpie-rust/magpie-rust.env",
        "sandbox/.config/magpie-rust/magpie-rust.env",
    ]
    .iter()
    .enumerate()
    {
        assert_eq!(
            resolve(
                |k| vars[n..]
                    .iter()
                    .find(|(name, _)| k == *name)
                    .map(|(_, v)| PathBuf::from(v)),
                |_| false
            ),
            Some(PathBuf::from(expected))
        );
    }
}

#[test]
fn legacy_kestrel_dir_used_when_present_and_new_dir_missing() {
    let resolved = resolve(
        |k| (k == "HOME").then(|| PathBuf::from("sandbox")),
        |p| p == Path::new("sandbox/.config/kestrel"),
    );
    assert_eq!(
        resolved,
        Some(PathBuf::from("sandbox/.config/kestrel/kestrel.env"))
    );
}

#[test]
fn new_magpie_rust_dir_preferred_when_both_exist() {
    let resolved = resolve(
        |k| (k == "HOME").then(|| PathBuf::from("sandbox")),
        |p| {
            p == Path::new("sandbox/.config/kestrel")
                || p == Path::new("sandbox/.config/magpie-rust")
        },
    );
    assert_eq!(
        resolved,
        Some(PathBuf::from("sandbox/.config/magpie-rust/magpie-rust.env"))
    );
}
