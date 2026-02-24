#!/usr/bin/env bash
# Convert C test runner output ([PASS]/[FAIL] lines) to JUnit XML.
# Usage: ./ci/c-test-to-junit.sh < test_output.txt > c-tests.xml
set -euo pipefail

tests=0
failures=0
entries=""
suite=""

while IFS= read -r line; do
    # Section headers become testsuite names
    if [[ "$line" =~ ^===\ (.+)\ ===$ ]]; then
        suite="${BASH_REMATCH[1]}"
        continue
    fi

    # Test result lines
    if [[ "$line" =~ \[PASS\] ]]; then
        name="$(echo "$line" | sed 's/\[PASS\].*//' | xargs)"
        entries+="    <testcase classname=\"${suite}\" name=\"${name}\" />\n"
        ((tests++)) || true
    elif [[ "$line" =~ \[FAIL\] ]]; then
        name="$(echo "$line" | sed 's/\[FAIL\].*//' | xargs)"
        entries+="    <testcase classname=\"${suite}\" name=\"${name}\">\n"
        entries+="      <failure message=\"Test failed\" />\n"
        entries+="    </testcase>\n"
        ((tests++)) || true
        ((failures++)) || true
    fi
done

printf '<?xml version="1.0" encoding="UTF-8"?>\n'
printf '<testsuite name="c-ffi-tests" tests="%d" failures="%d">\n' "$tests" "$failures"
printf '%b' "$entries"
printf '</testsuite>\n'
