# Sourced by the shell gates that scan every product crate.
#
# `workspace_crates [workspace.py list options]` fills WORKSPACE_CRATES, or
# prints why not and returns 1. A caller must stop on failure: an empty list
# scans nothing and looks clean.

workspace_crates() {
    local gates py out
    gates="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
    WORKSPACE_CRATES=()
    for py in python python3 py; do
        # The Windows Store stub answers to `python3` and runs nothing.
        "$py" -c 'import tomllib' >/dev/null 2>&1 || continue
        out=$("$py" "$gates/workspace.py" list "$@") || return 1
        mapfile -t WORKSPACE_CRATES <<< "$out"
        if [ -z "${WORKSPACE_CRATES[0]:-}" ]; then
            echo "FAIL: workspace crate list: empty" >&2
            return 1
        fi
        return 0
    done
    echo "FAIL: workspace crate list: no Python 3.11+ (tried python, python3, py)" >&2
    return 1
}
