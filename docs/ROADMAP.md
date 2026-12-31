<!--
Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)
Project: Cypher Fuck Me (CFM)
-->
# Roadmap

## Product direction

V2 is the unified current product: it contains all V1 text and individual-file capabilities plus folder and recursive directory-tree processing. Users install and use V2 only. V1 `v0.1.0` remains an immutable historical release.

| Phase | Milestone | Status |
|---|---|---|
| 1 | Project contract and documentation | Completed |
| 2 | Decision closure and specification alignment | Completed |
| 3 | Rust foundation and V1 implementation | Completed |
| 4 | V1 algorithm validation and hardening | Completed |
| 5 | V1 cross-platform validation | Completed |
| 6 | V1 public release `v0.1.0` | Completed |
| 7 | V2 repository audit and contract alignment | Audit completed |
| 8 | V2 folder input and byte-stream foundation | Implemented; Ubuntu and Windows CI passed; interactive UAC risk accepted by project owner |
| 9 | V2 Step One through Step Six, tested independently in order | Completed on Ubuntu and Windows, including full folder-byte pipeline |
| 10 | Recursive directory-tree acceptance | Completed; cross-platform CI passed, with Unix-specific permission/link cases on Ubuntu |
| 11 | Final `.cypherfuckme` output-file acceptance | Automated acceptance passed on Ubuntu and Windows; interactive UAC run waived by owner acceptance (not executed) |
| 12 | Unified V2 README, documentation, release workflow, and publication | Pending |

## Phase 7 — Repository audit findings

- The six-stage engine and V1 text/file commands are already implemented and validated.
- The V2 folder command is now exposed in CLI help and has end-to-end folder acceptance tests.
- Recursive aggregation, cancellable reads, permission preflight, explicit elevation, global progress, and original-user ownership restoration are implemented.
- Stage-by-stage terminal diagnostics and the full six-stage folder-byte pipeline have passed cross-platform CI.
- Linux CI has exercised actual sudo relaunch, original UID/GID restoration, folder Ctrl+C cancellation, and output-permission failure cleanup. Windows CI validates ACL application, original-user SID forwarding, and elevation argument quoting. The project owner accepted proceeding without the interactive UAC run; this is not represented as an executed manual test.
- README/help/release automation remain V1-oriented. Root README work is deliberately deferred until Phase 12.

## Phase 8 — Folder input and byte stream

**Implemented and cross-platform CI passed.** The folder command is public in CLI help; raw-byte aggregation, empty-input prevalidation, permission preflight, explicit elevation, cancellable traversal, global progress, and full-operation retry are implemented. V1 text/file contracts remain intact.

## Phase 9 — Six algorithm stages

Each stage is tested separately, in order, with deterministic fixtures and scripted random values. The development test run must print the stage input/result to the terminal so the result can be inspected. A stage must pass before work proceeds to the next stage.

1. **Step One — completed:** `0100000101000010`, N = `8`, result `0101010`; Ubuntu and Windows CI passed.
2. **Step Two — completed:** input `0101010`, result `42`; Ubuntu and Windows CI passed.
3. **Step Three — completed:** `42 → 42`; fixture `123456 → 30114`; Ubuntu and Windows CI passed.
4. **Step Four — completed:** `012 → 123`; Ubuntu and Windows CI passed.
5. **Step Five — completed:** `123 → abc` using lowercase rank mapping; Ubuntu and Windows CI passed.
6. **Step Six — completed:** BLAKE3-256 of `abc` matched the known vector; Ubuntu and Windows CI passed.

**Full pipeline — completed:** folder bytes `[41, 42]` passed through all six stages and produced `4c0d05aab37ae964ce922552a23afec473b72e18006b1c29ef1ef89c514a76bb`; Ubuntu and Windows CI passed. Intermediate diagnostics are for development tests only; normal user output remains the final digest.

## Phase 10 — Recursive tree

**Completed.** Nested directories, hidden and empty files, filesystem-order aggregation, canonical output exclusion, internal/external/broken links, loop prevention, duplicate internal-link encounters, inaccessible-directory skipping, file-read failure behavior, and source preservation are covered. The full tree becomes one aggregate byte stream and is transformed once.

## Phase 11 — Final output file

**Automated acceptance passed on Ubuntu and Windows.** Tests verify one 64-character lowercase digest, default and explicit output paths, extension normalization, nested parent creation, collision Skip without overwrite, empty-input rejection without progress, progress completion, complete-operation retry, Linux sudo relaunch and original-user ownership restoration, Ctrl+C cancellation, and failure cleanup. Windows ACL, original-user SID forwarding, and elevation argument quoting tests pass. The project owner accepted proceeding without the interactive [UAC acceptance/refusal](WINDOWS_UAC_ACCEPTANCE.md) run; the procedure remains available for later validation.

## Phase 12 — Unified V2 documentation and release

**Status: unified README and V2 release workflow prepared; final CI and publication pending.**

- Replace the root README with one complete V2 guide covering text, file, and folder commands.
- Provide one V2 installation workflow for Windows and Linux. Do not instruct users to install V1 separately.
- Align CLI help and all project specifications with the implemented behavior.
- Add V2 release automation for `v0.2.x`; retain the historical V1 workflow pinned to `v0.1.0` and preserve the existing V1 release and tag.
- Run all Ubuntu and Windows checks, publish V2 packages and SHA-256 files, and verify the release.

## Acceptance rule

The phases are sequential. A failed test blocks progression until the cause is corrected and the test is rerun. No phase is marked complete without evidence. V1 behavior and its historical release remain unchanged.
