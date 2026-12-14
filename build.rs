use std::process::Command;

fn git(args: &[&str]) -> Option<String> {
    let output = Command::new("git").args(args).output().ok()?;
    output.status.success().then(|| {
        String::from_utf8(output.stdout)
            .expect("git output must be UTF-8")
            .trim()
            .to_owned()
    })
}

fn main() {
    #[cfg(feature = "bundled-template")]
    embed_template();
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=YPST_BUILD_COMMIT");
    for name in ["HEAD", "packed-refs"] {
        if let Some(path) = git(&["rev-parse", "--git-path", name]) {
            println!("cargo:rerun-if-changed={path}");
        }
    }
    if let Some(reference) = git(&["symbolic-ref", "-q", "HEAD"])
        && let Some(path) = git(&["rev-parse", "--git-path", &reference])
    {
        println!("cargo:rerun-if-changed={path}");
    }
    let commit = std::env::var("YPST_BUILD_COMMIT")
        .ok()
        .or_else(|| git(&["rev-parse", "HEAD"]))
        .expect("build from a Git checkout or set YPST_BUILD_COMMIT");
    assert!(
        matches!(commit.len(), 40 | 64) && commit.bytes().all(|b| b.is_ascii_hexdigit()),
        "YPST_BUILD_COMMIT must be a full Git commit ID"
    );
    println!("cargo:rustc-env=YPST_BUILD_COMMIT={commit}");
}

// Share the package inventory with the standalone archive builder.
#[cfg(feature = "bundled-template")]
fn embed_template() {
    use std::{env, fs, path::PathBuf};
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    println!("cargo:rerun-if-changed=ypst-template/package.files");
    let mut files = String::from("&[\n");
    for source in include_str!("ypst-template/package.files").lines() {
        println!("cargo:rerun-if-changed={source}");
        let name = source.strip_prefix("ypst-template/").unwrap_or(source);
        let mut text = fs::read_to_string(source).unwrap();
        if name == "html/html.typ" {
            text = text.replace("../../html/", "./");
        }
        files.push_str(&format!("({name:?}, {text:?}),\n"));
    }
    files.push(']');
    fs::write(out.join("template.rs"), files).unwrap();
}
