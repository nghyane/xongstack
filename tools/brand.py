#!/usr/bin/env python3
"""Renders the brand assets of "xong" from design/tokens.json and the bundled font.

    python3 -I tools/brand.py        # writes design/brand/*

Outputs (re-run after changing a brand token; never edit the files by hand):
    mark.svg               the done dot (lime circle + check), 24 viewBox
    app-icon.svg           app icon: ink squircle + done dot
    app-icon-1024.png      app icon, rounded, transparent corners (Play listing, docs)
    app-icon-ios-1024.png  square, opaque (iOS AppIcon: the system rounds it; App Store
                           rejects transparency) — also copied into the iOS asset catalog
    wordmark-light.png     done dot + "xong" on light
    wordmark-dark.png      done dot + "xong" on dark
    brand-sheet.png        one-page overview: logo, icon, colours, type, voice
Needs Pillow.
"""
import json
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "design" / "brand"
TOKENS = json.loads((ROOT / "design" / "tokens.json").read_text())
LIGHT, DARK = TOKENS["theme"]["light"], TOKENS["theme"]["dark"]
FONT = ROOT / "design" / "fonts" / "BeVietnamPro"
SS = 4  # supersampling for anti-aliasing

BRAND, ON_BRAND = LIGHT["brand"], LIGHT["onBrand"]
INK = "#0A0A0B"
# Lucide "check": M20 6 9 17l-5-5 in a 24 box, stroke 2, round caps/joins.
CHECK = [(20, 6), (9, 17), (4, 12)]


def rgb(hex_color):
    h = hex_color.lstrip("#")
    return tuple(int(h[i:i + 2], 16) for i in (0, 2, 4))


def font(weight, size):
    return ImageFont.truetype(str(FONT / f"BeVietnamPro-{weight}.ttf"), size)


def done_dot(draw, cx, cy, d, fill, ink):
    """Circle of diameter d with the check at 60% of it (as BrandMark in crates/ui)."""
    r = d / 2
    draw.ellipse((cx - r, cy - r, cx + r, cy + r), fill=rgb(fill))
    s = d * 0.6 / 24  # icon box is 60% of the dot
    ox, oy = cx - 12 * s, cy - 12 * s
    pts = [(ox + x * s, oy + y * s) for x, y in CHECK]
    w = max(1, round(2 * s))
    draw.line(pts, fill=rgb(ink), width=w, joint="curve")
    for x, y in (pts[0], pts[-1]):
        draw.ellipse((x - w / 2, y - w / 2, x + w / 2, y + w / 2), fill=rgb(ink))


def canvas(w, h, bg):
    img = Image.new("RGB", (w * SS, h * SS), rgb(bg))
    return img, ImageDraw.Draw(img)


