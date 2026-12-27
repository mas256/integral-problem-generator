// 積分の問題生成：画面。問題は worker.js の中の WebAssembly エンジンが作る。
const $ = (id) => document.getElementById(id);
const HISTORY_KEY = 'integral:history';
const HISTORY_LIMIT = 2000;
const LEVEL_HELP = {
  1: '基本の公式と、見てすぐわかる置換・部分積分を使う問題。',
  2: '定番の手法を組み合わせるか、小さな工夫を1つ使う問題。',
  3: '有名な技巧を1つ使う問題。',
  4: '見抜きにくい技巧を使うか、技巧を重ねる問題。',
  5: '見抜きにくい技巧に、部分積分と置換を重ねる問題。',
};
const KIND_LABEL = {
  indefinite: '不定積分', definite: '定積分',
};

// ---------- engine worker ----------
const worker = new Worker(new URL('./worker.js', import.meta.url), { type: 'module' });
let nextId = 1;
const pending = new Map();
worker.onmessage = (event) => {
  const { id, ok, value, error } = event.data;
  const p = pending.get(id);
  if (!p) return;
  pending.delete(id);
  if (ok) p.resolve(value);
  else p.reject(new Error(error));
};
worker.onerror = (event) => {
  showError(`生成エンジンを読み込めませんでした（${event.message ?? 'worker error'}）。`);
  $('engine-status').textContent = '生成エンジンを読み込めませんでした';
};
function call(op, args = {}) {
  const id = nextId++;
  return new Promise((resolve, reject) => {
    pending.set(id, { resolve, reject });
    worker.postMessage({ id, op, args });
  });
}

// ---------- state ----------
const state = { level: 2, family: '', catalog: [], problem: null, hintsShown: 0, busy: false };

function loadHistory() {
  try {
    const v = JSON.parse(localStorage.getItem(HISTORY_KEY) ?? '[]');
    return Array.isArray(v) ? v : [];
  } catch {
    return [];
  }
}
function saveHistory(list) {
  try {
    localStorage.setItem(HISTORY_KEY, JSON.stringify(list.slice(-HISTORY_LIMIT)));
  } catch { /* storage may be unavailable */ }
  updateHistoryCount();
}
function remember(problem) {
  const list = loadHistory();
  list.push({ id: problem.id, family: problem.family, variant: problem.variant, level: problem.level });
  saveHistory(list);
}
function updateHistoryCount() {
  $('history-count').textContent = `出題の記録：${loadHistory().length}問`;
}

// ---------- math ----------
let mathFailed = false;
async function typeset(nodes) {
  if (mathFailed) return;
  try {
    for (let i = 0; !window.MathJax?.startup?.promise && i < 150; i++) {
      await new Promise((r) => setTimeout(r, 100));
    }
    if (!window.MathJax?.startup?.promise) throw new Error('MathJax is unavailable');
    await window.MathJax.startup.promise;
    window.MathJax.typesetClear?.(nodes);
    await window.MathJax.typesetPromise(nodes);
  } catch {
    if (!mathFailed) $('math-warning').hidden = false;
    mathFailed = true;
  }
}
const display = (tex) => `\\[${tex}\\]`;
function el(tag, attrs = {}, ...children) {
  const node = document.createElement(tag);
  for (const [k, v] of Object.entries(attrs)) {
    if (k === 'class') node.className = v;
    else node.setAttribute(k, v);
  }
  for (const c of children) if (c != null) node.append(c);
  return node;
}
function stepItem(step) {
  const li = el('li');
  if (step.text) li.append(el('span', { class: 'step-text' }, step.text));
  if (step.math) li.append(el('div', { class: 'math-block step-math' }, display(step.math)));
  return li;
}

