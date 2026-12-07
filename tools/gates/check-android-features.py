#!/usr/bin/env python
"""check-android-features.py -- the phone build keeps every engine capability
or says why not.

THE PROPERTY ASSERTED
=====================

Every name in `pdfcer-core`'s `default` feature list, at the revision
`Cargo.lock` pins, is either in the feature list `crates/pdfcer-android`
gives `pdfcer-gui`, or in `NOT_ON_PHONE` below with a reason.

WHY
===

`pdfcer-android` takes `pdfcer-gui` with `default-features = false`, so a
capability it does not name is stripped from the APK. Nothing fails: the phone
draws the page with the picture missing. `check-forwarded-features.sh` guards
the desktop crate only, and the phone lost JPEG 2000 and JPEG XL this way
(JPEG 2000 test patches showed their red X on a phone only).

`NOT_ON_PHONE` entries are `name -- reason`. A reason is required; an entry
naming a capability the engine no longer has on by default fails as stale.

Exit codes: 0 clean (or self-test passed), 1 violation, 2 SKIPPED (the pinned
engine manifest cannot be read).
"""

import os
import re
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
ENGINE = "D:/Dev/pdfcer"
ANDROID = os.path.join(ROOT, "crates", "pdfcer-android", "Cargo.toml")

# Scope of the phone build is an operator call (GUI_ROADMAP.md, "Phone scope").
NOT_ON_PHONE = {
    "ocrs": "OCR on the phone is an open phone-scope question in GUI_ROADMAP.md",
    "ocrcer": "OCR on the phone is an open phone-scope question in GUI_ROADMAP.md",
    "paddle": "OCR on the phone is an open phone-scope question in GUI_ROADMAP.md",
    "ocr-vl": "OCR on the phone is an open phone-scope question in GUI_ROADMAP.md",
    "signing": "signing on the phone is an open phone-scope question in GUI_ROADMAP.md",
    "svg-import": "Insert SVG on the phone is an open phone-scope question in GUI_ROADMAP.md",
}


def default_list(manifest):
    """The names in the `[features]` table's `default = [...]`, or None."""
    in_features = False
    text = ""
    for line in manifest.splitlines():
        stripped = line.split("#", 1)[0].strip()
        if stripped.startswith("["):
            in_features = stripped == "[features]"
            continue
        if in_features and (text or stripped.startswith("default")):
            text += stripped
            if "]" in stripped:
                break
    m = re.match(r'default\s*=\s*\[(.*)\]', text)
    return None if m is None else re.findall(r'"([^"]+)"', m.group(1))


def android_list(manifest):
    """The `features = [...]` on the `pdfcer-gui` dependency line, or None."""
    for line in manifest.splitlines():
        if line.split("#", 1)[0].strip().startswith("pdfcer-gui ="):
            m = re.search(r'features\s*=\s*\[([^\]]*)\]', line)
            return [] if m is None else re.findall(r'"([^"]+)"', m.group(1))
    return None


def verdict(engine, phone, exempt):
    """Problem lines; empty when clean."""
    problems = []
    for name in engine:
        if name in phone or name in exempt:
            continue
        problems.append("%s is on by default in the engine and absent from the phone build" % name)
    for name, why in exempt.items():
        if not why.strip():
            problems.append("%s is exempted with no reason" % name)
        if name not in engine:
            problems.append("%s is exempted but the engine no longer has it on by default" % name)
        if name in phone:
            problems.append("%s is both on the phone and exempted" % name)
    return problems


def self_test():
    eng = ["jpx", "jxl", "ocrs"]
    arms = [
        ("clean", eng, ["jpx", "jxl"], {"ocrs": "x"}, 0),
        ("dropped decoder", eng, ["jxl"], {"ocrs": "x"}, 1),
        ("no reason", eng, ["jpx", "jxl"], {"ocrs": " "}, 1),
        ("stale exemption", eng, ["jpx", "jxl"], {"ocrs": "x", "gone": "x"}, 1),
        ("both", eng, ["jpx", "jxl", "ocrs"], {"ocrs": "x"}, 1),
    ]
    ok = True
    for label, e, p, x, want in arms:
        got = len(verdict(e, p, x))
        if (got > 0) != (want == 1):
            print("  FAIL [%s] problems=%d" % (label, got))
            ok = False
    parse = default_list('[features]\n# default = ["bogus"]\ndefault = ["a",\n  "b"]\n[x]\n')
    if parse != ["a", "b"]:
        print("  FAIL [multi-line default] parsed %r" % (parse,))
        ok = False
    dep = android_list('pdfcer-gui = { path = "x", default-features = false, features = ["3d", "jpx"] }\n')
    if dep != ["3d", "jpx"]:
        print("  FAIL [dependency line] parsed %r" % (dep,))
        ok = False
    print("check-android-features self-test: " + ("PASS" if ok else "FAIL"))
    return 0 if ok else 1


def main():
    if "--self-test" in sys.argv[1:]:
        return self_test()
    with open(os.path.join(ROOT, "Cargo.lock"), newline="") as f:
        pin = re.search(r"pdfcer\?branch=main#([0-9a-f]{40})", f.read())
    try:
        engine_toml = subprocess.run(
            ["git", "-C", ENGINE, "show", "%s:crates/pdfcer-core/Cargo.toml" % pin.group(1)],
            capture_output=True, text=True, check=True).stdout if pin else ""
    except (OSError, subprocess.CalledProcessError):
        engine_toml = ""
    engine = default_list(engine_toml) if engine_toml else None
    if engine is None:
        print("check-android-features: SKIPPED - the pinned pdfcer-core manifest cannot be read")
        return 2
    with open(ANDROID, newline="") as f:
        phone = android_list(f.read())
    if phone is None:
        print("check-android-features: FAIL - no `pdfcer-gui =` dependency line in " + ANDROID)
        return 1
    problems = verdict(engine, phone, NOT_ON_PHONE)
    if problems:
        print("check-android-features: FAIL")
        for p in problems:
            print("    " + p)
        print("Add the name to the pdfcer-gui features in crates/pdfcer-android/Cargo.toml,\n"
              "or to NOT_ON_PHONE in this script with the reason.")
        return 1
    print("check-android-features: clean - %d engine defaults; on the phone: %s; not: %s"
          % (len(engine), ", ".join(n for n in engine if n in phone), ", ".join(sorted(NOT_ON_PHONE))))
    return 0


if __name__ == "__main__":
    sys.exit(main())
