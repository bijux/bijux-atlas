// SPDX-License-Identifier: Apache-2.0

use super::super::IngestError;
use super::extract::{ExonRecord, GeneRecord, TranscriptRecord};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::Path;

pub const NORMALIZED_SCHEMA_VERSION: u64 = 1;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct NormalizedRecord {
    schema_version: u64,
    kind: String,
    record_id: String,
    seqid: String,
    start: u64,
    end: u64,
    payload: serde_json::Value,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct ReplayCounts {
    pub genes: u64,
    pub transcripts: u64,
    pub exons: u64,
}

pub fn write_normalized_jsonl_zst(
    out_path: &Path,
    genes: &[GeneRecord],
    transcripts: &[TranscriptRecord],
    exons: &[ExonRecord],
    verify_replay: bool,
) -> Result<(), IngestError> {
    let mut items = Vec::<NormalizedRecord>::new();
    for g in genes {
        items.push(NormalizedRecord {
            schema_version: NORMALIZED_SCHEMA_VERSION,
            kind: "gene".to_string(),
            record_id: format!("gene:{}", g.gene_id),
            seqid: g.seqid.clone(),
            start: g.start,
            end: g.end,
            payload: serde_json::to_value(g).map_err(|e| IngestError(e.to_string()))?,
        });
    }
    for t in transcripts {
        items.push(NormalizedRecord {
            schema_version: NORMALIZED_SCHEMA_VERSION,
            kind: "transcript".to_string(),
            record_id: format!("transcript:{}", t.transcript_id),
            seqid: t.seqid.clone(),
            start: t.start,
            end: t.end,
            payload: serde_json::to_value(t).map_err(|e| IngestError(e.to_string()))?,
        });
    }
    for e in exons {
        items.push(NormalizedRecord {
            schema_version: NORMALIZED_SCHEMA_VERSION,
            kind: "exon".to_string(),
            record_id: format!(
                "exon:{}:{}:{}:{}",
                e.transcript_id, e.exon_id, e.start, e.end
            ),
            seqid: e.seqid.clone(),
            start: e.start,
            end: e.end,
            payload: serde_json::to_value(e).map_err(|e| IngestError(e.to_string()))?,
        });
    }
    items.sort_by(|a, b| {
        a.kind
            .cmp(&b.kind)
            .then(a.seqid.cmp(&b.seqid))
            .then(a.start.cmp(&b.start))
            .then(a.end.cmp(&b.end))
            .then(a.record_id.cmp(&b.record_id))
    });

    write_normalized_records(out_path, &items)?;
    if verify_replay {
        verify_normalized_replay(out_path, &items)?;
    }
    Ok(())
}

fn write_normalized_records(
    out_path: &Path,
    items: &[NormalizedRecord],
) -> Result<(), IngestError> {
    if let Some(parent) = out_path.parent() {
        fs::create_dir_all(parent).map_err(|e| IngestError(e.to_string()))?;
    }
    let file = fs::File::create(out_path).map_err(|e| IngestError(e.to_string()))?;
    let mut encoder =
        zstd::stream::write::Encoder::new(file, 3).map_err(|e| IngestError(e.to_string()))?;
    for item in items {
        let mut line =
            crate::core::stable_json_bytes(item).map_err(|e| IngestError(e.to_string()))?;
        line.push(b'\n');
        encoder
            .write_all(&line)
            .map_err(|e| IngestError(e.to_string()))?;
    }
    let _ = encoder.finish().map_err(|e| IngestError(e.to_string()))?;
    Ok(())
}

// Verify the decoded record stream against the exact ordered records prepared
// from the extracted rows. This is a content round trip, not an independent
// source decode, a query-equivalence check, or compressed-byte equality.
fn verify_normalized_replay(path: &Path, expected: &[NormalizedRecord]) -> Result<(), IngestError> {
    let file = fs::File::open(path).map_err(|e| IngestError(e.to_string()))?;
    let decoder = zstd::stream::read::Decoder::new(file).map_err(|e| IngestError(e.to_string()))?;
    let reader = BufReader::new(decoder);
    let mut index = 0;
    for (line_index, line) in reader.lines().enumerate() {
        let line = line.map_err(|e| IngestError(format!("normalized replay read failed: {e}")))?;
        if line.trim().is_empty() {
            continue;
        }
        let actual: NormalizedRecord = serde_json::from_str(&line).map_err(|e| {
            IngestError(format!(
                "normalized replay malformed record at line {}: {e}",
                line_index + 1
            ))
        })?;
        let next = expected.get(index).ok_or_else(|| {
            IngestError(format!(
                "normalized replay mismatch: unexpected extra record at position {}",
                index + 1
            ))
        })?;
        if &actual != next {
            let field = if actual.schema_version != next.schema_version {
                "schema_version"
            } else if actual.kind != next.kind {
                "kind"
            } else if actual.record_id != next.record_id {
                "record_id"
            } else if actual.seqid != next.seqid {
                "seqid"
            } else if actual.start != next.start || actual.end != next.end {
                "coordinates"
            } else {
                "payload"
            };
            return Err(IngestError(format!(
                "normalized replay mismatch: record {} differs in {field}",
                index + 1
            )));
        }
        index += 1;
    }
    if index != expected.len() {
        return Err(IngestError(format!(
            "normalized replay mismatch: missing records (expected {}, read {index})",
            expected.len()
        )));
    }
    Ok(())
}

/// Count decoded normalized records only; this does not verify content equality.
pub fn replay_counts_from_normalized(path: &Path) -> Result<ReplayCounts, IngestError> {
    let file = fs::File::open(path).map_err(|e| IngestError(e.to_string()))?;
    let decoder = zstd::stream::read::Decoder::new(file).map_err(|e| IngestError(e.to_string()))?;
    let reader = BufReader::new(decoder);
    let mut counts = ReplayCounts::default();
    for line in reader.lines() {
        let line = line.map_err(|e| IngestError(e.to_string()))?;
        if line.trim().is_empty() {
            continue;
        }
        let rec: NormalizedRecord =
            serde_json::from_str(&line).map_err(|e| IngestError(e.to_string()))?;
        if rec.schema_version != NORMALIZED_SCHEMA_VERSION {
            return Err(IngestError(format!(
                "normalized schema version mismatch: expected {}, got {}",
                NORMALIZED_SCHEMA_VERSION, rec.schema_version
            )));
        }
        match rec.kind.as_str() {
            "gene" => counts.genes += 1,
            "transcript" => counts.transcripts += 1,
            "exon" => counts.exons += 1,
            other => return Err(IngestError(format!("unknown normalized kind: {other}"))),
        }
    }
    Ok(counts)
}

pub fn diff_normalized_record_ids(
    base_path: &Path,
    target_path: &Path,
) -> Result<(Vec<String>, Vec<String>), IngestError> {
    let base = read_record_ids(base_path)?;
    let target = read_record_ids(target_path)?;
    let removed = base.difference(&target).cloned().collect::<Vec<_>>();
    let added = target.difference(&base).cloned().collect::<Vec<_>>();
    Ok((removed, added))
}

fn read_record_ids(path: &Path) -> Result<BTreeSet<String>, IngestError> {
    let file = fs::File::open(path).map_err(|e| IngestError(e.to_string()))?;
    let decoder = zstd::stream::read::Decoder::new(file).map_err(|e| IngestError(e.to_string()))?;
    let reader = BufReader::new(decoder);
    let mut out = BTreeSet::new();
    for line in reader.lines() {
        let line = line.map_err(|e| IngestError(e.to_string()))?;
        if line.trim().is_empty() {
            continue;
        }
        let rec: NormalizedRecord =
            serde_json::from_str(&line).map_err(|e| IngestError(e.to_string()))?;
        out.insert(rec.record_id);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    fn record(kind: &str, record_id: &str, start: u64) -> NormalizedRecord {
        NormalizedRecord {
            schema_version: NORMALIZED_SCHEMA_VERSION,
            kind: kind.to_string(),
            record_id: record_id.to_string(),
            seqid: "chr1".to_string(),
            start,
            end: 20,
            payload: serde_json::json!({"name": "original", "start": start}),
        }
    }

    #[test]
    fn replay_accepts_the_complete_expected_record_stream() {
        let root = tempdir().expect("tempdir");
        let path = root.path().join("normalized.jsonl.zst");
        let expected = [
            record("gene", "gene:g1", 1),
            record("transcript", "transcript:t1", 2),
        ];
        write_normalized_records(&path, &expected).expect("write records");
        verify_normalized_replay(&path, &expected).expect("verify records");
    }

    #[test]
    fn replay_rejects_equal_count_content_mismatches() {
        let root = tempdir().expect("tempdir");
        let path = root.path().join("normalized.jsonl.zst");
        let expected = [record("gene", "gene:g1", 1)];
        let mut changed = expected[0].clone();

        changed.start = 2;
        write_normalized_records(&path, &[changed.clone()]).expect("write coordinates");
        let err = verify_normalized_replay(&path, &expected).expect_err("changed coordinates");
        assert!(err.to_string().contains("coordinates"));

        changed = expected[0].clone();
        changed.record_id = "gene:g2".to_string();
        write_normalized_records(&path, &[changed.clone()]).expect("write identifier");
        let err = verify_normalized_replay(&path, &expected).expect_err("changed identifier");
        assert!(err.to_string().contains("record_id"));

        changed = expected[0].clone();
        changed.payload["name"] = serde_json::json!("changed");
        write_normalized_records(&path, &[changed]).expect("write payload");
        let counts = replay_counts_from_normalized(&path).expect("count-only diagnostic");
        assert_eq!(counts.genes, 1);
        let err = verify_normalized_replay(&path, &expected).expect_err("changed payload");
        assert!(err.to_string().contains("payload"));
    }

    #[test]
    fn replay_rejects_missing_extra_and_reordered_records() {
        let root = tempdir().expect("tempdir");
        let path = root.path().join("normalized.jsonl.zst");
        let expected = [record("gene", "gene:g1", 1), record("gene", "gene:g2", 2)];
        write_normalized_records(&path, &expected[..1]).expect("write partial stream");
        let err = verify_normalized_replay(&path, &expected).expect_err("missing record");
        assert!(err.to_string().contains("missing records"));

        write_normalized_records(&path, &expected).expect("write complete stream");
        let err = verify_normalized_replay(&path, &expected[..1]).expect_err("extra record");
        assert!(err.to_string().contains("extra record"));

        let reversed = [expected[1].clone(), expected[0].clone()];
        write_normalized_records(&path, &reversed).expect("write reordered stream");
        let err = verify_normalized_replay(&path, &expected).expect_err("reordered record");
        assert!(err.to_string().contains("record_id"));
    }

    #[test]
    fn replay_rejects_malformed_or_truncated_output() {
        let root = tempdir().expect("tempdir");
        let path = root.path().join("normalized.jsonl.zst");
        let expected = [record("gene", "gene:g1", 1)];
        let malformed = zstd::stream::encode_all(&b"not json\n"[..], 3).expect("compress");
        fs::write(&path, malformed).expect("write malformed");
        let err = verify_normalized_replay(&path, &expected).expect_err("malformed record");
        assert!(err.to_string().contains("malformed record"));

        write_normalized_records(&path, &expected).expect("write complete stream");
        let mut bytes = fs::read(&path).expect("read compressed stream");
        bytes.truncate(bytes.len() - 1);
        fs::write(&path, bytes).expect("write truncated");
        assert!(verify_normalized_replay(&path, &expected).is_err());
    }
}
