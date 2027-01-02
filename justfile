compare := ".work/release/compare/compare"

# Every package with a crate to compare with
ports := `ls pkgs | grep -vxe oracle -e letters -e kagura_core -e wac -e wite | tr '\n' ' '`

# List the recipes
default:
    @just --list

# Fetch the pinned Lyren and build its compiler
boot:
    git submodule update --init --depth 1
    . tools/env.sh && cd vendor/lyren && ./x boot

# Compare the answers of all ports, or of the named ones, with their crates
check *packages=ports: (build packages)
    # One process for all ports runs out of the steps that Lyren gives a program.
    for name in {{ packages }}; do {{ compare }} check "$name" || exit 1; done

# Compare the answers and the speed of all ports, or of the named ones
bench *packages=ports: (build packages)
    for name in {{ packages }}; do {{ compare }} bench "$name" || exit 1; done

# Time all ports, or the named ones, and write the speeds into the READMEs
speeds *packages=ports: (build packages)
    . tools/env.sh && tools/speeds.sh {{ packages }}

# Everything but the speed
[parallel]
ci: lint test components check soundness

# Check layout, style and types
lint:
    . tools/env.sh && lyr fmt --check && lyr lint && tools/check.sh pkgs/*/*.lyr compare/*.lyr

# Run the tests that need no crate
test:
    . tools/env.sh && for file in tests/*.lyr; do lyr test "$file"; done

# Build wite, which puts WebAssembly components together
wite:
    . tools/env.sh && lyr build //wite:wite --profile release

# Put guests of several compilers together with wite, and run them in wasmtime
components: wite
    tests/wite/run.sh

# Try to get wrong statements past the dependent checker, and see that it takes the right ones
soundness seed="1" runs="2000": (build "sat")
    . tools/env.sh && for file in proofs/*.lyr; do lyr check --dependent "$file"; done
    reference/target/release/soundness "$(cat vendor/lyren/.work/boot-path)" {{ seed }} {{ runs }} .work/release/compare/sat
    just refute proofs/pigeons.cnf
    just refute proofs/jobs.smt2

# Prove in Lyren that a file has no solution: clauses as DIMACS has them, or differences in *.smt2
refute file: (build "sat")
    reference/target/release/refute "$(cat vendor/lyren/.work/boot-path)" .work/release/compare/sat "{{ file }}"

# Build the programs that compare all ports, or the named ones
build *packages=ports: build-reference
    . tools/env.sh && for name in compare {{ packages }} {{ if packages =~ "\\bsmt\\b" { "smt_cases" } else { "" } }} {{ if packages =~ "\\bralloy\\b" { "ralloy_cases" } else { "" } }} {{ if packages =~ "\\brprob\\b" { "rprob_cases" } else { "" } }} {{ if packages =~ "\\bidealis_semantics\\b" { "idealis_semantics_cases" } else { "" } }}; do lyr build "//compare:$name" --profile release; done

[private]
build-reference:
    . tools/env.sh && cargo build --release --locked --manifest-path reference/Cargo.toml

# Write the large tables of the ports
tables:
    . tools/env.sh && cargo run --release --locked --manifest-path reference/Cargo.toml --bin tables
    . tools/env.sh && lyr fmt --write pkgs/letters/kinds.lyr pkgs/z85/pairs.lyr pkgs/blowfish/tables.lyr pkgs/crc/folds.lyr pkgs/des/tables.lyr pkgs/twofish/tables.lyr pkgs/rprob/known.lyr

# Look for secrets in what is about to be pushed
secrets:
    #!/usr/bin/env bash
    set -euo pipefail
    upstream=$(git rev-parse --symbolic-full-name '@{push}' 2>/dev/null \
            || git rev-parse --symbolic-full-name '@{u}' 2>/dev/null || true)
    if [ -n "$upstream" ]; then
      git diff --name-only --diff-filter=ACMR -z "$upstream..HEAD" -- . ':!vendor/lyren'
    else
      git ls-files -z -- . ':!vendor/lyren'
    fi | xargs -0 -r pnpm exec secretlint --

# Run the hooks in .githooks from now on
hooks:
    git config core.hooksPath .githooks
