# Source this from the root. It defines lyr as the compiler pinned in vendor/lyren.
set -eu

# xcrun fails if the chosen developer directory is gone. The Command Line Tools do.
if [ "$(uname -s)" = Darwin ] && ! xcrun --show-sdk-path >/dev/null 2>&1; then
    export DEVELOPER_DIR=/Library/Developer/CommandLineTools
fi

lyr() {
    [ -s vendor/lyren/.work/boot-path ] || { echo "Run pkf run boot first." >&2; return 1; }
    "$(cat vendor/lyren/.work/boot-path)" "$@"
}
