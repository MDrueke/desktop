import sys
from PIL import Image
b, c, out = sys.argv[1:4]
bi, ci = Image.open(b).convert("RGB"), Image.open(c).convert("RGB")
h = max(bi.height, ci.height); canvas = Image.new("RGB", (bi.width + ci.width + 20, h), (255, 0, 255))
canvas.paste(bi, (0, 0)); canvas.paste(ci, (bi.width + 20, 0))
canvas.thumbnail((1400, 1800)); canvas.save(out)
