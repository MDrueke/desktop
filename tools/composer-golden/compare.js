// Whether a recipient sees the same in what the two editors wrote (out/raw/NAME.wpe.html
// and NAME.native.html, from run.py). Each is shown as the message is sent
// (`<div dir="ltr">…</div>`, composing::message_html) in headless Chromium, and read back
// letter by letter: where it stands (line, gap to the line above, left edge, so alignment,
// indents, list and paragraph spacing count) and how it looks (bold, italic, underline,
// strikethrough, colour, background, font, size, link, list marker, quote bar). Markup that
// looks the same (<b> or <strong>, &nbsp; or a space) is the same.
//
//   node tools/composer-golden/compare.js [out]
// writes out/report.md, out/compare/NAME.txt (both readings) and out/compare/NAME.png
// (WebKit left, native right) for each case that differs.
const { chromium } = require(process.env.PLAYWRIGHT_CORE
  || '/usr/lib/node_modules/@playwright/cli/node_modules/playwright-core');
const fs = require('fs');
const path = require('path');

const out = process.argv[2] || path.join(__dirname, 'out');
const WIDTH = 560;
const STYLE = `
  body { margin: 0; font: 14px/1.4 Arial, sans-serif; color: rgb(34, 34, 34); background: white; }
  .col { position: absolute; top: 0; width: ${WIDTH}px; padding: 16px; }
  #wpe { left: 0; } #native { left: ${WIDTH + 48}px; border-left: 1px dashed #bbb; }
  .label { font: 11px monospace; color: #999; margin-bottom: 8px; }`;

