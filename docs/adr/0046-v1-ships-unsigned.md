# 0046: v1.0 ships with an unsigned installer

- **Status:** Approved by user on 2026-12-03
- **Date:** 2026-12-03
- **Spec sections:** §2 (out of scope), §3 (Installer signing), §13.5, §14 (Gate G3)
- **VERIFY item:** none

## Context

§3 has always said the installer is "Unsigned for now", and §2 puts code signing out of scope as deferred. That was comfortable while Knock went only to people the user invited and could reassure in person: the v0.3 beta and v0.9 both shipped unsigned, and no tester reported being blocked by it.

v1.0 changes the audience. Anyone can find the repository, and nobody vouches for the download. The lead raised this before the release:

- Windows SmartScreen shows "Windows protected your PC" for an unsigned installer. A stranger has to click **More info → Run anyway**, which is exactly what people are taught not to do.
- **Smart App Control**, when on, refuses to run unsigned applications at all. There is no "run anyway". Those users cannot install Knock.
- A code-signing certificate costs money every year and, for a new publisher, SmartScreen reputation takes time and downloads to build even after signing.

## Decision

The user chose on 2026-12-03: **v1.0 ships unsigned.** The "for now" in §3 becomes a plain statement of what Knock does, not a promise to change it.

- The README already warns about this under **Install**, tells the reader what Windows will show, says plainly that we do not suggest turning Smart App Control off to run Knock, and offers building from source as the alternative. That wording stands and is the project's answer to anyone who asks.
- Every release's notes repeat the same two points (unsigned; Smart App Control blocks it), as v0.3 and v0.9 did.

## Consequences

- SPEC.md §3 says "Unsigned, v1.0 included (ADR 0046)". §2 keeps code signing out of scope.
- Knock is unavailable to anyone running Smart App Control, and harder to install for everyone else. Accepted: Knock is a free, open-source tool with no revenue, and building from source is documented.
- If signing is ever wanted, it needs a new ADR and changes to `release.yml`; nothing in the current workflow assumes an unsigned build beyond not signing one.

## Evidence

v0.3.0-beta.1 (2026-11-08) and v0.9.0 (2026-12-03) both shipped unsigned. No tester reported being unable to install because of signing; the README's warning has carried that load since the beta.
