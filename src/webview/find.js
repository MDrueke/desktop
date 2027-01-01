// Finds the words typed in the find bar in an email's text, and marks them as a search's
// are (`mail_views::lit_html`). Run by the app, not the mail (`webview::find_script`), as
// `(…)(words, lit)`: `lit` is the one to mark strongest. Answers how far down the page each
// one is, in CSS pixels.
(function (words, lit) {
  const w = window, d = document, MOST = 1000;
  for (const marks of w.__nimbraFind || []) {
    for (const mark of marks) {
      const parent = mark.parentNode;
      if (!parent) continue;
      mark.replaceWith(...mark.childNodes);
      parent.normalize();
    }
  }
  w.__nimbraFind = [];
  if (!words || !d.body) return '[]';
  // What is typed, letter for letter in any case; a space is any run of them.
  const typed = new RegExp(
    words.replace(/[.*+?^${}()|[\]\\]/g, '\\$&').replace(/\s+/g, '\\s+'), 'gi');
  // The text as it reads: words set in several elements are whole, and two blocks (or the
  // two sides of a line break) are apart.
  const inline = new Map();
  const block = (e) => {
    while (e && e !== d.body) {
      if (!inline.has(e)) inline.set(e, getComputedStyle(e).display.startsWith('inline'));
      if (!inline.get(e)) break;
      e = e.parentElement;
    }
    return e;
  };
  const nodes = [];
  let text = '', last = null;
  const walk = d.createTreeWalker(d.body, NodeFilter.SHOW_TEXT | NodeFilter.SHOW_ELEMENT);
  for (let n = walk.nextNode(); n; n = walk.nextNode()) {
    if (n.nodeType === 1) {
      if (n.nodeName === 'BR') text += '\n';
      continue;
    }
    if (/^(SCRIPT|STYLE|TITLE|TEXTAREA|NOSCRIPT)$/i.test(n.parentNode.nodeName)) continue;
    const at = block(n.parentElement);
    if (at !== last) text += '\0';
    last = at;
    nodes.push({ node: n, from: text.length, to: text.length + n.data.length });
    text += n.data;
  }
  // Text an email hides (the line lists show as its preview) is not found: there would be
  // nothing to see.
  const shown = new Map();
  const seen = (e) => {
    if (!e || e === d.documentElement) return true;
    if (!shown.has(e)) {
      const s = getComputedStyle(e);
      const none = s.display === 'none' || s.visibility === 'hidden' || +s.opacity === 0 ||
        parseFloat(s.fontSize) < 2 ||
        (s.overflow !== 'visible' && s.display !== 'inline' &&
          (e.offsetHeight <= 1 || e.offsetWidth <= 1));
      shown.set(e, !none && seen(e.parentElement));
    }
    return shown.get(e);
  };
  const found = [];
  let first = 0;
  for (let m = typed.exec(text); m && found.length < MOST; m = typed.exec(text)) {
    const from = m.index, to = from + m[0].length;
    if (to === from) { typed.lastIndex++; continue; }
    while (first < nodes.length && nodes[first].to <= from) first++;
    const parts = [];
    for (let i = first; i < nodes.length && nodes[i].from < to; i++) {
      const n = nodes[i];
      const start = Math.max(from, n.from) - n.from, end = Math.min(to, n.to) - n.from;
      if (end > start) parts.push([n.node, start, end]);
    }
    if (parts.length && parts.every((p) => seen(p[0].parentElement))) found.push(parts);
  }
  // From the last to the first: a text cut in two keeps its start.
  const all = [];
  for (let i = found.length - 1; i >= 0; i--) {
    const strong = i === lit, marks = [];
    for (let k = found[i].length - 1; k >= 0; k--) {
      const [node, start, end] = found[i][k];
      node.splitText(end);
      const mark = d.createElement('mark');
      mark.style.cssText = strong
        ? 'background:#f5a623!important;color:#111!important'
        : 'background:#f5b84a80!important;color:inherit!important';
      mark.style.cssText += ';padding:0!important;margin:0!important;border:0!important;' +
        'font:inherit!important;display:inline!important';
      const part = node.splitText(start);
      part.replaceWith(mark);
      mark.appendChild(part);
      marks.unshift(mark);
    }
    all.unshift(marks);
  }
  w.__nimbraFind = all;
  return JSON.stringify(all.map((m) => m[0].getBoundingClientRect().top + w.scrollY));
})
