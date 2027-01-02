#!/usr/bin/env bash
# run.sh: put guests of four compilers together with wite, check what comes out with
# wasm-tools, and run it with wasmtime. Each program is built twice, the second time smaller.
# just components builds wite and calls this.
set -euo pipefail
cd "$(dirname "$0")"

root=../..
wite=$root/.work/release/wite/wite
out=$root/.work/wite-tests
lyr() { "$(cat $root/vendor/lyren/.work/boot-path)" "$@"; }
for tool in wasm-tools wasmtime; do
  command -v "$tool" >/dev/null || { echo "$tool is missing. mise install gets it" >&2; exit 1; }
done
rm -rf "$out"
mkdir -p "$out"

failed=0
# built NAME FUNCTION WANTED ARGUMENT...: call a function of a program, before and after it
# is made smaller
built() {
  local name=$1 function=$2 wanted=$3 got
  shift 3
  "$wite" build "$out/$name.wasm" -Oz -o "$out/$name.small.wasm"
  for file in "$name" "$name.small"; do
    got=$(wasm-tools validate "$out/$file.wasm" 2>&1 &&
      wasmtime run --invoke "$function($1)" "$out/$file.wasm" 2>&1) || true
    if [ "$got" = "$wanted" ]; then
      echo "ok   $file ($(wc -c <"$out/$file.wasm" | tr -d ' ') bytes)"
    else
      printf 'FAIL %s\n  wanted %s\n  got    %s\n' "$file" "$wanted" "$got"
      failed=1
    fi
  done
}

# Nothing in these modules says what they are, since MoonBit leaves that to the world.
moonbit=(--wit wit --encoding utf16)
for part in app kit; do
  "$wite" new guests/moonbit-$part.wasm --world $part "${moonbit[@]}" -o "$out/moonbit-$part.wasm"
  for compiler in rust c; do
    "$wite" new guests/$compiler-$part.wasm -o "$out/$compiler-$part.wasm"
  done
  lyr build --world sources/lyren/$part.wit sources/lyren/$part.lyr --out "$out/lyren-$part.wasm" >/dev/null
done

# Every program with every library, also with letters that take more than one byte
said() {
  case $1 in
    rust)    echo '"WÖRLD 🦀!, 8/2, at 11, counter 42, no label, 50:2"' ;;
    c)       echo '"WöRLD 🦀!, 8/2, at 11, counter 42, no label, 50:2"' ;;
    moonbit) echo '"WöRLD 🦀!, 8/2, at 8, counter 42, no label, 50:2"' ;;
  esac
}
for app in rust c moonbit; do
  for kit in rust c moonbit; do
    "$wite" plug "$out/$app-app.wasm" "$out/$kit-kit.wasm" -o "$out/$app-$kit.wasm"
    built "$app-$kit" run "$(said $kit)" '"wörld 🦀"'
  done
done

# Core modules need no step of their own.
"$wite" plug guests/rust-app.wasm guests/c-kit.wasm -o "$out/modules.wasm"
built modules run "$(said c)" '"wörld 🦀"'

# A program in Lyren imports single functions, and the libraries have them in an interface.
for kit in lyren rust c moonbit; do
  "$wite" plug "$out/lyren-app.wasm" "$out/$kit-kit.wasm" -o "$out/lyren-$kit.wasm"
  case $kit in lyren) count=9/2 ;; *) count=10/2 ;; esac
  built "lyren-$kit" run "\"BIG WORLD!, $count, at 9\"" '"big world"'
done

# Documents say how the parts go together.
"$wite" compose whole.wac --dep c:kit=guests/c-kit.wasm --dep rust:kit=guests/rust-kit.wasm \
  --dep moonbit:app=guests/moonbit-app.wasm "${moonbit[@]}" -o "$out/whole.wasm"
built whole run "$(said c)" '"wörld 🦀"'
"$wite" compose lyren.wac --dep lyren:kit="$out/lyren-kit.wasm" \
  --dep rust:app=guests/rust-words-app.wasm -o "$out/lyren.wasm"
built lyren go '"BIG WORLD!, 9/2, at 9"' '"big world"'

exit $failed
