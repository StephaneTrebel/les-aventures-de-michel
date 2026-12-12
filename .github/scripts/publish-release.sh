#!/usr/bin/env bash
set -euo pipefail

tag=${1:?release tag required}
linux=${2:?Linux archive required}
windows=${3:?Windows archive required}

for archive in "$linux" "$windows"; do
  if [[ ! -f "$archive" || ! -s "$archive" ]]; then
    printf 'Missing or empty archive: %s\n' "$archive" >&2
    exit 1
  fi
done

release=$(gh release view "$tag" --json isDraft,tagName)
if ! jq -e --arg tag "$tag" '.isDraft and .tagName == $tag' <<< "$release" >/dev/null; then
  printf 'Release %s is not a matching draft; refusing to modify it.\n' "$tag" >&2
  exit 1
fi

# A successful previous upload may have left attachments on the draft.
gh release upload "$tag" "$linux" "$windows" --clobber
release=$(gh release view "$tag" --json isDraft,tagName,assets)
for archive in "$linux" "$windows"; do
  size=$(stat -c '%s' -- "$archive")
  if ! jq -e --arg tag "$tag" --arg name "${archive##*/}" --argjson size "$size" \
    '.isDraft and .tagName == $tag and any(.assets[]; .name == $name and .size == $size and .state == "uploaded")' \
    <<< "$release" >/dev/null; then
    printf 'Could not verify uploaded archive: %s\n' "$archive" >&2
    exit 1
  fi
done

gh release edit "$tag" --draft=false
