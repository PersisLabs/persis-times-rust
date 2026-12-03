#!/usr/bin/env bash
# Unduh fixture paritas (dihasilkan dari package Dart persis_times) ke testdata/fixtures.
# Versi dan sha256 dipin di testdata/fixtures.lock.json.
set -euo pipefail
cd "$(dirname "$0")/.."

lock=testdata/fixtures.lock.json
field() { sed -n "s/.*\"$1\": *\"\([^\"]*\)\".*/\1/p" "$lock"; }
repo=$(field repo); version=$(field version); asset=$(field asset); sha=$(field sha256)
out=testdata/fixtures
want="$version $sha"
if [ -f "$out/.lock" ] && [ "$(cat "$out/.lock")" = "$want" ]; then
  echo "Fixture $version sudah terpasang di $out."; exit 0
fi

tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT
url="https://github.com/$repo/releases/download/$version/$asset"
echo "Mengunduh $url"
curl -fsSL "$url" -o "$tmp/f.tar.gz"
if command -v sha256sum >/dev/null; then got=$(sha256sum "$tmp/f.tar.gz" | cut -d' ' -f1)
else got=$(shasum -a 256 "$tmp/f.tar.gz" | cut -d' ' -f1); fi
[ "$got" = "$sha" ] || { echo "sha256 fixture tidak cocok: $got (diharapkan $sha)" >&2; exit 1; }

rm -rf "$out"; mkdir -p "$out" "$tmp/x"
tar -xzf "$tmp/f.tar.gz" -C "$tmp/x"
find "$tmp/x" -type f -name '*.json' -exec cp {} "$out/" \;
printf '%s' "$want" > "$out/.lock"
echo "Fixture $version terpasang di $out ($(ls "$out"/*.json | wc -l | tr -d ' ') file)."