// ---------- catalog ----------
function familiesAt(level) {
  return state.catalog.filter((f) => f.levels.includes(level));
}
function renderFamilies() {
  const select = $('family');
  const keep = state.family;
  select.replaceChildren(el('option', { value: '' }, '指定しない（総合演習）'));
  const groups = new Map();
  for (const f of familiesAt(state.level)) {
    if (!groups.has(f.pattern_label)) groups.set(f.pattern_label, []);
    groups.get(f.pattern_label).push(f);
  }
  for (const [label, fams] of groups) {
    const group = el('optgroup', { label });
    for (const f of fams) group.append(el('option', { value: f.id }, f.label));
    select.append(group);
  }
  state.family = familiesAt(state.level).some((f) => f.id === keep) ? keep : '';
  select.value = state.family;
  select.disabled = false;
  updateCount();
}
function updateCount() {
  const fams = state.family ? state.catalog.filter((f) => f.id === state.family) : state.catalog;
  let variants = 0;
  let problems = 0;
  for (const f of fams) for (const v of f.variants) {
    const n = (v.by_level ?? {})[state.level] ?? 0;
    if (n > 0) { variants++; problems += n; }
  }
  $('selection-count').textContent = `Lv${state.level}：${variants}細分類・係数の組 ${problems}通り`;
  $('level-help').textContent = LEVEL_HELP[state.level];
}

// ---------- problem ----------
function showError(message) {
  $('error').textContent = message;
  $('error').hidden = !message;
}
function showNotice(message) {
  $('notice').textContent = message ?? '';
  $('notice').hidden = !message;
}
function reset() {
  $('hints').replaceChildren();
  $('answer').hidden = true;
  $('answer-button').setAttribute('aria-expanded', 'false');
  $('action-status').textContent = '';
  state.hintsShown = 0;
}
async function showProblem(p) {
  state.problem = p;
  reset();
  showError('');
  showNotice('');
  $('problem-level').textContent = `Lv${p.level}`;
  $('problem-id').textContent = `#${p.id}`;
  const content = $('problem-content');
  content.replaceChildren();
  content.append(el('p', { class: 'statement' }, p.statement));
  if (p.display) content.append(el('div', { class: 'math-block' }, display(p.display)));
  if (state.family) content.append(el('p', { class: 'question-line' }, `系統：${p.family_label}`));
  for (const id of ['hint-button', 'answer-button', 'copy-link', 'print-problem', 'download-tex']) $(id).disabled = false;
  $('hint-button').textContent = 'ヒント';
  renderAnswer(p);
  renderDetails(p);
  history.replaceState(null, '', `#r=${encodeRecipe(p.recipe)}`);
  await typeset([content]);
  $('problem-title').focus({ preventScroll: true });
}
function completeRoutes(p) {
  return p.routes.filter((r) => r.complete);
}
function renderAnswer(p) {
  const routes = completeRoutes(p);
  const best = routes[0];
  $('method-title').textContent = best ? `解法：${best.label}（${best.operations.join(' → ')}）` : '';
  $('key-line').textContent = p.concrete_hint ? `この問題の鍵：${p.concrete_hint}` : '';
  $('key-line').hidden = !p.concrete_hint;
  $('solution-steps').replaceChildren(...(best?.steps ?? []).map(stepItem));
  $('answer-formula').replaceChildren(el('div', { class: 'math-block' }, display(p.answer)));
  const alts = $('alternate-container');
  alts.replaceChildren();
  routes.slice(1).forEach((r, i) => {
    const box = el('details', { class: 'alternate' },
      el('summary', {}, `別解 ${i + 1}：${r.label}`),
      el('p', { class: 'alt-meta' }, `${r.operations.join(' → ')}（スコア ${r.score}・Lv${r.level ?? '—'}）`),
      el('ol', { class: 'solution-steps' }, ...r.steps.map(stepItem)));
    box.addEventListener('toggle', () => { if (box.open) typeset([box]); });
    alts.append(box);
  });
  $('revealed-family').textContent = `${p.pattern_label} › ${p.family_label} › ${p.variant_label}（${p.chapter}）`;
}
function renderDetails(p) {
  const best = completeRoutes(p)[0];
  const blocks = $('block-list');
  blocks.replaceChildren();
  (best?.operations ?? []).forEach((op, i) => {
    if (i) blocks.append(el('span', { class: 'block-arrow' }, '→'));
    blocks.append(el('span', { class: 'block' }, op));
  });
  const table = el('table', { class: 'score-table' },
    el('thead', {}, el('tr', {}, el('th', {}, '解法'), el('th', {}, 'スコア'), el('th', {}, 'Lv'), el('th', {}, '検査'))));
  const body = el('tbody');
  for (const r of p.routes) {
    body.append(el('tr', {},
      el('td', {}, `${r.alternative ? '別解：' : ''}${r.label}`),
      el('td', {}, String(r.score)),
      el('td', {}, r.level ? `Lv${r.level}` : '—'),
      el('td', {}, r.complete ? '済' : '—')));
  }
  table.append(body);
  $('score-info').replaceChildren(
    el('p', { class: 'details-note' }, `種類：${KIND_LABEL[String(p.kind).toLowerCase().replace(/_/g, '')] ?? p.kind}・難易度 Lv${p.level}（スコア ${p.score}）・Lean区分 ${p.lean_tier}`),
    table);
  const checks = el('ul', { class: 'check-list' });
  for (const c of p.checks) checks.append(el('li', { class: c.passed ? 'ok' : 'ng' }, `${c.passed ? '✓' : '✗'} ${c.kind}：${c.detail}`));
  $('check-info').replaceChildren(el('p', { class: 'details-note' }, '答えの検査'), checks);
  $('recipe-details').hidden = false;
}

