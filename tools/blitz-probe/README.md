# blitz-probe

Spike for the Blitz email reader (plan phase 1). Renders HTML mail with Blitz
`0.3.0-beta.8` + vello_cpu to PNG, the way the reader will. Each mail is wrapped
in Nimbra's `DEFAULTS` and painted in 256-device-pixel tiles. It prints timings.

```sh
cargo build --release
./target/release/blitz-probe [--width 720] [--scale 2] [--dark] [--check-tiles] --out OUT ../../tests/blitz-corpus/*/*.html
# reference shots from Chromium (Blink, not WebKit), offline, data: only:
PLAYWRIGHT_CORE=/path/to/node_modules/playwright-core node scripts/chrome-ref.js CHROME_OUT 720 2 ../../tests/blitz-corpus/*/*.html
python3 -I scripts/compare.py OUT CHROME_OUT      # share of differing pixels per mail
python3 -I scripts/side.py OUT/x.png CHROME_OUT/x.png side.png
```

`PROBE_DEBUG=1` logs refused requests and the measured boxes.

## Results, 2026-12-19 (39 corpus mails, 720 px, scale 2, laptop CPU)

- **Speed is fine.** Parse takes ~14 ms, mostly fixed cost per document (font setup?). Layout takes 1–30 ms. Painting every tile of a whole mail takes 1–22 ms. Total is 16–100 ms per mail.
- **Tiles are seamless** at scale 2 and 1.25 (`--check-tiles`: 0 differing pixels against a one-piece paint).
- **Fidelity vs Chromium:** 8/39 mails differ by more than 15 % of pixels, and 31 are within 15 %, most under 3 %. Similar to upstream's numbers in DioxusLabs/blitz#1897.
- Main causes, all known upstream:
  - `display:block` on `<td>` makes the cell vanish (whole airmail template empty): issue #1430, PRs #781/#783. Repro `tests/blitz-corpus/repros/td-display-block.html`.
  - Blocked/broken images show no alt text but keep their sized box (neopolitan, sunday): PR #1423. This matters because Nimbra blocks remote images by default. Repro `repros/img-blocked-alt.html`.
  - Some font-family fallback differences (serif where Chromium picks sans): not yet investigated.

## Rules learned for the reader backend

- **The `NetProvider` must answer every request.** A stylesheet request that gets no answer leaves the document waiting on a critical resource, and `paint_scene` paints nothing, forever. Refuse with `handler.error(..)`.
- `paint_scene`'s `x_offset`/`y_offset` place the page *in* the surface. To paint a tile further down, set `BaseDocument::set_viewport_scroll` (CSS px) and paint at offset 0.
- Height as Nimbra's `MEASURE` takes it: the body's bottom plus the html padding, or the lowest element box when the page runs past its body (`html,body{height:100%}`). Still off for a few mails (meow, cleave, oxygen); revisit with the app's real measure.
