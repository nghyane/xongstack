#!/usr/bin/env python3
"""Fails if any bundled font (design/fonts/**.ttf, Android res/font) lacks Vietnamese
glyphs. A missing glyph silently falls back to another font mid-word ("Việc" in two
typefaces). Needs fontTools:  pip install fonttools

    python3 -I scripts/check-fonts.py
"""
import pathlib
import sys

from fontTools.ttLib import TTFont

ROOT = pathlib.Path(__file__).resolve().parent.parent
VIETNAMESE = (
    "ĐđƠơƯưĂăÂâÊêÔô"
    "ẠạẢảẤấẦầẨẩẪẫẬậẮắẰằẲẳẴẵẶặẸẹẺẻẼẽẾếỀềỂểỄễỆệỈỉỊịỌọỎỏỐốỒồỔổỖỗỘộ"
    "ỚớỜờỞởỠỡỢợỤụỦủỨứỪừỬửỮữỰựỲỳỴỵỶỷỸỹ"
    "ÀàÁáÃãÈèÉéÌìÍíĨĩÒòÓóÕõÙùÚúŨũÝý"
)


def main() -> int:
    fonts = sorted(ROOT.glob("design/fonts/**/*.ttf")) + sorted(
        ROOT.glob("apps/android/app/src/main/res/font/*.ttf")
    )
    failures = 0
    for path in fonts:
        cmap = TTFont(path).getBestCmap()
        missing = [c for c in VIETNAMESE if ord(c) not in cmap]
        status = "ok  " if not missing else "FAIL"
        failures += bool(missing)
        extra = f" missing {len(missing)}: {''.join(missing[:20])}" if missing else ""
        print(f"{status} {path.relative_to(ROOT)}{extra}")
    if failures:
        print(f"\n{failures} font(s) lack Vietnamese glyphs.")
        return 1
    print(f"\nAll {len(fonts)} fonts cover Vietnamese ({len(VIETNAMESE)} glyphs checked).")
    return 0


if __name__ == "__main__":
    sys.exit(main())
