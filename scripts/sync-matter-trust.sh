#!/usr/bin/env bash
set -euo pipefail

REPOSITORY="https://github.com/project-chip/connectedhomeip.git"
API_ROOT="https://api.github.com/repos/project-chip/connectedhomeip"
RAW_ROOT="https://raw.githubusercontent.com/project-chip/connectedhomeip"
WORKSPACE="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
TRUST_ROOT="${WORKSPACE}/backend/data/matter/attestation"

for command in curl git jq openssl; do
  if ! command -v "${command}" >/dev/null 2>&1; then
    echo "Missing required command: ${command}" >&2
    exit 1
  fi
done

COMMIT="$(git ls-remote "${REPOSITORY}" HEAD | awk '{print $1}')"
if [[ ! "${COMMIT}" =~ ^[0-9a-f]{40}$ ]]; then
  echo "Could not resolve the official connectedhomeip commit." >&2
  exit 1
fi

TEMP_DIR="$(mktemp -d "${TMPDIR:-/tmp}/haven-matter-trust.XXXXXX")"
trap 'rm -rf "${TEMP_DIR}"' EXIT
VERSION_DIR="${TRUST_ROOT}/${COMMIT}"
STAGED_DIR="${TEMP_DIR}/${COMMIT}"
mkdir -p "${STAGED_DIR}/paa" "${STAGED_DIR}/cd"

TREE="${TEMP_DIR}/tree.json"
curl --fail --silent --show-error --location \
  "${API_ROOT}/git/trees/${COMMIT}?recursive=1" \
  --output "${TREE}"

download_directory() {
  local source_prefix="$1"
  local destination="$2"
  local count=0
  while IFS= read -r path; do
    local filename="${path##*/}"
    curl --fail --silent --show-error --location \
      "${RAW_ROOT}/${COMMIT}/${path}" \
      --output "${destination}/${filename}"
    openssl x509 -inform DER -in "${destination}/${filename}" -noout
    count=$((count + 1))
  done < <(jq -r --arg prefix "${source_prefix}/" '.tree[] | select(.type == "blob" and (.path | startswith($prefix)) and (.path | endswith(".der"))) | .path' "${TREE}")
  if (( count == 0 )); then
    echo "No certificates found below ${source_prefix}." >&2
    exit 1
  fi
  echo "Validated ${count} certificates from ${source_prefix}."
}

download_directory "credentials/production/paa-root-certs" "${STAGED_DIR}/paa"
download_directory "credentials/production/cd-certs" "${STAGED_DIR}/cd"

mkdir -p "${TRUST_ROOT}"
if [[ ! -e "${VERSION_DIR}" ]]; then
  mv "${STAGED_DIR}" "${VERSION_DIR}"
fi
ln -sfn "${COMMIT}" "${TRUST_ROOT}/production-current"

echo "Matter production trust is ready at data/matter/attestation/production-current"
echo "Source commit: ${COMMIT}"
