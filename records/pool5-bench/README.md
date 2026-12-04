# records/pool5-bench — the 2026-11-27 pool5 session's working copies

**What these are.** The bench scripts as they sat in this repo's root
during the 2026-11-27 "three-links pool" session — the mainnet pool5
(category `0631da2b…`, deploy `d122abab…`) built in one evening to
produce the announcement post's three REAL-PUSD links (SHIELD
`627013ca…`, the TRANSFER link at the 11-20 pool, UNSHIELD `998a0474…`;
bitcoincashresearch topic 2666). They were committed at session end
(commit `0e9de9b`) to close the untracked-session-records landmine, and
are relocated here (owner order 2026-12-04) to keep the repo root
clean. **They are session records, not production tooling.**

**Canonical home:** `/Workspace/apecsdev/pusd-shielded-pool/mainnet-pool5/`.

**Byte-identity audit at relocation time (2026-12-04, `cmp`):**

| File | Status vs canonical |
|---|---|
| `pool5/gen-pool5-vectors.mjs` | byte-identical to `mainnet-pool5/` |
| `pool5/matrix5-deploy.mjs` | byte-identical |
| `pool5/merge-mpc-sweep.mjs` | byte-identical |
| `pool5/op5-shield.mjs` | byte-identical |
| `pool5/op5-unshield.mjs` | byte-identical |
| `pool5/pool5.cash` | byte-identical |
| `pool5/mn-ab.mjs` | byte-identical to `pusd-shielded-pool/wip-role2-hook/mn-ab.mjs` |
| `pool5/mn-unspents.mjs` | byte-identical to `pusd-shielded-pool/wip-role2-hook/mn-unspents.mjs` |
| `pool5/faucet-claim.mjs` | **THIS COPY IS THE ONLY COPY** — the chipnet faucet PoW claimer (POST /api/challenge → sha256 PoW → POST /api/claim); not present in `mainnet-pool5/` |
| `statecheck.mjs` | byte-identical to `mainnet-pool5/statecheck.mjs` |
| `unshield-probe.mjs` | byte-identical to `mainnet-pool5/unshield-probe.mjs` |

The duplicates are kept (not deleted) because the session-record commit
preserved them deliberately; `faucet-claim.mjs` must be kept regardless.
The full session record (commands, chain state, landmines) lives in
the repo `AGENTS.md` handoff sections for 2026-11-27 and in
`pusd-shielded-pool/mainnet-pool5/README.md`.
