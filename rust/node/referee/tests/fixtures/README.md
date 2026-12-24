# The Kernel's cases, and its tokens

`study.json` is CIRISKernel's `crates/ciris-kernel/tests/fixtures/study.json` at the commit
`54c3d5139fc5274ad23b19a7b8629d1a264f3baa`, the tag `kernel-v0.9.0`, byte for byte. Its SHA-256 is
`16a45fde33546d2ce54fc3a7ebddb9d1a0354d60d44b57c7ad6ef90118d29351`. It was read from that repository on 2026-12-23.

The referee's read is held to its 35 cases, and the referee's copy of the Kernel's door to its `door` cases
(`design/briefs/NODE.md`, 4.12).

`study.rs` is CIRISKernel's `crates/ciris-kernel/src/study.rs` at the same commit, byte for byte. Its SHA-256 is
`a2699ea593cbd1c2329b789dde564edc199e141c1111f0e4eb8407652bfa3f98`. It was read on 2026-12-24 from the copy of that
commit that cargo keeps for this workspace, whose `Cargo.lock` names the commit. CIRISKernel is public, and its
licence is AGPL-3.0-or-later, as this repository's is.

It is the one file of CIRISKernel's code here. It is kept as a text and is never built. `tests/words.rs` reads the
four texts of `Finding::as_str` from it and holds the four tokens of `words.jsonl` to them
(`design/briefs/WORDS.md`, 4.10). Nothing else of it is used.
