#!/usr/bin/env python3
"""Checks the design *data* (design/tokens.json and fonts). Code is not policed here:
screens cannot reach colours at all (see docs/ARCHITECTURE.md), so the only things
left to verify are the inputs the design system is built from.

    python3 -I scripts/check-design.py

1. generated   tokens (Rust/Swift/Kotlin) match tokens.json; icons match design/icons
2. contrast    every pair in `contrast.rules` meets its WCAG minimum, in every theme
3. fonts       bundled fonts cover Vietnamese (skipped without `pip install fonttools`)
"""
import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TOKENS = json.loads((ROOT / "design" / "tokens.json").read_text())
VIETNAMESE = (
    "ĐđƠơƯưĂăÂâÊêÔô"
    "ẠạẢảẤấẦầẨẩẪẫẬậẮắẰằẲẳẴẵẶặẸẹẺẻẼẽẾếỀềỂểỄễỆệỈỉỊịỌọỎỏỐốỒồỔổỖỗỘộ"
    "ỚớỜờỞởỠỡỢợỤụỦủỨứỪừỬửỮữỰựỲỳỴỵỶỷỸỹ"
    "ÀàÁáÃãÈèÉéÌìÍíĨĩÒòÓóÕõÙùÚúŨũÝý"
)


def generated():
    out = []
    for script in ("gen-tokens.py", "gen-icons.py"):
        r = subprocess.run([sys.executable, "-I", str(ROOT / "scripts" / script), "--check"], capture_output=True, text=True)
        if r.returncode:
            out.append((r.stdout + r.stderr).strip() or f"{script}: generated files are stale")
    return out


def luminance(hex_color):
    h = hex_color.lstrip("#")
    c = [int(h[i:i + 2], 16) / 255 for i in (0, 2, 4)]
    lin = [v / 12.92 if v <= 0.03928 else ((v + 0.055) / 1.055) ** 2.4 for v in c]
    return 0.2126 * lin[0] + 0.7152 * lin[1] + 0.0722 * lin[2]


def contrast():
    out = []
    for theme, color in TOKENS["theme"].items():
        if theme.startswith("$"):
            continue
        for fg, bg, minimum in TOKENS["contrast"]["rules"]:
            a, b = luminance(color[fg][:7]), luminance(color[bg][:7])
            ratio = (max(a, b) + 0.05) / (min(a, b) + 0.05)
            if ratio < minimum:
                out.append(f"{theme}: {fg} on {bg}: {ratio:.2f} < {minimum}")
    return out


def fonts():
    try:
        from fontTools.ttLib import TTFont
    except ImportError:
        return None
    out = []
    paths = sorted(ROOT.glob("design/fonts/**/*.ttf")) + sorted(ROOT.glob("apps/android/app/src/main/res/font/*.ttf"))
    for path in paths:
        cmap = TTFont(path).getBestCmap()
        missing = "".join(c for c in VIETNAMESE if ord(c) not in cmap)
        if missing:
            out.append(f"{path.relative_to(ROOT)} lacks {len(missing)} glyphs: {missing[:20]}")
    return out


def main():
    failed = 0
    for name, check in [("generated", generated), ("contrast", contrast), ("fonts", fonts)]:
        problems = check()
        if problems is None:
            print(f"skip {name} (pip install fonttools)")
            continue
        print(f"{'ok  ' if not problems else 'FAIL'} {name}")
        for p in problems:
            print(f"     {p}")
        failed += bool(problems)
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    main()
