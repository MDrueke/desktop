// Each view defines WORDS, CAN and ICONS before this, and after it: `received(result)`, what its
// tool answered; `draw()`, the view again; and, if it has one, `writing(arguments)`, what
// the assistant is still writing.
let input, shown = false, busy = false, writing;
const view = document.getElementById('view');
// The dates in the language of the words, as the window around writes them if it speaks it too.
let locale = WORDS.locale, zone;
document.documentElement.lang = locale;
// What is filled in is marked in the words by its place (`views::mark`); one with a count
// comes as it reads for each of 0 to 199 (`views::counted`).
const fill = (text, given) => text.replace(/\u0001(\d)\u0001/g, (_, at) => given[at]);
const W = Object.fromEntries(Object.entries(WORDS).map(([name, said]) => [name,
  Array.isArray(said) ? n => fill(said[n < said.length ? n : 100 + n % 100], [n])
    : typeof said === 'string' && said.includes('\u0001') ? (...given) => fill(said, given) : said]));

// ----- The assistant's app (MCP Apps: JSON-RPC with the window around this one) -----
let asked = 0, host = {}, hostName = '';
// On a phone a view is only read: Nimbra, its questions and the files it opens are on the
// computer, out of the user's sight.
let phone = false;
const waiting = new Map();
const post = message => parent.postMessage({ jsonrpc: '2.0', ...message }, '*');
const request = (method, params) => new Promise((yes, no) => { const id = ++asked; waiting.set(id, { yes, no }); post({ id, method, params }); });
const notify = (method, params = {}) => post({ method, params });

// The tools the assistant has too say why they couldn't in English, for it: here, only that.
const SHARED = ['show_mail', 'read_thread', 'change_threads', 'snooze_threads', 'read_draft'];
async function call(name, args) {
  let result;
  try { result = await request('tools/call', { name, arguments: args }); } catch { throw new Error(W.failed); }
  if (result.isError) throw new Error(!SHARED.includes(name) && result.content?.find(c => c.type === 'text')?.text || W.failed);
  return result.structuredContent ?? JSON.parse(result.content.find(c => c.type === 'text').text);
}

function wear(context) {
  if (!context) return;
  if (context.theme) document.documentElement.dataset.theme = context.theme;
  for (const [name, value] of Object.entries(context.styles?.variables || {})) if (value && name.startsWith('--')) document.documentElement.style.setProperty(name, value);
  if (context.platform) document.documentElement.toggleAttribute('data-phone', phone = context.platform === 'mobile');
  const language = tag => tag.split(/[-_]/)[0].toLowerCase();
  if (context.locale && language(context.locale) === language(WORDS.locale)) try { locale = Intl.getCanonicalLocales(context.locale)[0]; } catch { /* Not a language. */ }
  if (context.timeZone) zone = context.timeZone;
  const inset = context.safeAreaInsets;
  if (inset) document.body.style.padding = `${inset.top}px ${inset.right}px ${inset.bottom}px ${inset.left}px`;
  if (shown) draw();
}

addEventListener('message', event => {
  if (event.source !== parent) return;
  const message = event.data;
  if (!message || message.jsonrpc !== '2.0') return;
  if (message.method === undefined) {
    const answer = waiting.get(message.id);
    waiting.delete(message.id);
    if (answer) message.error ? answer.no(new Error(message.error.message)) : answer.yes(message.result);
  } else if (message.method === 'ui/notifications/tool-input') { input = message.params.arguments; writing?.(input); }
  else if (message.method === 'ui/notifications/tool-input-partial') writing?.(message.params.arguments);
  else if (message.method === 'ui/notifications/tool-result') received(message.params);
  else if (message.method === 'ui/notifications/host-context-changed') wear(message.params);
  else if (message.id !== undefined) post(message.method === 'ui/resource-teardown' || message.method === 'ping' ? { id: message.id, result: {} } : { id: message.id, error: { code: -32601, message: 'Method not found' } });
});

// Nimbra's font, carried by the page (`views::fonts`): read from memory, as a view may load
// nothing, not even from itself.
for (const [family, weight, data] of [/*FONTS*/]) {
  const font = new FontFace(family, Uint8Array.from(atob(data), c => c.charCodeAt(0)), { weight });
  document.fonts.add(font);
  font.load().catch(() => {});
}

// Text only: everything here was written by a sender or an assistant.
function node(tag, name, ...inside) {
  const made = document.createElement(tag);
  if (name) made.className = name;
  made.append(...inside.filter(i => i !== null && i !== undefined && i !== false));
  return made;
}
function icon(name) {
  const box = document.createElement('template');
  box.innerHTML = `<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${ICONS[name]}</svg>`;
  return box.content.firstChild;
}
function button(label, run, { sign, word = true, edge } = {}) {
  const made = node('button', `act${word ? ' word' : ''}${edge ? ' edge' : ''}`, sign && icon(sign), word && label);
  if (!word) { made.title = label; made.ariaLabel = label; }
  made.disabled = busy;
  made.onclick = run;
  return made;
}
// The initials and color someone has in Nimbra's list (`data::initials`, `data::tone_for`).
const TONES = [['#9b8cff', '#5b47e0'], ['#ff9cc8', '#e0457f'], ['#ffd08a', '#f07d2e'], ['#8bf0c7', '#16a979'], ['#9dd8ff', '#2f7fe0'], ['#6d6c78', '#2a2a33']];
function face(name, address) {
  const letters = name.split(/\s+/).map(w => w.match(/[\p{L}\p{N}]/u)?.[0]).filter(Boolean).slice(0, 2).join('') || [...(address || '?')][0];
  const sum = new TextEncoder().encode(name).reduce((s, b) => (Math.imul(s, 31) + b) >>> 0, 0);
  const made = node('span', 'face', letters.toUpperCase());
  made.style.background = `linear-gradient(135deg, ${TONES[sum % TONES.length]})`;
  made.ariaHidden = 'true';
  return made;
}
function when(date) {
  const at = new Date(date), day = { timeZone: zone };
  if (isNaN(at)) return '';
  const same = at.toLocaleDateString('en', day) === new Date().toLocaleDateString('en', day);
  // Another year's says so, but for the last months.
  const year = Date.now() - at > 180 * 864e5 ? { year: 'numeric' } : {};
  return at.toLocaleString(locale, same ? { hour: 'numeric', minute: '2-digit', ...day } : { day: 'numeric', month: 'short', ...year, ...day });
}
function show(...inside) { view.replaceChildren(...inside.flat()); }

// Told of its height, the window around fits it. Answers come after the whole script has run.
let tall = 0;
new ResizeObserver(() => { const height = Math.ceil(document.documentElement.getBoundingClientRect().height); if (height !== tall) { tall = height; notify('ui/notifications/size-changed', { height }); } }).observe(document.body);
request('ui/initialize', { protocolVersion: '2026-01-26', appInfo: { name: 'nimbra', version: '1' }, appCapabilities: { availableDisplayModes: ['inline'] } })
  .then(hello => { host = hello.hostCapabilities || {}; hostName = hello.hostInfo?.name || ''; wear(hello.hostContext); notify('ui/notifications/initialized'); });
