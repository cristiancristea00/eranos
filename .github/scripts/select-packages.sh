#!/usr/bin/env bash
# Prints the jobs that check or build the binding packages, as the JSON list a
# matrix reads: a package's language, and the runner that builds it.
#
#   select-packages.sh all              every package
#   select-packages.sh language <name>  one package, by its name for `cargo xtask`
#   select-packages.sh changed <base>   those that what changed since <base> can break
#
# A path that no rule below names selects every package, so a new directory is
# checked too much rather than not at all.
set -euo pipefail

# The Swift package and the Apple targets of the Kotlin Multiplatform one build
# on macOS alone, here with Xcode 27; the rest builds on Linux.
readonly JOBS='[
    {"language": "c", "runner": "ubuntu-26.04"},
    {"language": "java", "runner": "ubuntu-26.04"},
    {"language": "kmp", "runner": "xcode-27"},
    {"language": "kmp", "runner": "ubuntu-26.04"},
    {"language": "kotlin", "runner": "ubuntu-26.04"},
    {"language": "python", "runner": "ubuntu-26.04"},
    {"language": "swift", "runner": "xcode-27"},
    {"language": "web", "runner": "ubuntu-26.04"}
]'

# The languages that the paths on standard input can break, one a line.
languages_of_paths() {
    while IFS= read -r path; do
        case "$path" in
        bindings/.clang-format | bindings/c/* | bindings/cpp/*) echo c ;;
        bindings/java/*) echo java ;;
        bindings/kmp/*) echo kmp ;;
        # The Kotlin Multiplatform package compiles the Kotlin one's sources.
        bindings/kotlin/*) printf '%s\n' kmp kotlin ;;
        bindings/python/*) echo python ;;
        bindings/swift/*) echo swift ;;
        bindings/typescript/*) echo web ;;
        .github/actions/* | .github/scripts/* | .github/workflows/bindings.yml | .github/workflows/package.yml) echo all ;;
        *.md | .github/* | .gitignore | .markdownlint.yml | .vscode/* | deny.toml) ;;
        *) echo all ;;
        esac
    done
}

# The jobs of the languages on standard input, one a line.
jobs_of_languages() {
    jq --raw-input --slurp --compact-output --argjson jobs "$JOBS" \
        'split("\n") as $languages | $jobs | map(select(.language | IN($languages[]) or ("all" | IN($languages[]))))'
}

case "${1-} $#" in
"all 1")
    echo all | jobs_of_languages
    ;;
"language 2")
    echo "$2" | jobs_of_languages
    ;;
"changed 2")
    # A first push names no earlier commit, and a forced one may name a commit
    # that is gone.
    if git rev-parse --quiet --verify "$2^{commit}" >/dev/null; then
        # A moved file counts at both its paths.
        git diff --name-only --no-renames "$2" HEAD | languages_of_paths | jobs_of_languages
    else
        echo all | jobs_of_languages
    fi
    ;;
*)
    echo "usage: select-packages.sh all | language <name> | changed <base>" >&2
    exit 2
    ;;
esac
