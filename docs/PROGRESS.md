# Progress log

One entry per working session, newest first (SPEC.md §16). Use this format:

```
## YYYY-MM-DD: Phase N
Done:
- <what was finished, with ADR numbers>
Next:
- <the next step>
Dependencies added: <name, reason, who approved; or "none">
Clarifications: <spec clarifications made by the lead; or "none">
Open questions for the user:
- <question, or "none">
```

---

## 2026-12-03 (final): Gate G3 passed, v1.0.0 prepared
Done:
- **Gate G3 passed** (user decision, 2026-12-03). **Phase 6 is closed, and with it every phase in §14.**
- **ADR 0046, approved by the user:** v1.0 ships with an **unsigned** installer. §3's "Unsigned for now" becomes a plain statement rather than a promise to change. The README's Install warning already carries this: what Windows shows, that we do not suggest turning Smart App Control off, and that building from source is the alternative.
- Version bumped to **1.0.0**: `apps/desktop/src-tauri/Cargo.toml` (the single source `release.yml` reads), `Cargo.lock`, the README's installer name and both issue templates. `cargo fetch --locked` verified.
- Release notes written at `docs/releases/v1.0.0.md`, which `release.yml` picks up.
- README brought to v1.0: the "**Beta.** This is v0.3" notice is gone — it was stale by two releases — and the release badge no longer asks for pre-releases.
- **ADR 0043's ignore was removed.** That ADR asked the lead to check before each release whether the picomatch suppression could go. `pnpm audit` now reports **no known vulnerabilities at all** with the entry removed, so the `auditConfig` block is gone from `pnpm-workspace.yaml` and nothing is suppressed any more. ADR 0043 records it. This is the exact risk its Consequences section named — an ignored id stays ignored and CI never reminds anyone — caught by the release check.
- **Completeness audit by the lead, for a release after which nothing changes:**
  - All 15 FRs delivered; §12.1's 12 test rows all covered.
  - All 13 VERIFY items (V-1 to V-13) answered in ADRs, as Gate G0 required.
  - 46 ADRs, every one approved by the user; ADR 0032 correctly marked superseded.
  - No `TODO`, `FIXME`, `todo!` or `XXX` anywhere in `apps/` or `crates/`. The single `unimplemented!()` is inside a `#[cfg(test)]` fake and cannot ship.
  - Final run: `pnpm check` passes (164 desktop, 30 restore, 44 engine, 144 Vitest), `pnpm test:visual` 229 passed 0 failed, `pnpm art:check` passes, `cargo deny check` all four ok, `pnpm audit` clean, `cargo fetch --locked` ok.
  - Installer size 2.73 MB against the §6 budget of 25 MB.
Next:
- The user merges `develop` into `main`, runs the Release workflow from `main`, reviews the draft and publishes **v1.0.0** by hand.
- The user tells the v0.9 testers directly, once: they have no in-app way to learn about v1.0, because the **Check for a newer version** link only exists from v1.0 onward.
Dependencies added: none
Clarifications: none
- The **Setup report** issue form was removed (user, 2026-12-03), with its README link. It existed to give Gate G2 its evidence, and G2 passed on 2026-11-17. ADR 0035, which created it, records the retirement. **Bug report** is now the only issue form.
Open questions for the user:
- `.github/ISSUE_TEMPLATE/config.yml` sets `blank_issues_enabled: false`. With Setup report gone, **Bug report** is the only way to open an issue, so someone with a question or a suggestion has to file it as a bug. Turning blank issues on would give them somewhere to go. The lead changed nothing, because it was not asked for.

## 2026-12-03 (later): Phase 6 cut down to one feature
Done:
- **ADR 0044, approved by the user:** no auto-updater, no landing page, no case study, no demo recording. SPEC.md changed accordingly: §3 distribution, §7.1 and §13.1 drop `site/`, §13.4's release row (the manual trigger is now permanent), §14's Phase 6 row, and the lead's case-study task.
  - §11 rule 7 becomes **"No network access"**: Knock makes no requests at all, which is a stronger claim than before and is now in the README. Rule 9 (the updater key) is retired, with its number kept so the many references to rule 10 stay correct.
  - The v0.9.0 release notes no longer promise auto-update. v0.9.0 was still unpublished, so nothing had to be corrected after the fact.
- **ADR 0045, approved by the user:** `open_releases_page()` replaces the updater with a **Check for a newer version** link in Settings. A plain web link was not an option: a Tauri webview would navigate the Settings window instead of opening a browser. SPEC.md §8.5 and §9.7 amended.
- Brief 6.1 (`core-windows`, 7e14fe8): the platform method and the command. The agent's session ended before it could run `pnpm check` or report, so the lead verified the work instead of restarting it — 162 desktop tests pass, and the diff was reviewed in full.
  - The URL is a constant in the platform layer and the command takes no argument, so no caller can name another address. COM is initialized on the worker thread and only uninitialized by the thread that did it. The `windows` crate gains the `Win32_System_Com` **feature** — not a new dependency (§13.2) — which reverses a consequence of ADR 0013; that ADR now carries a note saying so.
  - `acl.rs` was tightened by the agent: the strip must not be granted this command.
- Fresh review of 7e14fe8 (ADR 0029): §11 rule 7, §13.2, the COM handling and the ACL agreement all check out. Five findings; the lead verified each:
  - **(1) `CoUninitialize` immediately after `ShellExecuteW` can drop an asynchronous activation and still report success.** Real. Where `https` is handled by a packaged browser — Edge on a default Windows 11, i.e. most users — the browser never opens while Settings says it worked. The lead checked this machine: its handler is Firefox via a classic `shell\open\command`, so **this would never show up in the user's own testing**. Sent back as brief 6.1a.
  - **(2) The call can block forever on shell UI**, with no owner window and no "no UI" flag, leaving Settings pending indefinitely — the very case the failure message exists for. Sent back.
  - **(3) The `SE_ERR_*` comment is wrong** for codes 26-32, so the most likely real failure (`SE_ERR_NOASSOC`, no browser associated) logs as `Uncategorized`. Sent back.
  - (4) §9.7 had no row for the new platform service. Added by the lead.
  - (5) `docs/PROGRESS.md` and ADR 0013 were out of date. Done here.
- Brief 6.1a done (f3a7882): all three findings fixed. `ShellExecuteExW` with `SEE_MASK_NOASYNC` so tearing down the apartment cannot drop an activation a packaged browser completes out of process; `SEE_MASK_FLAG_NO_UI` so a machine with no `https` association returns a code instead of a modal dialog that would leave Settings pending forever; and each shell-specific `SE_ERR_*` code mapped to a kind that means something.
- Brief 6.2 done (156f1e9): the **Check for a newer version** link in Settings, beside the version. The UI invokes the command by a plain literal so `acl.rs` can see it, supplies no URL, and never fails silently.
  - Accepted deviation from the brief: when the browser cannot be opened, the core's message shows the address as plain, unclickable text ("The releases page is at github.com/bandaranayake/knock/releases"). The brief said not to display a URL; the lead kept it, because it is the one useful thing to say when opening fails and it is the core's own constant.
  - Both agents were stopped by the user mid-flight. Both had finished their code, so the lead verified and committed the work rather than restarting it.
- Dependency advisories (8944a2a): the user updated `url`, `form_urlencoded` and `pin-project-lite`. `cargo deny` still failed on **RUSTSEC-2026-0594** in `cookie`, which arrives through Tauri itself. It affects only applications that `fork()` and then add private cookies, so it cannot reach Knock (Windows-only, no cookies anywhere in its code), but `cookie` 0.18.3 fixes it, so the lead took the update rather than writing an exemption. `cargo deny check`: advisories, bans, licenses and sources all ok.
- Brief 6.3 done (78afb7b): **19 overlay baselines had drifted again**, two weeks after the last time, from another Edge update. The overlay and `art/` are untouched on this branch, so it was not Knock's doing.
  - `ui` confirmed each of the 19 before anything was regenerated, per ADR 0040: no image changed size, and every diff was speckle on outlines, badge rings, chip corner radii and glyph edges, with no changed text, layout, pose, badge or chip. Each was then run twice more to catch instability; none flaked.
  - The drift is concentrated on circular strokes rather than glyphs, which is what a rasterizer change to curve anti-aliasing looks like. The spread was 11 to 118 pixels, not the uniform ~19 the lead first reported; `icons` is the outlier because it holds 72 separate renders.
  - This is the second drift in a fortnight. It is the cost ADR 0040 accepted, and the reason the visual tests are not a CI gate.
