# 0044: No auto-updater, landing page or case study; v1.0 is v0.9 proven

- **Status:** Approved by user on 2026-12-03
- **Date:** 2026-12-03
- **Spec sections:** §2, §3 (Distribution), §7.1, §8.5, §11 (rules 7 and 9), §13.1, §13.4, §13.5, §14
- **VERIFY item:** none

## Context

§14's Phase 6 delivers the `v*` tag trigger, an auto-updater and `latest.json`, a landing page in `site/`, a demo recording, and a case study, ending at Gate G3 and v1.0.

On 2026-12-03, with Phase 5 closed and v0.9.0 built and tested, the user asked to drop the landing page, the case study and the auto-updater, and asked what would remain.

The lead established:

- `site/` has never existed, so the landing page costs nothing to drop.
- The case study is writing only; nothing depends on it.
- The updater is the only reason for `latest.json`, for the updater key (§11 rule 9), and for Knock making any network call at all (§11 rule 7).
- Distribution is a **fixed decision** (§3: "GitHub Releases with in-app auto-update only"), so this needs an approved ADR before any change.
- v0.9.0 was not yet published, so its release notes, which say "Auto-update is the next release", can still be corrected.

## Decision

The user chose on 2026-12-03:

1. **No auto-updater, no `latest.json`, no updater key.** Knock is distributed as a GitHub Release that the user downloads and installs over their existing copy, as v0.3 and v0.9 already are.
2. **No landing page.** `site/` is dropped from the layout and from UI ownership.
3. **No case study.**
4. **No demo recording.** The README keeps its screenshots. The `demo` scenario stays in the simulator (§12.3), because `knock sim demo` is still useful for manual checks.
5. **Settings gains a "Check for a newer version" link** beside the version, which opens the GitHub releases page in the user's browser. Knock itself makes no request; it hands the URL to Windows. This replaces what the updater would have told people.
6. **`release.yml` keeps its manual trigger** (ADR 0036). No `v*` tag trigger is added: the user publishes every release by hand anyway (§13.4), and the manual workflow already builds, checksums and drafts.
7. **Gate G3 stands**, with its "update" clause meaning a manual upgrade over an installed copy, which the §12.2 matrix already covers: two weeks of dogfooding with zero missed Needs-you events, and a clean install on a fresh Windows 11 machine.

## Consequences

- SPEC.md changes:
  - §3 Distribution becomes "GitHub Releases, downloaded and installed by the user".
  - §11 rule 7 becomes "No network access." Knock makes no requests at all, which is a stronger and simpler claim than before, and belongs in the README.
  - §11 rule 9 (the updater key) is removed; there is no key to protect.
  - §13.4's `release.yml` row drops updater signing and `latest.json`, and the manual trigger becomes the permanent one.
  - §13.1 drops `site/`; §7.1 drops the Landing page row.
  - §14's Phase 6 row becomes: Settings' update link, then Gate G3 and v1.0.
  - §8.5 gains nothing: the link is opened by the existing Settings UI, not by a new command, unless the implementation shows otherwise, in which case that needs its own ADR.
- The v0.9.0 release notes lose the sentence promising auto-update, before the release is published.
- **v1.0 is v0.9 plus Gate G3 and a version bump.** No feature work remains beyond the Settings link.
- Knock ships v1.0 with no way to notify an existing user of a new version beyond the link they must click. Accepted: people who want updates can watch the repository.
- Dropped and not revisited unless the user asks: winget and the Microsoft Store were already out of scope (§2), and the installer stays unsigned (§3), which a public v1.0 audience will meet as a Windows warning.

## Evidence

`develop` at 2026-12-03: no `site/` directory; no updater plugin in `apps/desktop/src-tauri/Cargo.toml` or `tauri.conf.json`; `latest.json` named only in a `release.yml` comment deferring it to Phase 6; `git tag -l` shows no `v0.9.0`, so v0.9 was unpublished when this was decided.