def finish(img, path):
    w, h = img.size
    img.resize((w // SS, h // SS), Image.LANCZOS).save(path)


def app_icon(size=1024, square=False):
    img = Image.new("RGBA", (size * SS, size * SS), (0, 0, 0, 0) if not square else rgb(INK) + (255,))
    d = ImageDraw.Draw(img)
    S = size * SS
    if not square:
        d.rounded_rectangle((0, 0, S - 1, S - 1), radius=S * 0.225, fill=rgb(INK))
    done_dot(d, S / 2, S / 2, S * 0.52, BRAND, ON_BRAND)
    return img.resize((size, size), Image.LANCZOS)


def wordmark(bg, fill, ink, text_color, path):
    h, pad = 120, 40
    f = font("SemiBold", 64 * SS)
    tw = ImageDraw.Draw(Image.new("RGB", (1, 1))).textlength("xong", font=f) / SS
    img, d = canvas(int(pad * 2 + 72 + 20 + tw), h, bg)
    done_dot(d, (pad + 36) * SS, h / 2 * SS, 72 * SS, fill, ink)
    d.text(((pad + 72 + 20) * SS, h / 2 * SS), "xong", font=f, fill=rgb(text_color), anchor="lm")
    finish(img, path)


def svgs():
    check = "M20 6 9 17l-5-5"
    (OUT / "mark.svg").write_text(
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><circle cx="12" cy="12" r="12" fill="{BRAND}"/>'
        f'<path d="{check}" transform="translate(4.8 4.8) scale(0.6)" fill="none" stroke="{ON_BRAND}" stroke-width="2" '
        f'stroke-linecap="round" stroke-linejoin="round"/></svg>\n'
    )
    # 1024 icon: squircle 22.5% radius, dot 52%, check 60% of the dot.
    dot, s = 532.48, 532.48 * 0.6 / 24
    o = 512 - 12 * s
    (OUT / "app-icon.svg").write_text(
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024"><rect width="1024" height="1024" rx="230.4" fill="{INK}"/>'
        f'<circle cx="512" cy="512" r="{dot / 2:.2f}" fill="{BRAND}"/>'
        f'<path d="{check}" transform="translate({o:.2f} {o:.2f}) scale({s:.4f})" fill="none" stroke="{ON_BRAND}" stroke-width="2" '
        f'stroke-linecap="round" stroke-linejoin="round"/></svg>\n'
    )


def sheet(path):
    W, H = 1600, 1000
    img, d = canvas(W, H, LIGHT["surface"])
    t = lambda x, y, s, txt, weight="Regular", color=LIGHT["text"], anchor="la": d.text(
        (x * SS, y * SS), txt, font=font(weight, s * SS), fill=rgb(color), anchor=anchor)
    t(80, 70, 15, "XONG · NHẬN DIỆN THƯƠNG HIỆU", "SemiBold", LIGHT["textSecondary"])
    t(80, 100, 56, "Việc gì cũng xong.", "SemiBold")
    t(80, 180, 20, "Minimal, đơn sắc; màu chanh chỉ xuất hiện ở khoảnh khắc “xong”.", "Regular", LIGHT["textSecondary"])

    # Logo on light and dark
    d.rounded_rectangle((80 * SS, 250 * SS, 560 * SS, 450 * SS), radius=24 * SS, fill=rgb(LIGHT["canvas"]))
    done_dot(d, 160 * SS, 350 * SS, 72 * SS, LIGHT["done"], LIGHT["onDone"])
    t(216, 350, 64, "xong", "SemiBold", LIGHT["text"], "lm")
    d.rounded_rectangle((600 * SS, 250 * SS, 1080 * SS, 450 * SS), radius=24 * SS, fill=rgb(DARK["surface"]))
    done_dot(d, 680 * SS, 350 * SS, 72 * SS, DARK["done"], DARK["onDone"])
    t(736, 350, 64, "xong", "SemiBold", DARK["text"], "lm")
    # App icon
    icon = app_icon(200).resize((200 * SS, 200 * SS), Image.LANCZOS)
    img.paste(icon, (1160 * SS, 250 * SS), icon)
    t(1400, 300, 15, "Icon ứng dụng", "SemiBold")
    t(1400, 326, 15, "Nền mực, chấm xong", "Regular", LIGHT["textSecondary"])

    # Colours
    t(80, 510, 15, "MÀU", "SemiBold", LIGHT["textSecondary"])
    swatches = [
        ("Chanh", BRAND, ON_BRAND, "brand"),
        ("Mực", INK, "#FFFFFF", "accent tối"),
        ("Xong · sáng", LIGHT["done"], LIGHT["onDone"], "done"),
        ("Xong · tối", DARK["done"], DARK["onDone"], "done"),
        ("Giấy", LIGHT["canvas"], LIGHT["text"], "canvas"),
        ("Sao", LIGHT["star"], "#FFFFFF", "star"),
        ("Lỗi", LIGHT["danger"], "#FFFFFF", "danger"),
    ]
    for i, (name, fill, ink, role) in enumerate(swatches):
        x = 80 + i * 205
        d.rounded_rectangle((x * SS, 540 * SS, (x + 185) * SS, 660 * SS), radius=16 * SS, fill=rgb(fill),
                            outline=rgb(LIGHT["border"]), width=SS)
        t(x + 16, 560, 17, name, "SemiBold", ink)
        t(x + 16, 630, 13, fill.upper(), "Regular", ink)
        t(x, 672, 13, role, "Regular", LIGHT["textSecondary"])

    # Type
    t(80, 740, 15, "CHỮ · BE VIETNAM PRO", "SemiBold", LIGHT["textSecondary"])
    t(80, 770, 40, "Tất cả việc hôm nay", "SemiBold")
    t(80, 830, 20, "Đọc kiến trúc Element X · Viết Rust core trước", "Regular")
    t(80, 864, 15, "Regular 400 · Medium 500 · SemiBold 600 · đủ dấu tiếng Việt", "Medium", LIGHT["textSecondary"])

    # Voice
    t(1000, 740, 15, "GIỌNG VĂN · NGẮN, ẤM, DỨT KHOÁT", "SemiBold", LIGHT["textSecondary"])
    for i, line in enumerate(["Việc gì tiếp theo?", "Còn 3 việc · xong 1", "Xong hết rồi. Nghỉ tay chút đi.",
                              "Tick một việc — nhẹ cả người."]):
        t(1000, 772 + i * 34, 20, line, "Regular")
    finish(img, path)


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    svgs()
    app_icon(1024).save(OUT / "app-icon-1024.png")
    ios = app_icon(1024, square=True).convert("RGB")
    ios.save(OUT / "app-icon-ios-1024.png")
    ios.save(ROOT / "apps" / "ios" / "Resources" / "Assets.xcassets" / "AppIcon.appiconset" / "AppIcon.png")
    wordmark(LIGHT["surface"], LIGHT["done"], LIGHT["onDone"], LIGHT["text"], OUT / "wordmark-light.png")
    wordmark(DARK["surface"], DARK["done"], DARK["onDone"], DARK["text"], OUT / "wordmark-dark.png")
    sheet(OUT / "brand-sheet.png")
    for p in sorted(OUT.iterdir()):
        print(f"wrote {p.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
