compare := ".work/release/compare/compare"

# List the recipes
default:
    @just --list

# Fetch the pinned Lyren and build its compiler
boot:
    git submodule update --init --depth 1
    . tools/env.sh && cd vendor/lyren && ./x boot

# Compare the answers of all ports, or of the named ones, with their crates
check *packages: build
    {{ compare }} check {{ packages }}

# Compare the answers and the speed of all ports, or of the named ones
bench *packages: build
    {{ compare }} bench {{ packages }}

# Everything but the speed
[parallel]
ci: lint test check

# Check layout, style and types
lint:
    . tools/env.sh && lyr fmt --check && lyr lint && lyr check

# Run the tests that need no crate
[parallel]
test: (test-file "oracle") (test-file "ports")

[private]
test-file name:
    . tools/env.sh && lyr test tests/{{ name }}.lyr

# Build the three programs that compare
[parallel]
build: (build-lyren "port") (build-lyren "compare") build-reference

[private]
build-lyren name:
    . tools/env.sh && lyr build //compare:{{ name }} --profile release

[private]
build-reference:
    . tools/env.sh && cargo build --release --locked --manifest-path reference/Cargo.toml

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
