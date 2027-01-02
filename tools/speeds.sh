#!/usr/bin/env bash
# speeds.sh PACKAGE...: time the packages, one after the other, and write the tables into
# their READMEs. The one of the repository gets a summary of all packages and a list of the
# cases below the goal.
set -euo pipefail
cd "$(dirname "$0")/.."

# fill MARK FILE: put stdin between the lines <!-- MARK --> and <!-- /MARK --> of the file.
fill() {
  local mark=$1 table
  shift
  table=$(cat)
  grep -q "^<!-- $mark -->\$" "$1" || { echo "$1 has no place for $mark" >&2; exit 1; }
  TABLE=$table awk -v first="<!-- $mark -->" -v last="<!-- /$mark -->" '
    $0 == first { print; print ENVIRON["TABLE"]; skip = 1; next }
    $0 == last  { skip = 0 }
    !skip' "$1" > "$1.new"
  mv "$1.new" "$1"
}

chip=$(sysctl -n machdep.cpu.brand_string 2>/dev/null || uname -m)
rust=$(rustc --version | cut -d' ' -f2)
lyren=$(git -C vendor/lyren log -1 --format=%h)
for name in "$@"; do
  table=$(.work/release/compare/compare bench "$name")
  printf '%s\n\n%s, rustc %s, Lyren %s, %s.\n' \
    "$table" "$chip" "$rust" "$lyren" "$(date +%F)" | fill speed "pkgs/$name/README.md"
  echo "$name"
done

{
  echo '| Package | Port of | Covers | Speed |'
  echo '| --- | --- | --- | ---: |'
  for file in pkgs/*/README.md; do
    grep -q '^<!-- speed -->$' "$file" || continue  # no crate to compare with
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
} | fill speed README.md

{
  echo '| Case | Speed |'
  echo '| --- | ---: |'
  awk -F' [|] ' '
    /^\| .* \| [0-9.]+ \|$/ && $4 + 0 < 0.8 {
      split(FILENAME, path, "/")
      printf "| [%s](pkgs/%s) | %.2f |\n", substr($1, 3), path[2], $4
    }
  ' pkgs/*/README.md | sort -t'|' -k3,3n -k2,2
} | fill slow README.md
