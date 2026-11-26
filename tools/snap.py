#!/usr/bin/env python3
"""Screenshot every desktop scenario (and the component gallery) headlessly.

    python3 -I tools/snap.py                 # all scenarios + gallery, light and dark
    python3 -I tools/snap.py default toast   # only these
    python3 -I tools/snap.py --theme dark    # one theme
    python3 -I tools/snap.py --compare DIR   # also diff against approved PNGs in DIR

Output: `<name>-<theme>.png` per scenario, `index.png` (contact sheet) and, with --compare,
`diff-<name>.png` for every scenario whose pixels changed. Exit code 1 if any differ.

Each scenario runs in its own Xvfb (window at top-left, pointer outside it), with
APP_REDUCE_MOTION=1 and fixed scenario data, so runs are deterministic. To compare, copy the
approved PNGs elsewhere first: comparing against --out would compare each image with itself.
Needs: Xvfb, xdotool, Pillow (python3-pil).
"""
import argparse
import os
import subprocess
import sys
import time
from pathlib import Path

from PIL import Image, ImageChops, ImageDraw, ImageGrab

ROOT = Path(__file__).resolve().parent.parent
BIN = ROOT / "target" / "debug" / "app_desktop"
SETTLE_S = 2.5  # > settle (2 x slow) + fonts/first frames


def scenarios():
    out = subprocess.run([str(BIN), "--list"], capture_output=True, text=True, check=True).stdout
    rows = []
    for line in out.splitlines():
        name, size, *_ = line.split(None, 2)
        w, h = (int(float(v)) for v in size.split("x"))
        rows.append((name, w, h))
    return rows


def window_origin(title, env):
    """Where X actually put the window (without a window manager it is not exactly 0,0)."""
    try:
        wid = subprocess.run(["xdotool", "search", "--name", f"^{title}$"], env=env, capture_output=True, text=True,
                             timeout=5).stdout.split()[0]
        geo = subprocess.run(["xdotool", "getwindowgeometry", "--shell", wid], env=env, capture_output=True,
                             text=True, timeout=5).stdout
        g = dict(line.split("=", 1) for line in geo.split())
        return int(g["X"]), int(g["Y"])
    except (IndexError, KeyError, ValueError, OSError, subprocess.SubprocessError):
        return 0, 0


def snap(name, theme, w, h, display, out):
    # Screen is 2x the window: the pointer starts at screen centre, i.e. just outside the
    # window (top-left), so no row is hovered. The grab is cropped back to the window.
    xvfb = subprocess.Popen(["Xvfb", f":{display}", "-screen", "0", f"{2 * w + 2}x{2 * h + 2}x24", "-nolisten", "tcp"],
                            stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    env = dict(os.environ, DISPLAY=f":{display}", APP_REDUCE_MOTION="1")
    env.pop("WAYLAND_DISPLAY", None)
    app = None
    try:
        time.sleep(0.5)
        args = (["--gallery"] if name == "gallery" else ["--scenario", name]) + ["--theme", theme]
        app = subprocess.Popen([str(BIN), *args], env=env, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE)
        time.sleep(SETTLE_S)
        if app.poll() is not None:
            raise RuntimeError(f"{name}: app exited\n{app.stderr.read().decode()[-2000:]}")
        x, y = window_origin("Gallery" if name == "gallery" else name, env)
        img = ImageGrab.grab(xdisplay=f":{display}").convert("RGB").crop((x, y, x + w, y + h))
        img.save(out)
        return img
    finally:
        if app and app.poll() is None:
            app.terminate()
            app.wait(5)
        xvfb.terminate()
        xvfb.wait(5)


def contact_sheet(shots, path, thumb_w=440):
    cols = 3
    thumbs = []
    for name, img in shots:
        t = img.copy()
        t.thumbnail((thumb_w, 720))
        thumbs.append((name, t))
    grid = [thumbs[i:i + cols] for i in range(0, len(thumbs), cols)]
    heights = [max(t.height for _, t in row) + 34 for row in grid]
    sheet = Image.new("RGB", (cols * (thumb_w + 16) + 16, sum(heights) + 16), (24, 24, 26))
    d = ImageDraw.Draw(sheet)
    y = 16
    for row, h in zip(grid, heights):
        for c, (name, t) in enumerate(row):
            x = 16 + c * (thumb_w + 16)
            d.text((x, y), name, fill=(220, 215, 205))
            sheet.paste(t, (x, y + 18))
        y += h
    sheet.save(path)


def compare(name, img, baseline_dir, out_dir):
    ref_path = Path(baseline_dir) / f"{name}.png"
    if not ref_path.exists():
        return f"{name}: no baseline"
    ref = Image.open(ref_path).convert("RGB")
    if ref.size != img.size:
        return f"{name}: size {img.size} != baseline {ref.size}"
    diff = ImageChops.difference(ref, img)
    bbox = diff.getbbox()
    if not bbox:
        return None
    changed = sum(1 for px in diff.getdata() if max(px) > 8)
    if changed == 0:
        return None
    mask = diff.convert("L").point(lambda v: 255 if v > 8 else 0)
    overlay = img.copy()
    overlay.paste((215, 89, 49), mask=mask)
    overlay.save(out_dir / f"diff-{name}.png")
    return f"{name}: {changed} px changed in {bbox}"


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("names", nargs="*", help="scenario names (default: all)")
    ap.add_argument("--out", default=str(ROOT / "target" / "snapshots"))
    ap.add_argument("--compare", metavar="DIR", help="approved PNGs to diff against")
    ap.add_argument("--theme", choices=["light", "dark", "both"], default="both")
    ap.add_argument("--no-build", action="store_true")
    a = ap.parse_args()

    if not a.no_build:
        subprocess.run(["cargo", "build", "-q", "-p", "app_desktop"], cwd=ROOT, check=True)
    out = Path(a.out)
    if a.compare and Path(a.compare).resolve() == out.resolve():
        sys.exit("--compare DIR must not be the output folder (each new image would overwrite its baseline)")
    out.mkdir(parents=True, exist_ok=True)

    todo = [s for s in scenarios() if not a.names or s[0] in a.names]
    unknown = set(a.names) - {s[0] for s in todo}
    if unknown:
        sys.exit(f"unknown scenario(s): {', '.join(sorted(unknown))} (see app_desktop --list)")

    themes = ["light", "dark"] if a.theme == "both" else [a.theme]
    shots, problems = [], []
    display = 140
    for name, w, h in todo:
        for theme in themes:
            key = f"{name}-{theme}"
            img = snap(name, theme, w, h, display, out / f"{key}.png")
            display += 1
            shots.append((key, img))
            print(f"  {key:<28} {w}x{h}  -> {out / (key + '.png')}")
            if a.compare:
                msg = compare(key, img, a.compare, out)
                if msg:
                    problems.append(msg)
    if len(shots) > 1:
        contact_sheet(shots, out / "index.png")
        print(f"  contact sheet          -> {out / 'index.png'}")
    for p in problems:
        print("  DIFF", p)
    sys.exit(1 if problems else 0)


if __name__ == "__main__":
    main()
