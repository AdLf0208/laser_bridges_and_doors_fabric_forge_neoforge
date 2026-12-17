# Package receipt — laserbridges 0.2.6

| field | value |
|---|---|
| version | `0.2.6` |
| file | `laserbridges.hmod` |
| bytes | 88,040 |
| sha256 | `ead302c40ed0bfff5f411043f99d4233ecc23b97504db41ceb7f1015f7edad45` |
| source | this tree — the port tree is the source that produced the archive |
| game | 26.3 |
| horizon | `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` |
| horizon-mixins | `e59da9094f0c2fdda6c627fe9eff22dec6a906f0` |

## Verification of these exact bytes

Two `cargo horizon-mod build` runs produced byte-identical archives (`cmp`), the
digest above is the deployed `laserbridges.hmod` at the port root, and
`cargo horizon-mod check` and `cargo horizon-mod fits --build 7ec3f5b` both exit 0.

Hosted re-verification on `test/github-actions-laserbridges` (branch
`05ac4631`, run **49902538783**, conclusion success, `ROUTE_DECISION
backend=github kind=full`): ladder `fmt`/`unit` (**52 passed**)/`clippy`/
`native-build` all EXIT:0; `tools/e2e.sh` printed `PASS` + `EXIT:0` and the
inverted `SELFTEST=1` leg `FAIL` + `EXIT:1`. The in-game evidence is Slice 9 of
`notes.md`; the digest above is this package's.

Hosted re-verification of the same bytes after the phase-R window hardening
(Slice 10, branch `69df8a58`): runs **49923769844**, **49933684724** and
**49936184284**, all success, each with `PASS` + `EXIT:0` and the inverted
`SELFTEST=1` leg `EXIT:1`; the two fresh builds differ from this archive only in
`README.md`, so the digest above is unchanged and stays the deployed one.
