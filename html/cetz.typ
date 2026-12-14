#let _ypst-original-canvas = canvas
#let canvas(..args) = context {
  if target() == "html" {
    html.frame(_ypst-original-canvas(..args))
  } else {
    _ypst-original-canvas(..args)
  }
}
