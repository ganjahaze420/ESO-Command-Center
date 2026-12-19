#!/usr/bin/env bash
# Optional maintainer action. Use an existing publisher key outside the source tree.
set -euo pipefail
: "${SIGNING_KEY:?Set SIGNING_KEY to the publisher signing key fingerprint}"
test "$#" -gt 0
sha256sum -- "$@" >SHA256SUMS
gpg --local-user "$SIGNING_KEY" --armor --detach-sign SHA256SUMS
gpg --verify SHA256SUMS.asc SHA256SUMS
