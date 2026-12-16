# Common inner products for prescribed generalized inverses

The note answers Question 6 of Aouichaoui, Buchała and Garcia, arXiv:2606.12865v1,
§6, p. 17, negatively. Theorem 1 gives the exact finite-dimensional criterion for
every integer m >= 1. Corollary 2 gives the rank-one norm threshold for m=2;
Corollary 3 gives the odd/even classification and the sharp even-order cutoff.
The rank-one similarity ranges are consequences of the posing paper's
Theorem 4.2 and Examples 2.3, 4.3 and 4.4.

Build the PDF with Tectonic 0.17.0:

```
tectonic note.tex
```

Alternatively, run `pdflatex note.tex` twice. The bibliography is embedded in
the source, so BibTeX is unnecessary. The typography uses A4 paper, 11 pt
Latin Modern, and one-inch margins.

Reproduce the finite scalar checks using stable Rust:

```
rustc --edition=2021 -C overflow-checks=yes check.rs -o check
./check
```

The expected output is `checks.txt`. Arithmetic is exact. The grid includes
17,100 triples with m=1..12, q=1..30, and p=0..3q, with t=p/q; repeated
representations of the same rational number count separately. The program
also checks the rational two-dimensional witness. The proofs in the note
establish the claims for all stated parameters.

The pinned [Lean source](https://github.com/the-omega-institute/trureturing/blob/0870b51c90b574bac55a680aa6a5540082d3bed3/D5/S3/Quantum/MatrixAnalysis/MPartialIsometryCommonMetricInverseRefutation.lean)
contains `family_refutes`, covering the real rank-one family for r >= 2,
and `result`, negating the universal assertion through r=25.
The general finite-dimensional criterion, the affirmative rank-one cases,
the parity cutoff, and the generalized-inverse tests have written proofs.

Authors: Haobo Ma (ChronoAI Pte Ltd, Singapore) and Wenlin Zhang
(National University of Singapore; ChronoAI Pte Ltd, Singapore).
Copyright 2026, the authors. CC BY 4.0.
