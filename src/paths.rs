use std::path::PathBuf;

pub fn config_path() -> Option<PathBuf> {
    resolve(|key| {
        std::env::var_os(key)
            .filter(|s| !s.is_empty())
            .map(PathBuf::from)
    })
}

fn resolve(get: impl Fn(&str) -> Option<PathBuf>) -> Option<PathBuf> {
    get("MAGPIE_RUST_CONFIG")
        .or_else(|| get("KESTREL_CONFIG"))
        .or_else(|| {
            get("XDG_CONFIG_HOME")
                .or_else(|| get("HOME").map(|p| p.join(".config")))
                .or_else(|| if cfg!(windows) { get("APPDATA") } else { None })
                .or_else(|| get("USERPROFILE").map(|p| p.join(".config")))
                .map(|p| p.join("kestrel").join("kestrel.env"))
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
        "xdg/kestrel/kestrel.env",
        "sandbox/.config/kestrel/kestrel.env",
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
