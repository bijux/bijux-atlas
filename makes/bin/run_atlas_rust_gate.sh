#!/usr/bin/env bash
set -euo pipefail

repo_root="$(git rev-parse --show-toplevel)"
shared_gate="${repo_root}/.bijux/shared/bijux-makes-rs/scripts/rust_gate.sh"

if [[ ! -x "${shared_gate}" ]]; then
  echo "shared Rust gate is unavailable: ${shared_gate}" >&2
  exit 1
fi

if [[ "${1:-}" == "audit" ]]; then
  allowlist="${repo_root}/configs/sources/security/audit-allowlist.toml"
  if [[ -f "${allowlist}" ]]; then
    match_status=0
    matches="$(grep -Eo 'RUSTSEC-[0-9]{4}-[0-9]{4}' "${allowlist}")" || match_status=$?
    if (( match_status > 1 )); then
      echo "unable to read Rust advisory allowlist: ${allowlist}" >&2
      exit "${match_status}"
    fi
    if [[ -n "${matches}" ]]; then
      audit_ignore_args="$(printf '%s\n' "${matches}" | sort -u | sed 's/^/--ignore /' | paste -sd ' ' -)"
      export RUST_AUDIT_IGNORE_ARGS="${audit_ignore_args}"
    fi
  fi
fi

exec "${shared_gate}" "$@"
