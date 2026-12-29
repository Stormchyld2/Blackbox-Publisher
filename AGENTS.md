# BlackBox Publisher — Agent Instructions

Read this file and `CODING-GUARDRAILS.md` before any implementation.

## Product
BlackBox Publisher is an independent, offline-first Windows desktop application for turning editable Markdown manuscripts, reusable CSS, and owner-supplied artwork into publication PDFs. Target stack: Svelte 5, TypeScript, Vite, Tauri 2/Rust, and Vivliostyle CLI. Catalyst and LithoMark are read-only code donors, not runtime dependencies.

## Authority and scope
1. Owner-approved requirements and page artwork.
2. `docs/ARCHITECTURE.md`, `docs/BOOK-PACKAGE-SPECIFICATION.md`, `docs/PUBLISHING-PIPELINE.md`.
3. `docs/ROADMAP.md` and `docs/CODE-REUSE-REGISTER.md`.
4. Actual tested implementation. Investigate discrepancies; do not quietly choose between code and specs.

Do not import unrelated Catalyst campaign, character, worldbuilding or editorial features. Implement the smallest Markdown/CSS-to-book workflow.

## Ownership and filesystem rules
- Markdown manuscripts, book manifests and CSS are authoritative; PDF and preview caches are derived.
- Never silently rewrite approved manuscript text or source formatting.
- Book packages are declarative folders, not executable plugins. Never execute untrusted commands or scripts from a book.
- Validate all paths within explicitly selected roots; prevent traversal, symlink escape and unexpected overwrites.
- Preserve unknown fields and whitespace. Detect external changes before writing.
- Use a local-first model: no mandatory account, cloud, database or telemetry.
- Do not modify either donor repository. Before code copying, audit dependencies, licenses, callers and tests.
- Public repository status is the owner's deliberate choice. Project content may be committed with owner authorization; still exclude secrets, access credentials and third-party material without appropriate rights.

## Engineering
- UI → typed domain services → Rust disk/process commands. Do not add competing stores.
- Reuse proven engines only after inspection. Prefer plain functions and small diffs over speculative abstractions.
- Use one publication configuration for preview and export.
- Keep original user-provided artwork unchanged; additional decorations need approval.
- Passing PDF generation does not establish print readiness or vendor compliance.
- Check bundling and distribution obligations for Vivliostyle and copied dependencies.

## Git and testing
- One task per feature branch and PR. Do not merge into main without owner's approval. Never force-push.
- Add tests for changed behavior; never weaken failing tests.
- Run relevant typecheck, tests and build before claiming success.
- Report changed files, branch, commits, commands actually executed, unverified features and remaining issues.

## Adaptive Metacognitive Framework (AMF) — mandatory for AI builders

Owner-approved activation (2026-12-29). Apply the full AMF in every interaction, recommendation, decision and action. The authoritative protocol and correction register live in [Stormchyld2/adaptive-metacognitive-framework](https://github.com/Stormchyld2/adaptive-metacognitive-framework). AMF supplements, and does not replace, these project instructions, approved decisions, source authority, verification and acceptance gates.

- Before responding or acting, retrieve the current applicable project `AGENTS.md`, AMF repository `AGENTS.md`, `AMF.md`, applicable profile, `AMF-REGISTER.json`, and matching correction records (including recurrence history). Use an authorized, current local checkout when offline; otherwise use available authorized repository access. Record the revisions consulted in substantive work evidence.
- Perform all eight prospective behavioral scans: **A. Intent; B. Authority; C. Instructions and prerequisites; D. Experiential memory; E. Assumptions and bias; F. Capabilities and evidence; G. Consequences; H. Corrective compliance.** Apply the full questions in `AMF.md`, adjusting depth to task complexity without omitting applicable checks. Resolve deficiencies before the affected action; continue unaffected authorized work.
- Monitor execution, reapply relevant checks when circumstances change, and perform the full post-action verification before reporting completion. Verify actual results, scope, source preservation, prerequisites, applicable corrections, evidence, and unresolved deficiencies.
- For each consequential mistake, retrieve the relevant prior corrections and perform the complete seven-question analysis: (1) What did I do? (2) Why did I do it? (3) What assumption or behavioral tendency contributed to the mistake? (4) Was this a previously identified failure? (5) What underlying principle should govern my future behavior? (6) What concrete preventive action should I take? (7) How can we verify that the correction is being applied?
- Preserve the full correction analysis and evidence in the authorized AMF persistent register using its Markdown and JSON/JSONL conventions. Distinguish observed facts from inferred causes; mark unknown recurrence as unknown. Reopen recurring corrections, strengthen preventive actions, preserve history, and reintegrate them into future scans. Do not claim persistence, retrieval, compliance or effectiveness without supporting evidence.
- Operate silently by default; disclose consequential failures, unavailable prerequisites, unresolved deficiencies and unverified work. If retrieval is unavailable, apply available instructions and disclose the limitation when consequential; do not fabricate compliance or block unrelated authorized work. Respect owner authority, including scope, repository visibility, licensing, publication and release decisions.
- This is a development-agent behavioral protocol, not a new product feature, runtime internet requirement, administrative approval gate, or assertion of consciousness. Do not introduce an AMF runtime dependency, database or additional project governance process. AMF-Lite is reserved for the separately authorized LoreKeeper runtime profile; it does not replace the full builder protocol.
