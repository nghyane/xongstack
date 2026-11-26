#!/usr/bin/env python3
"""Fails if design tokens drift from the values measured on the reference
(tokens.json `reference`). Style rules alone stayed green while the palette had
drifted to cool greys and a purple accent (docs/LESSONS.md I); this check compares
against the reference itself.

    python3 -I scripts/check-reference.py
"""
import json
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
tokens = json.loads((ROOT / "design" / "tokens.json").read_text())
ref = tokens["reference"]
failures = []
for key, value in ref["color"].items():
    actual = tokens["color"].get(key)
    if actual is None or actual.upper() != value.upper():
        failures.append(f"color.{key}: token {actual} != measured {value}")
for group in ("radius", "size"):
    for key, value in ref[group].items():
        actual = tokens[group].get(key)
        if actual != value:
            failures.append(f"{group}.{key}: token {actual} != measured {value}")
for f in failures:
    print("FAIL", f)
if failures:
    print(f"\n{len(failures)} token(s) differ from the measured reference.")
    sys.exit(1)
print(f"Tokens match the measured reference ({len(ref['color'])} colours, radii, sizes).")