// Runs in the page: the reading of one column.
function read(root) {
  const base = root.getBoundingClientRect();
  const DEFAULT_COLOR = 'rgb(34, 34, 34)';
  const style = (el) => {
    const cs = getComputedStyle(el);
    const k = [];
    if (+cs.fontWeight >= 600) k.push('bold');
    if (cs.fontStyle !== 'normal') k.push('italic');
    const lines = new Set();
    let back = null;
    for (let e = el; e && e !== root.parentElement; e = e.parentElement) {
      const s = getComputedStyle(e);
      for (const l of s.textDecorationLine.split(' ')) if (l !== 'none') lines.add(l);
      const bg = s.backgroundColor;
      if (!back && bg !== 'rgba(0, 0, 0, 0)' && bg !== 'transparent') back = bg;
    }
    for (const l of [...lines].sort()) k.push(l);
    if (cs.color !== DEFAULT_COLOR) k.push(`color ${cs.color}`);
    if (back && back !== 'rgb(255, 255, 255)') k.push(`back ${back}`);
    const family = cs.fontFamily.replace(/["']/g, '').toLowerCase();
    if (family !== 'arial, sans-serif') k.push(`font ${family}`);
    if (cs.fontSize !== '14px') k.push(`size ${cs.fontSize}`);
    const a = el.closest('a[href]');
    if (a && root.contains(a)) k.push(`link ${a.getAttribute('href')}`);
    return k.join(', ');
  };
  // The list item a line starts, and the quote bars beside it.
  const listOf = (node) => {
    const li = (node.nodeType === 1 ? node : node.parentElement).closest('li');
    if (!li || !root.contains(li)) return null;
    let depth = 0;
    for (let e = li; e && e !== root; e = e.parentElement) if (/^(UL|OL)$/.test(e.tagName)) depth += 1;
    return { li, mark: `${getComputedStyle(li).listStyleType}/${depth}` };
  };
  const bars = (node) => {
    let n = 0;
    for (let e = node.nodeType === 1 ? node : node.parentElement; e && e !== root; e = e.parentElement) {
      const s = getComputedStyle(e);
      if (parseFloat(s.borderLeftWidth) > 0 && s.borderLeftStyle !== 'none') n += 1;
    }
    return n;
  };
  const glyphs = [];
  const range = document.createRange();
  const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT | NodeFilter.SHOW_ELEMENT);
  for (let n = walker.nextNode(); n; n = walker.nextNode()) {
    if (n.nodeType === 1) {
      if (n.tagName === 'IMG' || n.tagName === 'HR') {
        const r = n.getBoundingClientRect();
        if (r.width) glyphs.push({ c: `[${n.tagName.toLowerCase()} ${Math.round(r.width)}x${Math.round(r.height)}]`, r, s: '', node: n });
      }
      continue;
    }
    const s = style(n.parentElement);
    for (let i = 0; i < n.data.length; i++) {
      range.setStart(n, i);
      range.setEnd(n, i + 1);
      const rects = range.getClientRects();
      if (!rects.length) continue;
      const r = rects[rects.length - 1];
      const c = n.data[i].replace(/[\u00a0\t\n\r]/, ' ');
      if (r.width === 0 && c === ' ') continue;
      glyphs.push({ c, r, s, node: n });
    }
  }
  const lines = [];
  let line = null;
  let lastLi = null;
  for (const g of glyphs) {
    const top = g.r.top - base.top;
    if (!line || Math.abs(top - line.top) > g.r.height / 2 || g.r.left < line.right - 1) {
      line = { top, left: g.r.left - base.left, right: g.r.left, runs: [], node: g.node };
      lines.push(line);
    }
    const last = line.runs[line.runs.length - 1];
    if (last && last.s === g.s) last.t += g.c;
    else line.runs.push({ t: g.c, s: g.s });
    line.right = g.r.right;
  }
  let above = 0;
  return lines.map((l) => {
    const list = listOf(l.node);
    const marker = list && list.li !== lastLi ? `• ${list.mark} ` : list ? '  ' : '';
    lastLi = list ? list.li : null;
    const gap = Math.round(l.top - above);
    above = l.top;
    const runs = l.runs.map((r) => `"${r.t}"${r.s ? ` {${r.s}}` : ''}`).join(' ');
    return `${'|'.repeat(bars(l.node))}${marker}+${gap} @${Math.round(l.left)} ${runs}`;
  });
}

// The lines of `a` and `b` that differ (a longest common subsequence's complement).
function diff(a, b) {
  const n = a.length, m = b.length;
  const t = Array.from({ length: n + 1 }, () => new Array(m + 1).fill(0));
  for (let i = n - 1; i >= 0; i--) for (let j = m - 1; j >= 0; j--) {
    t[i][j] = a[i] === b[j] ? t[i + 1][j + 1] + 1 : Math.max(t[i + 1][j], t[i][j + 1]);
  }
  const lines = [];
  let i = 0, j = 0;
  while (i < n || j < m) {
    if (i < n && j < m && a[i] === b[j]) { i++; j++; } else if (j < m && (i === n || t[i][j + 1] >= t[i + 1][j])) lines.push(`+ native: ${b[j++]}`);
    else lines.push(`- webkit: ${a[i++]}`);
  }
  return lines;
}

(async () => {
  const raw = path.join(out, 'raw');
  const names = [...new Set(fs.readdirSync(raw).filter((f) => f.endsWith('.html'))
    .map((f) => f.replace(/\.(wpe|native)\.html$/, '')))].sort();
  fs.mkdirSync(path.join(out, 'compare'), { recursive: true });
  const browser = await chromium.launch({ executablePath: process.env.CHROMIUM || '/usr/bin/chromium', args: ['--no-sandbox'] });
  const page = await browser.newPage({ viewport: { width: 2 * WIDTH + 100, height: 400 } });
  await page.route('**/*', (r) => (r.request().url().startsWith('data:') ? r.continue() : r.abort()));
  const rows = [];
  const details = [];
  for (const name of names) {
    const html = (e) => { try { return fs.readFileSync(path.join(raw, `${name}.${e}.html`), 'utf8'); } catch { return null; } };
    const [wpe, native] = [html('wpe'), html('native')];
    if (wpe === null || native === null) { rows.push(`| ${name} | missing | |`); continue; }
    await page.setContent(`<!doctype html><meta charset="utf-8"><style>${STYLE}</style>`
      + `<div class="col" id="wpe"><div class="label">WebKit</div><div class="mail"><div dir="ltr">${wpe}</div></div></div>`
      + `<div class="col" id="native"><div class="label">Native</div><div class="mail"><div dir="ltr">${native}</div></div></div>`);
    const a = await page.$eval('#wpe .mail', read);
    const b = await page.$eval('#native .mail', read);
    const same = a.join('\n') === b.join('\n');
    // Every case writes or loads some text: none means the run went wrong.
    const empty = !a.length || !b.length;
    fs.writeFileSync(path.join(out, 'compare', `${name}.txt`),
      `WebKit:\n${a.join('\n')}\n\nNative:\n${b.join('\n')}\n\nWebKit HTML:\n${wpe}\n\nNative HTML:\n${native}\n`);
    if (same && !empty) { rows.push(`| ${name} | same | |`); continue; }
    const lines = diff(a, b);
    rows.push(`| ${name} | ${empty ? 'NO TEXT' : 'differs'} | ${lines.length} lines |`);
    const h = await page.evaluate(() => Math.ceil(Math.max(...[...document.querySelectorAll('.col')].map((c) => c.getBoundingClientRect().bottom))));
    await page.setViewportSize({ width: 2 * WIDTH + 100, height: Math.max(60, h) });
    await page.screenshot({ path: path.join(out, 'compare', `${name}.png`) });
    details.push(`### ${name}\n\n![](compare/${name}.png)\n\n\`\`\`\n${lines.slice(0, 40).join('\n')}\n\`\`\`\n\n`
      + `<details><summary>HTML</summary>\n\nWebKit:\n\`\`\`html\n${wpe}\n\`\`\`\nNative:\n\`\`\`html\n${native}\n\`\`\`\n</details>\n`);
  }
  await browser.close();
  const same = rows.filter((r) => r.includes('| same |')).length;
  const report = `# What a recipient sees: WebKit's editor vs the native one\n\n${same} of ${rows.length} cases the same.\n\n`
    + `| case | result | |\n|---|---|---|\n${rows.join('\n')}\n\n${details.join('\n')}`;
  fs.writeFileSync(path.join(out, 'report.md'), report);
  console.log(`${same} of ${rows.length} the same; ${path.join(out, 'report.md')}`);
})();
