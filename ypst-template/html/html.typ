/// HTML-specific rendering helpers for the document theme.

/// Emit the note structure at compile time; details also works without scripts.
#let sidenote(body, aside) = {
    if aside == none {
        body
    } else {
        block(html.div(class: "sidenote", [
            #html.div(class: "sidenote-body", body)
            #html.details(class: "sidenote-toggle", [
                #html.summary(html.sup("※"))
                #html.aside(role: "note", class: "sidenote-panel", [
                    #html.div(class: "note-content", aside)
                ])
            ])
        ]))
    }
}

/// Apply HTML-safe layout rules and emit browser resources.
#let template(theme: "light", body) = {
    // HTML follows the browser; the public theme parameter controls PDF only.
    let theme = "auto"
    set raw(theme: "highlight.tmTheme")
    // Keep SVG rendering; box gives frames inline paragraph semantics in Typst 0.15.
    show math.equation.where(block: false): it => context { if target() == "html" { box(html.frame(it)) } else { it } }
    show math.equation.where(block: true): it => context {
        if target() != "html" { return it }
        let formula = html.frame(math.equation(math.display(it.body), block: false, numbering: none))
        html.div(class: "display-equation", [
            #formula
            #if it.numbering != none {
                html.div(class: "equation-number", numbering(it.numbering, ..counter(math.equation).at(it.location())))
            }
        ])
    }
    show heading: it => {
        show math.equation: math.bold
        it
    }

    // During bundle document rendering the contextual target is HTML, so the
    // wrapper marks bundle mode with a private compiler input.
    let shared = "../../html/"
    let bundled = sys.inputs.at("ypst-template-bundle", default: "false") == "true"
    let assets = sys.inputs.at("ypst-template-assets-prefix", default: "assets/")
    let title = sys.inputs.at("ypst-template-title", default: "Document")
    if bundled {
        html.elem("link", attrs: (rel: "stylesheet", href: assets + "theme.css", "data-theme": theme))
    } else {
        let font = "@font-face { font-family: 'Monaspace Neon'; src: url('https://cdn.jsdelivr.net/gh/githubnext/monaspace@v1.400/fonts/Web%20Fonts/Variable%20Web%20Fonts/Monaspace%20Neon/Monaspace%20Neon%20Var.woff') format('woff'); font-style: normal; font-weight: 200 800; font-display: swap; }"
        html.elem("style", attrs: ("data-theme": theme), font + "\n" + read(shared + "theme.css") + "\n" + read(shared + "highlight.css") + "\n" + read(shared + "footnotes.css") + "\n" + read(shared + "headings.css"))
    }
    block(html.elem("div", attrs: (class: "typst-document", "data-ypst-template": "true"), body))
    if bundled {
        html.script("document.title = " + repr(title) + ";")
        html.script(src: assets + "theme.js")
    } else {
        html.script("document.title = " + repr(title) + ";\n" +
            "(() => {\n" + read(shared + "links.js") + "\n" + read(shared + "footnotes.js") + "\n" + read(shared + "table-wrap.js") + "\n" + read(shared + "headings.js") + "\n" + read(shared + "line_navigation.js") + "\n})();")
    }
}
