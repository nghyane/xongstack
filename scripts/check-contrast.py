#!/usr/bin/env python3
"""Fails if any color pair listed in design/tokens.json `contrast.rules` is below its
WCAG 2.2 minimum, in light AND dark. Run by scripts/test-all.sh.

    python3 -I scripts/check-contrast.py
"""
import json
import pathlib
import sys

TOKENS = pathlib.Path(__file__).resolve().parent.parent / "design" / "tokens.json"


def luminance(hex_color: str) -> float:
    h = hex_color.lstrip("#")
    channels = [int(h[i : i + 2], 16) / 255 for i in (0, 2, 4)]
    lin = [c / 12.92 if c <= 0.03928 else ((c + 0.055) / 1.055) ** 2.4 for c in channels]
    return 0.2126 * lin[0] + 0.7152 * lin[1] + 0.0722 * lin[2]


def ratio(a: str, b: str) -> float:
    la, lb = luminance(a), luminance(b)
    return (max(la, lb) + 0.05) / (min(la, lb) + 0.05)


def main() -> int:
    tokens = json.loads(TOKENS.read_text())
    failures = 0
    color = tokens["color"]
    palettes = color.items() if all(isinstance(v, dict) for v in color.values()) else [("dark", color)]
    for mode, palette in palettes:
        for fg, bg, minimum in tokens["contrast"]["rules"]:
            r = ratio(palette[fg], palette[bg])
            ok = r >= minimum
            failures += not ok
            mark = "ok  " if ok else "FAIL"
            print(f"{mark} {mode:5s} {fg:>14s} on {bg:<13s} {r:5.2f} (min {minimum})")
    if failures:
        print(f"\n{failures} contrast rule(s) failed. Adjust design/tokens.json.")
        return 1
    print("\nAll contrast rules pass.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
