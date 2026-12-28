---
title: Ingest Architecture
audience: maintainer
type: concept
status: canonical
owner: atlas-docs
last_reviewed: 2026-07-22
---

# Ingest Architecture

Ingest is a deterministic compiler from governed biological sources to Atlas
dataset artifacts. The engine keeps source decoding, canonical biological
meaning, artifact construction, and publication separate. This prevents
transport or serving concerns from changing how a feature is interpreted.

```mermaid
flowchart LR
    Inputs["GFF3 + FASTA + FAI"] --> Decode["decode and validate sources"]
    Decode --> Canonical["canonical feature model"]
    Canonical --> Policy["normalization and anomaly policy"]
    Policy --> SQLite["query SQLite"]
    Policy --> Evidence["QC, anomaly, and source facts"]
    Policy --> Index["release gene index"]
    SQLite --> Manifest["artifact manifest and checksums"]
    Evidence --> Manifest
    Index --> Manifest
```

## Ownership boundaries

| Boundary | Owns | Rejects |
| --- | --- | --- |
| source decoder | compressed input handling, GFF3 parsing, FAI and reference facts | unreadable or structurally invalid source sets |
| annotation model | genes, transcripts, exons, identifiers, coordinates, and normalization traces | semantic conflicts selected by policy |
| ingest policy | strictness, identifier policy, anomaly thresholds, sharding choice | inputs outside the accepted policy envelope |
| artifact writer | SQLite, source copies, canonical evidence, reports, indexes, manifests | write or internal consistency failures |
| dataset publication | verified candidate transfer into the serving store | mutable or integrity-ambiguous release state |

The ingest crate ends at the candidate build root. It does not update a serving
catalog, choose a runtime backend, or refresh a server cache.

## Canonical meaning precedes storage

The decoder produces a canonical feature model before SQLite is written. Its
summary and hashes are emitted as evidence, alongside source facts and sequence
normalization traces. This makes two important comparisons possible:

- query-semantic equality compares the fields in the declared canonical
  query-semantic payload; it does not establish every query response;
- lineage-sensitive equality includes source and normalization decisions that
  may differ even when query results are equivalent.

Storage is therefore an encoding of accepted domain state. SQLite layout must
not become the only definition of biological meaning.

## Output contract

A normal ingest copies the accepted source set and emits derived artifacts
under the dataset identity. The result identifies:

- the artifact manifest and checksums;
- the query SQLite database;
- QC and anomaly reports;
- canonical model and source-fact evidence;
- the release gene index;
- an optional shard catalog and shard databases;
- optional normalized debug output outside production mode.

`region_grid` sharding is reserved and currently rejected. Contig sharding is
the implemented partitioning path. Consumers must follow the emitted shard
catalog instead of deriving shard filenames or coverage rules themselves.

## Report-only is an evidence path

Report-only ingest writes canonical evidence and quality reports without
creating the normal SQLite and manifest publication payload. It is useful for
measuring source defects. It is not a build that can pass normal dataset
publication gates.

```mermaid
flowchart TD
    Policy{report only?}
    Policy -- yes --> Reports["canonical evidence + QC reports"]
    Reports --> Review["source assessment"]
    Policy -- no --> Payload["SQLite + indexes + evidence + manifest"]
    Payload --> Verify["dataset verify --deep"]
    Verify --> Publish["explicit dataset publication"]
```

## A database commit is not a dataset commit

The SQLite writer uses a transaction for the rows and indexes it owns. That
transaction protects database consistency; it cannot make the complete build
root atomic. Reports, source facts, canonical evidence, shard databases, and
the manifest are separate files produced around that database.

Treat completion as a chain of increasingly stronger claims:

```mermaid
flowchart LR
    Rows["SQLite transaction committed"] --> Files["declared artifacts written"]
    Files --> Closure["manifest closes over hashes and paths"]
    Closure --> Deep["deep verification succeeds"]
    Deep --> Candidate["candidate is admissible"]
    Candidate --> Store["store publication succeeds"]
    Store --> Catalog["catalog makes identity discoverable"]
```

No earlier state implies a later one. In particular, a valid SQLite file does
not prove that evidence is complete, and a deeply verified candidate is not
yet a published dataset. Automation should retain the command outcome and
verification result together rather than inferring success from selected
files.

## Failure and replay rules

An output root may contain partial files after a failed process. Its mere
existence is not evidence of a completed build. Accept a candidate only when
the command succeeds and deep verification passes for the exact identity.

Resume may continue a compatible interrupted job. A changed source hash,
dataset identity, or policy requires a distinct build decision. Normalized
replay, when enabled, checks the decoded normalized record stream against the
ordered gene, transcript, and exon records prepared from the current extraction.
It rejects missing, extra, malformed, reordered, or materially different
records, including equal-count mismatches. Both explicit normalized debug
output and replay (which emits that output) are disabled in production mode.
Report-only ingest cannot verify normalized replay: the CLI rejects
`--normalized-replay` together with `--report-only` or
`--strictness report-only`, and the ingest API rejects simultaneous
`report_only` and `normalized_replay_mode` options before writing artifacts.
Run replay independently of report-only diagnostics.

For fixed sources, policy, and toolchain, these checks support different claims:

| Check | Supported claim | Not established |
| --- | --- | --- |
| `ingest-replay` count diagnostic | decoded record counts | record content equality |
| opt-in normalized replay during ingest | round-trip equality of the normalized record envelope and payload | an independent source decode or rebuild |
| canonical query-semantic hash | equality of the declared query-semantic payload | equality of every query response |
| canonical lineage-sensitive hash and source hashes | equality of the recorded canonical lineage and source bytes | biological correctness or every possible policy/toolchain input |
| manifest artifact hashes and deep verification | integrity of the declared artifact bytes | independent byte-for-byte reproducibility |

The record comparison uses decoded JSON values in the writer's deterministic
order, not the compressed bytes. For example, changing a gene name changes the
normalized record and source lineage, even though the current canonical
query-semantic payload excludes gene names. A semantic hash match alone
therefore cannot establish equality of every normalized field. A different
source or policy can produce a different normalized stream while passing its own
round trip. Compare the
separate source, policy, toolchain, semantic, and lineage identities when
qualifying builds; a count match or a successful round trip alone is not a
cross-build equivalence claim. None of these checks establishes the biological
correctness of upstream annotations.

See [Ingest workflows](../workflows/ingest-workflows.md) for the user journey
and [Artifact and store contracts](../contracts/artifact-and-store-contracts.md)
for the durable layout.
