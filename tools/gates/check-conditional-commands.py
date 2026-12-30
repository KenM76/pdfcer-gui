#!/usr/bin/env python
"""check-conditional-commands.py -- a command compiled out of some build is
named in the built-in manifest only with a `capability:`.

THE PROPERTY ASSERTED
=====================

Every command the catalog (`crates/pdfcer-gui/src/shell/commands/catalog/`)
registers under a `#[cfg(...)]` is named in the built-in manifest only with
its capability: `.provided_by("...")` in `pdfcer-gui-chrome/src/ribbontabs/`,
and `capability: "..."` in its mirror `built_in.ron`.

WHY
===

The merge drops an item naming an unregistered command as `CapabilityAbsent`
only when the item says which capability provides it. Without the marker the
item is a stale reference, the manifest fails validation, and the build runs
with no shell: no ribbon on the desktop, no app bar or bottom bar on a phone.
The host test suite cannot see this for a `target_os` gate, because the host
always registers the command; the phone lost its whole menu this way.

Exit codes: 0 clean (or self-test passed), 1 violation.
"""

import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
CATALOG = os.path.join(ROOT, "crates", "pdfcer-gui", "src", "shell", "commands", "catalog")
MANIFEST = os.path.join(ROOT, "crates", "pdfcer-gui", "src", "shell", "ron", "built_in.ron")
TABS = os.path.join(ROOT, "crates", "pdfcer-gui-chrome", "src", "ribbontabs")
# A builder item in the Rust manifest: `command("id")`, `large("id")`, ...
TAB_ITEM = re.compile(r'\b[a-z_]+\(\s*"([a-z0-9_]+\.[a-z0-9_.]+)"\s*\)(\.provided_by\()?')

# A cfg attribute, then within the next few lines the command's id literal.
CFG_COMMAND = re.compile(
    r'#\[cfg\([^\n]*\)\]\s*\n\s*command\(\s*"([a-z0-9_]+\.[a-z0-9_.]+)"'
)
ITEM = re.compile(r"Command\(([^()]*)\)")
ITEM_ID = re.compile(r'id:\s*"([^"]+)"')


def conditional_ids(sources):
    """Ids registered under a cfg, from the catalog sources' text."""
    found = set()
    for text in sources:
        found.update(CFG_COMMAND.findall(text))
    return found


def violations(conditional, manifest):
    """`Command` items naming a conditional id without a capability."""
    out = []
    for body in ITEM.findall(manifest):
        m = ITEM_ID.search(body)
        if m and m.group(1) in conditional and "capability:" not in body:
            out.append(m.group(1))
    return out


def tab_violations(conditional, source):
    """Builder items in the Rust manifest naming a conditional id without `.provided_by`."""
    return [m.group(1) for m in TAB_ITEM.finditer(source)
            if m.group(1) in conditional and not m.group(2)]


def self_test():
    catalog = '        #[cfg(not(target_os = "android"))]\n        command("file.x", t, 1)\n'
    multi = '        #[cfg(feature = "y")]\n        command(\n            "file.y",\n'
    ids = conditional_ids([catalog, multi])
    assert ids == {"file.x", "file.y"}, ids
    bad = 'Command(id: "file.x"),\nCommand(\n id: "file.y",\n capability: "y",\n)'
    assert violations(ids, bad) == ["file.x"], violations(ids, bad)
    good = 'Command(id: "file.x", capability: "desktop-print"),'
    assert violations(ids, good) == []
    tabs = 'command("file.x"),\n large("file.y").provided_by("y"),'
    assert tab_violations(ids, tabs) == ["file.x"], tab_violations(ids, tabs)
    print("check-conditional-commands: self-test passed")
    return 0


def main():
    if "--self-test" in sys.argv:
        return self_test()
    sources = []
    for name in sorted(os.listdir(CATALOG)):
        if name.endswith(".rs"):
            with open(os.path.join(CATALOG, name), encoding="utf-8") as f:
                sources.append(f.read())
    ids = conditional_ids(sources)
    if not ids:
        print("check-conditional-commands: no cfg-gated command found; the pattern is stale")
        return 1
    with open(MANIFEST, encoding="utf-8") as f:
        manifest = f.read()
    bad = violations(ids, manifest)
    for name in sorted(os.listdir(TABS)):
        if name.endswith(".rs"):
            with open(os.path.join(TABS, name), encoding="utf-8") as f:
                bad += tab_violations(ids, f.read())
    for cid in bad:
        print(f"check-conditional-commands: `{cid}` is compiled out of some build but "
              f"the manifest names it without `capability:` / `.provided_by`; that build loses its whole shell")
    if bad:
        return 1
    print(f"check-conditional-commands: {len(ids)} conditional commands, all marked")
    return 0


if __name__ == "__main__":
    sys.exit(main())
