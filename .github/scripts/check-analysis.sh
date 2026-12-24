#!/usr/bin/env bash
# Fails where CodeQL read the code in part: the analysis succeeds all the same,
# and then finds little. CodeQL measures this for Java and Rust alone.
#
#   check-analysis.sh <language> <directory>   the directory of the SARIF files
set -euo pipefail

readonly LANGUAGE=$1
readonly RESULTS=$2

fail() {
    echo "::error::${1//$'\n'/ }"
    exit 1
}

# Every analysis notes something, such as its build mode. One without a note
# has another form than the check below reads, and would pass it unread.
notes=$(jq --slurp '[.[].runs[] | [.invocations[]?.toolExecutionNotifications[]?] | length] | min // 0' "$RESULTS"/*.sarif)
((0 < notes)) || fail "the results hold no notes of CodeQL's, where its warnings would be"

# The warning that many calls lack their target, or many expressions their type.
warnings=$(jq --raw-output \
    '.runs[].invocations[]?.toolExecutionNotifications[]?
     | select(.descriptor.id // "" | endswith("/diagnostic/database-quality"))
     | .message.text' "$RESULTS"/*.sarif)
[[ -z "$warnings" ]] || fail "$warnings"

# For Rust that warning comes only once half of the calls lack their target, so
# a crate that did not load would pass; each file read without its types counts.
if [[ "$LANGUAGE" == rust ]]; then
    count() {
        jq --exit-status --slurp --arg id "rust/summary/number-of-$1" \
            '[.[].runs[].properties.metricResults[]? | select(.ruleId == $id or .rule.id == $id).value] | first' "$RESULTS"/*.sarif
    }

    whole=$(count successfully-extracted-files) || fail "the results do not count the files read whole"
    partly=$(count files-extracted-with-errors) || fail "the results do not count the files read in part"
    echo "$whole files read whole, $partly in part"
    ((0 < whole && 0 == partly)) || fail "CodeQL read $whole Rust files whole, and $partly without their types and macros"
fi
