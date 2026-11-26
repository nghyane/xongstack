#!/usr/bin/env python3
"""Records a GIF of the desktop app while running xdotool steps (Linux + Xvfb).

    Xvfb :150 -screen 0 2400x1600x24 &
    DISPLAY=:150 APP_REDUCE_MOTION=0 cargo run -p app_desktop -- --scenario default &
    DISPLAY=:150 python3 -I tools/capture-motion.py out.gif "mousemove 448 425 click 1" "sleep 0.6"

Each step is an xdotool command, "type <text>" or "sleep N". Frames are grabbed continuously
(~30-50 fps under Xvfb) and cropped to the app window: the first visible window of the
`app_desktop` process. Then open the GIF and look at it frame by frame.
"""
import os
import subprocess
import sys
import threading
import time

from PIL import ImageGrab

DISPLAY = os.environ.get("DISPLAY") or sys.exit("set DISPLAY to the Xvfb display (e.g. :150)")


def window_box():
    run = lambda *a: subprocess.run(["xdotool", *a], capture_output=True, text=True).stdout
    pids = subprocess.run(["pgrep", "-x", "app_desktop"], capture_output=True, text=True).stdout.split()
    wids = [w for pid in pids for w in run("search", "--onlyvisible", "--pid", pid).split()]
    if not wids:
        sys.exit(f"no app_desktop window on {DISPLAY}: start the app first (see the top of this file)")
    wid = wids[0]
    geo = run("getwindowgeometry", "--shell", wid)
    g = dict(line.split("=") for line in geo.split())
    x, y, w, h = int(g["X"]), int(g["Y"]), int(g["WIDTH"]), int(g["HEIGHT"])
    return (x, y, x + w, y + h)


def main():
    out, steps = sys.argv[1], sys.argv[2:]
    box = window_box()
    frames, stamps, stop = [], [], threading.Event()

    def grab():
        while not stop.is_set():
            frames.append(ImageGrab.grab(bbox=box, xdisplay=DISPLAY))
            stamps.append(time.monotonic())

    t = threading.Thread(target=grab)
    t.start()
    time.sleep(0.2)
    for step in steps:
        if step.startswith("sleep"):
            time.sleep(float(step.split()[1]))
        elif step.startswith("type "):
            # Keep the text as one argument so spaces survive.
            subprocess.run(["xdotool", "type", "--delay", "35", step[5:]])
        else:
            subprocess.run(["xdotool", *step.split()])
    time.sleep(0.2)
    stop.set()
    t.join()

    durations = [int((b - a) * 1000) for a, b in zip(stamps, stamps[1:])] + [400]
    small = [f.convert("P", palette=1, colors=128) for f in frames]  # ADAPTIVE palette
    small[0].save(out, save_all=True, append_images=small[1:], duration=durations, loop=0, optimize=True)
    fps = len(frames) / (stamps[-1] - stamps[0])
    print(f"{out}: {len(frames)} frames, {fps:.0f} fps")


if __name__ == "__main__":
    main()
