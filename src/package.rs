//! Optional local Typst package installation and synchronization.
use super::BUILD_COMMIT;
use std::{
    env, fs,
    io::Write,
    path::{Path, PathBuf},
};

const COMMIT_FILE: &str = ".ypst-commit";
const PACKAGE_FILES: &[(&str, &str)] = include!(concat!(env!("OUT_DIR"), "/template.rs"));

fn package_directory(
    platform: &str,
    appdata: Option<&str>,
    xdg: Option<&str>,
    home: Option<&str>,
) -> Result<PathBuf, String> {
    let home = home.filter(|v| !v.is_empty()).map(PathBuf::from);
    let base = match platform {
        "windows" => appdata
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .or_else(|| home.as_ref().map(|p| p.join("AppData/Roaming"))),
        "macos" => home.as_ref().map(|p| p.join("Library/Application Support")),
        _ => xdg
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .or_else(|| home.as_ref().map(|p| p.join(".local/share"))),
    }
    .ok_or("cannot locate the user package directory")?;
    Ok(base.join("typst/packages/local/ypst-template/0.1.0"))
}

pub(super) fn default_package_directory() -> Result<PathBuf, String> {
    package_directory(
        env::consts::OS,
        env::var("APPDATA").ok().as_deref(),
        env::var("XDG_DATA_HOME").ok().as_deref(),
        env::var("HOME")
            .ok()
            .or_else(|| env::var("USERPROFILE").ok())
            .as_deref(),
    )
}

pub(super) fn compile_package_directory(args: &[String]) -> Result<PathBuf, String> {
    let mut root = env::var_os("TYPST_PACKAGE_PATH").map(PathBuf::from);
    for (i, arg) in args.iter().enumerate() {
        if arg == "--package-path" {
            root = Some(PathBuf::from(
                args.get(i + 1).ok_or("missing --package-path value")?,
            ));
        } else if let Some(value) = arg.strip_prefix("--package-path=") {
            root = Some(PathBuf::from(value));
        }
    }
    match root {
        Some(root) => Ok(root.join("local/ypst-template/0.1.0")),
        None => default_package_directory(),
    }
}

pub(super) fn ensure_package(target: &Path) -> Result<bool, String> {
    if fs::read_to_string(target.join(COMMIT_FILE)).ok().as_deref() == Some(BUILD_COMMIT) {
        return Ok(false);
    }
    install_package(target)?;
    Ok(true)
}

pub(super) fn install_package(target: &Path) -> Result<(), String> {
    for (name, contents) in PACKAGE_FILES {
        let path = target.join(name);
        fs::create_dir_all(path.parent().unwrap())
            .map_err(|e| format!("{}: {e}", path.display()))?;
        if fs::read(&path).ok().as_deref() != Some(contents.as_bytes()) {
            let mut temp = tempfile::NamedTempFile::new_in(path.parent().unwrap())
                .map_err(|e| e.to_string())?;
            temp.write_all(contents.as_bytes())
                .map_err(|e| e.to_string())?;
            temp.persist(&path)
                .map_err(|e| format!("{}: {e}", path.display()))?;
        }
    }
    fs::write(target.join(COMMIT_FILE), BUILD_COMMIT)
        .map_err(|e| format!("{}: {e}", target.join(COMMIT_FILE).display()))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn package_commit_controls_automatic_refresh() {
        let root = tempfile::tempdir().unwrap();
        let target = root.path().join("package");
        assert!(ensure_package(&target).unwrap());
        assert_eq!(
            fs::read_to_string(target.join(COMMIT_FILE)).unwrap(),
            BUILD_COMMIT
        );
        fs::write(target.join("lib.typ"), "local edit").unwrap();
        assert!(!ensure_package(&target).unwrap());
        assert_eq!(
            fs::read_to_string(target.join("lib.typ")).unwrap(),
            "local edit"
        );
        fs::write(target.join(COMMIT_FILE), "older commit").unwrap();
        assert!(ensure_package(&target).unwrap());
        assert_eq!(
            fs::read_to_string(target.join("lib.typ")).unwrap(),
            include_str!("../ypst-template/lib.typ")
        );
        fs::remove_file(target.join(COMMIT_FILE)).unwrap();
        assert!(ensure_package(&target).unwrap());
    }

    #[test]
    fn compile_package_path_accepts_both_option_forms() {
        for args in [
            vec!["--package-path", "custom"],
            vec!["--package-path=custom"],
        ] {
            let args: Vec<String> = args.into_iter().map(str::to_owned).collect();
            assert_eq!(
                compile_package_directory(&args).unwrap(),
                PathBuf::from("custom/local/ypst-template/0.1.0")
            );
        }
    }

    #[test]
    fn install_uses_fixed_version_and_preserves_other_files() {
        let root = tempfile::tempdir().unwrap();
        let target = root.path().join("ypst-template/0.1.0");
        fs::create_dir_all(target.join("fonts")).unwrap();
        fs::write(target.join("fonts/custom.ttf"), b"font").unwrap();
        install_package(&target).unwrap();
        assert_eq!(
            fs::read_to_string(target.join("lib.typ")).unwrap(),
            include_str!("../ypst-template/lib.typ")
        );
        assert_eq!(fs::read(target.join("fonts/custom.ttf")).unwrap(), b"font");
        install_package(&target).unwrap();
    }
    #[test]
    #[cfg(not(windows))]
    fn package_path_respects_xdg_and_fixed_version() {
        let path = package_directory("linux", None, Some("relative"), Some("/home/test")).unwrap();
        assert_eq!(
            path,
            PathBuf::from("/home/test/.local/share/typst/packages/local/ypst-template/0.1.0")
        );
        assert_eq!(
            package_directory("linux", None, Some("/data"), Some("/home/test")).unwrap(),
            PathBuf::from("/data/typst/packages/local/ypst-template/0.1.0")
        );
    }
    #[test]
    fn package_path_respects_windows_appdata_and_fixed_version() {
        let appdata = std::env::temp_dir().join("ypst-test-appdata");
        let path = package_directory("windows", appdata.to_str(), None, None).unwrap();
        assert_eq!(
            path,
            appdata.join("typst/packages/local/ypst-template/0.1.0")
        );
    }
}
