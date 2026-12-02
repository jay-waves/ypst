//! Externalize literal images after remote-image preprocessing, before Typst.
use sha2::{Digest, Sha256};
use std::{
    cell::RefCell,
    collections::BTreeMap,
    fs,
    io::Write,
    path::{Path, PathBuf},
};
use typst_syntax::{
    LinkedNode, Source,
    ast::{self, AstNode},
};

pub struct SiteImages {
    site: PathBuf,
    page: PathBuf,
    pending: Option<RefCell<BTreeMap<PathBuf, tempfile::NamedTempFile>>>,
}

impl SiteImages {
    pub fn new(site: PathBuf, page: PathBuf, preview: bool) -> Self {
        Self {
            site,
            page,
            pending: preview.then(RefCell::default),
        }
    }

    pub fn publish(self) -> Result<(), String> {
        for (path, staged) in self.pending.unwrap_or_default().into_inner() {
            staged.persist(path).map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    fn write_image(&self, target: &Path, bytes: &[u8]) -> Result<(), String> {
        if let Some(pending) = &self.pending
            && let Some(staged) = pending.borrow().get(target)
            && fs::read(staged.path()).ok().as_deref() == Some(bytes)
        {
            return Ok(());
        }
        if fs::read(target).ok().as_deref() == Some(bytes) {
            if let Some(pending) = &self.pending {
                pending.borrow_mut().remove(target);
            }
            return Ok(());
        }
        let dir = target.parent().unwrap();
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        let mut temp = tempfile::NamedTempFile::new_in(dir).map_err(|e| e.to_string())?;
        temp.write_all(bytes).map_err(|e| e.to_string())?;
        if let Some(pending) = &self.pending {
            pending.borrow_mut().insert(target.to_owned(), temp);
        } else {
            temp.persist(target).map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    pub fn rewrite(
        &self,
        source: &str,
        input: &Path,
        root: &Path,
        downloads: Option<&Path>,
    ) -> Result<String, String> {
        let parsed = Source::detached(source);
        let linked = LinkedNode::new(parsed.root());
        let mut edits = Vec::new();
        fn visit(
            node: &LinkedNode<'_>,
            source: &str,
            input: &Path,
            root: &Path,
            downloads: Option<&Path>,
            config: &SiteImages,
            edits: &mut Vec<(std::ops::Range<usize>, String)>,
        ) -> Result<(), String> {
            if let Some(call) = node.get().cast::<ast::FuncCall>()
                && matches!(call.callee(), ast::Expr::Ident(name) if name.as_str() == "image")
            {
                let args: Vec<_> = call.args().items().collect();
                if let Some(ast::Arg::Pos(ast::Expr::Str(path))) = args.first() {
                    let mut attrs = Vec::new();
                    let mut dimensions = Vec::new();
                    let mut supported = true;
                    for arg in args.iter().skip(1) {
                        if let ast::Arg::Named(named) = arg {
                            let name = named.name();
                            if matches!(name.as_str(), "width" | "height") {
                                let range = node
                                    .find(named.expr().span())
                                    .ok_or("missing image argument")?
                                    .range();
                                dimensions.push(format!(
                                    "\"{}:\" + repr({})",
                                    name.as_str(),
                                    &source[range]
                                ));
                            } else if name.as_str() == "alt" {
                                let range = node
                                    .find(named.expr().span())
                                    .ok_or("missing image argument")?
                                    .range();
                                attrs.push(format!("alt: {}", &source[range]));
                            } else {
                                supported = false;
                            }
                        } else {
                            supported = false;
                        }
                    }
                    if supported {
                        let name = path.get();
                        let path = if name.starts_with('/') {
                            root.join(name.trim_start_matches('/'))
                        } else {
                            input
                                .parent()
                                .ok_or("source has no parent")?
                                .join(name.as_str())
                        };
                        let path = fs::canonicalize(&path)
                            .map_err(|e| format!("image {}: {e}", path.display()))?;
                        let relative = path
                            .strip_prefix(root)
                            .map_err(|_| format!("image {} is outside --root", path.display()))?;
                        let bytes = fs::read(&path).map_err(|e| e.to_string())?;
                        let extension = path
                            .extension()
                            .and_then(|e| e.to_str())
                            .unwrap_or("")
                            .to_ascii_lowercase();
                        if matches!(
                            extension.as_str(),
                            "png" | "jpg" | "jpeg" | "gif" | "webp" | "svg"
                        ) {
                            let shared = config.site.join("_shared/typst");
                            let target = if config.pending.is_none() {
                                shared
                                    .join("images")
                                    .join(format!("{:x}.{extension}", Sha256::digest(&bytes)))
                            } else if downloads.is_some() && path.parent() == downloads {
                                // The download filename is derived from its URL.
                                shared
                                    .join("preview-images/remote")
                                    .join(path.file_name().unwrap())
                            } else {
                                shared.join("preview-images/local").join(format!(
                                    "{:x}.{extension}",
                                    Sha256::digest(relative.as_os_str().as_encoded_bytes())
                                ))
                            };
                            config.write_image(&target, &bytes)?;
                            let href = super::escape_relative_url(&super::relative_path(
                                &config.page,
                                &target,
                            )?);
                            attrs.insert(
                                0,
                                format!(
                                    "src: {}",
                                    serde_json::to_string(&href).map_err(|e| e.to_string())?
                                ),
                            );
                            // Dimensions belong in CSS: HTML width/height attributes do not accept pt/%.
                            if !dimensions.is_empty() {
                                attrs.push(format!(
                                    "style: ({},).join(\";\")",
                                    dimensions.join(",")
                                ));
                            }
                            let mut replacement =
                                format!("html.elem(\"img\", attrs: ({},))", attrs.join(", "));
                            replacement.push_str(&"\n".repeat(
                                source[node.range()].bytes().filter(|b| *b == b'\n').count(),
                            ));
                            edits.push((node.range(), replacement));
                            return Ok(());
                        }
                    }
                }
            }
            for child in node.children() {
                visit(&child, source, input, root, downloads, config, edits)?;
            }
            Ok(())
        }
        visit(&linked, source, input, root, downloads, self, &mut edits)?;
        let mut output = source.to_owned();
        for (range, text) in edits.into_iter().rev() {
            output.replace_range(range, &text);
        }
        Ok(output)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn literal_images_externalize_once_and_keep_dimensions() {
        let temp = tempfile::tempdir().unwrap();
        let root = fs::canonicalize(temp.path()).unwrap();
        fs::create_dir(root.join("nested")).unwrap();
        let bytes = b"<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"10\" height=\"10\"/>";
        fs::write(root.join("pic.svg"), bytes).unwrap();
        let site = SiteImages::new(root.join("site"), root.join("site/note.typ"), false);
        let source = "#image(\"../pic.svg\", width: 75%, alt: \"Example\")\n#image(\"/pic.svg\")\n#image(path)\n#image(\"../pic.svg\", fit: \"contain\")\n";
        let result = site
            .rewrite(source, &root.join("nested/note.typ"), &root, None)
            .unwrap();
        assert!(
            Source::detached(result.clone())
                .root()
                .errors_and_warnings()
                .0
                .is_empty()
        );
        assert!(result.contains("html.elem(\"img\""));
        assert!(result.contains("repr(75%)"));
        assert!(result.contains("alt: \"Example\""));
        assert!(result.contains("../_shared/typst/images/"));
        assert!(result.contains("#image(path)"));
        assert!(result.contains("fit: \"contain\""));
        assert!(!result.contains("base64"));
        let files = fs::read_dir(site.site.join("_shared/typst/images"))
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        assert_eq!(files.len(), 1);
        assert_eq!(fs::read(files[0].path()).unwrap(), bytes);
    }

    #[test]
    fn preview_reuses_image_path_and_publishes_only_when_requested() {
        let temp = tempfile::tempdir().unwrap();
        let root = fs::canonicalize(temp.path()).unwrap();
        let input = root.join("note.typ");
        let image = root.join("figure.svg");
        let site = root.join("site");
        let stage = || SiteImages::new(site.clone(), site.join("note.typ"), true);
        let rewrite = |staged: &SiteImages| {
            staged
                .rewrite("#image(\"figure.svg\")", &input, &root, None)
                .unwrap()
        };

        fs::write(&image, "<svg>first</svg>").unwrap();
        let preview = stage();
        let first = rewrite(&preview);
        preview.publish().unwrap();
        let directory = site.join("_shared/typst/preview-images/local");
        let target = fs::read_dir(&directory)
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path();

        fs::write(&image, "<svg>second</svg>").unwrap();
        let preview = stage();
        assert_eq!(rewrite(&preview), first);
        let staged_path = || {
            preview.pending.as_ref().unwrap().borrow()[&target]
                .path()
                .to_owned()
        };
        let staged = staged_path();
        assert_eq!(rewrite(&preview), first);
        assert_eq!(staged_path(), staged);
        assert_eq!(fs::read_to_string(&target).unwrap(), "<svg>first</svg>");
        drop(preview);
        assert_eq!(fs::read_dir(&directory).unwrap().count(), 1);

        let preview = stage();
        assert_eq!(rewrite(&preview), first);
        preview.publish().unwrap();
        assert_eq!(fs::read_to_string(&target).unwrap(), "<svg>second</svg>");
        assert_eq!(fs::read_dir(&directory).unwrap().count(), 1);

        let preview = stage();
        assert_eq!(rewrite(&preview), first);
        assert!(preview.pending.as_ref().unwrap().borrow().is_empty());
    }

    #[test]
    fn rejects_outside_root() {
        let temp = tempfile::tempdir().unwrap();
        let base = fs::canonicalize(temp.path()).unwrap();
        let root = base.join("root");
        fs::create_dir(&root).unwrap();
        fs::write(base.join("outside.svg"), "<svg/>").unwrap();
        let site = SiteImages::new(root.join("site"), root.join("site/note.typ"), false);
        assert!(
            site.rewrite(
                "#image(\"../outside.svg\")",
                &root.join("note.typ"),
                &root,
                None
            )
            .unwrap_err()
            .contains("outside --root")
        );
    }
}
