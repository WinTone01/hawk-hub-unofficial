"""README görselleri: banner, vitrin, özellik kartları, renk seçenekleri, mimari ve simge.

python3 make.py <repo> <art-dizini>
"""
import math, os, random, re, subprocess, sys, tempfile
from PIL import Image, ImageDraw, ImageFilter, ImageFont

REPO, ART = sys.argv[1], sys.argv[2]
OUT = os.path.join(REPO, "docs")
FONTS = os.path.join(REPO, "hub/assets/fonts")
SS = 2  # süper örnekleme

BG = (6, 6, 8)
CARD = (14, 14, 19)
FILL = (22, 22, 29)
LINE = (29, 29, 38)
TEXT = (244, 244, 246)
TEXT2 = (139, 139, 145)
TEXT3 = (94, 94, 100)
ACCENT = (155, 123, 255)
SEL = (38, 27, 69)
INK = (183, 163, 255)


def font(w, size):
    name = {"r": "Inter-Regular", "m": "Inter-Medium", "s": "Inter-SemiBold", "b": "Inter-Bold", "d": "InterDisplay-Bold", "mono": "JetBrainsMono-Medium"}[w]
    return ImageFont.truetype(os.path.join(FONTS, name + ".ttf"), int(size * SS))


ICONS = dict(re.findall(r'\("([a-z-]+)", "([^"]+)"\)', open(os.path.join(REPO, "hub/src/icons.rs")).read()))
# README'ye özel ek ikonlar.
ICONS.update({
    "windows": "M3 5.5l7.5-1v7H3zM12.5 4.2L21 3v8.5h-8.5zM3 12.5h7.5v7L3 18.5zM12.5 12.5H21V21l-8.5-1.2z",
    "linux": "M12 3c-2.2 0-3.5 1.8-3.5 4.5 0 1.6-.6 2.7-1.6 4.2C5.6 13.5 5 15 5 16.5c0 1 .4 1.8 1 2.3M12 3c2.2 0 3.5 1.8 3.5 4.5 0 1.6.6 2.7 1.6 4.2 1.3 1.8 1.9 3.3 1.9 4.8 0 1-.4 1.8-1 2.3M7 19.5c1.2.9 3 1.5 5 1.5s3.8-.6 5-1.5M10.5 8h.01M13.5 8h.01M11 10.5l1 .8 1-.8",
    "box": "M3 7l9-4 9 4v10l-9 4-9-4zM3 7l9 4 9-4M12 11v10",
    "map": "M9 4L3 6v14l6-2 6 2 6-2V4l-6 2zM9 4v14M15 6v14",
    "heart": "M12 20s-7-4.4-9-9a4.8 4.8 0 0 1 9-3 4.8 4.8 0 0 1 9 3c-2 4.6-9 9-9 9z",
    "scale": "M12 3v18M7 21h10M5 7h14M5 7l-3 7a3 3 0 0 0 6 0zM19 7l-3 7a3 3 0 0 0 6 0z",
    "code": "M8 7l-5 5 5 5M16 7l5 5-5 5M14 4l-4 16",
    "shield-check": "M12 3l8 3v6c0 5-3.5 8-8 9-4.5-1-8-4-8-9V6zM9 12l2 2 4-4",
    "download-box": "M12 3v12M7 10l5 5 5-5M4 19h16",
})


def icon(name, size, color):
    svg = f'<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="white" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="{ICONS[name]}"/></svg>'
    with tempfile.TemporaryDirectory() as d:
        p = os.path.join(d, "i.svg")
        open(p, "w").write(svg)
        px = int(size * SS)
        png = subprocess.run(["rsvg-convert", "-w", str(px), "-h", str(px), p], capture_output=True, check=True).stdout
        o = os.path.join(d, "i.png")
        open(o, "wb").write(png)
        m = Image.open(o).convert("RGBA").split()[3]
    im = Image.new("RGBA", m.size, color + (255,))
    im.putalpha(m)
    return im


def canvas(w, h, bg=BG):
    return Image.new("RGBA", (w * SS, h * SS), bg + (255,))


def s(v):
    return int(round(v * SS))


def rrect(img, box, r, fill=None, outline=None, width=1):
    layer = Image.new("RGBA", img.size, (0, 0, 0, 0))
    d = ImageDraw.Draw(layer)
    d.rounded_rectangle([s(v) for v in box], radius=s(r), fill=fill, outline=outline, width=s(width))
    img.alpha_composite(layer)


def text(img, xy, t, f, color, anchor="la"):
    ImageDraw.Draw(img).text((s(xy[0]), s(xy[1])), t, font=f, fill=color, anchor=anchor)


