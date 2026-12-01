#!/usr/bin/env python3
"""Checks that every message the plugin writes has its French template in plugin/messages/fr.json.

A message is a sentence in a string literal of src/ (out of the tests): a lowercase start, a space,
12 characters or more. Its values (`{name}`, `{x:.3}`) become `{}`. The few messages that a user
never reads are listed in INTERNAL.
"""
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
INTERNAL = {"load makes a list", "timeline.group returned no folder id", "{} returned invalid JSON: {}", "{} tool turn",
            "beyond needs two different axes", "wood-joinery panel 1"}


def literals(src):
    i, n, out = 0, len(src), []
    while i < n:
        if src.startswith("//", i):
            j = src.find("\n", i)
            i = n if j < 0 else j
            continue
        if src.startswith("/*", i):
            i = src.find("*/", i) + 2
            continue
        c = src[i]
        if c == "'" and i + 3 < n and (src[i + 2] == "'" or (src[i + 1] == "\\" and src[i + 3] == "'")):
            i += 3 if src[i + 2] == "'" else 4
            continue
        if c == '"':
            j, buf = i + 1, []
            while j < n and src[j] != '"':
                if src[j] == "\\":
                    buf.append(src[j:j + 2])
                    j += 2
                    continue
                buf.append(src[j])
                j += 1
            out.append("".join(buf))
            i = j + 1
            continue
        i += 1
    return out


def template(lit):
    lit = re.sub(r"\\\n\s*", "", lit)
    t = re.sub(r"\{[^{}]*\}", "{}", lit.replace("{{", "\0").replace("}}", "\1"))
    return t.replace("\0", "{").replace("\1", "}").replace('\\"', '"')


def main():
    known = json.loads((ROOT / "plugin" / "messages" / "fr.json").read_text(encoding="utf-8"))
    missing = []
    for f in sorted((ROOT / "src").glob("*.rs")):
        for lit in literals(f.read_text(encoding="utf-8").split("#[cfg(test)]")[0]):
            t = template(lit)
            if len(t) < 12 or " " not in t or not re.match(r"[a-z`{]", t) or t in known or t in INTERNAL:
                continue
            missing.append(f"{f.name}: {t}")
    for m in missing:
        print(f"no French template: {m}", file=sys.stderr)
    sys.exit(1 if missing else 0)


if __name__ == "__main__":
    main()
