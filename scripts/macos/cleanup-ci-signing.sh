#!/usr/bin/env bash

set -euo pipefail
set +x

source "$(dirname "${BASH_SOURCE[0]}")/ci-run-with-timeout.sh"

if [[ -n "${RUSTUDIO_SIGNING_KEYCHAIN:-}" && -f "${RUSTUDIO_SIGNING_KEYCHAIN}" ]]; then
  run_with_timeout 30 security delete-keychain "${RUSTUDIO_SIGNING_KEYCHAIN}" >/dev/null 2>&1 \
    || echo "Warning: failed to delete signing keychain (non-fatal)." >&2
fi

# Also removes the App Store Connect API key written next to the keychain.
if [[ -n "${RUSTUDIO_SIGNING_DIR:-}" && "${RUSTUDIO_SIGNING_DIR}" == "${RUNNER_TEMP:-}/rustudio-macos-signing" ]]; then
  rm -rf "${RUSTUDIO_SIGNING_DIR}"
fi
