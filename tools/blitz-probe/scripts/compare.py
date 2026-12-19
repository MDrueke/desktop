"""Compare Blitz and Chromium PNGs: share of pixels that differ (max channel diff > 32)
over the larger of the two pages, padded with white. Usage: compare.py BLITZ_DIR CHROME_DIR"""
import sys, pathlib
from PIL import Image, ImageChops
b_dir, c_dir = map(pathlib.Path, sys.argv[1:3])
rows = []
for c in sorted(c_dir.glob("*.png")):
    b = b_dir / c.name
    if not b.exists():
        continue
    bi, ci = Image.open(b).convert("RGB"), Image.open(c).convert("RGB")
    w, h = max(bi.width, ci.width), max(bi.height, ci.height)
    pad = lambda im: (lambda canvas: (canvas.paste(im, (0, 0)), canvas)[1])(Image.new("RGB", (w, h), "white"))
    diff = ImageChops.difference(pad(bi), pad(ci)).convert("L").point(lambda v: 255 if v > 32 else 0)
    data = diff.get_flattened_data() if hasattr(diff, "get_flattened_data") else diff.getdata()
    share = sum(1 for v in data if v) / (w * h)
    rows.append((share, c.name, bi.height, ci.height))
for share, name, bh, ch in sorted(rows, reverse=True):
    print(f"{share*100:6.1f}%  {name:<45} blitz_h={bh:>5} chrome_h={ch:>5}")
print(f"{sum(1 for r in rows if r[0] > 0.15)}/{len(rows)} differ by more than 15%")
