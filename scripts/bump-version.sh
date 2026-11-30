#!/usr/bin/env bash
# Usage: scripts/bump-version.sh X.Y.Z
# Updates the workspace version, tauri.conf.json (version + Android versionCode)
# and package.json. Prints the git commands to run; does not run them.
set -euo pipefail

VERSION="${1:-}"
if [[ ! "$VERSION" =~ ^([0-9]+)\.([0-9]+)\.([0-9]+)$ ]]; then
  echo "usage: $0 X.Y.Z" >&2
  exit 1
fi
MAJOR="${BASH_REMATCH[1]}"; MINOR="${BASH_REMATCH[2]}"; PATCH="${BASH_REMATCH[3]}"
VERSION_CODE=$((MAJOR * 1000000 + MINOR * 1000 + PATCH))
if (( MINOR > 999 || PATCH > 999 )); then
  echo "minor and patch must be <= 999 (versionCode scheme)" >&2
  exit 1
fi

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

python3 - "$VERSION" "$VERSION_CODE" <<'PY'
import re, sys
version, code = sys.argv[1], sys.argv[2]

def sub(path, pattern, repl, flags=0):
    s = open(path, encoding="utf-8").read()
    new, n = re.subn(pattern, repl, s, count=1, flags=flags)
    if n != 1:
        sys.exit(f"{path}: pattern not found: {pattern}")
    open(path, "w", encoding="utf-8").write(new)

# [workspace.package] version (first `version = "..."` after the section header)
sub("Cargo.toml", r'(\[workspace\.package\][^\[]*?\nversion\s*=\s*")[^"]*(")',
    lambda m: m.group(1) + version + m.group(2), re.S)
sub("src-tauri/tauri.conf.json", r'("version"\s*:\s*")[^"]*(")',
    lambda m: m.group(1) + version + m.group(2))
sub("src-tauri/tauri.conf.json", r'("versionCode"\s*:\s*)\d+',
    lambda m: m.group(1) + code)
sub("package.json", r'("version"\s*:\s*")[^"]*(")',
    lambda m: m.group(1) + version + m.group(2))
# iOS project (Tauri also rewrites these at build time; keep the committed copy in sync)
sub("src-tauri/gen/apple/project.yml", r'(CFBundleShortVersionString:\s*)\S+',
    lambda m: m.group(1) + version)
sub("src-tauri/gen/apple/project.yml", r'(CFBundleVersion:\s*")[^"]*(")',
    lambda m: m.group(1) + version + m.group(2))
plist = "src-tauri/gen/apple/pocketpharma_iOS/Info.plist"
for key in ("CFBundleShortVersionString", "CFBundleVersion"):
    sub(plist, r'(<key>' + key + r'</key>\s*<string>)[^<]*(</string>)',
        lambda m: m.group(1) + version + m.group(2))
PY

# Keep Cargo.lock in sync for the workspace crates (offline, no dependency changes).
if command -v cargo >/dev/null 2>&1; then
  cargo update --workspace --offline >/dev/null 2>&1 || true
fi

echo "PocketPharma $VERSION (Android versionCode $VERSION_CODE)"
echo
echo "Next, run:"
echo "  git commit -am \"[REL] PocketPharma $VERSION\""
echo "  git tag v$VERSION"
echo "  git push && git push origin v$VERSION"
