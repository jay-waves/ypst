#import "../ypst-template/lib.typ": template
#show: template
#import "@preview/ctheorems:1.1.3": thmrules, thmbox
#show: thmrules
#show figure.where(kind: "thmenv"): it => context {
  if target() != "html" { return it }
  show pad: box => box.body
  show h: _ => [ ]
  html.div(class: "ctheorem", it)
}
#let theorem = thmbox("theorem", "Theorem", base_level: 1)
= 标题 Heading
= 数学标题 $f(x) = alpha x^2 + beta$
正文公式 $f(x) = alpha x^2 + beta$。

== 二级标题 $sum_(i=1)^n x_i$
=== 三级标题 $bold(v) in RR^n$
==== 四级标题 $A x = b$

正文 Latin，中文。 *加粗 Bold* _强调 Italic_

#strong[加粗 #emph[强调 Both 中文]]

#emph[强调 #strong[加粗 Both 中文]]

#table(columns: 2, table.header([表头 Header], [值 Value]), [中文 Text], [450])

`code 中文`

```cpp
// 中文 comment
int value = 1;
```

#theorem[中文 theorem *加粗 Bold*]
