#!/usr/bin/env python3
"""Guards the "edges are made of light" rule (docs/LESSONS.md G) in screen code.

Screens must use the depth helpers (raised / floating / well / etched divider /
focus ring) instead of solid strokes. Allowed exception: the checkbox ring, which
must keep a 3:1 boundary (WCAG 1.4.11) — mark such lines with `edge-ok`.

    python3 -I scripts/check-edges.py
"""
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
RULES = {
    # The depth helpers themselves: the previous fix only scanned screens and missed
    # hairlines hidden inside raised()/floating()/accent_raised().
    "apps/desktop/src/theme.rs": [
        (r"\.border_\d\(\)|\.border_color\(", "depth helpers draw edges with light (shadows), never strokes"),
        (r"spread_radius: px\(3\.\)", "focus is a soft glow (tokens focusGlow), not a crisp ring"),
    ],
    "apps/ios/Sources/Other/DesignSystem.swift": [
        (r"strokeBorder\(\s*$|strokeBorder\(LinearGradient|strokeBorder\(Color\.white", "depth helpers draw edges with light (inner shadows), never strokes"),
    ],
    "apps/android/app/src/main/kotlin/**/designsystem/Depth.kt": [
        (r"\.border\(", "depth helpers draw edges with light (inner/drop shadows), never strokes"),
        (r"alpha = if \(enabled\) 1f else 0\.", "disabled = recessed (well), not a faded enabled control"),
    ],
    "apps/desktop/src/*_screen.rs": [
        (r"\.border_[trbl]_1\(\)", "one-sided solid stroke; use etched_divider / etched_edge_vertical"),
        (r"border_color\(p\.border\)", "solid hairline; use raised() outline or etched_divider"),
        (r"border_color\(p\.accent", "focus must be a ring (raised_with_ring), not a recolored outline"),
        (r"\.shadow_(xs|sm|md|lg|xl)\(\)", "generic shadow; use raised()/floating() tokens"),
        (r"opacity\(0\.[3-5]\d*\)\.cursor_default", "disabled = recessed(), not a faded enabled control"),
    ],
    "apps/ios/Sources/Screens/**/*.swift": [
        (r"DS\.Colors\.border\b", "solid hairline; use dsRaised / etched divider tone"),
        (r"\.stroke\(composerBorder,", "focus must be a ring, not a recolored outline"),
    ],
    "apps/android/app/src/main/kotlin/**/todolist/*.kt": [
        (r"HorizontalDivider\(", "use EtchedDivider(inset = …)"),
        (r"border\([^)]*c\.border\b", "solid hairline; use raised()/well()/EtchedDivider"),
        (r"alpha = if \(enabled\) 1f else 0\.4", "disabled = recessed, not a faded enabled control"),
    ],
}


def main() -> int:
    problems = []
    for pattern, rules in RULES.items():
        for path in sorted(ROOT.glob(pattern)):
            for n, line in enumerate(path.read_text().splitlines(), 1):
                if "edge-ok" in line or line.strip().startswith(("//", "///")):
                    continue
                for regex, why in rules:
                    if re.search(regex, line):
                        problems.append(f"{path.relative_to(ROOT)}:{n}: {why}\n    {line.strip()}")
    for p in problems:
        print(p)
    if problems:
        print(f"\n{len(problems)} edge rule violation(s). See docs/LESSONS.md section G.")
        return 1
    print("Edge rules OK (no solid strokes in screens).")
    return 0


if __name__ == "__main__":
    sys.exit(main())
