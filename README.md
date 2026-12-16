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
ypst compile note.typ note.html --no-default-css
ypst compile note.typ note.pdf
ypst compile note.typ --root . --site-root _site
```

ypst applies its built-in theme by default to HTML without `ypst-template`.
In template-free HTML, `#footnote[...]` produces numbered links such as `[1]`
and `[2]`. Click a link to show or hide the note below its paragraph.
Use `--no-default-css` for a custom theme. Footnotes, heading controls, line navigation
and MathML layout stay active. `--default-css` remains supported. Neither
flag overrides the template's own theme. Standalone HTML embeds the styles; site output shares them in
the page's hashed asset directory. HTML without the template also gets
collapsible heading sections. When MathML is present, standalone HTML embeds
the bundled New Computer Modern Math font; site output shares it in the hashed
asset directory. In HTML, `$overline(x+y)$` draws a line across the entire
expression with or without the template.

Site output writes `_site/note.typ/index.html`; deploy the entire `_site`
directory. Write links relative to the output page. Pass native compiler options
after `--`, for example `-- --font-path ./fonts`. Source directories must be
writable for temporary preprocessing copies; original sources are not changed.

PDF defaults to light A4 portrait in one column. To change the layout, replace
`#show: template` with:

```typst
#show: template.with(theme: "dark", layout: "landscape", columns: 2)
```

## Package support

| Package | Tested behavior |
| --- | --- |
| [CeTZ 0.5.2](https://typst.app/universe/package/cetz/) | ypst adapts literal imports to render canvases as SVG in HTML. PDF uses native drawings. |
| [Physica 0.9.8](https://typst.app/universe/package/physica/) | Derivatives and vector operators use Typst math. For literal imports of this version, ypst preserves mixed upper and lower tensor index order in MathML. See [scientific examples](examples/scientific.typ). |
| [headcount 0.1.1](https://typst.app/universe/package/headcount/) | The template uses chapter counters for equations, figures and tables. |

## Standalone math environments

Copy [MATH.typ](MATH.typ) beside your document. Apply its rule after any template.

```typ
#import "MATH.typ": *
#show: math-rules

#theorem[Nonnegativity][For real $x$, $x^2 >= 0$.] <squares>
#proof[A square is a product of two factors of the same sign or zero.]
#example[By @squares, $(-3)^2 >= 0$.]
```

Theorem, lemma, proposition, corollary, definition and example share one
sequence that restarts at each numbered level-one heading (1.1, 1.2, 2.1).
Enable heading numbers with `#set heading(numbering: "1.1")` if needed.
Before the first numbered chapter, statements use plain integers (1, 2, 3).
Use `numbering: none` to skip a number. All environments are unframed by
default. Use `framed: true` to add a thin border.

Proofs are unnumbered and end with a right-aligned `$square$`. After a display
equation the mark falls on a separate line. To keep it inside the equation,
use `#proof(qed: false)[Hence $ x - x = 0 quad square $]`.
HTML uses a labeled section with the environment name as its class.

## Images and drawings

Use native `image` for local images. ypst automatically adapts literal CeTZ
package imports for HTML, including local dependencies. Dynamic imports and
imports inside registry packages are not rewritten. In site mode, set image
`width`, `height`, and `alt` directly; externalized images do not apply native
image set/show rules. ypst preserves content inside Typst layout containers in
HTML, but some PDF layout details such as grid columns, stack spacing, padding,
and placement become simple browser containers.

## Preview and fragments

```sh
ypst serve note.typ --fragment L42
ypst serve note.typ --fragment section
ypst serve note.typ --no-default-css
ypst serve --site-root _site --port 8766
ypst stop
```

`serve INPUT` compiles and prints a URL on `127.0.0.1:8766`. Open that URL and
rerun the command after edits to refresh the preview. ypst uses its own preview
server, separate from cmrak.
Use `--no-default-css` to preview template-free HTML without the default theme.

For existing HTML, open the URL printed by `serve --site-root`. The server runs
until Ctrl+C. After updating the files, rerun the command with the same directory
and port to refresh open tabs. Standalone HTML opened directly does not auto-reload.

`--fragment L42` and `--fragment '#L42'` both jump to line 42 in open
previews, with or without the template. The printed URL stays the same across
line changes. Append `#L42` once when opening the preview for the first time. If line 42 has no
anchor, ypst uses the preceding heading or paragraph start, or the first
anchor if none precedes it. Line numbers refer only to the entry file in HTML. Use a named fragment to jump to a label.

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

From a source checkout, import `"ypst-template/lib.typ"` from a document at
the repository root and compile with `--root .`. The source template reads
shared browser assets from `html/`. Use a release archive for a portable copy.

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
See [YPST.md](YPST.md) for development and maintenance.