- **Lead's full run:** `pnpm check` passes (164 desktop, 30 restore, 44 engine, 144 Vitest), `pnpm test:visual` 229 passed 0 failed, `pnpm art:check` passes, `cargo deny check` all ok.
- **The user published v0.9.0** (2026-12-03). The tag points at `100a2fa` on `main`, which holds the build the §12.2 matrix passed: the update link and its §8.5 row are on `develop` only, so the released code and the released spec agree with each other.
- Checked for ADR 0043: picomatch is still 4.0.7, so the advisory still has no published fix and the ignore entry stays.
Next:
- **Gate G3.** The lead's advice, for the user to decide: bump to **1.0.0 now**, build that, install it and dogfood **that exact binary** for the two weeks, then publish the same commit. Testing one build and shipping another is what went wrong on 2026-12-03 with the Copy diagnostics button.
- Still open for the user before v1.0: whether an **unsigned** installer is acceptable once the audience is strangers rather than invited testers.
- The user publishes v0.9.0 whenever convenient; it is built, tested and independent of this work.
- Then **Gate G3**: two weeks of dogfooding with zero missed Needs-you events, and a clean install on a fresh Windows 11 machine. Then v1.0.
Dependencies added: none (the `windows` crate gained a feature, not a dependency)
Clarifications: none
Open questions for the user:
- Before a public v1.0: whether an **unsigned** installer is still acceptable once the audience is strangers rather than invited testers, and whether the picomatch advisory (ADR 0043) has a fix by then.

## 2026-12-03: Phase 5 closed, v0.9.0 ready to publish
Done:
- **The user passed the whole §12.2 release matrix, tests 1 to 6**, against a real 0.9.0 build: fresh install and setup; terminals and jumping; 100/150/200% scaling; taskbar auto-hide and one and two monitors; Do Not Disturb and animation effects; upgrade and uninstall.
- **Phase 5's exit criterion is met** (§14: "User's manual matrix passes (FR-12, FR-13). v0.9"), and §12.4 item 6 is met for every user-visible Phase 5 change. **The user declared Phase 5 closed on 2026-12-03.**
- First run of test 1 failed at steps 3 and 4: no version line, and Copy diagnostics said "Knock couldn't gather the details just now". Diagnosed by the lead, and it was not a bug:
  - The running app reported `0.3.0-beta.1` from `GET /v1/health`, yet its log showed "sessions restored", a Phase 5 feature. The installed binary at `%LOCALAPPDATA%\Knock\knock-desktop.exe` was dated 2026-11-18 00:53, and no `Knock_0.9.0_x64-setup.exe` had ever been built.
  - That build came from the window after the Copy diagnostics **UI** merged (df2a99a, in fee183d) but before the **core** command and its ACL fix merged (a838270, in b013043). The button existed with nothing behind it, which is exactly those two symptoms.
  - The lead built 0.9.0 (2.73 MB, well under the §6 25 MB budget) and the user retested: both steps passed.
  - Lesson worth keeping: a release build must be made from the commit being released. The three evidence sources that settled it in minutes were `/v1/health`'s version, the app's own log, and the binary's timestamp.
Next:
- The user runs the Release workflow from `main` (manual, `workflow_dispatch`), reviews the draft pre-release and publishes it by hand (§13.4, ADR 0036). Testers must be told the installer is unsigned and asked about Smart App Control (§13.5), and that there is no auto-update yet (ADR 0042).
- Then **Phase 6 (ship)**: the `v*` tag trigger for `release.yml`, the updater and its key (§11 rule 9), `latest.json`, the landing page in `site/`, the demo recording via `knock sim demo`, and the lead's case study. Ends at **Gate G3**: two weeks of dogfooding with zero missed Needs-you events, and a clean install and update on a fresh Windows 11 machine. **v1.0**
Dependencies added: none
Clarifications: none
Open questions for the user:
- none

## 2026-11-17: Phase 5 (hardening) started
Done:
- **Gate G2 passed** (user decision, 2026-11-17). Phase 4 is closed.
- Local `develop` fast-forwarded to `origin/develop` (it was 9 commits behind).
- Survey by the lead of what Phase 5 needs:
  - Already built: the health check command and its screen in Settings (FR-12, Phase 2); `ended_unexpectedly` and the `crash` scenario.
  - Not built: `knock doctor` (only named in the usage text); restoring `sessions.json` at start (FR-13; the file is written but never read); the **Copy diagnostics** button (§11 rule 8).
- Brief 5.1 sent to `core-windows` on `phase-5/doctor`: `knock doctor`, read-only, inside `crates/knock-cli/`.
- Brief 5.1 done (475a1a7): `knock doctor`, read-only, std only. Lead review passed; `pnpm check` passes. The fresh review is running; not merged yet.
  - Lead fix: `.claude/settings.local.json` added to `.gitignore`, because Biome failed on it (1f93bf0).
  - Clarifications (lead): doctor always reads the real §8.2 file, also in debug builds, since it only reads. It does not detect a hard-linked settings file (ADR 0024); std can't read a link count.
- Fresh review of 475a1a7 (ADR 0029): no serious findings and no §8.1, §8.2 or §11 violation. Four minor ones, verified by the lead:
  - (1) "Listening" passed on any `200`, even from another program on Knock's port. Real; fixed by `core-windows` (follow-up brief 5.1a): only Knock's own §8.1 health reply passes. Lead review passed; `pnpm check` passes. Merged into `develop`.
  - **Accepted by the user as known limits (2026-11-17):**
    - (2) Doctor does not detect a hard-linked settings file.
    - (3) Doctor ignores `KNOCK_CLAUDE_SETTINGS`, so it can disagree with a development build.
    - (4) Doctor uses the terminal's `CLAUDE_CONFIG_DIR`, which can differ from the running app's.
- Three ADRs written and **approved by the user on 2026-11-17**. SPEC.md §8.4, §8.5 and §10.4 were updated. The user's choices are recorded in them:
  - ADR 0037, restoring sessions after a restart: a Needs-you session knocks again with no second notification; a session whose program is gone shows "Session ended".
  - ADR 0038, a `get_diagnostics()` command: Settings shows the version and gets a **Copy diagnostics** button.
  - ADR 0039, deferred finding (4): setup opens by itself only until it has been finished once.
- `phase-5/doctor` merged into `develop` (ea92203). Manual test for `knock doctor` given to the user; result not in yet.
- Branch `phase-5/restore` created from `develop`. Two briefs are in flight on it:
  - Brief 5.2 (`core-windows`), FR-13 restore. The agent stopped once on a usage limit and was resumed; `knock-core` has `Engine::restore`, `Saved`, `SavedNeeds`, `Liveness` and `RestoreError`, and the app-shell side is still to come.
    - Lead note sent: the ADR 0019 test assertion "an episode always waits on at least one requester" must hold across a restore (counting the unknown requester), not be deleted.
  - Brief 5.3 (`ui`), the UI side of ADR 0038: the version line and the **Copy diagnostics** button, built against the dev mock. The core side of `get_diagnostics()` is a later brief.
