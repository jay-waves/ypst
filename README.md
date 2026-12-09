# ypst

ypst extends Typst 0.15+ with HTML resource handling, site output, and local
preview. Its companion template provides bilingual typography, interactive
notes, and PDF support.

## Install or update

Install the Typst CLI first, then install ypst.

Linux:

```sh
curl -fsSL https://raw.githubusercontent.com/jay-waves/ypst/main/install.sh | sh
```

Windows PowerShell:

```powershell
irm https://raw.githubusercontent.com/jay-waves/ypst/main/install.ps1 | iex
```

The installer replaces an existing `ypst` on PATH and stops its running
processes. The default install directory is `~/.local/bin` on Linux or
`%LOCALAPPDATA%/Programs/ypst` on Windows. Override it with `INSTALL_DIR`
(`$env:INSTALL_DIR` in PowerShell). On Linux, open a new terminal after installing.

The template is installed with ypst and synchronized when a source imports it;
template-free Typst files need no package installation. Fonts are a separate
download.

## Write and compile

Create `note.typ`:

```typst
#import "@local/ypst-template:0.1.0": template, front-matter, sidenote
#set document(title: "Technical Notes")
#show: template

#front-matter[
  = Technical Notes
  Author and introductory remarks.
]

= Introduction
#sidenote[Main text.][Additional explanation.]
A statement with a note.#footnote[Supporting details.]
```

```sh
ypst compile note.typ note.html --root .
ypst compile note.typ note.html --css styles.css
ypst compile note.typ note.pdf
ypst compile note.typ --root . --site-root _site
```

`--css` adds the named stylesheet after ypst's MathML fallback styles, so it
also works when the Typst source does not use `ypst-template`. The path is
relative to the current directory. Standalone HTML embeds the CSS; site output
stores it as `custom.css` in the page's hashed shared-assets directory. CSS
`url(...)` references resolve from the HTML page in standalone mode and from
that shared CSS file in site mode. Use absolute or self-contained asset URLs if
the same stylesheet must work in both modes. HTML without the template also
gets collapsible heading sections. When MathML is present, standalone HTML
embeds the bundled New Computer Modern Math font; site output shares it in the
hashed asset directory.

Site output writes `_site/note.typ/index.html`; deploy the entire `_site`
directory. Write links relative to the output page. Pass native compiler options
after `--`, for example `-- --font-path ./fonts`. Source directories must be
writable for temporary preprocessing copies; original sources are not changed.

Use `#theorem([Name])[Body] <label>` for a named, referenceable theorem.
PDF defaults to light A4 portrait in one column. To change the layout, replace
`#show: template` with:

```typst
#show: template.with(theme: "dark", layout: "landscape", columns: 2)
```

## Images and drawings

Use native `image` for local images. ypst automatically adapts literal CeTZ
package imports for HTML, including local dependencies. Dynamic imports and
imports inside registry packages are not rewritten. In site mode, set image
`width`, `height`, and `alt` directly; externalized images do not apply native
image set/show rules.

## Preview and fragments

```sh
ypst serve note.typ --fragment L42
ypst serve note.typ --fragment section
ypst serve --site-root _site --port 8765
ypst stop
```

`serve INPUT` compiles and prints a URL on `127.0.0.1:8765`. Open that URL and
rerun the command after edits to refresh the preview. The server is shared with
cmrak. After upgrading, run `ypst stop` if an older server is still running.

For existing HTML, open the URL printed by `serve --site-root`. The server runs
until Ctrl+C. After updating the files, rerun the command with the same directory
and port to refresh open tabs. Standalone HTML opened directly does not auto-reload.

`L42` jumps near line 42 of the entry file. It refers only to that file, and
line fragments are available only in HTML. Use a named fragment to jump to a label.

## Fonts

Download `ypst-fonts.tar.xz` from the latest release and pass its extracted
directory with `--font-path` when compiling. For HTML, install the prose fonts
on the device viewing the page. Standalone HTML loads the code font from a CDN;
site output includes it. Pages containing MathML use the bundled New Computer
Modern Math font; standalone pages embed it and site output includes it in the
hashed shared-assets directory.

Georgia is supplied as its original installer and EULA. From the extracted
font archive, extract it with:

```sh
python download-georgia.py --archive Georgia/georgi32.exe --license Georgia/EULA.html --destination Georgia/extracted
```

Linux requires `cabextract` or 7-Zip. Keep font licenses with redistributed assets.

## Standalone template

The release archives `ypst-template-0.1.0.zip` and `.tar.xz` work without
ypst. Extract inside your project and replace the import with
`"ypst-template-0.1.0/lib.typ"`, then run:

```sh
typst compile note.typ note.html --features html --root .
typst compile note.typ note.pdf --root .
```

Alternatively, copy the archive contents into the local package directory:

| System | Directory |
| --- | --- |
| Windows | `%APPDATA%/typst/packages/local/ypst-template/0.1.0/` |
| Linux | `${XDG_DATA_HOME:-$HOME/.local/share}/typst/packages/local/ypst-template/0.1.0/` |
| macOS | `~/Library/Application Support/typst/packages/local/ypst-template/0.1.0/` |

Place `typst.toml` directly inside `0.1.0/`. The first compilation may need
internet access to fetch template dependencies.

With native Typst, CeTZ HTML output needs `cetz-frame(...)`. Use ypst for site
output and source-line navigation.

## GitHub Actions

The action installs Typst, ypst, and the template. It supports Linux and
Windows x64 runners with GitHub CLI (`gh`).

```yaml
steps:
  - uses: actions/checkout@v4
  - uses: jay-waves/ypst-template@main
  - run: ypst compile article.typ article.pdf
```

The action downloads the latest ypst rolling release regardless of the action
revision you select.

## Further reading

The repository's `examples/` directory contains `typography.typ`,
`components.typ`, and `scientific.typ`. Examples import the checkout directly;
your own documents should import the installed package.
See [YPST.md](YPST.md) for development and maintenance and
[GLOSSARY.md](GLOSSARY.md) for terminology.
