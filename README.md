# A negative answer to the Moore–Penrose inverse question of Aouichaoui, Buchała and Garcia

**Authors:** Haobo Ma, Wenlin Zhang

Question 6 of Aouichaoui, Buchała and Garcia (arXiv:2606.12865v1, §6, p. 17) has a negative answer: the two Penrose products of their example cannot be orthogonal projections in one inner product. More generally, for every integer m≥1 and every finite-dimensional m-partial isometry, we characterize when the prescribed generalized inverse is Moore–Penrose in some inner product. The criterion is mA*A≤I, with an equality condition, where A is the component from the initial space into the kernel. In rank one it always holds for odd m; for even m we give the sharp cutoff.

- PDF: [frozen public file](paper.pdf)
- DOI: [https://doi.org/10.5281/zenodo.25251269](https://doi.org/10.5281/zenodo.25251269)
- Concept DOI: [https://doi.org/10.5281/zenodo.25251268](https://doi.org/10.5281/zenodo.25251268)
- License: CC-BY-4.0
- Version: 2
- Mathesis record: [abg-common-inner-product](https://mathesis-omega-research.apps.chrono-ai.fun/papers/abg-common-inner-product?version=2)

## How to cite

Haobo Ma, Wenlin Zhang (2026). A negative answer to the Moore–Penrose inverse question of Aouichaoui, Buchała and Garcia. Mathesis, version 2. https://doi.org/10.5281/zenodo.25251269

## Statement progress

| Statement | Formalization status | Source | Verification basis |
|---|---|---|---|
| Theorem (s1) | preparing | [Lean source](https://github.com/the-omega-institute/trureturing/blob/0870b51c90b574bac55a680aa6a5540082d3bed3/D5/S3/Quantum/MatrixAnalysis/MPartialIsometryCommonMetricInverseRefutation.lean) | No public receipt |
| Corollary (s2) | preparing | [Lean source](https://github.com/the-omega-institute/trureturing/blob/0870b51c90b574bac55a680aa6a5540082d3bed3/D5/S3/Quantum/MatrixAnalysis/MPartialIsometryCommonMetricInverseRefutation.lean) | No public receipt |
| Corollary (s3) | preparing | [Lean source](https://github.com/the-omega-institute/trureturing/blob/0870b51c90b574bac55a680aa6a5540082d3bed3/D5/S3/Quantum/MatrixAnalysis/MPartialIsometryCommonMetricInverseRefutation.lean) | No public receipt |

## Prove a result from this paper

For a ready paper-owned target, read its statement, mathematical value and source in `lean/targets.json`, then the exact proposition in `lean/targets/TARGET_ID/Target.lean`. In GitHub's browser editor, edit `lean/proofs/TARGET_ID/Solution.lean` and optional helpers under `lean/proofs/TARGET_ID/Modules/`, then open one target per pull request. Read the **Mathesis paper proof** check on that revision. This route needs no local Rust or Lean build, NyxID API token or shared-request registration. See [CONTRIBUTING.md](CONTRIBUTING.md) for the proof declaration, optional local setup and other contribution routes.

Mathesis aggregates paper targets and existing shared requests in one task pool and leaderboard, preserving original proof evidence and existing credit eligibility. Original paper authors and proof contributors remain separate; `formalization/nodes.json` retains the projected statement evidence and attribution. If this repository has no ready paper-owned target, follow the target's linked action in the Mathesis task pool.
