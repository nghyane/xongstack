#!/usr/bin/env python3
"""Measure alignment on a screenshot: for every line of content inside a box, where
the leading glyph sits (centre), where the text starts, where the trailing element ends.
Lines that share a keyline print the same numbers; a stray value is a misalignment.

    python3 -I tools/keylines.py target/snapshots/default.png --box 336 160 1016 500
    python3 -I tools/keylines.py shot.png --box ... --overlay out.png   # draw the keylines

x values are relative to the box's left edge (trailing: distance from the right edge).
Expected (docs/DESIGN.md): leading centre = 1 + INSET + LEADING/2 = 27, text = 1 + 48 = 49
(1 = the surface's stroke), trailing box end >= TRAILING_INSET.
"""
import argparse
from collections import Counter

from PIL import Image, ImageDraw

THRESHOLD = 40  # ink = this far (max channel difference) from the box's background
GAP = 7         # px of background that separates two elements on a line
TOLERANCE = 1   # px
EDGE = 10       # ignore ink this close to the box sides: surface strokes, not content


RUN = 0.6       # a horizontal ink run over this share of the box width is a stroke, not content
CURVE = 26      # rounded ends of such a stroke reach this far in from the box sides


BG = (0, 0, 0)  # set per box in main(): the most common colour, i.e. the surface


def ink(img, x, y):
    p = img.getpixel((x, y))
    return max(abs(p[i] - BG[i]) for i in range(3)) > THRESHOLD


def stroke_mask(img, x0, y0, x1, y1):
    """Pixels that belong to surface strokes: long horizontal runs and their rounded ends."""
    long_rows = set()
    for y in range(y0, y1):
        run = 0
        for x in range(x0, x1):
            run = run + 1 if ink(img, x, y) else 0
            if run >= RUN * (x1 - x0):
                long_rows.add(y)
                break
    def masked(x, y):
        if y in long_rows:
            return True
        near = any(abs(y - r) <= 12 for r in long_rows)
        return near and (x < x0 + CURVE or x >= x1 - CURVE)
    return masked


def lines(img, x0, y0, x1, y1, masked):
    """Horizontal bands of rows that contain ink (ignoring 1px strokes at the box edge)."""
    out, start = [], None
    for y in range(y0, y1):
        has = any(ink(img, x, y) and not masked(x, y) for x in range(x0 + EDGE, x1 - EDGE))
        if has and start is None:
            start = y
        elif not has and start is not None:
            if y - start >= 5:
                out.append((start, y))
            start = None
    return out


def clusters(img, x0, x1, ya, yb, masked):
    xs = sorted({x for y in range(ya, yb) for x in range(x0 + EDGE, x1 - EDGE) if ink(img, x, y) and not masked(x, y)})
    out = []
    for x in xs:
        if out and x - out[-1][1] <= GAP:
            out[-1][1] = x
        else:
            out.append([x, x])
    return out


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("png")
    ap.add_argument("--box", nargs=4, type=int, metavar=("X0", "Y0", "X1", "Y1"), required=True)
    ap.add_argument("--overlay")
    a = ap.parse_args()
    img = Image.open(a.png).convert("RGB")
    x0, y0, x1, y1 = a.box
    global BG
    region = img.crop((x0, y0, x1, y1))
    pixels = region.get_flattened_data() if hasattr(region, "get_flattened_data") else region.getdata()
    BG = Counter(pixels).most_common(1)[0][0]
    masked = stroke_mask(img, x0, y0, x1, y1)
    rows = []
    for ya, yb in lines(img, x0, y0, x1, y1, masked):
        cl = clusters(img, x0, x1, ya, yb, masked)
        if not cl:
            continue
        lead = cl[0]
        text = cl[1] if len(cl) > 1 and lead[1] - lead[0] <= 24 else lead
        has_lead = text is not lead
        rows.append({
            "y": ya,
            "lead": (lead[0] + lead[1]) / 2 - x0 if has_lead else None,
            "text": text[0] - x0,
            "trail": x1 - cl[-1][1] if len(cl) > 1 else None,
        })
    print(f"{'y':>5} {'lead centre':>12} {'text start':>11} {'trail end':>10}")
    for r in rows:
        f = lambda v: f"{v:>.1f}" if isinstance(v, float) else ("-" if v is None else str(v))
        print(f"{r['y']:>5} {f(r['lead']):>12} {f(r['text']):>11} {f(r['trail']):>10}")
    for key in ("lead", "text"):
        values = Counter(round(r[key]) for r in rows if r[key] is not None)
        # Glyph side bearings differ by ~1px ("H" vs "V"): treat neighbours as one keyline.
        groups = []
        for v in sorted(values):
            if groups and v - groups[-1][-1] <= TOLERANCE:
                groups[-1].append(v)
            else:
                groups.append([v])
        print(f"{key}: {dict(values)}" + ("" if len(groups) <= 1 else f"   <- {len(groups)} keylines"))
    if a.overlay:
        out = img.copy()
        d = ImageDraw.Draw(out)
        for key, colour in (("lead", (80, 160, 255)), ("text", (215, 89, 49))):
            for v in {round(r[key]) for r in rows if r[key] is not None}:
                d.line([(x0 + v, y0), (x0 + v, y1)], fill=colour)
        out.save(a.overlay)


if __name__ == "__main__":
    main()
