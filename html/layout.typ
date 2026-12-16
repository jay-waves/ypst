#show grid.cell: it => context { if target() == "html" { it.body } else { it } }
#show grid: it => context { if target() == "html" { it.children.map(html.div).join() } else { it } }
#show h: it => context { if target() == "html" { "\u{2002}" } else { it } }
#show align: it => context {
  if target() != "html" { return it }
  let horizontal = it.alignment.x
  let css-align = if horizontal == center { "center" } else if horizontal == right { "right" } else if horizontal == end { "end" } else if horizontal == start { "start" } else { "left" }
  html.div(style: "text-align: " + css-align, it.body)
}
#show pad: it => context { if target() == "html" { it.body } else { it } }
#show stack: it => context { if target() == "html" { it.children.map(html.div).join() } else { it } }
#show place: it => context { if target() == "html" { it.body } else { it } }
// Typst 0.15 drops overline during MathML export. Preserve it as an accent.
#show math.overline: it => context { if target() == "html" { math.accent(it.body, "\u{0305}") } else { it } }
