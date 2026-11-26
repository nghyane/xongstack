#!/usr/bin/env python3
"""Measures how a surface's edges are drawn in a screenshot (reference or our app).

Give a point INSIDE a surface; the tool walks up, down and left until the fill
changes and prints the fill, the stroke pixels and what lies outside. Use it on the
reference BEFORE designing, then on our render to compare.

    python3 -I tools/measure-surface.py shot.png 700 193 [--scale 3]

Reading the output:
    stroke lighter on top, darker at the bottom, nothing outside  -> gradient hairline
    gradual ramp outside the edge                                 -> drop shadow
    lighter/darker band just inside the edge                      -> inner light/shadow
"""
import sys

from PIL import Image


def walk(im, x, y, dx, dy, steps=60):
    fill = im.getpixel((x, y))
    out = []
    for i in range(1, steps):
        px = im.getpixel((x + dx * i, y + dy * i))
        out.append(px)
    # first index where the pixel differs from the fill by more than 2
    edge = next((i for i, p in enumerate(out) if max(abs(a - b) for a, b in zip(p, fill)) > 2), None)
    return fill, edge, out


def main():
    path, x, y = sys.argv[1], int(sys.argv[2]), int(sys.argv[3])
    scale = int(sys.argv[sys.argv.index("--scale") + 1]) if "--scale" in sys.argv else 1
    im = Image.open(path).convert("RGB")
    for name, dx, dy in (("top", 0, -1), ("bottom", 0, 1), ("left", -1, 0)):
        fill, edge, px = walk(im, x, y, dx, dy, steps=400)
        if edge is None:
            print(f"{name:6s}: no edge found")
            continue
        band = px[edge : edge + 6 * scale]
        print(f"{name:6s}: fill {fill[0]:3d} | edge+0..{6 * scale}: " + " ".join(str(p[0]) for p in band))


if __name__ == "__main__":
    main()