// ---------- actions ----------
async function generateOne() {
  if (state.busy) return;
  state.busy = true;
  $('generate').disabled = true;
  $('engine-status').textContent = '問題を作成中…';
  try {
    const seed = Math.floor(Math.random() * 2 ** 52);
    const p = await call('generate', { level: state.level, family: state.family, seed, history: loadHistory() });
    remember(p);
    await showProblem(p);
    $('engine-status').textContent = '生成エンジンの準備ができました';
  } catch (error) {
    showError(error.message);
    $('engine-status').textContent = '問題を作れませんでした';
  } finally {
    state.busy = false;
    $('generate').disabled = false;
  }
}
function showHint() {
  const p = state.problem;
  // the operations one by one; last, the key transformation where the problem has one
  const ops = completeRoutes(p)[0]?.operations ?? [];
  const extra = p.concrete_hint ? 1 : 0;
  const total = ops.length + extra;
  if (state.hintsShown >= total) return;
  state.hintsShown++;
  const hints = $('hints');
  hints.replaceChildren(el('div', { class: 'hint' }, el('strong', {}, `ヒント ${state.hintsShown} / ${total}`), ops.slice(0, state.hintsShown).join(' → '),
    state.hintsShown > ops.length ? el('div', {}, `この問題の鍵：${p.concrete_hint}`) : ''));
  $('hint-button').textContent = state.hintsShown < total ? '次のヒント' : 'ヒント（すべて表示）';
  typeset([hints]); // the key sentence may hold $…$
}
async function toggleAnswer() {
  const open = $('answer').hidden;
  $('answer').hidden = !open;
  $('answer-button').setAttribute('aria-expanded', String(open));
  if (open) await typeset([$('answer')]);
}
function encodeRecipe(recipe) {
  const bytes = new TextEncoder().encode(JSON.stringify(recipe));
  let s = '';
  for (const b of bytes) s += String.fromCharCode(b);
  return btoa(s).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
}
function decodeRecipe(text) {
  const b = atob(text.replace(/-/g, '+').replace(/_/g, '/'));
  return JSON.parse(new TextDecoder().decode(Uint8Array.from(b, (c) => c.charCodeAt(0))));
}
async function copyLink() {
  try {
    await navigator.clipboard.writeText(location.href);
    $('action-status').textContent = 'リンクをコピーしました';
  } catch {
    $('action-status').textContent = 'コピーできませんでした。アドレス欄のURLを使ってください';
  }
}
function download(text, type, name) {
  const a = el('a', { href: URL.createObjectURL(new Blob([text], { type })), download: name });
  document.body.append(a);
  a.click();
  a.remove();
  setTimeout(() => URL.revokeObjectURL(a.href), 1000);
}
function downloadRecipe() {
  const p = state.problem;
  download(JSON.stringify(p.recipe, null, 2), 'application/json', `integral-${p.id}.json`);
}
async function downloadTex() {
  const p = state.problem;
  const answers = !$('answer').hidden;
  try {
    download(await call('tex', { recipe: p.recipe, answers }), 'text/plain;charset=utf-8', `integral-${p.id}.tex`);
    $('action-status').textContent = answers ? '問題と解答の TeX を保存しました' : '問題の TeX を保存しました（答えを開くと解答も含みます）';
  } catch (error) {
    $('action-status').textContent = `TeX を作れませんでした：${error.message}`;
  }
}
async function replayRecipe(recipe, quiet = false) {
  try {
    const p = await call('replay', { recipe });
    state.level = p.level;
    for (const b of $('levels').querySelectorAll('button')) b.setAttribute('aria-pressed', String(Number(b.dataset.level) === p.level));
    renderFamilies();
    await showProblem(p);
    showNotice(p.notice);
    if (!quiet) $('replay-status').textContent = p.notice ? `再現しました（#${p.id}）。上の注意を確認してください` : `再現しました（#${p.id}）`;
  } catch (error) {
    if (quiet) showError(`リンクの問題を再現できませんでした：${error.message}`);
    else $('replay-status').textContent = `再現できませんでした：${error.message}`;
  }
}