def twidth(t, f):
    return f.getlength(t) / SS


def paste(img, im, xy):
    img.alpha_composite(im, (s(xy[0]), s(xy[1])))


def glow(img, cx, cy, r, color, a):
    layer = Image.new("RGBA", img.size, (0, 0, 0, 0))
    d = ImageDraw.Draw(layer)
    d.ellipse([s(cx - r), s(cy - r), s(cx + r), s(cy + r)], fill=color + (int(255 * a),))
    img.alpha_composite(layer.filter(ImageFilter.GaussianBlur(s(r * 0.45))))


def ascii_field(img, x0, y0, w, h, strength=0.11, seed=3):
    """Uygulamadaki gibi sağ üstten yayılan ASCII doku."""
    ramp = " .,:;-=+*x%#"
    f = font("mono", 10)
    cw, ch = 6.0, 12.0
    cols, rows = int(w / cw) + 1, int(h / ch) + 1
    rnd = random.Random(seed)
    grid = [[rnd.random() for _ in range(cols // 8 + 3)] for _ in range(rows // 4 + 3)]

    def noise(x, y):
        gx, gy = x / 8, y / 4
        xi, yi = int(gx), int(gy)
        fx, fy = gx - xi, gy - yi
        sx, sy = fx * fx * (3 - 2 * fx), fy * fy * (3 - 2 * fy)
        a = grid[yi][xi] + (grid[yi][xi + 1] - grid[yi][xi]) * sx
        b = grid[yi + 1][xi] + (grid[yi + 1][xi + 1] - grid[yi + 1][xi]) * sx
        return a + (b - a) * sy

    layer = Image.new("RGBA", img.size, (0, 0, 0, 0))
    d = ImageDraw.Draw(layer)
    for y in range(rows):
        v = (y + 0.5) / rows
        for x in range(cols):
            u = (x + 0.5) / cols
            dist = math.sqrt((1 - u) ** 2 * 1.1 + v * v * 0.9)
            r = max(0.0, min(1.0, 1 - dist / 0.9))
            r = r * r * (3 - 2 * r)
            t = min(1.0, r * (0.25 + 1.3 * noise(x, y))) ** 1.3
            i = int(round(max(0, min(len(ramp) - 1, t * (len(ramp) - 1) + (rnd.random() - 0.5) * 0.9))))
            if ramp[i] != " ":
                a = int(255 * strength * math.sqrt(r) * 1.6)
                d.text((s(x0 + x * cw), s(y0 + y * ch)), ramp[i], font=f, fill=INK + (min(255, a),))
    img.alpha_composite(layer)


def logo(img, x, y, size):
    """Uygulama simgesi (packaging/hawk-hub.png), gölge payı dahil; görünen kare `size` kadar."""
    im = Image.open(os.path.join(REPO, "packaging", "hawk-hub.png")).convert("RGBA")
    full = size * 1024 / 840
    im = im.resize((s(full), s(full)), Image.LANCZOS)
    paste(img, im, (x - (full - size) / 2, y - (full - size) / 2 - full * 0.008))


def chip(img, x, y, label, selected=False, size=14):
    f = font("m", size)
    w = twidth(label, f) + 26
    h = size * 2.1
    if selected:
        rrect(img, (x, y, x + w, y + h), 7, fill=SEL, outline=ACCENT + (150,), width=1)
    else:
        rrect(img, (x, y, x + w, y + h), 7, fill=FILL, outline=LINE, width=1)
    text(img, (x + 13, y + h / 2), label, f, TEXT if selected else TEXT2, "lm")
    return w


def mouse(name, scale):
    im = Image.open(os.path.join(ART, name)).convert("RGBA")
    return im.resize((s(im.width * scale), s(im.height * scale)), Image.LANCZOS)


def save(img, name):
    w, h = img.width // SS, img.height // SS
    img.resize((w, h), Image.LANCZOS).convert("RGB").save(os.path.join(OUT, name), optimize=True)
    print(name, w, h)


# ── Banner ────────────────────────────────────────────────────────────
def banner():
    W, H = 1600, 560
    img = canvas(W, H)
    ascii_field(img, 560, 0, W - 560, H, 0.12)
    glow(img, 1180, 330, 260, (110, 70, 230), 0.22)
    m = mouse("hero-black.png", 0.78)
    paste(img, m, (1240 - m.width / SS / 2, 300 - m.height / SS / 2))
    logo(img, 96, 112, 64)
    text(img, (96, 214), "Hawk Hub", font("d", 82), TEXT)
    text(img, (100, 306), "Unofficial", font("s", 34), TEXT3)
    text(img, (98, 372), "A native configurator for the Hawk HM220 mouse.", font("r", 22), TEXT2)
    x = 98
    for i, c in enumerate(["Windows", "Linux", "Rust + GPUI", "Open source"]):
        x += chip(img, x, 420, c, i == 2, 15) + 10
    rrect(img, (0.5, 0.5, W - 0.5, H - 0.5), 18, outline=LINE, width=1)
    # Köşeleri yuvarla.
    mask = Image.new("L", img.size, 0)
    ImageDraw.Draw(mask).rounded_rectangle([0, 0, img.width - 1, img.height - 1], radius=s(18), fill=255)
    out = Image.new("RGBA", img.size, (0, 0, 0, 0))
    out.paste(img, (0, 0), mask)
    w, h = W, H
    out.resize((w, h), Image.LANCZOS).save(os.path.join(OUT, "banner.png"), optimize=True)
    print("banner.png", w, h)


# ── Vitrin: ekran görüntüsü, dokulu zeminde pencere gibi ───────────────
def showcase(shot, name, caption=None):
    W, H = 1600, 1020
    img = canvas(W, H, (4, 4, 6))
    # Yatay tarama çizgileri ve ASCII doku: referanstaki koyu, dokulu zemin.
    layer = Image.new("RGBA", img.size, (0, 0, 0, 0))
    d = ImageDraw.Draw(layer)
    for y in range(0, H, 3):
        d.line([(0, s(y)), (img.width, s(y))], fill=(255, 255, 255, 5), width=1)
    img.alpha_composite(layer)
    ascii_field(img, 0, 0, W, H, 0.07, seed=9)
    glow(img, W / 2, 470, 520, (90, 60, 200), 0.16)
    sh = Image.open(os.path.join(OUT, "screenshots", shot)).convert("RGBA")
    sw = 1360
    sh = sh.resize((s(sw), s(sw * sh.height / sh.width)), Image.LANCZOS)
    x, y = (W - sw) / 2, 56
    hgt = sh.height / SS
    # Gölge
    shadow = Image.new("RGBA", img.size, (0, 0, 0, 0))
    ImageDraw.Draw(shadow).rounded_rectangle([s(x), s(y + 18), s(x + sw), s(y + hgt + 18)], radius=s(14), fill=(0, 0, 0, 200))
    img.alpha_composite(shadow.filter(ImageFilter.GaussianBlur(s(28))))
    mask = Image.new("L", sh.size, 0)
    ImageDraw.Draw(mask).rounded_rectangle([0, 0, sh.width - 1, sh.height - 1], radius=s(12), fill=255)
    frame = Image.new("RGBA", sh.size, (0, 0, 0, 0))
    frame.paste(sh, (0, 0), mask)
    paste(img, frame, (x, y))
    rrect(img, (x, y, x + sw, y + hgt), 12, outline=(60, 50, 90), width=1)
    by = y + hgt + 46
    f = font("s", 24)
    lw = 34 + 12 + twidth("Hawk Hub", f)
    lx = W / 2 - lw / 2
    logo(img, lx, by - 17, 34)
    text(img, (lx + 46, by), "Hawk Hub", f, TEXT, "lm")
    if caption:
        text(img, (W / 2, by + 40), caption, font("r", 15), TEXT3, "mm")
    save(img, name)


# ── Özellik kartları ───────────────────────────────────────────────────
def features():
    items = [
        ("cube", "Hawk's own 3D model", "The original HM220 model, drawn on the CPU. The wheel light follows your colour, brightness and effect live."),
        ("sparkle", "Lighting that works", "The official app sends HM220 LED commands with a wrong checksum. Here they are correct and colour-calibrated."),
        ("buttons", "Click to remap", "Pick a button on the 3D mouse, then one of 33 functions or one of your macros."),
        ("macro", "Recorded macros", "Record from the keyboard with real timings, edit every step, upload to any of 32 slots."),
        ("layers", "Profiles per app", "Link a profile to a game or program. It is applied when that window comes to the front."),
        ("terminal", "Nothing hidden", "Every HID frame the app builds, with checksum bytes marked, plus a send log and a CLI."),
    ]
    W, cols, gap, pad = 1600, 3, 20, 0
    cw = (W - gap * (cols - 1)) / cols
    chh = 214
    H = int(chh * 2 + gap)
    img = Image.new("RGBA", (s(W), s(H)), (0, 0, 0, 0))
    ft, fd = font("s", 21), font("r", 16)
    for i, (ic, title, body) in enumerate(items):
        x = (i % cols) * (cw + gap)
        y = (i // cols) * (chh + gap)
        rrect(img, (x, y, x + cw, y + chh), 14, fill=CARD + (255,), outline=LINE, width=1)
        rrect(img, (x + 26, y + 26, x + 74, y + 74), 11, fill=SEL, outline=ACCENT + (90,), width=1)
        paste(img, icon(ic, 26, ACCENT), (x + 37, y + 37))
        text(img, (x + 26, y + 104), title, ft, TEXT)
        # Satırlara böl
        words, line, ly = body.split(), "", y + 142
        for wd in words:
            t = (line + " " + wd).strip()
            if twidth(t, fd) > cw - 52:
                text(img, (x + 26, ly), line, fd, TEXT2)
                ly += 25
                line = wd
            else:
                line = t
        text(img, (x + 26, ly), line, fd, TEXT2)
    img.resize((W, H), Image.LANCZOS).save(os.path.join(OUT, "features.png"), optimize=True)
    print("features.png", W, H)


# ── Renk seçenekleri: genel bakıştaki cihaz kartları gibi ───────────────
def variants():
    items = [("black", "Black", (143, 92, 255)), ("white", "White", (183, 140, 255)), ("red", "Red", (255, 159, 10)), ("pink", "Pink", (255, 55, 143))]
    W, gap = 1600, 20
    cw = (W - gap * 3) / 4
    H = 470
    img = Image.new("RGBA", (s(W), s(H)), (0, 0, 0, 0))
    for i, (key, name, led) in enumerate(items):
        x = i * (cw + gap)
        sel = i == 0
        rrect(img, (x, 0, x + cw, H), 14, fill=CARD + (255,), outline=(ACCENT + (170,)) if sel else LINE, width=1)
        text(img, (x + 24, 30), f"HM220 {name}", font("s", 21), TEXT)
        hexs = "#%02X%02X%02X" % led
        f = font("mono", 13)
        pw = twidth(hexs, f) + 34
        rrect(img, (x + cw - 24 - pw, 26, x + cw - 24, 52), 6, fill=led + (34,))
        dot = Image.new("RGBA", (s(8), s(8)), (0, 0, 0, 0))
        ImageDraw.Draw(dot).ellipse([0, 0, s(8) - 1, s(8) - 1], fill=led + (255,))
        paste(img, dot, (x + cw - 24 - pw + 10, 35))
        text(img, (x + cw - 24 - pw + 24, 39), hexs, f, led, "lm")
        text(img, (x + 24, 64), "Wheel light shown live", font("r", 14), TEXT2)
        glow(img, x + cw / 2, 270, 110, led, 0.16)
        m = mouse(f"back-{key}.png", 0.46)
        paste(img, m, (x + cw / 2 - m.width / SS / 2, 268 - m.height / SS / 2))
    img.resize((W, H), Image.LANCZOS).save(os.path.join(OUT, "variants.png"), optimize=True)
    print("variants.png", W, H)


# ── Mimari: üç crate kartı ve oklar ─────────────────────────────────────
def stack():
    W, H = 1600, 300
    img = Image.new("RGBA", (s(W), s(H)), (0, 0, 0, 0))
    items = [
        ("cube", "mouse3d", "Loads Hawk's Draco glTF and renders it", "on the CPU in layers: body, light, buttons."),
        ("mouse", "hub", "The GPUI app. Pages, 3D stage,", "profiles, auto-switching and screenshots."),
        ("terminal", "hm220", "HID protocol, settings and profiles,", "plus the hawk-hm220 command line tool."),
    ]
    cw, gap = 460, 110
    x0 = (W - (cw * 3 + gap * 2)) / 2
    for i, (ic, name, a, b) in enumerate(items):
        x = x0 + i * (cw + gap)
        mid = i == 1
        rrect(img, (x, 40, x + cw, 260), 14, fill=CARD + (255,), outline=(ACCENT + (170,)) if mid else LINE, width=1)
        rrect(img, (x + 26, 66, x + 74, 114), 11, fill=SEL, outline=ACCENT + (90,), width=1)
        paste(img, icon(ic, 26, ACCENT), (x + 37, 77))
        text(img, (x + 92, 90), name, font("mono", 24), TEXT, "lm")
        text(img, (x + 26, 150), a, font("r", 16), TEXT2)
        text(img, (x + 26, 176), b, font("r", 16), TEXT2)
        tag = ["renders", "the app", "talks to the mouse"][i]
        chip(img, x + 26, 208, tag, mid, 13)
        if i < 2:
            ax = x + cw + 14
            d = ImageDraw.Draw(img)
            d.line([(s(ax), s(150)), (s(ax + gap - 28), s(150))], fill=TEXT3, width=s(2))
            if i == 0:
                d.polygon([(s(ax + gap - 28), s(143)), (s(ax + gap - 18), s(150)), (s(ax + gap - 28), s(157))], fill=TEXT3)
            else:
                d.polygon([(s(ax + 10), s(143)), (s(ax), s(150)), (s(ax + 10), s(157))], fill=TEXT3)
    img.resize((W, H), Image.LANCZOS).save(os.path.join(OUT, "stack.png"), optimize=True)
    print("stack.png", W, H)


def app_icon():
    """Uygulama simgesi: koyu mor zeminde, tekerleği mor yanan HM220 (mouse3d'nin üstten çizimi)."""
    N = 1024
    m = 92  # kenar boşluğu (macOS simge ızgarası gibi)
    size = N - 2 * m
    bg = Image.new("RGBA", (N, N), (0, 0, 0, 0))
    # Zemin: üstte mor, altta neredeyse siyah dikey geçiş ve üstten radyal mor parıltı.
    grad = Image.new("RGBA", (size, size))
    gd = ImageDraw.Draw(grad)
    top, bot = (46, 28, 96), (8, 7, 14)
    for y in range(size):
        t = (y / size) ** 0.8
        gd.line([(0, y), (size, y)], fill=tuple(int(top[i] * (1 - t) + bot[i] * t) for i in range(3)) + (255,))
    glow_l = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    ImageDraw.Draw(glow_l).ellipse([size * 0.18, size * 0.02, size * 0.82, size * 0.52], fill=(155, 92, 255, 120))
    grad.alpha_composite(glow_l.filter(ImageFilter.GaussianBlur(size * 0.12)))
    mask = Image.new("L", (size, size), 0)
    ImageDraw.Draw(mask).rounded_rectangle([0, 0, size - 1, size - 1], radius=int(size * 0.225), fill=255)
    tile = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    tile.paste(grad, (0, 0), mask)
    # İnce iç kenar ışığı
    rim = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    ImageDraw.Draw(rim).rounded_rectangle([2, 2, size - 3, size - 3], radius=int(size * 0.225), outline=(190, 160, 255, 70), width=4)
    tile.alpha_composite(rim)
    # Gölge
    sh = Image.new("RGBA", (N, N), (0, 0, 0, 0))
    ImageDraw.Draw(sh).rounded_rectangle([m, m + 18, m + size, m + size + 18], radius=int(size * 0.225), fill=(0, 0, 0, 150))
    bg.alpha_composite(sh.filter(ImageFilter.GaussianBlur(26)))
    bg.alpha_composite(tile, (m, m))
    # Fare: alfa sınırından mor kenar ışığı, sonra çizim.
    mouse_im = Image.open(os.path.join(ART, "icon-top.png")).convert("RGBA")
    bbox = mouse_im.split()[3].point(lambda a: 255 if a > 40 else 0).getbbox()
    mouse_im = mouse_im.crop(bbox)
    h = int(size * 0.74)
    w = int(mouse_im.width * h / mouse_im.height)
    mouse_im = mouse_im.resize((w, h), Image.LANCZOS)
    mx, my = (N - w) // 2, m + (size - h) // 2 + 8
    a = mouse_im.split()[3].point(lambda v: 255 if v > 60 else 0)
    halo = Image.new("RGBA", (N, N), (0, 0, 0, 0))
    col = Image.new("RGBA", (w, h), (170, 120, 255, 255))
    halo.paste(col, (mx, my), a)
    bg.alpha_composite(halo.filter(ImageFilter.GaussianBlur(18)))
    bg.alpha_composite(halo.filter(ImageFilter.GaussianBlur(5)))
    bg.alpha_composite(mouse_im, (mx, my))
    out = os.path.join(REPO, "packaging")
    os.makedirs(out, exist_ok=True)
    bg.save(os.path.join(out, "hawk-hub.png"), optimize=True)
    bg.resize((256, 256), Image.LANCZOS).save(os.path.join(out, "hawk-hub-256.png"), optimize=True)
    bg.save(os.path.join(out, "hawk-hub.ico"), sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)])
    print("icon: packaging/hawk-hub.png, hawk-hub-256.png, hawk-hub.ico")



# ── Bölüm başlıkları ───────────────────────────────────────────────────
HEADERS = [
    ("highlights", "sparkle", "Highlights", "What makes it different"),
    ("tour", "window", "Tour", "Every page, rendered by the app itself"),
    ("colourways", "palette", "Every colourway", "Pick the colour of your own mouse"),
    ("compare", "scale", "Compared with the official app", "Same mouse, smaller and more capable app"),
    ("devices", "mouse", "Supported devices", "Wired, 2.4 GHz receiver and Bluetooth"),
    ("install", "download", "Install", "One script for Windows, one for Linux"),
    ("cli", "terminal", "Command line", "The same library, for scripts"),
    ("built", "cube", "How it is built", "Three small Rust crates"),
    ("dev", "code", "Development", "Build, test and regenerate this README"),
    ("roadmap", "map", "Roadmap", "Done and next"),
    ("credits", "heart", "Credits", "Standing on the shoulders of"),
    ("license", "shield-check", "License", "MIT for the code, nothing more"),
]


def headers():
    os.makedirs(os.path.join(OUT, "h"), exist_ok=True)
    W, H = 1600, 104
    for key, ic, title, sub in HEADERS:
        img = Image.new("RGBA", (s(W), s(H)), (0, 0, 0, 0))
        rrect(img, (0, 0, W, H), 16, fill=CARD + (255,), outline=LINE + (255,))
        ascii_field(img, W - 640, 2, 636, H - 4, 0.10, seed=len(key))
        glow(img, 52, H / 2, 60, (110, 70, 230), 0.18)
        rrect(img, (22, 22, 82, 82), 14, fill=SEL + (255,), outline=ACCENT + (110,), width=1)
        paste(img, icon(ic, 30, ACCENT), (37, 37))
        text(img, (104, 39), title, font("b", 28), TEXT, "lm")
        text(img, (104, 70), sub, font("r", 16), TEXT2, "lm")
        rrect(img, (0, 0, W, H), 16, outline=LINE + (255,))
        img.resize((W, H), Image.LANCZOS).save(os.path.join(OUT, "h", key + ".png"), optimize=True)
    print("headers", len(HEADERS))


def mark(img, x, y, ok):
    if ok is True:
        rrect(img, (x, y, x + 26, y + 26), 7, fill=SEL + (255,), outline=ACCENT + (120,))
        paste(img, icon("check", 16, ACCENT), (x + 5, y + 5))
    elif ok is False:
        rrect(img, (x, y, x + 26, y + 26), 7, fill=(244, 63, 94, 26), outline=(244, 63, 94, 90))
        paste(img, icon("x", 16, (244, 63, 94)), (x + 5, y + 5))
    else:
        rrect(img, (x, y, x + 26, y + 26), 7, fill=FILL + (255,), outline=LINE + (255,))
        paste(img, icon("minus", 16, TEXT2), (x + 5, y + 5))


def compare():
    rows = [
        ("window", "Platforms", "Windows only", None, "Windows and Linux", True),
        ("box", "Footprint", "About 414 MB (Electron)", False, "One ~50 MB executable", True),
        ("sparkle", "HM220 lighting", "Rejected by the mouse", False, "Works, colour-calibrated", True),
        ("layers", "Per-app profiles", "No", False, "Yes, automatic", True),
        ("terminal", "Command line", "No", False, "hawk-hm220", True),
        ("code", "Source", "Closed", False, "Open source, MIT", True),
    ]
    W, rh, top = 1600, 74, 96
    H = top + rh * len(rows) + 20
    img = Image.new("RGBA", (s(W), s(H)), (0, 0, 0, 0))
    lw, cw = 430, (W - 430 - 20) / 2
    ox, ux = lw, lw + cw + 20
    # Sütun kartları
    rrect(img, (0, 0, W, H), 16, fill=CARD + (255,), outline=LINE + (255,))
    rrect(img, (ux, 10, W - 10, H - 10), 12, fill=(26, 20, 48, 255), outline=ACCENT + (150,))
    text(img, (ox + 30, 52), "Official Hawk Hub", font("s", 20), TEXT2, "lm")
    text(img, (ox + 30, 76), "1.0.20-beta", font("r", 14), TEXT3, "lm")
    logo(img, ux + 26, 30, 40)
    text(img, (ux + 80, 52), "Hawk Hub Unofficial", font("s", 20), TEXT, "lm")
    text(img, (ux + 80, 76), "this project", font("r", 14), ACCENT, "lm")
    d = ImageDraw.Draw(img)
    for i, (ic, label, a, aok, b, bok) in enumerate(rows):
        y = top + i * rh
        d.line([(s(24), s(y)), (s(ux - 10), s(y))], fill=LINE + (255,), width=s(1))
        d.line([(s(ux + 20), s(y)), (s(W - 30), s(y))], fill=(60, 45, 110, 255), width=s(1))
        cy = y + rh / 2
        rrect(img, (28, cy - 18, 64, cy + 18), 9, fill=FILL + (255,), outline=LINE + (255,))
        paste(img, icon(ic, 20, TEXT2), (36, cy - 10))
        text(img, (82, cy), label, font("m", 19), TEXT, "lm")
        mark(img, ox + 30, cy - 13, aok)
        text(img, (ox + 70, cy), a, font("r", 18), TEXT2, "lm")
        mark(img, ux + 26, cy - 13, bok)
        text(img, (ux + 66, cy), b, font("mono" if b == "hawk-hm220" else "m", 18), TEXT, "lm")
    img.resize((W, H), Image.LANCZOS).save(os.path.join(OUT, "compare.png"), optimize=True)
    print("compare.png", W, H)


def devices():
    items = [
        ("usb", "Wired", "1d57:2027", "Full support", True, ["DPI, polling, lighting", "Buttons and macros", "Reads settings back"]),
        ("wireless", "2.4 GHz receiver", "1d57:fa60", "Full support", True, ["Everything wired does", "Wireless macro upload", "Battery level"]),
        ("bluetooth", "Bluetooth LE", "HM220", "Status only", None, ["Connection and battery", "Same as the official app", "Not yet tested on hardware"]),
    ]
    W, gap, H = 1600, 20, 330
    cw = (W - gap * 2) / 3
    img = Image.new("RGBA", (s(W), s(H)), (0, 0, 0, 0))
    for i, (ic, name, uid, status, full, lines) in enumerate(items):
        x = i * (cw + gap)
        rrect(img, (x, 0, x + cw, H), 16, fill=CARD + (255,), outline=(ACCENT + (150,)) if full else LINE + (255,))
        rrect(img, (x + 26, 26, x + 82, 82), 13, fill=SEL + (255,), outline=ACCENT + (100,))
        paste(img, icon(ic, 30, ACCENT), (x + 39, 39))
        text(img, (x + 100, 44), name, font("s", 22), TEXT, "lm")
        text(img, (x + 100, 70), uid, font("mono", 15), TEXT3, "lm")
        c = (74, 222, 128) if full else (242, 193, 78)
        f = font("s", 14)
        pw = twidth(status, f) + 32
        rrect(img, (x + cw - 26 - pw, 32, x + cw - 26, 60), 7, fill=c + (30,))
        dot = Image.new("RGBA", (s(8), s(8)), (0, 0, 0, 0))
        ImageDraw.Draw(dot).ellipse([0, 0, s(8) - 1, s(8) - 1], fill=c + (255,))
        paste(img, dot, (x + cw - 26 - pw + 11, 42))
        text(img, (x + cw - 26 - pw + 25, 46), status, f, c, "lm")
        ImageDraw.Draw(img).line([(s(x + 26), s(110)), (s(x + cw - 26), s(110))], fill=LINE + (255,), width=s(1))
        for j, l in enumerate(lines):
            y = 146 + j * 56
            mark(img, x + 26, y - 13, True if full or j < 2 else None)
            text(img, (x + 66, y), l, font("r", 18), TEXT2 if full or j < 2 else TEXT3, "lm")
    img.resize((W, H), Image.LANCZOS).save(os.path.join(OUT, "devices.png"), optimize=True)
    print("devices.png", W, H)


def terminal(name, title, lines, W=1600):
    lh = 30
    H = 70 + lh * len(lines) + 30
    img = Image.new("RGBA", (s(W), s(H)), (0, 0, 0, 0))
    rrect(img, (0, 0, W, H), 14, fill=(9, 9, 13, 255), outline=LINE + (255,))
    d = ImageDraw.Draw(img)
    for k, c in enumerate([(244, 63, 94), (242, 193, 78), (74, 222, 128)]):
        d.ellipse([s(22 + k * 22), s(19), s(34 + k * 22), s(31)], fill=c + (200,))
    text(img, (W / 2, 25), title, font("m", 15), TEXT3, "mm")
    d.line([(0, s(50)), (s(W), s(50))], fill=LINE + (255,), width=s(1))
    f = font("mono", 17)
    for i, (kind, t) in enumerate(lines):
        y = 76 + i * lh
        if kind == "$":
            text(img, (28, y), "$", f, ACCENT, "lm")
            text(img, (50, y), t, f, TEXT, "lm")
        elif kind == "#":
            text(img, (28, y), t, f, TEXT3, "lm")
        elif kind == "ok":
            text(img, (28, y), t, f, (74, 222, 128), "lm")
        else:
            text(img, (28, y), t, f, TEXT2, "lm")
    img.resize((W, H), Image.LANCZOS).save(os.path.join(OUT, name), optimize=True)
    print(name, W, H)


def install():
    W, gap = 1600, 20
    cw = (W - gap) / 2
    H = 300
    img = Image.new("RGBA", (s(W), s(H)), (0, 0, 0, 0))
    items = [
        ("windows", "Windows 10 / 11", "PowerShell", ["Installs Rust, Git and the C++ build tools", "Builds Hawk Hub in release mode", "Adds Start menu and desktop shortcuts"]),
        ("linux", "Linux", "bash", ["Installs build packages (apt, dnf, pacman, zypper)", "Builds and installs to ~/.local", "Adds the udev rule and an app menu entry"]),
    ]
    for i, (ic, name, shell, lines) in enumerate(items):
        x = i * (cw + gap)
        rrect(img, (x, 0, x + cw, H), 16, fill=CARD + (255,), outline=LINE + (255,))
        rrect(img, (x + 26, 26, x + 82, 82), 13, fill=SEL + (255,), outline=ACCENT + (100,))
        paste(img, icon(ic, 30, ACCENT), (x + 39, 39))
        text(img, (x + 100, 44), name, font("s", 22), TEXT, "lm")
        text(img, (x + 100, 70), shell, font("mono", 15), TEXT3, "lm")
        ImageDraw.Draw(img).line([(s(x + 26), s(108)), (s(x + cw - 26), s(108))], fill=LINE + (255,), width=s(1))
        for j, l in enumerate(lines):
            y = 142 + j * 54
            rrect(img, (x + 26, y - 14, x + 54, y + 14), 8, fill=FILL + (255,), outline=LINE + (255,))
            text(img, (x + 40, y), str(j + 1), font("s", 14), ACCENT, "mm")
            text(img, (x + 70, y), l, font("r", 18), TEXT2, "lm")
    img.resize((W, H), Image.LANCZOS).save(os.path.join(OUT, "install.png"), optimize=True)
    print("install.png", W, H)


def roadmap():
    items = [
        (True, "Native GPUI interface", "Black and purple dark theme, plus light"),
        (True, "Hawk's 3D model, live light", "CPU renderer, no GPU driver needed"),
        (True, "Install scripts", "Windows and Linux, build from source"),
        (False, "Prebuilt releases", "Installer, AppImage, .deb and .rpm"),
        (False, "English interface", "The app is in Turkish today"),
        (False, "More Hawk devices", "HM420, HM620 and HK keyboards"),
        (False, "Tray and autostart", "Start with the system, live in the tray"),
        (False, "Hardware-tested Bluetooth", "Connection and battery over BLE"),
    ]
    W, gap, cols = 1600, 16, 4
    cw = (W - gap * (cols - 1)) / cols
    ch = 128
    H = int(ch * 2 + gap)
    img = Image.new("RGBA", (s(W), s(H)), (0, 0, 0, 0))
    for i, (done, title, sub) in enumerate(items):
        x = (i % cols) * (cw + gap)
        y = (i // cols) * (ch + gap)
        rrect(img, (x, y, x + cw, y + ch), 14, fill=CARD + (255,), outline=(ACCENT + (140,)) if done else LINE + (255,))
        mark(img, x + 22, y + 22, True if done else None)
        text(img, (x + 60, y + 35), "Done" if done else "Next", font("s", 13), ACCENT if done else TEXT3, "lm")
        text(img, (x + 22, y + 76), title, font("s", 18), TEXT if done else TEXT2, "lm")
        text(img, (x + 22, y + 102), sub, font("r", 14), TEXT3, "lm")
    img.resize((W, H), Image.LANCZOS).save(os.path.join(OUT, "roadmap.png"), optimize=True)
    print("roadmap.png", W, H)


def cli():
    terminal("cli.png", "hawk-hm220", [
        ("$", "hawk-hm220 list"),
        ("o", "/dev/hidraw4  1d57:fa60  2.4 GHz alıcı"),
        ("$", "hawk-hm220 battery"),
        ("ok", "Pil: %82"),
        ("$", "hawk-hm220 --dry-run polling 1000"),
        ("#", "report 0x06: 09 01 01 fe 00 00 00 00"),
        ("ok", "Tamam."),
        ("$", "hawk-hm220 --dry-run led --mode breathing --color 9b7bff --brightness 8"),
        ("#", "report 0x05: 0f 01 06 03 c8 9b 7b ff 3c 00 03 22"),
        ("ok", "Tamam."),
    ])

for job in (sys.argv[3:] or ["banner", "showcase", "features", "variants", "stack", "headers", "compare", "devices", "install", "roadmap", "cli"]):
    {"banner": banner, "showcase": lambda: showcase("overview-dark.png", "showcase.png"), "features": features,
     "variants": variants, "stack": stack, "icon": app_icon, "headers": headers, "compare": compare,
     "devices": devices, "install": install, "roadmap": roadmap, "cli": cli}[job]()
