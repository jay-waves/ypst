// Preview with: ypst compile examples/mathml.typ mathml.html --default-css
// Keep this page template-free to inspect native MathML.
= MathML typography

== Inline baselines and punctuation

Let $a_i^2 + b_(i+1)^2 = c^2$, where $x = sqrt(a^2+b^2)$ and $alpha = 1/2$.
Compare $f(x)$, $sin(x)$, $sin x$, and $abs(x)$ within a sentence.

== Delimiters and operators

$f(x) = sin(x) + (a+b)^2 + abs(x) + [x]$

$ (x+1)(x-1) = f(g(x)) quad sin x + cos y quad x in (-1, 1] $
$ A = mat(1,2;3,4) quad (a/b) quad sqrt(x^2+1) quad sum_(i=1)^n i $

== Fractions, roots, accents, and scripts

$ x_(1,2) = (-b plus.minus sqrt(b^2 - 4 a c))/(2 a) quad root(3,x^2+1) quad hat(x) + arrow(v) $
$ sqrt(pi) + sqrt(2) + sqrt(x) + sqrt(1 + sqrt(1+x)) quad root(3, a/b) quad x_(i_j)^(2^k) $

== Limits, sums, and integrals

$ lim_(x -> 0) (sin x)/x = 1 quad P(A ∣ B) = (P(A inter B))/(P(B)) $
$ sum_(k=1)^n k^2 = (n(n+1)(2n+1))/6 quad integral_0^infinity e^(-x^2) dif x = sqrt(pi)/2 $

== Cases and matrices

$ f(x) = cases(x^2 & "if" x >= 0, -x & "otherwise") quad A = mat(1,2,3;4,5,6;7,8,9) $
$ cases(1/2 & x < 0, sqrt(x+1) & x >= 0) quad sum_(i=1)^n 1/(i^2) quad integral_0^1 x^2 dif x $

== Aligned equations

$ y &= x^2 + 1 \ &= (x+i)(x-i) $
$ a &= b + c \ &= d - e $