// ---------- theme ----------
function renderTheme() {
  const dark = document.documentElement.dataset.theme !== 'light';
  $('theme-toggle').textContent = dark ? '☀' : '☾';
}
$('theme-toggle').addEventListener('click', () => {
  const next = document.documentElement.dataset.theme === 'light' ? 'dark' : 'light';
  document.documentElement.dataset.theme = next;
  try { localStorage.setItem('bookshelf:theme', next); } catch { /* ignore */ }
  renderTheme();
});

// ---------- wiring ----------
for (const button of $('levels').querySelectorAll('button')) {
  button.addEventListener('click', () => {
    state.level = Number(button.dataset.level);
    for (const b of $('levels').querySelectorAll('button')) b.setAttribute('aria-pressed', String(b === button));
    renderFamilies();
  });
}
$('family').addEventListener('change', (e) => { state.family = e.target.value; updateCount(); });
$('generate').addEventListener('click', generateOne);
$('hint-button').addEventListener('click', showHint);
$('answer-button').addEventListener('click', toggleAnswer);
$('copy-link').addEventListener('click', copyLink);
$('print-problem').addEventListener('click', () => window.print());
$('download-recipe').addEventListener('click', downloadRecipe);
$('download-tex').addEventListener('click', downloadTex);
$('clear-history').addEventListener('click', () => { saveHistory([]); });
$('replay-button').addEventListener('click', () => {
  let recipe;
  try {
    recipe = JSON.parse($('recipe-input').value);
  } catch {
    $('replay-status').textContent = 'JSON を読めません';
    return;
  }
  replayRecipe(recipe);
});

async function start() {
  renderTheme();
  updateHistoryCount();
  try {
    const [catalog, versions] = await Promise.all([call('catalog'), call('versions')]);
    state.catalog = catalog;
    $('family-count').textContent = catalog.length;
    $('variant-count').textContent = catalog.reduce((n, f) => n + f.variants.length, 0);
    const tag = `engine ${versions.engine} / rules ${versions.rules}`;
    $('version').textContent = `v${versions.engine}`;
    $('footer-version').textContent = tag;
    renderFamilies();
    $('generate').disabled = false;
    $('replay-button').disabled = false;
    $('engine-status').textContent = '生成エンジンの準備ができました';
    const m = location.hash.match(/^#r=([A-Za-z0-9_-]+)$/);
    if (m) {
      let recipe = null;
      try { recipe = decodeRecipe(m[1]); } catch { showError('リンクの Recipe を読めません。'); }
      if (recipe) await replayRecipe(recipe, true);
    }
  } catch (error) {
    showError(`生成エンジンを読み込めませんでした：${error.message}`);
    $('engine-status').textContent = '生成エンジンを読み込めませんでした';
  }
}
start();
