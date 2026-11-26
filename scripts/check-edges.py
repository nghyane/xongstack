#!/usr/bin/env python3
"""Guards the surface rule measured from the reference (tokens.json `surface`,
docs/LESSONS.md H): raised = flat fill + one 1pt stroke (gradient top→bottom);
ghost = transparent + 1pt hairline; NO drop shadows, NO inner shadows, NO glow,
NO gradient fills on surfaces, NO "disabled = lower opacity".

The checkbox ring (2px borderStrong, WCAG 1.4.11) is allowed. Mark any other
deliberate exception with `edge-ok`.

    python3 -I scripts/check-edges.py
"""
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
NO_SHADOW = "surfaces have no shadows/inner light/glow (measured reference)"
RULES = {
    "apps/desktop/src/theme.rs": [
        (r"BoxShadow|\.shadow\(|inset: true", NO_SHADOW),
    ],
    "apps/desktop/src/*_screen.rs": [
        (r"BoxShadow|\.shadow\(|\.shadow_(xs|sm|md|lg|xl)\(\)", NO_SHADOW),
        (r"linear_gradient", "no gradient fills on surfaces; strokes come from theme::frame"),
        (r"border_color\(p\.border\)", "hairlines use the `hairline` token (ghost / hairline_divider)"),
        (r"\.border_[trbl]_1\(\)(?!.*hairline)", "one-sided strokes must use the hairline token"),
        (r"opacity\(0\.[3-5]\d*\)\.cursor_default", "disabled = primary_disabled() (ghost), not lower opacity"),
        (r"\.bg\(p\.accent\)", "accent is for brand/feature icons/starred/errors, never a fill (tokens roles)"),
    ],
    "apps/ios/Sources/Other/DesignSystem.swift": [
        (r"\.shadow\(", NO_SHADOW),
        (r"glassEffect|\.glassProminent", "reference is flat + hairline, not Liquid Glass"),
    ],
    "apps/ios/Sources/Screens/**/*.swift": [
        (r"\.tint\(DS\.Colors\.accent\)|fill\(DS\.Colors\.accent\)|background\(DS\.Colors\.accent", "accent is never a fill/tint for controls (tokens roles)"),
        (r"\.shadow\(", NO_SHADOW),
        (r"DS\.Colors\.border\b", "hairlines use DS.Colors.hairline"),
    ],
    "apps/android/app/src/main/kotlin/**/designsystem/*.kt": [
        (r"dropShadow|innerShadow|\.shadow\(", NO_SHADOW),
    ],
    "apps/android/app/src/main/kotlin/**/todolist/*.kt": [
        (r"dropShadow|innerShadow|\.shadow\(", NO_SHADOW),
        (r"HorizontalDivider\(", "use HairlineDivider(inset = …)"),
        (r"border\([^)]*c\.border\b", "hairlines use c.hairline"),
        (r"alpha = if \(enabled\) 1f else 0\.", "disabled = ghost, not lower alpha"),
        (r"background\(c\.accent\)", "accent is never a fill (tokens roles)"),
    ],
}


def main() -> int:
    problems = []
    for pattern, rules in RULES.items():
        for path in sorted(ROOT.glob(pattern)):
            for n, line in enumerate(path.read_text().splitlines(), 1):
                stripped = line.strip()
                if "edge-ok" in line or stripped.startswith(("//", "///", "*", "/*")):
                    continue
                for regex, why in rules:
                    if re.search(regex, line):
                        problems.append(f"{path.relative_to(ROOT)}:{n}: {why}\n    {stripped}")
    for p in problems:
        print(p)
    if problems:
        print(f"\n{len(problems)} surface rule violation(s). See docs/LESSONS.md section H.")
        return 1
    print("Surface rules OK (flat fill + 1pt stroke, no shadows/glow).")
    return 0


if __name__ == "__main__":
    sys.exit(main())
