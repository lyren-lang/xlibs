#!/usr/bin/env bash
# speeds.sh PACKAGE...: time the packages, one after the other, and write the tables into
# their READMEs and a summary of all packages into the one of the repository.
set -euo pipefail
cd "$(dirname "$0")/.."

# Put stdin between the lines <!-- speed --> and <!-- /speed --> of a file.
fill() {
  local table
  table=$(cat)
  grep -q '^<!-- speed -->$' "$1" || { echo "$1 has no place for speeds" >&2; exit 1; }
  TABLE=$table awk '
    /^<!-- speed -->$/   { print; print ENVIRON["TABLE"]; skip = 1; next }
    /^<!-- \/speed -->$/ { skip = 0 }
    !skip' "$1" > "$1.new"
  mv "$1.new" "$1"
}

chip=$(sysctl -n machdep.cpu.brand_string 2>/dev/null || uname -m)
rust=$(rustc --version | cut -d' ' -f2)
lyren=$(git -C vendor/lyren log -1 --format=%h)
for name in "$@"; do
  table=$(.work/release/compare/compare bench "$name")
  printf '%s\n\n%s, rustc %s, Lyren %s, %s.\n' \
    "$table" "$chip" "$rust" "$lyren" "$(date +%F)" | fill "pkgs/$name/README.md"
  echo "$name"
done

{
  echo '| Package | Port of | Covers | Speed |'
  echo '| --- | --- | --- | ---: |'
  for file in pkgs/*/README.md; do
    name=$(basename "$(dirname "$file")")
    # The second line of each README has the crate and what the port covers.
    about=$(sed -n '3s/^Port of \(.*\): \(.*\)$/\1 | \2/p' "$file")
    awk -v name="$name" -v about="$about" -F'|' '
      /^\| .* \| [0-9.]+ \|$/ {
        s = $(NF - 1) + 0
        if (!n++ || s < low) low = s
        if (s > high) high = s
      }
      END { printf "| [%s](pkgs/%s) | %s | %.2f to %.2f |\n", name, name, about, low, high }
    ' "$file"
  done
} | fill README.md
