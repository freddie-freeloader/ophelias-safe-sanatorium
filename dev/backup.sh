#!/usr/bin/env bash
# The whole history in one file, in a folder on another disk: backup.sh /Volumes/<disk>/<folder>
# What `devenv up` keeps (.devenv) is not in it: invented data only.
set -euo pipefail
target=${1:?"where to: backup /Volumes/<disk>/<folder>"}
[ -d "$target" ] || { echo "$target is not there. Is the disk plugged in?" >&2; exit 1; }
[ -z "$(git status --porcelain)" ] || echo "⚠️  Changes that are not committed are not in the backup."
file="$target/ophelias-sanatorium-$(date +%Y-%m-%d-%H%M%S).bundle"
git bundle create --quiet "$file" --all
git bundle verify --quiet "$file"
echo "💾 $file"
echo "   To bring it back: git clone \"$file\" ophelias-sanatorium"
