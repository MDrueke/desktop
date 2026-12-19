// Reference screenshots of corpus mails in headless Chromium, wrapped as the Blitz probe
// wraps them, with every request but data: refused. Usage: node chrome-ref.js OUT WIDTH SCALE FILE...
const { chromium } = require(process.env.PLAYWRIGHT_CORE || 'playwright-core');
const fs = require('fs'), path = require('path');
const DEFAULTS = ":where(html){font:14px/1.5 Geist,-apple-system,BlinkMacSystemFont,'Helvetica Neue',Arial,sans-serif}html{padding:20px!important}body{margin:0!important}:where(body){display:flow-root}:where(pre,code,tt){font-family:ui-monospace,SFMono-Regular,Menlo,monospace;font-size:0.92em}";
const MEASURE = `(function(){var d=document.documentElement,b=document.body;if(!b)return 0;var s=getComputedStyle(d),r=b.getBoundingClientRect(),y=window.scrollY;var h=Math.max(r.bottom+y,r.top+y+b.scrollHeight)+parseFloat(s.paddingBottom||0);if(d.scrollHeight>window.innerHeight+1)h=Math.max(h,d.scrollHeight);return Math.ceil(h);})()`;
(async () => {
  const [out, width, scale, ...files] = process.argv.slice(2);
  fs.mkdirSync(out, { recursive: true });
  const browser = await chromium.launch({ executablePath: process.env.CHROMIUM || '/usr/bin/chromium', args: ['--no-sandbox'] });
  const ctx = await browser.newContext({ viewport: { width: +width, height: 800 }, deviceScaleFactor: +scale, javaScriptEnabled: true, offline: true });
  for (const f of files) {
    const page = await ctx.newPage();
    await page.route('**/*', r => r.request().url().startsWith('data:') ? r.continue() : r.abort());
    const body = fs.readFileSync(f, 'utf8');
    await page.setContent(`<!doctype html><meta charset="utf-8"><style>${DEFAULTS}</style>${body}`, { waitUntil: 'load' });
    const h = await page.evaluate(MEASURE);
    await page.setViewportSize({ width: +width, height: Math.max(1, h) });
    const name = `${path.basename(f, '.html')}-${width}w-${scale}x.png`;
    await page.screenshot({ path: path.join(out, name), fullPage: false });
    console.log(`${path.basename(f)} h=${h}`);
    await page.close();
  }
  await browser.close();
})();
