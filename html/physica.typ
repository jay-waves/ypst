// Physica 0.9.8 uses hide() to reserve the opposite slot. MathML drops
// those placeholders, so emit one attachment per index in source order.
#let _ypst-tensor = tensor
#let tensor(symbol, ..args) = context {
  if target() != "html" { return _ypst-tensor(symbol, ..args) }
  if args.pos().len() == 0 { return symbol }
  args.pos().enumerate().map(((i, arg)) => {
    // Let Physica interpret the sign and handle compound indices.
    let slot = _ypst-tensor(symbol, arg)
    let base = if i == 0 { symbol } else { [] }
    if slot.t.func() == hide {
      math.attach(base, b: slot.b.body)
    } else {
      math.attach(base, t: slot.t.body)
    }
  }).join()
}