- Lead survey of the deferred finding (5): all three misleading messages are core-side strings (`hooks.rs` `NoServer`, `main.rs` `CANT_START` and the health check's server detail). The one about "Choose Repair" with no button is the setup Connect screen, which shows the `NoServer` text while only Settings has a Repair button. They go in brief 5.4 with ADR 0039, after 5.2 merges, because they share `src-tauri` paths.
- Brief 5.3 (`ui`) done and committed (df2a99a): the version line and **Copy diagnostics** in Settings, against the dev mock. Lead review passed; 139 Vitest and 88 settings screenshot tests pass, Biome clean, scope clean. Not user-testable until the core side exists.
  - Deviations accepted by the lead: two short sentences instead of one beside the button; "Copied" clears after 8 s so the screenshot test doesn't flake; a `diagnostics.ts` module, since Vitest here tests pure logic and Playwright tests rendering.
- Lead found: `pnpm test:visual` had 5 failing overlay screenshots (13-122 px, threshold 10), caused by an Edge update, not by any change: nothing in `overlay/` or `art/` had changed since the baselines of 2026-11-04 (1ff0a25). The lead opened the `icons` diff image and saw only anti-aliasing on edges. Brief 5.5 sent to `ui` to confirm each diff and regenerate only those five.
- Lead found: `.github/workflows/ci.yml` runs only `pnpm check`, `cargo fetch --locked`, `cargo-deny` and `pnpm audit`. §13.4 also lists `pnpm test:visual`, `pnpm art:check`, a Windows build and a smoke test; none of them has ever run on GitHub.
  - **ADR 0040, approved by the user on 2026-11-17:** CI gains `art:check`, the Windows build and the smoke test. `pnpm test:visual` stays local, run by the lead before merging any UI or art change, with the anti-aliasing check before any baseline is regenerated. The threshold stays at 10. SPEC.md §13.4 amended.
- Brief 5.2 (`core-windows`) done and committed (f6881dc): sessions are restored at start (FR-13), with each process re-checked by PID and start time. Lead review passed; `pnpm check` passes (141 desktop, 44 engine, 27 restore, 2 invariants, 139 Vitest). Scope clean. Fresh review running (§11 rule 4 and 5 are in play), so not merged yet.
  - `knock-core` stays pure: `Engine::restore` takes plain `Saved` data and the restore time. The new `snapshot.rs` is the only reader of `sessions.json`; the liveness check is passed in as a closure, so no OS call lives there.
  - Snapshot: `turnDone` added (default `false`), so a file the released version wrote still restores. `simulated` is read and refused although it is never written.
  - Invariants now generate restore points: snapshot → restore → continue, with each process randomly alive, gone or unknown.
  - Existing tests changed, all justified and verified by the lead: the ADR 0019 "an open episode always waits on at least one requester" assertion now counts the unknown requester, as the lead instructed; the requester model accepts the unknown one; `snapshot_holds_no_agent_id_cwd_or_free_text` extended to the new keys and to a restored `Core`.
  - Clarifications (lead), from the agent's open questions:
    - A restored episode in which the main agent made its own request after the restart keeps knocking when that agent's `Stop` arrives, because the pre-restart requester may have been a sub-agent. `turn.started`, `agent.failed` and `session.ended` still close it, so it can't stick.
    - An unknown `activity` or `precision` string refuses the whole file, like any other entry Knock can't understand (item 7).
    - No length or charset check on `project`, `projectKey` or `animal`: Knock is the only writer, and the overlay already falls back to the fox for an unknown animal id (Phase 3 decision, with a visual test).
    - **To do in brief 5.4:** the health check's "last heard from Claude Code" is not restored, so after a restart it says Knock has heard nothing until the first hook arrives. FR-12 says the health check reports the last event time, so it should read the saved `lastEventMs`. This also feeds `GET /v1/health` and `knock doctor`.
- Fresh review of f6881dc (ADR 0029): §11 rules 4 and 5 hold, §7.3 holds, and ADR 0037 items 1, 2, 4, 6, 7 and 8 check out. Three findings, all verified by the lead in the committed tests, all sent back as brief 5.2a:
  - **(1) A missed knock.** For a restored episode, `turn.completed` consumed the unknown requester, so a session whose sub-agent was waiting became "Done, ready to review" when the main agent's turn ended, while the permission prompt sat unanswered and nothing could bring it back. Breaks §6 Reliability. The code exceeded ADR 0037 item 5, which gives only `activity` that power, and contradicted the existing §8.4 `turn.completed` row. ADR 0037 item 5 now pins this, with the accepted cost: a lingering knock the user can clear beats a silently lost one.
  - **(2) The 6-hour clock restarted at every restart** for a session found gone, against §8.4 Restore, ADR 0037 item 4 and the code's own doc comment. A failed session with a closed terminal lingered 6 h from each restart instead of from its last event.
  - **(3) The health check said "no events" right after a restore**, although every saved entry carries its last-event time. Fixed per FR-12; also feeds `GET /v1/health` and `knock doctor`. Recorded in ADR 0037.
  - Not changed: `project`, `projectKey` and `animal` are read unchecked. Robustness only, nothing leaves the machine, and the overlay falls back to the fox.
- Brief 5.5 (`ui`) done and committed (0048226): four overlay baselines regenerated after each diff was confirmed to be anti-aliasing only (13-53 px; same text, layout, poses, badges).
  - The fifth was **refused**, correctly: `animals-stepping-down` is not drift but a flaky mid-animation capture — the fox one pixel lower, 122 px, intermittent. The lead reproduced it: 1 pass, 3 failures in four runs, identical every time. It has been unreliable since it was written and would fail at random on any machine; ADR 0040 makes that a merge blocker. Brief 5.7 sent to `ui` to fix the timing at its source, with 12 consecutive passes required as evidence. Loosening the threshold, a retry, a mask or a sleep are all ruled out.
- Brief 5.2a done (ca2ffaf): all three findings fixed and verified by the lead. `turn.completed` passes `stand_in: false` to `remove()`, so only `activity` may stand in for the unknown requester; `Session::gone(now, gone_since)` separates the fade clock from the 6-hour clock; `last_event_at` is seeded from the restored sessions. New test `a_subagents_knock_survives_a_restart_and_the_main_agents_stop` builds the review's scenario through a real save and restore.
  - Consequence pinned by the fix: a session found gone whose saved last event is already over 6 h old is dropped at restore instead of fading for 60 s. That is what §8.4 asks for.
- Brief 5.7 done (0cc31cc): the flaky step-down capture is fixed at its source. Playwright's fake clock puts animation frames on a 16 ms grid whose phase carries a few ms of real time, so the capture landed anywhere in a 32 ms window. A repeated `sessions-changed` restarts nothing and draws one more frame at exactly the clock's reading. 18 consecutive passes (12 by the agent, 6 by the lead) against 1 in 4 before. The threshold stays at 10; no tolerance, retry, mask or sleep.
  - `ui` noted that `animals-knocking`, `animals-den-step-out` and the looping states are stable only because their instants sit where ±32 ms is sub-pixel. If one starts flaking, the same pinning fixes it.
- **`phase-5/restore` merged into `develop` (fee183d).** Lead's full run before the merge, per ADR 0040: `pnpm check` passes (144 desktop, 30 restore, 44 engine, 2 invariants, 49 CLI, 139 Vitest), `pnpm test:visual` 225 passed 0 failed, `pnpm art:check` passes.
- Brief 5.4 done (efaecac) on `phase-5/diagnostics-core`. Lead review passed; `pnpm check` passes (156 desktop tests). Scope clean. Fresh review running (§11 rule 8), so not merged yet.
  - `get_diagnostics()` builds the text in a new `diagnostics.rs`; `run_health_check` was split so there is one copy of the checks. The privacy test asserts the text holds no token, session id, project name, tool name, monitor id, project key, user name or port, no `\` or `/`, and no window geometry.
  - The Windows version and display scaling go through the platform trait (§7.3); the registry read is read-only.
  - Start-up rule: `at_start(server_ok, hooks_installed, launch_at_sign_in)` — Repair when the server failed, Setup only while `launchAtSignIn` is `null`, else nothing (ADR 0039).
  - The three messages now distinguish their causes: a port in use versus an unusable `server.json`; a development build versus a release build with no `USERPROFILE`; and "Choose Repair in Settings", verified against all four places `NoServer` can reach the user.
  - Lead decisions on its two questions: display resolution stays out (ADR 0038 lists scaling only), and `launchAtSignIn` printing as "not chosen yet" is right, since that value now decides whether setup opens by itself.
  - To do: the UI's `settings/dev/mock.ts` diagnostics text no longer matches the real format, and the `settings-report-refused-*` screenshots show the mock's text. Cosmetic, UI-owned; fold into the next `ui` brief.
- Fresh review of efaecac (ADR 0029): §7.1, §7.3, §8.1, §8.2, §8.5, §8.6, §10.4 and §11 rules 3-5 and 8 all check out, and the exclusion tests are genuine. Four findings, all verified by the lead, sent back as brief 5.4a:
  - **(1) The whole feature was dead in a real build.** `get_diagnostics` was missing from `build.rs` `COMMANDS`, from `capabilities/settings.json` and from `permissions/autogenerated/`, so Tauri's ACL rejects the invoke: the version line never renders and every click says "Knock couldn't gather the details just now". All 156 tests passed, because none of them goes through a window's ACL. The fix must include a test that compares the real lists, not a fourth hand-written copy.
  - (2) `start_failed()` still claimed "another program may be using its connection" for a `PermissionDenied` from `save()`, i.e. a locked-down `%APPDATA%\Knock`. Repair cannot help, so the user loops forever on a false explanation.
  - (3) An unreadable `server.json` now logs as `InvalidData`, losing the real error kind.
  - (4) `firstRun` still means "settings.json didn't exist", so a setup closed before step 4 — exactly the case ADR 0039 keeps offering again — is greeted with "Set up Knock again". The UI's dev mock already had the right rule; the core is the wrong side.
- Brief 5.6 done and committed (0a9a90e): `ci.yml` now runs `pnpm art:check`, a debug build, a smoke test and the installer build, with no `continue-on-error`, read-only permissions and a 90-minute timeout. `pnpm test:visual` appears only in a comment explaining why it is not there (ADR 0040). The lead parsed the workflow and checked those properties.
  - The smoke test launches the debug build with `%APPDATA%` pointed at a throwaway folder and `KNOCK_CLAUDE_SETTINGS` cleared, checks `/v1/debug/snapshot` refuses an untokened request (§8.1, §11 rule 1), plays `three-knocks` through the real server with `knock sim`, and asserts the published sessions. It never touches the real `%APPDATA%` or any Claude Code settings file.
  - Honest gaps, stated in the workflow itself: no install, nothing visual, no taskbar maths, no toasts, no tray.
- **ADR 0041, approved by the user on 2026-11-18:** Knock has no nightly workflow — `nightly.yml` has never existed, although §13.4 listed it since the start. SPEC.md §13.4 drops the row and §12.1's Smoke row now says CI does not install. Also recorded: installing stays the user's manual test, and CI gets no Rust cache (it would need a new action and would break the "exactly one installer" check).
- **2026-11-18: the user passed both manual tests**, each against a build of `develop`:
  - `knock doctor` (FR-12): the three lines agree with the in-app health check, and they change as expected when Knock is stopped and started again.
  - Restart recovery (FR-13): sessions come back after a restart, a knocking session is still knocking, a finished one is still "Done, ready to review", the health check reports a real last-event time, and an ended session fades.
  - §12.4 item 6 is therefore met for both. The full §12.2 release matrix is still to run before v0.9.
- Brief 5.4a done (a838270): all four findings fixed. The ACL guard is `src/acl.rs`, two tests that read the real files — `build.rs` `COMMANDS`, the identifiers in `generate_handler!`, the generated `permissions/autogenerated/*.toml`, every `capabilities/*.json`, and the command literals each window's UI actually invokes. The lead verified it independently by deleting `allow-get-diagnostics` and confirming both tests fail, one with "ui/settings invokes get_diagnostics, but settings.json doesn't grant it", then restoring it.
  - `listen()` now returns a typed `StartError { step, error }`, so a save failure is never reported as a busy port and the log keeps the real kind. `firstRun` is `launchAtSignIn.is_none()`, used for both `setup_status()` and `at_start`, so they cannot disagree.
  - What the ACL test cannot catch, per the agent: whether Tauri accepts the invoke at run time. One line added to the user's checklist instead.
- Brief 5.4b done (141e1af): `repair()` carries the same `Step`, so pressing Repair with an unwritable `%APPDATA%\Knock` now says nothing changed, that trying again will not help until the cause is fixed, and what to do. The bind case still invites a retry, which is honest. The agent reported this residual itself rather than widening brief 5.4a's scope.
- **`phase-5/diagnostics-core` merged into `develop` (b013043).** Lead's full run before the merge, per ADR 0040: `pnpm check` passes (159 desktop, 30 restore, 44 engine, 139 Vitest), `pnpm test:visual` 225 passed 0 failed, `pnpm art:check` passes.
- README privacy note for Copy diagnostics written (ADR 0038): what it collects, what it never collects, and that nothing is sent anywhere.
- Briefs 5.8, 5.9 and 5.9a (`ui`) done (cc812b6, 1536232, and the fixture alignment): the Settings dev mock now produces the core's real diagnostics text and the core's three fixed health-check labels, and the Vitest fixture quotes wording the core really emits.
  - This mattered beyond tidiness: ADR 0040 makes the Settings screenshots the gate the lead runs before any UI merge, and they had been verifying wording the app never produces. `ui` checked all 18 regenerated screenshots individually by bounding the changed pixels; 17 changed only inside the three-line checks block, and `settings-errors-*` grew 21 px because the core's real failure sentence wraps to a second line.
  - `ui` flagged rather than silently changed: one assertion in `settings.visual.ts` that quoted an invented sentence, and the Vitest fixture. Both were then fixed on the lead's say-so.
- **ADR 0042, approved by the user on 2026-11-18:** v0.9 is downloaded from a GitHub pre-release, not auto-updated. §13.5 said "via auto-update" although no updater, `latest.json` or updater key exists and §14 puts all three in Phase 6. SPEC.md §13.5 amended.
- The §12.2 release matrix was written and given to the user as six standalone tests (fresh install and setup; terminals and jumping; display scaling; taskbar and monitors; Do Not Disturb and animation effects; upgrade and uninstall), about 90 minutes in total. It includes the one thing no automated test can prove: that a built app's Settings window may actually invoke `get_diagnostics` (the ACL fix of brief 5.4a).
- Four spec-versus-reality gaps were closed this session: CI checks that never ran (ADR 0040), a `nightly.yml` that never existed (ADR 0041), a v0.9 auto-update that cannot happen (ADR 0042), and visual baselines that compared against invented wording (briefs 5.8, 5.9).
- Version bumped to **0.9.0** (8724947): `apps/desktop/src-tauri/Cargo.toml` (the single source `release.yml` reads via `cargo metadata`), `Cargo.lock`, the README's installer name and both issue templates' placeholders. Release notes written at `docs/releases/v0.9.0.md`, which `release.yml` picks up. `cargo fetch --locked` verified, since a stale lock file fails CI.
- **First pull request on the new CI failed at `pnpm audit`** (2026-11-18): GHSA-fc5q-39xc-vjpf, picomatch ReDoS, high.
  - Lead's findings: no fixed version exists (`npm view picomatch version` → 4.0.7; the advisory names 4.0.8, never published), it reaches the tree only through `vite` as a dev dependency across 12 paths, it is absent from `apps/desktop/ui/dist` and so from the installer, and the only glob patterns it sees are this repository's own.
  - **ADR 0043, approved by the user on 2026-11-18:** ignore that one advisory by id until a fix ships.
  - The setting had to go in `pnpm-workspace.yaml`, not `package.json`: pnpm 11 warns that "the `pnpm` field in package.json is no longer read". The lead found this by checking the real exit code — the first two attempts looked plausible but still exited 1.
  - `pnpm audit` now exits 0 and still prints "1 high (1 ignored)", so the finding stays visible, and it still fails on anything else.
Next:
- The user builds 0.9.0 (`pnpm build`) and runs the §12.2 matrix.
- When it passes: Phase 5 ends, the user publishes v0.9 as a pre-release (unsigned installer, Smart App Control, §13.5), then Phase 6 (ship): `release.yml` tag trigger, updater, `latest.json`, landing page, demo recording, and Gate G3.
- Then: the README privacy note (ADR 0038), the dev-mock alignment, and the §12.2 manual matrix for v0.9.
- Then: an error-handling survey, the README privacy note (ADR 0038), and the §12.2 manual matrix for v0.9.
- Brief 5.4: the core side of `get_diagnostics()`, the ADR 0039 start-up rule, the restored last-event time, and the finding (5) messages.
- Brief 5.6 (`core-windows`, `.github/`): make `ci.yml` match the amended §13.4 (ADR 0040).
- Then: an error-handling survey, the README privacy note for Copy diagnostics (ADR 0038), and the §12.2 manual matrix for v0.9.
Dependencies added: none
Clarifications: none
Open questions for the user:
- none
- Reminder for the lead: when Copy diagnostics is merged, add the README privacy note (ADR 0038).

## 2026-11-06: Phase 4, public beta preparation
Done:
- ADR 0035 (approved by the user): v0.3 is a **public** beta via a GitHub pre-release, and the user judges G2 from setup reports. SPEC.md §13.5 and §14 were updated.
- README written for the public, with screenshots in docs/images (lead).
- `core-windows`: GitHub issue forms, "Setup report" and "Bug report" (313eca8). Neither asks for agent content (§11).
- Fresh pre-release review of §8.1, §8.2, §9.7 and §11 (ADR 0029 process, user request). No serious findings. Six minor ones were verified by the lead. The user chose:
  - Fixed now (72939db):
    - (1) An undone sign-in turn-off no longer clears the Task Manager mark. The mark is now cleared only after the save.
    - (3) A second launch opens Settings.
    - (6) CI runs `cargo fetch --locked`.
  - (2) A manual upgrade with "Run Knock" unticked leaves sign-in off until Knock is started once. This is now a README note.
  - **Deferred to Phase 5:**
    - (4) Setup reopens at every start after the hooks are removed while sign-in is on.
    - (5) Misleading messages: the server error text for an invalid server.json; "development build" text when USERPROFILE is unset; the health check says "Choose Repair" while no Repair button is shown.
- History scan before going public: no secrets or personal paths, only test placeholder tokens. `pnpm audit` is clean. cargo-deny runs in CI.
- 2026-11-07, ADR 0036 (approved by the user): a manual `release.yml` (90e73e6).
  - Run from `main`, it builds the installer on GitHub and creates a draft pre-release with the SHA-256 and the notes from `docs/releases/`.
  - It never publishes.
  - The build job is read-only; only the release job can write.
  - Reviewed by the lead and the user; action SHAs verified against their tags. Not yet run on GitHub.
- 2026-11-08: the user ran the Release workflow and **published v0.3.0-beta.1** as a public GitHub pre-release. The sidebar shows a tag count, not "Latest", because it is a pre-release; this is expected.
- 2026-11-08: the user tested the GitHub-built installer and passed the quick check:
  - Upgrade keeps settings.
  - A second launch opens Settings.
  - Setup works.
- README badges, added by the user: the beta badge works. The shields.io license badge showed "repo not found", a stale cache from when the repo was private (GitHub's API reports MIT). The user chose to leave it as is.
Next:
- Gate G2: the user judges it from setup reports.
Dependencies added: none
Clarifications: none
Open questions for the user:
- G2 verdict, once setup reports come in.
- Later: should the app show its version (Settings or diagnostics)? Testers currently read it from the installer name.

## 2026-11-04 (evening): Phase 4 (interaction and scale)
Done:
- Survey: FR-5 escalation, FR-6 jump (with the flash fallback and the toast click), FR-11 stall, suppression, multiple monitors and FR-15 were already built and tested (checked by `core-windows`). The quiet-hours and pause controls were in Settings and the tray since Phase 2.
- ADR 0034, approved by the user: the away card lists sessions that entered Ready, Failed or Needs you while the user was away and are still there on return. A seen session that asks again while the user is away is listed too (user, same day).
- 4.1 (`core-windows`): idle time in the platform layer, and a pure `Away` tracker in knock-core. `away-summary` is sent on return, and `dismiss_away_summary()` clears it (8472163, e1eba3e).
  - A debug-only `KNOCK_AWAY_SECONDS` shortens the 10 minutes for manual tests.
- 4.2 (`ui`): the den in both modes (1ff0a25). It shows per-tier counts, and only Needs-you sessions step out.
  - Slot rule: Needs-you first, then the core's order. The lead accepted this because it matches FR-10.
- 4.2 (`ui`): the away card, above the strip.
  - Lead review caught the card placed beside the strip, past the core's 6-slot width cap. It was moved, and the dev mock now applies the cap.
- Lead review: `pnpm check` passes, 216/216 screenshot tests, `art:check` passes, 17/17 replays.
- Merged into `develop`: phase-4/away-core, phase-4/away-reask, phase-4/den-away-ui.
- Version set to 0.3.0-beta.1.
Next:
- The user's manual test of the den, eight-den and the away card.
- Then G2: build the beta, the lead writes tester instructions (unsigned installer, Smart App Control, §13.5), and the user publishes the GitHub pre-release by hand.
Dependencies added: none
Clarifications (lead):
- A PC that sleeps before 10 idle minutes produces no away summary. Accepted for v1.
- The den is not clickable.
- The away card shows at most 5 items, then "and N more".
- 2026-11-06: the user passed the Phase 4 manual test, all 9 steps:
  - The den and eight-den read correctly (Phase 4 exit criterion).
  - Plain-mode den.
  - The away card appears on return, closes on a click, and folds after 60 s.
Open questions for the user:
- The G2 tester list.

## 2026-11-04 (later): Phase 3 done, Gate G1 passed
Done:
- **Gate G1 passed** (user decision, 2026-11-04).
- Version bumped to 0.2.0 (2f01cf2). The user built the installer on their v0.1 machine and passed every v0.2 checklist step (1-16):
  - Upgrade over v0.1, uninstall and reinstall.
  - Hover box goes away, and clicks pass through.
  - Second-monitor placement is also tested now.
  - No issues found.
- **Phase 3 exit criteria are met.**
- ADR 0033 (approved by the user): latency and CPU are goals, not tests. It supersedes 0032. SPEC.md §6 and §14 were updated.
Next:
- Plan Phase 4 (interaction and scale, v0.3 beta, Gate G2).
Dependencies added: none
Clarifications: none
Open questions for the user:
- none

## 2026-11-04: Phase 3 (animals)
Done:
- The user asked to start Phase 3 while the Gate G1 week is still running. G1 still ends with the user's pass/fail. If it fails, §14 says to fix detection or the plain strip before more animal work.
- ADRs approved by the user:
  - 0030: the v1 animals are fox, rabbit, cat and owl, in that order.
  - 0031: calm animals play one cycle of their clip, then hold still. Only Needs-you clips loop.
  - SPEC.md §8.7 and §10.1 were updated to match.
- 3.2 (`ui`): rabbit, cat and owl art (899ee72). The user approved the art from the review images.
  - The lead fixed two artCheck tests that assumed the fox was the only animal.
- 3.3 (`core-windows`): the engine assigns fox, rabbit, cat, owl from one `knock_core::ANIMALS` list (bd86d06).
  - 4 new engine tests. 17/17 replays still match.
- 3.1 (`ui`): animals mode with a PixiJS renderer (83855ed):
  - The controller picks clips from `state` and `needs.seen` only.
  - Chips show the §10.1 texts, with leader lines.
  - Tooltips, the red marker, and badges when Animation effects are off.
  - Narrator names, hit regions, and a live animals/plain switch (FR-3, FR-4 UI side, FR-7).
  - Lead review: `pnpm check` passes, `pnpm test:visual` 188/188, `art:check` passes.
  - Two plain-strip baselines were refreshed. The only differences were anti-aliasing specks after an Edge update (lead, integration fix).
- Merged into `develop`: phase-3/animals, phase-3/core-animals, phase-3/renderer. `main` was not touched.
- 3.4 latency and CPU measurement: started, then stopped at the user's request. The unfinished work was discarded and `phase-3/perf` deleted (ADR 0032). It never launched a test build.
Next:
- Build a v0.2 test installer from `develop` and give the user one checklist: animals in every state, hover and tooltip going away (needs real Windows), mode switch, sizes, Animation effects off, upgrade from v0.1, uninstall (ADRs 0027 and 0028).
- At the end of the G1 week: ask whether G1 passes.
Dependencies added: pixi.js 8.22.0 (UI runtime, named in §13.2, approved by the lead).
Clarifications (lead):
- An animal id with no art falls back to the fox.
- A seen `needs_input` and `ended_unexpectedly` hold the rig pose.
- The unused `waiting_agent` and `communicating` states use `wait`, settled.
Open questions for the user:
- The v0.2 manual test (checklist to follow).
- Later, before Phase 5 or G3: run the deferred performance measurement? (ADR 0032)

## 2026-11-02: Phase 2 (plain overlay), v0.1
Done:
- 2.1: engine wired into the app, plain strip, tray and app icons (d7a661a). Review fixes (be83e04): tray pause follows the in-effect value; the strip stays hidden until it is placed.
- 2.2: hook setup (§8.2), setup commands, settings window, sign-in entry (421599a, 35a5824). Review fixes (acf7763): HKCU-only sign-in, link handling, the file's own indentation is kept, a race before the rename.
- ADRs approved: 0022 (CLAUDE_CONFIG_DIR), 0023 (Repair), 0024 (linked settings files). SPEC.md §8.2 and §8.5 were updated to match.
- 2.3: Repair, stale-hook check, placement on the chosen display with auto-hide and FR-15 re-placement, and sign-in ownership (948fa53, 9556fc2). Settings got a "Which taskbar" choice (user request, e061464). Fresh-review fixes are in 4b9fda9.
- User manual tests passed: setup preview, Repair screen preview, strip placement at 100/150/200% scaling, auto-hide on and off, and the Settings taskbar line.
- 2.4: per-user NSIS installer, 2.65 MB, unsigned, version 0.1.0 (8d1f1aa). Fresh-review fixes are in ab4550f and 3c2d25b. ADRs approved: 0025 (sign-in entry), 0026 (memory budget is a goal, not a test), 0027 (sign-in entry restored at start) and 0028 (uninstall uses Tauri's default).
- The user installed the release build and ran the real setup. All steps passed:
  - no administrator prompt; the desktop shortcut box was unticked
  - the real Claude Code settings were changed only after Confirm
  - toasts showed "Knock" with the fox icon
  - a real permission request showed "Allow?", and clicking it jumped to the session
  - the health check was all green
  - the Task Manager "disabled" mark was cleared by turning the setting on in Knock
- The user approved **v0.1** on 2026-11-02 (local only, user only, §13.5). Merged into `main` and tagged `v0.1.0` locally. Not pushed.
- Process change (ADR 0029, user decision):
  - From now on, reviewed branches merge into `develop`, and the lead never touches `main`.
  - The user pushes `develop` and merges into `main` through a reviewed pull request.
  - The lead runs fresh reviews itself, with a new agent that has no session context.
  - `develop` was created from v0.1.0. SPEC.md §16 and `CLAUDE.md` were updated to match.
Next:
- **Gate G1** started on 2026-11-02: the user runs v0.1 for at least one week of real work. The user asked for no Phase 3 planning until after it.
- Second-monitor checks (placement steps 8-9) wait until the user has a second display.
- Not tested yet: uninstall and a manual upgrade (ADRs 0027 and 0028). Test them at the v0.2 upgrade.
Dependencies added:
- UI: react 19.3.1, react-dom 19.3.1, zustand 5.0.16 (§13.2). Dev only: @playwright/test 1.64.1 and @types/react.
- Rust: tauri-plugin-single-instance 2.5.5 (§13.2), the tauri `tray-icon` and `image-png` features (these bring in the `image` crate), and extra `windows` crate features.
- tauri-plugin-autostart was added, then removed: its HKLM risk led to a direct HKCU Run value.
- All approved by the lead.
Clarifications (lead):
- The debug snapshot uses views.
- Free functions in `platform/` are fine alongside the trait.
- `sessions.json` leaves out simulated sessions.
- The §10.2 notify texts use the singular "1 minute" (user approved).
- The server can't stop on its own once started (axum 0.8), so there is no runtime "stopped" text.
Open questions for the user:
- At the end of the G1 week: does G1 pass?

## 2026-10-29: Phase 1 (core engine)
Done:
- `core-windows` built the `knock-core` engine and `knock replay` (b66c13f):
  - the §8.3 event, and the `claude-code` adapter with the allow-list
  - the §8.4 engine, kept pure
  - proptest invariants and insta adapter snapshots
  - hand-written `.expected.json` files for all 17 fixtures. All replay exactly, and the engine agreed with the hand derivation on the first run.
- `ui` built the §8.7 format, a first fox draft, the gallery (`pnpm gallery`), the shared animated sleep "z" (the user asked for it) and `pnpm art:check` (dd1dd19). The user reviewed the fox and the z: LGTM.
- `core-windows` applied ADR 0018 and built `knock sim` with all 7 §12.3 scenarios, live or `--local` (aea12c3). 115 Rust tests pass and every scenario has zero missed Needs-you.
- ADRs approved by the user on 2026-10-29: 0017 (art format details) and 0018 (gaps in the §8.4 transitions). SPEC.md §8.4 and §8.7 were updated to match.
- **The Phase 1 exit criteria are met:** all replay and property tests pass (FR-1 partial, FR-2, FR-14).
- Fresh review of the core is done. The user approved ADRs 0019 (several pending requests; only the main agent clears Failed), 0020 (home project name) and 0021 (two ADR 0019 edge cases) on 2026-11-01, and SPEC.md §8.3 and §8.4 were updated to match.
  - `core-windows` fixed everything in 7b25c98 and 7ee86e2:
    - requester sets, and per-requester dedup
    - `session_id` and `agent_id` charset-checked
    - wrong-typed optional fields count as missing
    - an explicit `Input::SetSuppressed`
    - the replay guard sees a new episode that replaces a seen one
  - Result: 124+ Rust tests, 17/17 replays (`subagent` updated per ADR 0021), and 7/7 scenarios with no missed Needs-you.
- Merged into `main` (fast-forward, local only).
Next:
- Plan Phase 2 (plain overlay, v0.1, Gate G1).
- The fresh review's finding 7 is deferred: the adapter's install, uninstall and health-check implementations land in Phase 2 with §8.2 and FR-12.
- The app must send `SetSuppressed` before the first event and on every settings change. Agent ids from `Needs::waiting()` must not be persisted (§11.4).
- A background answer after the user acknowledged Ready brings the session back to Ready, with a batched ReadyBatchAdd, never a notification (lead reading of ADR 0021).
Dependencies added: proptest 1.12.0 and insta 1.49.0 (dev-only, §13.2). knock-core uses serde and serde_json (approved).
Clarifications (lead):
- The app works out whether notifications are suppressed (pause or quiet hours in local time) and passes it with each `Tick`, so the engine stays pure.
- First-event implied states:
  - activity gives working
  - turn.completed gives ready, with ReadyBatchAdd
  - needs.* gives needs_input, with Notify
  - agent.failed gives failed, with Notify
  - anything else gives idle
- An episode is one stay in a Needs-you state, so needs_input followed by failed sends a new `Notify(failed)`.
- `Persist` is emitted once per input whenever the session set, the state or the episode changed.
- Dedup is one-way: only the `permission_prompt` Notification can be the duplicate.
- A question's PreToolUse and PermissionRequest (about 20 ms apart) both count as requests for ADR 0018 item 1. This is accepted, because a click between them is unlikely.
- A `permission_prompt` Notification never opens a new episode while a seen episode is open.
- "Known process" means some event carried `context.pid`. That's the app's job in Phase 2.
- Phase 2 items:
  - a live way to end a sim session for the `crash` scenario (needs an ADR)
  - `knock sim --speed` speeds only the sim's own pacing, not the app's timers; the demo may lower stallMinutes
  - leave room above the strip for the sleep "z", which floats above the 64×64 box
  - the Claude Code hooks docs now list a `Notification` type `agent_needs_input` (a background session waiting on input). Test whether it's a Needs-you source.
  - set HTTP hook `onFailure: "continue"` explicitly
  - the gallery's clip player ignores reduced motion (the z respects it)
Open questions for the user:
- none

---

## 2026-10-28: Gate G0 passed, Phase 1 starts
Done:
- **Gate G0 approved by the user on 2026-10-28.**
  - All 13 VERIFY items are answered in approved ADRs 0001-0016.
  - Spikes A-C and the V-12 toast click work on the user's machine.
  - There are 17 sanitized fixtures.
  - The recorder and every raw recording are deleted.
- With the user's OK, the lead deleted the throwaway test folder `%LOCALAPPDATA%\Knock\phase0-project`. Its project-local hook config held the token.
- All Phase 0 branches were merged into `main` (fast-forward, local only, not pushed).
Next:
- Phase 1, core engine (§14):
  - CW: `knock-core` (schema, adapter, reducer, timers), `knock replay`, `knock sim`, the engine and adapter tests, and the `.expected.json` files.
  - UI: the rig and clip format, the first animal draft, the gallery skeleton, `art:check`.
  - Exit criteria: all replay and property tests pass (FR-1 partial, FR-2, FR-14).
Carried forward:
- Phase 2:
  - the Repair flow, and port reservations on the dynamic range
  - repositioning (FR-15) and the chosen monitor
  - ADR 0002 auto-hide placement
  - a real CSP, the final identifier and icon
  - the installer AUMID so toasts show "Knock" (ADR 0015)
  - the engine's `Notify` replaces the toast spike
- Phase 3: a release-build memory check (dev build was 154 MB).
- G2: check jumping on testers' machines (ADR 0013).
Dependencies added: none
Clarifications (lead): none
Open questions for the user:
- none

---

## 2026-10-25: Phase 0 (fixtures)
Done:
- The user recorded 16 sessions in the test folder, following the lead's checklist (option A), plus a deny/Esc retest.
- `core-windows` built `knock fixtures sanitize` and a guard test that scans `fixtures/`, then wrote 15 fixtures (6fb9522). The lead sanitized 2 more (4234a4c): `deny-then-wait` and `esc-then-wait`. 17 fixtures in total, and the lead review passed.
- The fresh review is done. Its findings (a repeated-key bypass, guard coverage, the home-folder cwd, the sanitizer and checker disagreeing, a line number, the exit code) went to `core-windows`, together with removing the Phase 0 recorder (ADR 0008).
- ADR 0016, approved by the user on 2026-10-25: clicking a Needs-you character marks it seen, with no knock and no escalation. Reason: deny and Esc send no hook. SPEC.md §8.4, §8.5 and §10.1 were updated to match.
Next:
- Review the follow-up.
- Done 2026-10-25, with the user's OK: the lead deleted all 5 raw recording files (`phase0-rec`, `fixtures-rec`) and confirmed no `*.jsonl` remains under `%LOCALAPPDATA%\Knock`, `%APPDATA%\Knock` or the scratchpad. The recorder code was removed in ddd6b89. The ADR 0008 G0 item is closed.
- Fresh review of ddd6b89 is done. Its findings were fixed in 3625935:
  - `.expected.json` files must match the exact §8.8 shape.
  - A cwd named like the user's name gives `home`, in fixtures and in the app.
  - An empty fixture folder fails `fixtures check`.
- Phase 0 work is complete. Gate G0 is waiting on the user's decision.
- Gate G0 decision.
Dependencies added: none new. knock-cli now uses serde_json and serde, both already approved.
Clarifications (lead):
- A fixture `cwd` directly under `\Users\` gets the project `home`, so no username can get into a fixture.
- `.expected.json` files come in Phase 1, together with the engine.
- Findings for Phase 1, from the fixtures:
  - `--continue` reuses the session id after `SessionEnd`.
  - A background subagent can raise a PermissionRequest while the session is Ready, and Knock should knock for it.
  - An automatic `UserPromptSubmit` can follow a subagent's result.
  - Window close and `/exit` both send `SessionEnd`, with reason `other` and `prompt_input_exit`.
Open questions for the user:
- none

---

## 2026-10-18: Phase 0 (V-12 toast spike)
Done:
- Branch `phase-0/v12-toast`:
  - ADR 0014 is implemented: the owner is looked up on every prompt and re-walked only when it changed.
  - A debug-only toast is shown for each PermissionRequest, and clicking it jumps to the session (a94132d).
- The fresh review is done. The lead fixed its 3 findings as small integration fixes:
  - A failed first lookup is logged again.
  - Toasts use the question text for AskUserQuestion.
  - Test header strings now end in CRLF.
- User manual test passed:
  - A click on the on-screen toast brought the console to the front (SetForegroundWindow).
  - Clicks in Win+N do nothing.
  - Do Not Disturb holds back the pop-up, and the notification stays listed.
  - The dev build shows as "Windows PowerShell".
- ADR 0015 (V-12) approved by the user on 2026-10-18. SPEC.md §9.7 updated.
- **All 13 VERIFY items are now answered in approved ADRs:** 0001, 0002, 0005-0007, 0009, 0010, 0012, 0013, 0015.
Next:
- Fixtures: record 10+ of the user's real sessions, then sanitize them per §8.8 and ADR 0008.
- Remove the Phase 0 recorder and the raw recordings.
- Gate G0 decision (user).
Dependencies added: tauri-plugin-notification 2.7.0 (named in §13.2; it brings in notify-rust 4.18.2 and tauri-winrt-notification 0.8.1).
Clarifications (lead):
- §10.2 doesn't cover a permission request with no tool name. The body is then "Claude Code is asking for permission." The question tool uses §10.2's question text (ADR 0010).
- Phase 2: check that the NSIS installer's Start menu shortcut carries the app identity, so toasts show "Knock" (ADR 0015).
Open questions for the user:
- none

---

## 2026-10-18: Phase 0 (Spike C)
Done:
- Spike C (branch `phase-0/spike-c`, dd87727 to 5fc4624):
  - `core-windows` built the connection-owner lookup and the parent walk to the window, plus `get_sessions` and `jump_to_session`.
  - `ui` updated the test page: a session label, and click to jump.
- The fresh review is done. Its findings were fixed: ADR 0013 cleanup, sim requests skip the lookup, the log is trimmed to the owner, and ADR 0012's evidence wording was corrected.
- The lead made small integration fixes to the V-9 diagnostics (712fdbb, a67b3a5). They showed the first "SetForegroundWindow failed" readings were a check made too early.
- ADRs 0012 (V-7, V-8) and 0013 (V-9) were approved by the user on 2026-10-18. SPEC.md §9.4 and §9.6 were updated to match.
- User manual tests passed in four runs: classic console (normal and minimized), Windows Terminal (normal and minimized) and VS Code's terminal. The final run used the cleaned-up code.
Next:
- ADR 0014: re-check the process on every prompt (user approved on 2026-10-18). It goes to `core-windows` together with V-12.
- Remaining Phase 0 work:
  - V-12, clicking a toast to jump.
  - Fixtures from 10+ real sessions, sanitized.
  - Remove the recorder and the raw recordings (ADR 0008).
- Then the Gate G0 decision.
Dependencies added: none. Only `windows` crate features changed.
Clarifications (lead):
- Before UI work builds on it, the TypeScript `SessionView` type must match §8.5 exactly (fresh-review finding 5).
- The `simulated` flag lands with the engine snapshot (Phase 1).
- The stored owner exe stays (§11.4); SessionView will use it later.
Open questions for the user:
- none

---

## 2026-10-18: Phase 0 (Spike B)
Done:
- Spike B (branch `phase-0/spike-b`, cdec79b): `core-windows` built the §8.1 server inside the desktop app.
  - The server binds 127.0.0.1 only, keeps its port and token in `server.json`, and serves the token-checked hook and health endpoints.
  - Hooks get `200 {}` at once and are processed on a worker afterwards.
  - Logs rotate daily (a small hand-written `tracing` subscriber).
  - A debug-only recorder is included for Phase 0 (ADR 0008).
  - Lead review and `pnpm check` passed, and the fresh review is done.
- ADRs, all approved by the user on 2026-10-18 except 0008, which the user approved on 2026-10-16:
  - 0005: no SessionStart HTTP hook (V-1).
  - 0006: handler schema and a 1 s timeout (V-1, V-2, V-6, V-11).
  - 0007: StopFailure is the source of `agent.failed` (V-4).
  - 0008: rules for the Phase 0 raw recorder.
  - SPEC.md §6, §8.2, §8.3 and §8.4 were updated to match.
- Incident (ADR 0008): for about 5 minutes, a test wrote hook config into this repo's `.claude\settings.local.json`. The file was deleted, the token rotated, and every test recording deleted with the user's approval on 2026-10-18. The real `%USERPROFILE%\.claude\settings.json` was never touched.
- More ADRs, approved by the user on 2026-10-18: 0009 (V-3, V-5), 0010 (state-model fixes from the recordings), 0011 (16 MB body limit, never an error reply). SPEC.md §8.1, §8.2, §8.3 and §8.4 were updated to match.
- User manual tests on 2026-10-17 and 2026-10-18 passed: a real interactive session, Knock stopped mid-session, the window closed with X, no firewall prompt, and two permission prompts in default mode.
- Follow-up brief sent to `core-windows` for fresh-review findings 3-5 and the recorder rules: token check before routing, `server.json` validation and a durable write, event timestamps taken in queue order, recorder only under `%LOCALAPPDATA%`.
- Second fresh review (21ec9eb, 704dcdc):
  - Finding 1, an over-limit upload was reset: fixed. The server now reads and discards the rest of the body before replying, and a test covers it.
  - Finding 2: ADR 0011's wording was narrowed to the hook endpoint.
- Spike B is complete.
Next:
- Spike C: request → process → window → focus (V-7, V-8, V-9).
Dependencies added: serde_json 1.0.154 (user-approved), axum 0.8.9, tokio 1.53.3, tracing 0.1.44 (§13.2). New transitive crates: axum-core, matchit, httpdate, tokio-macros.
Clarifications (lead):
- An over-limit body currently returns `413`; this is pending the user's decision.
- `fill_random` is a free function in `platform/`, not a trait method. That's accepted for Stage A.
- Logging uses a hand-written subscriber, because `tracing-subscriber` and `tracing-appender` aren't on the §13.2 list.
- Gate G0 items carried forward:
  - Remove the Phase 0 recorder and all raw recordings (ADR 0008).
- Must be settled before Phase 2:
  - Handle the case where the fixed port can't bind: Hyper-V, WSL2 and Docker reserve blocks of ports in 49152-65535, and those blocks can change at reboot. This needs the Repair flow and a visible error (fresh-review finding 7).
- `sessionCount` and `lastEventAt` are spike-only and get redone in Phase 2.
Open questions for the user:
- none (body limit decided: ADR 0011)

## 2026-10-17: Phase 0 (Spike A)
Done:
- Spike A (branch `phase-0/spike-a`, d81fc40):
  - `core-windows` built the Tauri shell (`knock-desktop`): the §9.1 strip window, placement on the primary work area, and Win32 click-through driven by a 30 Hz cursor poll.
  - `ui` built the test page with one target.
  - Lead review passed, the fresh-session review is done, and the user's manual checks 1-5 passed.
- Fresh-review finding 1 (tao can rewrite the strip's styles): fixed by the lead with a small integration fix. The styles are now re-asserted every poll tick (ADR 0001).
- `cargo deny check` was run locally for the first time (cargo-deny 0.20.2): advisories, bans, licenses and sources are all OK. It only warned about duplicate crate versions and unused license allow-list entries.
- ADRs, all approved by the user on 2026-10-17: 0001 V-10 strip behavior, 0002 V-13 auto-hide placement, 0003 hit-region shape for §8.5, 0004 allow MPL-2.0. SPEC.md §8.5 and §9.2 were updated to match ADRs 0003 and 0002.
Next:
- Spike B: hook → server round trip (V-1, V-2, V-3, V-6, V-11).
Dependencies added: tauri 2.12.4, tauri-build 2.7.3, windows 0.62.2 (named in §13.2). serde 1.0.229 (approved by the user 2026-10-16; serde_json is approved too but not used yet). Dev tools: Vite 8.3.4, @tauri-apps/cli 2.12.3.
Clarifications (lead):
- Deferred from the Spike A review, to Phase 2 (§9.2) and Phase 4 (FR-15), not lost:
  - repositioning on display, DPI and work-area changes, with the 5 s polling fallback
  - auto-hide placement, per ADR 0002
  - the chosen monitor instead of always the primary one
- Before Phase 2:
  - set a real CSP in `tauri.conf.json`; it is `null` in the spike (§11)
  - replace `eprintln!` with tracing logs (§11.5)
  - final identifier and icon
- Memory was 154 MB in a dev build, against the 150 MB budget in §6. Measure a release build in Phase 3.
Open questions for the user:
- none

## 2026-10-16: Phase 0 (session 2)
Done:
- Phase 0 task 1, repo scaffold. `core-windows` set up the Cargo workspace (`knock-core`, `knock-cli`), pinned Rust to 1.99.0, and added `deny.toml` and the CI skeleton (`ci.yml`). `ui` set up the pnpm workspace (`@knock/ui`), TypeScript (strict), Biome, Vitest and the root `pnpm check`. The lead reviewed the diff and `pnpm check` passed.
- Lead added `LICENSE` (MIT), with the user's approval.
Next:
- Spike A: strip window with a test rectangle (§9.1-9.3, V-10). CW does the Tauri shell; UI does the test sprite.
- Spike B: hook → server round trip (V-1, V-2, V-3, V-6, V-11). Spike C: process → window → focus (V-7, V-8, V-9).
Dependencies added: dev tools only (TypeScript 7.0.2, Biome 2.5.15, Vitest 5.0.4). No runtime dependencies.
Clarifications (lead):
- CI installs cargo-deny with `cargo install --locked`. The cargo-deny action is a container action and can't run on Windows runners.
- "Dependencies are pinned" (§11.10) is met by the committed `Cargo.lock` and `pnpm-lock.yaml`, plus exact versions in `package.json`. Cargo.toml version requirements don't need `=`.
- pnpm's minimum-release-age check stays on. Don't add `minimumReleaseAgeExclude`; pin an older version instead.
- `cargo deny check` hasn't run locally yet. It first runs in CI.
Open questions for the user:
- none

## 2026-10-16: Phase 0 (not started)
Done:
- Wrote CLAUDE.md, the `core-windows` and `ui` agent definitions (both Opus), this log and the ADR template.
Next:
- Phase 0 task 1 (branch `phase-0/scaffold` created): brief `core-windows` on the Rust workspace + CI skeleton, and `ui` on the pnpm/TS/Vite tooling and root scripts, in parallel. Then Spikes A-C.
Clarifications (lead):
- Vite is the dev-only bundler for the UI pages (dev tool, not a runtime dependency).
Dependencies added: none
Clarifications (user decisions):
- Files not listed in §7.1: Rust files go to `core-windows`, UI and JS tooling files go to `ui`, README.md goes to the lead.
- Phase 0 raw recordings may exist unsanitized on the user's machine temporarily, outside the repo. They are sanitized before anything goes into `fixtures/`.
- Git: the lead commits and never pushes. Branches are created as needed.
Open questions for the user:
- none
