# Roadmap

The selected finite mathematics implementation is complete for the 1.0.0-rc.1 candidate. The owner has authorized prerelease distribution after Codex source review and technical qualification. Independent human review for stable `1.0.0` is pending.

## Current release work

Run exact-candidate technical qualification and verify the prerelease on crates.io. For stable admission, complete the cold-start usability review, independent mathematical and implementation review, ownership and notice review, and obtain separate owner authorization. A stable version change requires its own qualification. See the [release checklist](RELEASE_CHECKLIST.md).

## 1.x scope freeze and future research

Keep the selected 1.x mathematical scope frozen: usability, legitimate review findings, maintenance, and separately authorized stable-release preparation only. A correctness repair requires explicit review and fresh candidate evidence. The owner intends to specify the larger research extraction as a separate 2.0 development project after the RH research is finalized; that repository is not yet asserted to exist. Do not treat the future extraction as committed 1.x functionality.

Any future additional operation needs a separately specified mathematical domain, error and resource contract, source correspondence or independent justification, exact references and adversarial controls. Prioritize actual consumer needs, not a larger API for its own sake.

The [explicit exclusions](DEFERRED_OPERATIONS.md) are not promised features. No arbitrary-precision, floating/complex backend, automatic solver, source-specific analytic module or adaptive tree extension is scheduled by this document.

## History

The original milestone roadmap and all dated evidence remain available in [development history](HISTORY.md). They are not current execution receipts.
