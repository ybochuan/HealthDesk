# H9 host fixture isolation hardening — R2 (2026-12-29)

Scope: test harness only, independent candidate based on `0cddb470fe31062b1bbcee25e06e2ae6f98e60c4`. No Android app/contract, frozen native source lock, overlay checker, actual H9 evidence, permission policy, CI or main change. Native H9 4K/16K 9/9 each were already captured independently; this patch does not amend those captures or assert production synchronization.

## What changed

- `test_preflight.py`: requires exactly the frozen 25 source files in a standalone, non-Git, non-reparse snapshot; rejects extra directories/files, .git at any depth, symlinks and repository ancestry. Copies only validated bytes, not a worktree.
- Before any fixture Git init/config/add/commit, independently establish that the new temporary directory is outside a repository, then verify actual Git top-level, absolute git-dir and common-dir under that isolated root; repo-local synthetic identity only. Git-related environment variables are removed for the fixture process; no inherited global/system config. Reject worktree pointer/alternate objects. The pre-existing 12 test assertions remain intact.
- `test_snapshot_safety.py`: validates its own input seed independently even when exercising the old harness, copies only the 25 approved paths, then creates disposable synthetic negative controls. No real repository is used as a fixture or as an intentional negative control.

## Windows local evidence

Source: actual raw 25 locked blobs exported to a non-repository directory, verified before harness invocation. No real worktree copied.

| Stage | Actual outcome |
|---|---|
| R2 regression against old harness | 2/9 pass (independent seed protections); 6 assertion failures + 1 missing-helper error, exit 1. No fixture Git write attempted by the unsafe old harness in this regression. |
| R2 regression against patched harness | 9/9, exit 0 (3.497 s) |
| Original 12 host assertions against R2 | 11/12; sole error is Windows WinError 1314 when creating real symlink. No elevation/bypass, no claim of that test passing. 9.858 s, exit 1. |

R2 tests cover pointer, nested Git metadata, extra unlocked entries, synthetic repository ancestor, inherited Git env, real isolated local fixture initialization, post-copy pointer and two driver seed refusal cases before any copy.

Local raw evidence SHA-256 (retained locally; not uploading host-path logs):

- RED: `3ba5fb691d76f8a3d3969a7363e632e2713da11120d7654a9a0f23674f5ff59c`
- GREEN: `43bead58f93987231c0bbcd0bd0ec3c2664082e5d4d00846faf07339b6ca65a4`
- original regression: `bb85b8e88ace739c4f1c5db8ec0e3ffd90989463f85388d980975929071b7e58`
- patched harness: `10b5a0a5f1a65900cbc77989fa1d9ed830cd40ce77326f778f801c2b24a2eeec`
- R2 regression driver: `155c1bbc03dfdeafbd45d13c6d3493eb1b55b0b6140fd8b5291e018583af7da1`

After reruns, repository tracked status, main HEAD and local identity checked unchanged. This is a test-only prevention fix, not a new native run. Real symlink/reparse behavior must still be exercised on an environment where creating symlinks is permitted. No change to the frozen original acceptance branch.

## Reproduction

Use only the 25 raw locked source blobs extracted into a fresh standalone directory with no .git or other files. Do **not** pass a working checkout. Run:

```
python -B test_preflight.py --snapshot <pure_snapshot>
python -B test_snapshot_safety.py --suite <patched_test_kit> --snapshot <pure_snapshot>
```

For the RED comparison, select the immutable old test kit with `--suite`; the regression driver verifies its own pure seed first and the old unsafe code is never allowed to write outside disposable synthetic controls.
