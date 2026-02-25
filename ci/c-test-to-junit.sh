#!/usr/bin/env bash
# Convert C test runner output ([PASS]/[FAIL] lines) to JUnit XML.
# Usage: ./ci/c-test-to-junit.sh < test_output.txt > c-tests.xml
set -euo pipefail

tests=0
failures=0
entries=""
suite=""
pending_name=""

xml_escape() {
    local s="$1"
    s="${s//&/&amp;}"
    s="${s//</&lt;}"
    s="${s//>/&gt;}"
    s="${s//\"/&quot;}"
    printf '%s' "$s"
}

while IFS= read -r line; do
    # Section headers become testsuite names
    if [[ "$line" =~ ^===\ (.+)\ ===$ ]]; then
        suite="${BASH_REMATCH[1]}"
        pending_name=""
        continue
    fi

    # Test result lines
    if [[ "$line" =~ \[PASS\] ]]; then
        name="$(echo "$line" | sed 's/\[PASS\].*//' | xargs)"
        # If [PASS] was on its own line, use the pending name
        if [[ -z "$name" && -n "$pending_name" ]]; then
            name="$pending_name"
        fi
        pending_name=""
        entries+="    <testcase classname=\"$(xml_escape "${suite}")\" name=\"$(xml_escape "${name}")\" />\n"
        ((tests++)) || true
    elif [[ "$line" =~ \[FAIL\] ]]; then
        name="$(echo "$line" | sed 's/\[FAIL\].*//' | xargs)"
        # If [FAIL] was on its own line, use the pending name
        if [[ -z "$name" && -n "$pending_name" ]]; then
            name="$pending_name"
        fi
        pending_name=""
        entries+="    <testcase classname=\"$(xml_escape "${suite}")\" name=\"$(xml_escape "${name}")\">\n"
        entries+="      <failure message=\"Test failed\" />\n"
        entries+="    </testcase>\n"
        ((tests++)) || true
        ((failures++)) || true
    elif [[ "$line" =~ ^[[:space:]]+([a-zA-Z_][a-zA-Z0-9_]*) ]]; then
        # Track potential test name from indented lines (RUN_TEST format: "  %-40s ")
        pending_name="${BASH_REMATCH[1]}"
    fi
done

printf '<?xml version="1.0" encoding="UTF-8"?>\n'
printf '<testsuite name="c-ffi-tests" tests="%d" failures="%d">\n' "$tests" "$failures"
printf '%b' "$entries"
printf '</testsuite>\n'
