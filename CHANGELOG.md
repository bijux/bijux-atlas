# Changelog
<a id="top"></a>

All notable changes to **Bijux Atlas** are documented in this file.
This project adheres to [Semantic Versioning](https://semver.org) and the
[Keep a Changelog](https://keepachangelog.com/en/1.0.0/) format.

---

## Unreleased

### [#205](https://github.com/bijux/bijux-atlas/pull/205) — publish Atlas documentation through UI

- Select accepted bijux-ui/v1 as the renderer and regenerate the publication caller from accepted Std.
- Replace the vendored Std renderer and qualify the exact publication artifact without deploying.

### [#204](https://github.com/bijux/bijux-atlas/pull/204) — Rust runtime and compression dependencies

- Update the Tokio and zstd dependency groups and tiny_http, retaining the declared Rust toolchain.
- Preserve advisory exception handling when ripgrep is unavailable, and fail on allowlist read errors.
- Correct SQLite and store-read benchmark fixtures to satisfy their current input contracts.
- Adopt accepted Std `669421c1f0d0ffcc7b76079d3dddc4f60c181934`, including the shared release action update, while preserving the independent documentation source pin.
- Align the repository action inventory with the accepted Ruby and release action pins.


### [#201](https://github.com/bijux/bijux-atlas/pull/201) — consolidate dependency updates and security fixes

- Adopt accepted Std `0721b9104440e8df231d24d854c225fffd0a19ae` for runtime and documentation, including DOMPurify 3.5.1, es-toolkit 1.54.0 and the matching Mermaid assets, integrity metadata and licenses.
- Reconcile the six accepted action pins with the positive toolchain inventory and existing workflow callers, preserving workflow duties, permissions and the Rust 1.89 compiler.
- Patch serde_json, URL and rustix, replace the yanked pin-project-lite lock, and update the Rust dependency groups including Redis, SQLite, jemalloc and walkdir while retaining Rust 1.89.
- Update the repository-owned Python, spelling and Markdown tooling locks and advance the dependency-review and lockfile automation action pins with the matching inventory.
- Verify exact source/package hashes, complete governed projection and docs ownership; retain the pre-existing actionlint diagnostics and the RustSec unmaintained warning for `unsafe-libyaml`.


### Changed

- Pending review: strengthen normalized ingest replay to reject equal-count content
  mismatches and incomplete output while distinguishing count diagnostics from
  content verification; reject report-only ingest combined with normalized replay
  instead of silently skipping verification ([#200](https://github.com/bijux/bijux-atlas/pull/200)).

- Consolidate dependency proposals in [#176](https://github.com/bijux/bijux-atlas/pull/176): qualify TOML 1.2, SHA-2 0.11, HMAC 0.13 and the revision-date plugin patch; repair constant-time utility and bundled SQLite advisories with Rust 1.89; adopt accepted shared workflow action pins and preserve hash and cursor compatibility.

- Qualify Brotli 9.1 and current documentation tooling, and adopt accepted
  shared workflow actions while preserving secure Rust 1.86 cryptography.

- Use secure SHA-2 0.10 and HMAC 0.12 dependencies compatible with Rust 1.86,
  preserve SHA-256 signatures, and patch Rustls, WebPKI and certificate trust roots.
- Keep owned workflow action pins and their security inventory consistent with
  the accepted shared workflow revisions.

- Qualify current Rust, spelling and Markdown lint dependencies, patch the lint
  engine's regex dependency, and adopt accepted shared workflow action pins.
- Check SQLite benchmark fixture growth by gene counts without assuming that
  whole-page database allocation must increase for every larger row set.

- Adopt accepted reader preference recovery, inert native search, truthful clipboard feedback, patched publication dependencies and authenticated workflow actions; retain the frozen documentation spelling dependency graph ([#158](https://github.com/bijux/bijux-atlas/pull/158)).

- Bound manual documentation publication to the canonical 60-minute hosted budget and verify common governance independently from the retained documentation source ([#156](https://github.com/bijux/bijux-atlas/pull/156)).

- Keep repository new-tab warnings compact and accessible, and align catalogue input identities with independent publication admission ([#152](https://github.com/bijux/bijux-atlas/pull/152)).
- Bind documentation render dates to committed source, permit repository-owned workflow badge images, and batch publication custody checks ([#151](https://github.com/bijux/bijux-atlas/pull/151)).
- Adopt trusted manual publication admission and accepted shared documentation policy ([#148](https://github.com/bijux/bijux-atlas/pull/148)).
## v0.2.2 – 2026-06-28

### Changed
- Expanded the Atlas `0.2.2` crates.io surface to the split eleven-crate set:
  `bijux-atlas`, `bijux-atlas-api`, `bijux-atlas-cli`, `bijux-atlas-core`,
  `bijux-atlas-ingest`, `bijux-atlas-model`, `bijux-atlas-ops`,
  `bijux-atlas-query`, `bijux-atlas-runtime`, `bijux-atlas-server`, and
  `bijux-atlas-store`, while `bijux-atlas-dev` stays repository-only.
- Reworked the release-facing README, crate READMEs, and handbook entry pages
  so Atlas now presents an artifact-first product story, direct Cargo binary
  installation, and explicit split-crate ownership instead of a monolithic
  runtime narrative.
- Raised the Atlas telemetry stack to `opentelemetry` `0.32`,
  `opentelemetry-otlp` `0.32`, `opentelemetry_sdk` `0.32.1`, and
  `tracing-opentelemetry` `0.33` so release builds ship on the current
  observability baseline.
- Refreshed repository docs-tooling inputs, including `cspell`,
  `mkdocs-git-revision-date-localized-plugin`, `js-yaml`, `linkify-it`, and
  `markdown-it`, so docs builds stay on patched dependencies.
- Updated the pinned GitHub Actions inventory and release workflow references,
  including `actions/checkout` `v7.0.0`,
  `actions/dependency-review-action` `v4.9.0`, and
  `softprops/action-gh-release` `v3.0.1`.

### Fixed

- Resolve patched HTTP/2 and TLS dependencies for the repository dependency audit ([#148](https://github.com/bijux/bijux-atlas/pull/148)).
- Realigned the checked-in toolchain inventory with the workflow pins actually
  executed by CI so release, policy, and supply-chain checks validate the same
  action set that GitHub runs.
- Removed stale release documentation that still described `bijux-atlas-ops`
  as repository-only, counted only ten publishable crates, or pointed readers
  at the retired `bijux.github.io` docs hostname.
- Removed installation and ownership drift that still implied wrapper-first
  install flows or runtime-owned surfaces where a direct crate owner now
  exists.

## v0.2.1 – 2026-04-22

### Changed
- Expanded shared governance adoption from `bijux-std`, including reusable CI wrappers,
  release workflow contracts, standards checks, and protected-change policy enforcement.
- Migrated repository tooling consumption to `.bijux/shared` with checksum-backed sync
  contracts, so standards and docs tooling stay aligned with upstream refreshes.
- Normalized docs surfaces and generated badge contracts across repository and package
  pages, including release-channel badge rows and package rust-docs badges.
- Refined maintainers and repository handbook structure around explicit workflow ownership,
  release evidence paths, and decision authority boundaries.

### Fixed
- Resolved CI policy drift in minimal and docs-focused lanes (cache/temp roots, jq/awk
  checks, action pin alignment, domain-driven suite coverage, and timeout stability).
- Corrected docs validation and navigation checks to match the Atlas taxonomy and current
  docs shell inheritance model.
- Repaired release and governance verification flows to match active artifacts, workflow
  inventories, and control-plane report contracts.
- Cleared dependency and docs-tooling advisory paths with patched lockfile and transitive
  dependency updates.

## v0.2.0

### Added
- Added the public runtime release line around the shipped binaries `bijux-atlas`, `bijux-atlas-server`, and `bijux-atlas-openapi`, plus the workspace maintainer control plane `bijux-atlas-dev`.
- Added a numbered documentation spine and GitHub Pages structure that map directly to the live runtime, operations, contracts, development, and reference surfaces.
- Added release evidence generation, signing, packet assembly, and verification flows that bundle docs, SBOMs, ops reports, and publish artifacts under `ops/release/`.
- Added crates.io release support for `bijux-atlas` with crate-owned runtime contracts, packaged security policy inputs, and publish-time validation that succeeds from the crate tarball instead of only from the workspace checkout.
- Added public GitHub release workflows and a thin `makes/` helper surface so automation can stay declarative while the real orchestration lives in Rust.

### Changed
- Changed the repository layout to use durable ownership boundaries across `crates/`, `docs/`, `ops/`, `configs/`, `.github/`, and root metadata so the code, contracts, and operating guidance describe the same system.
- Changed runtime and release version identity to derive from real `v*` git tags, keeping checkout builds honest about the latest published release line until a newer tag exists.
- Changed authoritative repository inputs to live under `configs/sources/...`, with generated material kept separate from source authority data and checked through the maintainer control plane.
- Changed the Atlas README, crate READMEs, docs navigation, contributor guidance, security policy, and workflow templates to match the current product and maintainer surfaces instead of older split-layout assumptions.
- Changed release specification filenames from version-shaped names to stable names under `ops/release/` so automation refers to durable contracts rather than release-era placeholders.

### Removed
- Removed split legacy crate trees, duplicate root-level runtime wrappers, stale compatibility facades, and placeholder module paths that no longer matched the merged `bijux-atlas` runtime ownership model.
- Removed obsolete docs, generated registry authority drift, stale config aliases, and retired ops markdown surfaces that were creating duplicate or misleading sources of truth.
- Removed release and governance assumptions that depended on manual interpretation instead of validated repository contracts and signed evidence outputs.

### Fixed
- Fixed the ingest SQLite golden hash checks so cross-machine determinism no longer depends on volatile build metadata.
- Fixed crates.io packaging by embedding runtime contract assets inside the published crate instead of reading files from workspace-only paths.
- Fixed release validation to read dependency, governance, compatibility, and docs policy from canonical sources, including publishable-crate filtering for dependency policy checks.
- Fixed security workflow pin validation so GitHub Actions pinned by SHA remain valid even when inline version comments are present.
- Fixed release evidence signing and verification so the normalized bundle includes the same ops evidence and report artifacts declared in the manifest, and `release verify --evidence` accepts the evidence directory contract directly.
- Fixed docs redirects, deprecation validation, compatibility rule coverage, and stale operations/security references so repository guidance stays aligned with validated live surfaces.

### Breaking Changes
- Renamed `ops/release/crates-v0.1.toml`, `ops/release/images-v0.1.toml`, and `ops/release/ops-v0.1.toml` to `crates-release.toml`, `images-release.toml`, and `ops-release.toml`.
- Renamed the public runtime binaries to the `bijux-atlas*` family and moved the stable umbrella namespaces to `bijux atlas ...` and `bijux dev atlas ...`.

## v0.1.1

### Added
- Added installable binary entrypoints for runtime-facing crates that were previously library-only.
- Added root directory and ops subdirectory rationale documentation in `artifacts/why.md`.

### Fixed
- Fixed workspace version and internal crate pin drift by aligning the workspace to `0.1.1`.
- Fixed repo integration contract expectations for workspace package metadata version consistency.
- Fixed slow tutorial workflow summary test classification by tagging it with the `slow_` convention.
- Fixed CI workflow policy allowlist coverage for normalized temp/cache root setup steps.
- Fixed `ci-pr` supply-chain lane by routing through `bijux-atlas-dev` security commands instead of brittle tool installs.
- Fixed security supply-chain governance bootstrap by ensuring required governance evidence files are present before validation.
- Fixed system simulation and final readiness workflows by creating artifact directories before output redirection.
- Fixed dependency-review workflow behavior to avoid blocking repository validation on external platform-side issues.

## v0.1.0

### Added
- Established a Rust workspace with runtime crates and a dedicated control-plane crate.
- Delivered runtime crates for core, model, policies, store, query, ingest, api, client, cli, and server.
- Standardized command surfaces so make/workflows route through `bijux-atlas-dev`.
- Built contract-driven governance across `ops/`, `configs/`, `docs/`, `make/`, and root surfaces.
- Added docs inventory, link validation, nav integrity checks, and generated docs registries.
- Introduced real-data tutorial run contracts, dataset metadata, and evidence-oriented docs pages.
- Added release and compatibility reporting surfaces with machine-readable JSON outputs.
- Added GitHub Actions lanes for release candidate, docs deploy, ops validate/publish, and crates publish.
- Added container, helm, and ops packaging workflows aligned with deterministic artifact generation.
- Set Apache-2.0 licensing and release metadata baseline for `v0.1.0`.

[Back to top](#top)
