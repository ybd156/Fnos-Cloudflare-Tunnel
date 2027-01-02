/* Cloudflare Tunnel for fnOS — 前端应用（由 design/prototype.js 生产化）
 * 无外部依赖；所有数据来自 fncfd 的 /api/* 与 SSE。 */
const ICONS = {
  route: '<circle cx="6" cy="19" r="3"/><path d="M9 19h8.5a3.5 3.5 0 0 0 0-7h-11a3.5 3.5 0 0 1 0-7H15"/><circle cx="18" cy="5" r="3"/>',
  cloud: '<path d="M17.5 19H9a7 7 0 1 1 6.71-9h1.79a4.5 4.5 0 1 1 0 9Z"/>',
  scroll: '<path d="M15 12h-5"/><path d="M15 8h-5"/><path d="M19 17V5a2 2 0 0 0-2-2H4"/><path d="M8 21h12a2 2 0 0 0 2-2v-1a1 1 0 0 0-1-1H11a1 1 0 0 0-1 1v1a2 2 0 1 1-4 0V5a2 2 0 1 0-4 0v2a1 1 0 0 0 1 1h3"/>',
  settings: '<path d="M12.22 2h-.44a2 2 0 0 0-2 2v.18a2 2 0 0 1-1 1.73l-.43.25a2 2 0 0 1-2 0l-.15-.08a2 2 0 0 0-2.73.73l-.22.38a2 2 0 0 0 .73 2.73l.15.1a2 2 0 0 1 1 1.72v.51a2 2 0 0 1-1 1.74l-.15.09a2 2 0 0 0-.73 2.73l.22.38a2 2 0 0 0 2.73.73l.15-.08a2 2 0 0 1 2 0l.43.25a2 2 0 0 1 1 1.73V20a2 2 0 0 0 2 2h.44a2 2 0 0 0 2-2v-.18a2 2 0 0 1 1-1.73l.43-.25a2 2 0 0 1 2 0l.15.08a2 2 0 0 0 2.73-.73l.22-.39a2 2 0 0 0-.73-2.73l-.15-.08a2 2 0 0 1-1-1.74v-.5a2 2 0 0 1 1-1.74l.15-.09a2 2 0 0 0 .73-2.73l-.22-.38a2 2 0 0 0-2.73-.73l-.15.08a2 2 0 0 1-2 0l-.43-.25a2 2 0 0 1-1-1.73V4a2 2 0 0 0-2-2z"/><circle cx="12" cy="12" r="3"/>',
  sun: '<circle cx="12" cy="12" r="4"/><path d="M12 2v2"/><path d="M12 20v2"/><path d="m4.93 4.93 1.41 1.41"/><path d="m17.66 17.66 1.41 1.41"/><path d="M2 12h2"/><path d="M20 12h2"/><path d="m6.34 17.66-1.41 1.41"/><path d="m19.07 4.93-1.41 1.41"/>',
  moon: '<path d="M12 3a6 6 0 0 0 9 9 9 9 0 1 1-9-9Z"/>',
  cpu: '<rect width="16" height="16" x="4" y="4" rx="2"/><rect width="6" height="6" x="9" y="9" rx="1"/><path d="M15 2v2"/><path d="M15 20v2"/><path d="M2 15h2"/><path d="M2 9h2"/><path d="M20 15h2"/><path d="M20 9h2"/><path d="M9 2v2"/><path d="M9 20v2"/>',
  plus: '<path d="M5 12h14"/><path d="M12 5v14"/>',
  refresh: '<path d="M3 12a9 9 0 0 1 9-9 9.75 9.75 0 0 1 6.74 2.74L21 8"/><path d="M21 3v5h-5"/><path d="M21 12a9 9 0 0 1-9 9 9.75 9.75 0 0 1-6.74-2.74L3 16"/><path d="M8 16H3v5"/>',
  rotate: '<path d="M21 12a9 9 0 1 1-9-9c2.52 0 4.93 1 6.74 2.74L21 8"/><path d="M21 3v5h-5"/>',
  play: '<polygon points="6 3 20 12 6 21 6 3"/>',
  square: '<rect x="5" y="5" width="14" height="14" rx="2"/>',
  ellipsis: '<circle cx="12" cy="12" r="1.2" fill="currentColor" stroke="none"/><circle cx="19" cy="12" r="1.2" fill="currentColor" stroke="none"/><circle cx="5" cy="12" r="1.2" fill="currentColor" stroke="none"/>',
  'chevron-right': '<path d="m9 18 6-6-6-6"/>',
  'chevron-down': '<path d="m6 9 6 6 6-6"/>',
  'arrow-left': '<path d="m12 19-7-7 7-7"/><path d="M19 12H5"/>',
  'arrow-right': '<path d="M5 12h14"/><path d="m12 5 7 7-7 7"/>',
  external: '<path d="M15 3h6v6"/><path d="M10 14 21 3"/><path d="M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6"/>',
  copy: '<rect width="14" height="14" x="8" y="8" rx="2" ry="2"/><path d="M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2"/>',
  check: '<path d="M20 6 9 17l-5-5"/>',
  'check-circle': '<circle cx="12" cy="12" r="10"/><path d="m9 12 2 2 4-4"/>',
  search: '<circle cx="11" cy="11" r="8"/><path d="m21 21-4.3-4.3"/>',
  'triangle-alert': '<path d="m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3Z"/><path d="M12 9v4"/><path d="M12 17h.01"/>',
  globe: '<circle cx="12" cy="12" r="10"/><path d="M12 2a14.5 14.5 0 0 0 0 20 14.5 14.5 0 0 0 0-20"/><path d="M2 12h20"/>',
  clock: '<circle cx="12" cy="12" r="10"/><path d="M12 6v6l4 2"/>',
  activity: '<path d="M22 12h-2.48a2 2 0 0 0-1.93 1.46l-2.35 8.36a.25.25 0 0 1-.48 0L9.24 2.18a.25.25 0 0 0-.48 0l-2.35 8.36A2 2 0 0 1 4.49 12H2"/>',
  'shield-check': '<path d="M20 13c0 5-3.5 7.5-7.66 8.95a1 1 0 0 1-.67-.01C7.5 20.5 4 18 4 13V6a1 1 0 0 1 1-1c2 0 4.5-1.2 6.24-2.72a1.17 1.17 0 0 1 1.52 0C14.51 3.81 17 5 19 5a1 1 0 0 1 1 1z"/><path d="m9 12 2 2 4-4"/>',
  'shield-alert': '<path d="M20 13c0 5-3.5 7.5-7.66 8.95a1 1 0 0 1-.67-.01C7.5 20.5 4 18 4 13V6a1 1 0 0 1 1-1c2 0 4.5-1.2 6.24-2.72a1.17 1.17 0 0 1 1.52 0C14.51 3.81 17 5 19 5a1 1 0 0 1 1 1z"/><path d="M12 8v4"/><path d="M12 16h.01"/>',
  shield: '<path d="M20 13c0 5-3.5 7.5-7.66 8.95a1 1 0 0 1-.67-.01C7.5 20.5 4 18 4 13V6a1 1 0 0 1 1-1c2 0 4.5-1.2 6.24-2.72a1.17 1.17 0 0 1 1.52 0C14.51 3.81 17 5 19 5a1 1 0 0 1 1 1z"/>',
  key: '<path d="M2.586 17.414A2 2 0 0 0 2 18.828V21a1 1 0 0 0 1 1h3a1 1 0 0 0 1-1v-1a1 1 0 0 1 1-1h1a1 1 0 0 0 1-1v-1a1 1 0 0 1 1-1h.172a2 2 0 0 0 1.414-.586l.814-.814a6.5 6.5 0 1 0-4-4z"/><circle cx="16.5" cy="7.5" r=".8" fill="currentColor"/>',
  zap: '<path d="M4 14a1 1 0 0 1-.78-1.63l9.9-10.2a.5.5 0 0 1 .86.46l-1.92 6.02A1 1 0 0 0 13 10h7a1 1 0 0 1 .78 1.63l-9.9 10.2a.5.5 0 0 1-.86-.46l1.92-6.02A1 1 0 0 0 11 14z"/>',
  'file-code': '<path d="M10 12.5 8 15l2 2.5"/><path d="m14 12.5 2 2.5-2 2.5"/><path d="M14 2v4a2 2 0 0 0 2 2h4"/><path d="M15 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7z"/>',
  terminal: '<polyline points="4 17 10 11 4 5"/><line x1="12" x2="20" y1="19" y2="19"/>',
  pause: '<rect x="14" y="4" width="4" height="16" rx="1"/><rect x="6" y="4" width="4" height="16" rx="1"/>',
  hash: '<line x1="4" x2="20" y1="9" y2="9"/><line x1="4" x2="20" y1="15" y2="15"/><line x1="10" x2="8" y1="3" y2="21"/><line x1="16" x2="14" y1="3" y2="21"/>',
  trash: '<path d="M3 6h18"/><path d="M19 6v14c0 1-1 2-2 2H7c-1 0-2-1-2-2V6"/><path d="M8 6V4c0-1 1-2 2-2h4c1 0 2 1 2 2v2"/><line x1="10" x2="10" y1="11" y2="17"/><line x1="14" x2="14" y1="11" y2="17"/>',
  pencil: '<path d="M17 3a2.85 2.83 0 1 1 4 4L7.5 20.5 2 22l1.5-5.5Z"/>',
  download: '<path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/><polyline points="7 10 12 15 17 10"/><line x1="12" x2="12" y1="15" y2="3"/>',
  'arrow-down': '<path d="M12 17V3"/><path d="m6 11 6 6 6-6"/><path d="M19 21H5"/>',
  link: '<path d="M10 13a5 5 0 0 0 7.54.54l3-3a5 5 0 0 0-7.07-7.07l-1.72 1.71"/><path d="M14 11a5 5 0 0 0-7.54-.54l-3 3a5 5 0 0 0 7.07 7.07l1.71-1.71"/>',
  info: '<circle cx="12" cy="12" r="10"/><path d="M12 16v-4"/><path d="M12 8h.01"/>',
  loader: '<path d="M21 12a9 9 0 1 1-6.219-8.56"/>',
  x: '<path d="M18 6 6 18"/><path d="m6 6 12 12"/>',
  power: '<path d="M12 2v10"/><path d="M18.4 6.6a9 9 0 1 1-12.77.04"/>',
  sliders: '<line x1="21" x2="14" y1="4" y2="4"/><line x1="10" x2="3" y1="4" y2="4"/><line x1="21" x2="12" y1="12" y2="12"/><line x1="8" x2="3" y1="12" y2="12"/><line x1="21" x2="16" y1="20" y2="20"/><line x1="12" x2="3" y1="20" y2="20"/><line x1="14" x2="14" y1="2" y2="6"/><line x1="8" x2="8" y1="10" y2="14"/><line x1="16" x2="16" y1="18" y2="22"/>',
  gauge: '<path d="m12 14 4-4"/><path d="M3.34 19a10 10 0 1 1 17.32 0"/>',
  'corner-down-right': '<polyline points="15 10 20 15 15 20"/><path d="M4 4v7a4 4 0 0 0 4 4h12"/>',
  'help-circle': '<circle cx="12" cy="12" r="10"/><path d="M9.09 9a3 3 0 0 1 5.83 1c0 2-3 3-3 3"/><path d="M12 17h.01"/>',
  logout: '<path d="m16 17 5-5-5-5"/><path d="M21 12H9"/><path d="M9 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h4"/>',
  wifi: '<path d="M12 20h.01"/><path d="M2 8.82a15 15 0 0 1 20 0"/><path d="M5 12.859a10 10 0 0 1 14 0"/><path d="M8.5 16.429a5 5 0 0 1 7 0"/>',
};
function ic(name, cls = '') {
  return '<svg class="ic ' + cls + '" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">' + (ICONS[name] || ICONS.info) + '</svg>';
}
function esc(v) {
  return String(v == null ? '' : v).replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
}

/* ── world clock & formatting ── */
const now = () => new Date();
const pad2 = (n) => String(n).padStart(2, '0');
const hms = (d) => pad2(d.getHours()) + ':' + pad2(d.getMinutes()) + ':' + pad2(d.getSeconds());
const ymdhm = (d) => d.getFullYear() + '-' + pad2(d.getMonth() + 1) + '-' + pad2(d.getDate()) + ' ' + pad2(d.getHours()) + ':' + pad2(d.getMinutes());
const MIN = 60e3, HOUR = 3600e3, DAY = 24 * HOUR;
function fmtDur(ms) {
  if (ms < 0) ms = 0;
  if (ms < MIN) return Math.max(1, Math.round(ms / 1000)) + ' 秒';
  if (ms < HOUR) return Math.round(ms / MIN) + ' 分钟';
  if (ms < DAY) { const h = Math.floor(ms / HOUR), m = Math.round((ms % HOUR) / MIN); return m ? h + ' 小时 ' + m + ' 分钟' : h + ' 小时'; }
  const d = Math.floor(ms / DAY), h = Math.round((ms % DAY) / HOUR);
  return h ? d + ' 天 ' + h + ' 小时' : d + ' 天';
}
function rel(isoStr) {
  if (!isoStr) return '—';
  const diff = now().getTime() - Date.parse(isoStr);
  if (diff < 45e3) return '刚刚';
  if (diff < HOUR) return Math.max(1, Math.round(diff / MIN)) + ' 分钟前';
  if (diff < DAY) return Math.round(diff / HOUR) + ' 小时前';
  return Math.round(diff / DAY) + ' 天前';
}
function copyText(text) {
  const fallback = () => {
    const ta = document.createElement('textarea');
    ta.value = text; ta.style.position = 'fixed'; ta.style.opacity = '0';
    document.body.appendChild(ta); ta.select();
    try { document.execCommand('copy'); } catch (_) {}
    ta.remove();
  };
  if (navigator.clipboard && window.isSecureContext) navigator.clipboard.writeText(text).catch(fallback);
  else fallback();
}

/* ── mock data ── */
const TYPES = {
  local: { label: '本地管理', icon: 'route' },
  token: { label: 'Token', icon: 'key' },
  quick: { label: '快速隧道', icon: 'zap' },
  config: { label: '自定义配置', icon: 'file-code' },
};
const TYPE_META = {
  quick: { label: '快速隧道', icon: 'zap', tag: '最快上手', desc: '无需账号，立即获得一个临时的 trycloudflare.com 公网地址，适合临时演示与测试。' },
  token: { label: 'Token 隧道', icon: 'key', tag: '推荐 · 生产', desc: '粘贴 Zero Trust 控制台生成的 Token，路由由云端下发，适合长期运行的服务。' },
  local: { label: '本地管理隧道', icon: 'route', tag: '应用内管理', desc: '登录 Cloudflare 账号后，在应用内创建隧道、配置入站规则并自动添加 DNS 记录。' },
  config: { label: '自定义配置', icon: 'file-code', tag: '高级', desc: '直接使用您自己编写的 config.yml，应用只负责托管进程与查看日志。' },
};
const STATUS_LABEL = { running: '运行中', starting: '启动中', stopping: '停止中', stopped: '已停止', error: '异常' };

const DEFAULT_SETTINGS = { protocol: 'auto', edgeIpVersion: '', logLevel: 'info', metricsPort: 20241, region: '', extraArgs: '', autoStart: true, autoRestart: true };

/* ── real-time state & API ── */
const BASE = (() => {
  let p = location.pathname || '/';
  if (!p.endsWith('/')) {
    const last = p.slice(p.lastIndexOf('/') + 1);
    p = last.includes('.') ? p.slice(0, p.lastIndexOf('/') + 1) : p + '/';
  }
  return p + 'api/';
})();
const enc = encodeURIComponent;
const clone = (v) => JSON.parse(JSON.stringify(v));
function apiUrl(path) { return /^https?:/i.test(path) ? path : BASE + String(path).replace(/^\/+/, ''); }
async function api(path, opts = {}) {
  const init = { method: opts.method || 'GET', headers: { Accept: 'application/json' }, cache: 'no-store' };
  if (opts.body !== undefined) { init.headers['Content-Type'] = 'application/json'; init.body = JSON.stringify(opts.body); }
  let res;
  try { res = await fetch(apiUrl(path), init); } catch (_) { throw new Error('无法连接到 fncfd 服务，请确认应用正在运行'); }
  const text = await res.text();
  let data = null;
  if (text) { try { data = JSON.parse(text); } catch (_) { data = null; } }
  if (!res.ok) throw new Error((data && (data.error || data.message)) || ('请求失败（HTTP ' + res.status + '）'));
  return data;
}
function parseRoute() {
  const p = location.hash.replace(/^#\/?/, '').split('/').filter(Boolean);
  if (p[0] === 'tunnels') {
    if (p[1]) return { name: 'tunnel', id: decodeURIComponent(p[1]), tab: p[2] || 'overview' };
    return { name: 'tunnels' };
  }
  if (p[0] === 'account') return { name: 'account' };
  if (p[0] === 'logs') return { name: 'logs' };
  if (p[0] === 'settings') return { name: 'settings' };
  return { name: 'tunnels' };
}
function initialTheme() {
  try {
    const saved = localStorage.getItem('fncfd-theme');
    if (saved === 'light' || saved === 'dark') return saved;
    if (window.matchMedia && window.matchMedia('(prefers-color-scheme: dark)').matches) return 'dark';
  } catch (_) {}
  return 'light';
}
const state = {
  route: parseRoute(),
  theme: initialTheme(),
  filter: 'all',
  tunnels: [],
  logs: {},
  applog: [],
  logSeq: { app: 0, tunnel: {} },
  logInit: { app: false, tunnel: {} },
  logLoading: { tunnel: {} },
  lastSync: '—',
  account: { loggedIn: false, status: 'idle', url: '', error: '', checking: false, checks: null, certPath: '', remote: [], query: '' },
  settings: { ...DEFAULT_SETTINGS },
  savedSettings: { ...DEFAULT_SETTINGS },
  binary: { path: '', version: '', builtin_version: '', updated: false, exists: false, stale_version: '' },
  appUpdate: { checking: false, downloading: false, info: null, downloaded: null, error: '' },
  server: { version: '', startedAt: '', uptimeSec: 0, rust: false, gatewayPrefix: '' },
  logView: { tunnel: { filter: 'all', q: '', paused: false, linenos: true }, app: { filter: 'all', q: '', paused: false, linenos: true } },
  ui: { modal: null, menu: null, toast: null, probing: false, dnsBusy: false, binBusy: false, refreshing: false, saving: false, accountBusy: false, connected: true },
};
document.documentElement.dataset.theme = state.theme;
let toastTimer = null;
let pendingRender = false;
let renderTimer = null;
let snapPromise = null;
let snapAgain = false;
let dirtyTimer = null;
let resyncTimer = null;
let sse = null;
let sseOpened = false;

function toast(msg, kind = 'ok') {
  state.ui.toast = { msg, kind };
  renderToast();
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => { state.ui.toast = null; renderToast(); }, kind === 'err' ? 4600 : 2800);
}
function renderToast() {
  const root = document.getElementById('toast-root');
  if (!root) return;
  root.innerHTML = state.ui.toast
    ? '<div class="toast ' + (state.ui.toast.kind === 'err' ? 'is-err' : '') + '" role="status">' + ic(state.ui.toast.kind === 'err' ? 'triangle-alert' : 'check-circle') + '<span>' + esc(state.ui.toast.msg) + '</span></div>'
    : '';
}
function isTyping() {
  if (state.ui.modal) return true;
  const ae = document.activeElement;
  if (!ae) return false;
  if (ae.tagName === 'TEXTAREA') return true;
  if (ae.tagName === 'INPUT') { const t = (ae.type || 'text').toLowerCase(); return !['checkbox', 'radio', 'button', 'submit', 'file', 'range', 'color'].includes(t); }
  return false;
}
function scheduleRender() {
  pendingRender = true;
  if (isTyping()) return;
  if (renderTimer) return;
  renderTimer = setTimeout(() => {
    renderTimer = null;
    if (pendingRender && !isTyping()) { pendingRender = false; render(); }
  }, 90);
}
function rerender() { if (isTyping()) pendingRender = true; else render(); }

function applySnapshot(snap) {
  if (!snap || typeof snap !== 'object') return;
  const prevAccount = state.account;
  const hadDirty = isDirty();
  const s = snap.settings || DEFAULT_SETTINGS;
  state.savedSettings = clone(s);
  if (!hadDirty) state.settings = clone(s);
  state.tunnels = Array.isArray(snap.tunnels) ? snap.tunnels : [];
  state.tunnels.forEach((t) => {
    if (t.error === undefined) t.error = t.lastError || '';
    if (t.tokenPreview === undefined) t.tokenPreview = t.tokenMasked || '';
    if (t.dnsStatus === 'failed') t.dnsStatus = 'error';
    if (!t.transfer) t.transfer = { interrupted: 0, tooLarge: 0, reset: 0 };
    if (!Array.isArray(t.ingress)) t.ingress = [];
    if (!Array.isArray(t.origins)) t.origins = [];
  });
  const a = snap.account || {};
  state.account = {
    loggedIn: !!a.loggedIn, status: a.status || 'idle', url: a.url || '', error: a.error || '', checking: !!a.checking,
    checks: a.checks || null, certPath: a.certPath || '', remote: Array.isArray(a.remote) ? a.remote : [], query: prevAccount.query || '',
  };
  if (snap.binary) state.binary = { ...state.binary, ...snap.binary };
  state.server = { version: snap.version || '', startedAt: snap.startedAt || '', uptimeSec: snap.uptimeSec || 0, rust: !!snap.rust, gatewayPrefix: snap.gatewayPrefix || '' };
  if (typeof snap.binaryBusy === 'boolean' && snap.binaryBusy) state.ui.binBusy = true;
  state.lastSync = hms(now());
  const ids = new Set(state.tunnels.map((t) => t.id));
  Object.keys(state.logs).forEach((id) => { if (!ids.has(id)) { delete state.logs[id]; delete state.logSeq.tunnel[id]; delete state.logInit.tunnel[id]; } });
  if (prevAccount.status === 'waiting' && state.account.loggedIn) toast('登录成功，证书已保存到本机');
  else if (prevAccount.status === 'waiting' && state.account.status === 'idle' && state.account.error) toast(state.account.error, 'err');
  if (prevAccount.status === 'waiting' && state.account.loggedIn && wizardDraft) {
    const d = wizardDraft; wizardDraft = null;
    if (d && d.kind === 'wizard') {
      d.cloudMode = state.account.remote.length ? 'existing' : 'new';
      d.errors = {}; d.submitError = '';
      state.ui.modal = d;
      renderModal();
    }
  }
  updateDirtyUI();
  scheduleRender();
}
function refreshSnapshot() {
  if (snapPromise) { snapAgain = true; return snapPromise; }
  snapPromise = (async () => {
    try {
      do {
        snapAgain = false;
        const snap = await api('snapshot');
        applySnapshot(snap);
      } while (snapAgain);
    } finally { snapPromise = null; }
  })();
  return snapPromise;
}

/* ── logs: fetch + SSE ── */
async function loadAppLogs() {
  try {
    const r = await api('logs?limit=300');
    state.applog = (r.lines || []).map((x) => x.line);
    state.logSeq.app = r.lastSeq || 0;
  } catch (_) { state.logInit.app = false; throw _; }
}
async function loadTunnelLogs(id, force) {
  if (!id) return;
  if (!force && state.logLoading.tunnel[id]) return;
  state.logLoading.tunnel[id] = true;
  try {
    const r = await api('tunnels/' + enc(id) + '/logs?limit=600');
    const seq = r.lastSeq || 0;
    const cur = state.logSeq.tunnel[id] || 0;
    if (cur <= seq) { state.logs[id] = (r.lines || []).map((x) => x.line); state.logSeq.tunnel[id] = seq; }
  } finally { state.logLoading.tunnel[id] = false; }
}
function ensureRouteLogs() {
  const r = state.route;
  if (r.name === 'logs' && !state.logInit.app) {
    state.logInit.app = true;
    loadAppLogs().then(() => { if (state.route.name === 'logs') refreshLogView('app'); }).catch(() => {});
  }
  if (r.name === 'tunnel' && (r.tab === 'logs' || r.tab === 'overview')) {
    const id = r.id;
    if (!state.logInit.tunnel[id]) {
      state.logInit.tunnel[id] = true;
      loadTunnelLogs(id).then(() => {
        if (state.route.name === 'tunnel' && state.route.id === id) {
          if (state.route.tab === 'logs') refreshLogView('tunnel');
          else if (state.route.tab === 'overview') scheduleRender();
        }
      }).catch(() => {});
    }
  }
}
function resyncLogs() {
  if (resyncTimer) return;
  resyncTimer = setTimeout(async () => {
    resyncTimer = null;
    try {
      const r = await api('logs?limit=300');
      state.applog = (r.lines || []).map((x) => x.line);
      state.logSeq.app = r.lastSeq || 0;
      if (state.route.name === 'logs') refreshLogView('app');
    } catch (_) {}
    const rt = state.route;
    if (rt.name === 'tunnel' && (rt.tab === 'logs' || rt.tab === 'overview')) {
      try {
        await loadTunnelLogs(rt.id, true);
        if (state.route.name === 'tunnel' && state.route.id === rt.id) {
          if (state.route.tab === 'logs') refreshLogView('tunnel');
          else if (state.route.tab === 'overview') scheduleRender();
        }
      } catch (_) {}
    }
  }, 30);
}
function handleAppLog(item) {
  if (!item || typeof item.seq !== 'number' || typeof item.line !== 'string') return;
  if (item.seq <= state.logSeq.app) return;
  if (state.logSeq.app && item.seq > state.logSeq.app + 1) resyncLogs();
  state.logSeq.app = item.seq;
  state.applog.push(item.line);
  if (state.applog.length > 300) state.applog.splice(0, state.applog.length - 300);
  if (state.route.name === 'logs' && !state.logView.app.paused) appendLiveLog('app', item.line);
}
function handleTunnelLog(id, item) {
  if (!id || id === '__login__' || !item || typeof item.seq !== 'number' || typeof item.line !== 'string') return;
  if (!state.tunnels.some((t) => t.id === id)) return;
  const cur = state.logSeq.tunnel[id] || 0;
  if (item.seq <= cur) return;
  if (cur && item.seq > cur + 1) resyncLogs();
  state.logSeq.tunnel[id] = item.seq;
  const lines = state.logs[id] || (state.logs[id] = []);
  lines.push(item.line);
  if (lines.length > 600) lines.splice(0, lines.length - 600);
  const r = state.route;
  if (r.name === 'tunnel' && r.id === id) {
    if (r.tab === 'logs' && !state.logView.tunnel.paused) appendLiveLog('tunnel', item.line);
    else if (r.tab === 'overview') scheduleRender();
  }
}
function connectSSE() {
  if (!window.EventSource) { state.ui.connected = false; return; }
  try { sse = new EventSource(apiUrl('events')); } catch (_) { state.ui.connected = false; return; }
  sse.onopen = () => {
    state.ui.connected = true;
    if (sseOpened) { refreshSnapshot().catch(() => {}); resyncLogs(); }
    sseOpened = true;
  };
  sse.onerror = () => { state.ui.connected = false; };
  sse.onmessage = (e) => {
    let d;
    try { d = JSON.parse(e.data); } catch (_) { return; }
    if (!d || !d.type) return;
    if (d.type === 'dirty') {
      if (d.scope === 'all') resyncLogs();
      if (dirtyTimer) return;
      dirtyTimer = setTimeout(() => { dirtyTimer = null; refreshSnapshot().catch(() => {}); }, 80);
    } else if (d.type === 'app-log') {
      handleAppLog(d.line);
    } else if (d.type === 'tunnel-log') {
      handleTunnelLog(d.id, d.line);
    }
  };
}


/* ── derived helpers ── */
const findTunnel = (id) => state.tunnels.find((t) => t.id === id);
const isDirty = () => JSON.stringify(state.settings) !== JSON.stringify(state.savedSettings);
function statusPill(t) {
  const map = { running: 'pill-ok', starting: 'pill-warn', stopping: 'pill-warn', stopped: 'pill-neutral', error: 'pill-err' };
  return '<span class="pill ' + map[t.status] + '"><span class="pdot"></span>' + STATUS_LABEL[t.status] + '</span>';
}
function typeBadge(t) {
  const m = TYPES[t.type] || TYPES.config;
  return '<span class="badge">' + ic(m.icon) + m.label + '</span>';
}
function originStateOf(t, hostname, service) {
  if (!t.origins || !t.origins.length) return 'unknown';
  const o = t.origins.find((x) => x.hostname === hostname && x.service === service) || t.origins.find((x) => x.hostname === hostname);
  if (!o) return 'unknown';
  return o.ok ? 'ok' : 'bad';
}
function originSummary(t) {
  if (!t.origins || !t.origins.length) return { ok: 0, total: 0, level: 'unknown' };
  const ok = t.origins.filter((o) => o.ok).length;
  return { ok, total: t.origins.length, level: ok === t.origins.length ? 'ok' : 'bad' };
}
function quickTargetParts(t) {
  const m = /^(https?|tcp|ssh):\/\/([^/:]+)(?::(\d+))?/i.exec(t.target || '');
  return m ? { protocol: m[1].toLowerCase(), host: m[2], port: m[3] || '' } : { protocol: 'http', host: t.target || '127.0.0.1', port: '' };
}

/* ── log parsing / rendering ── */
function stripAnsi(s) {
  return String(s == null ? '' : s)
    .replace(/\x1b\][^\x07\x1b]*(?:\x07|\x1b\\)/g, '')
    .replace(/\x1b\[[0-9;?]*[ -/]*[@-~]/g, '')
    .replace(/\r/g, '');
}
function parseLog(line) {
  const raw = stripAnsi(line);
  let time = '', lvl = '', msg = raw, cls = '';
  let m = /^\[(\d{2}:\d{2}:\d{2})\]\s+(\S+)?\s*(.*)$/.exec(raw);
  if (m) {
    time = m[1]; lvl = m[2] || ''; msg = m[3] || '';
  } else {
    // cloudflared 原始输出：2026-01-01T12:00:00Z INF message
    m = /^(\d{4}-\d{2}-\d{2})[T ](\d{2}:\d{2}:\d{2})(?:\.\d+)?(?:Z|[+-]\d{2}:?\d{2})?\s+([A-Za-z]+)\s+(.*)$/.exec(raw);
    if (m) { time = m[2]; lvl = m[3]; msg = m[4] || ''; }
  }
  const u = lvl.toUpperCase();
  if (['ERR', 'ERROR', 'FATAL', 'FTL'].includes(u)) cls = 'is-err';
  else if (['WRN', 'WARN'].includes(u)) cls = 'is-warn';
  else if (['DBG', 'DEBUG', 'TRC', 'TRACE'].includes(u)) cls = 'is-debug';
  if (!cls && /Request Entity Too Large|stream (?:error|closed|reset)|unexpected EOF|connection reset by peer|broken pipe|context canceled|Unable to reach the origin|Bad Gateway/i.test(msg)) cls = 'is-stream';
  return { time, lvl, msg, cls, raw };
}
function logLineHtml(item, withLn) {
  const p = item.parsed || parseLog(item.line);
  const ln = withLn ? '<span class="ln">' + (item.idx + 1) + '</span>' : '';
  const lvl = p.lvl ? '<span class="lvl">' + esc(p.lvl) + '</span>' : '';
  return '<div class="logline ' + p.cls + '">' + ln + '<span class="lt">' + esc(p.time) + '</span><span class="lm">' + lvl + esc(p.msg) + '</span></div>';
}
function filterLogLines(lines, lv) {
  const q = lv.q.trim().toLowerCase();
  const out = [];
  lines.forEach((line, idx) => {
    const parsed = parseLog(line);
    if (lv.filter === 'err' && parsed.cls !== 'is-err') return;
    if (lv.filter === 'warn' && parsed.cls !== 'is-warn') return;
    if (q && !parsed.raw.toLowerCase().includes(q)) return;
    out.push({ line, idx, parsed });
  });
  return out;
}
function logCounts(lines) {
  let err = 0, warn = 0;
  lines.forEach((l) => { const c = parseLog(l).cls; if (c === 'is-err') err++; else if (c === 'is-warn') warn++; });
  return { all: lines.length, err, warn };
}
function logLinesHtml(items, withLn, emptyText) {
  if (!items.length) return '<div class="empty-log">' + esc(emptyText || '没有匹配的日志行') + '</div>';
  return items.map((it) => logLineHtml(it, withLn)).join('');
}
function logScopeLines(scope) {
  return scope === 'app' ? state.applog : (state.logs[state.route.id] || []);
}
function logToolbarHtml(scope) {
  const lv = state.logView[scope];
  const lines = logScopeLines(scope);
  const c = logCounts(lines);
  return '<div class="logbar">' +
    '<span class="live ' + (lv.paused ? 'is-paused' : 'is-live') + '"><span class="ldot"></span>' + (lv.paused ? '已暂停' : '实时') + '</span>' +
    '<button class="chip ' + (lv.filter === 'all' ? 'is-on' : '') + '" data-action="log-filter" data-scope="' + scope + '" data-filter="all">全部 <span class="cnt">' + c.all + '</span></button>' +
    '<button class="chip ' + (lv.filter === 'err' ? 'is-on' : '') + '" data-action="log-filter" data-scope="' + scope + '" data-filter="err">错误 <span class="cnt">' + c.err + '</span></button>' +
    '<button class="chip ' + (lv.filter === 'warn' ? 'is-on' : '') + '" data-action="log-filter" data-scope="' + scope + '" data-filter="warn">警告 <span class="cnt">' + c.warn + '</span></button>' +
    '<span class="spacer"></span>' +
    '<div class="search">' + ic('search') + '<input class="input" type="search" data-logq="' + scope + '" placeholder="筛选日志内容…" value="' + esc(lv.q) + '" aria-label="筛选日志内容"></div>' +
    '<button class="iconbtn ' + (lv.linenos ? 'is-on' : '') + '" data-action="log-linenos" data-scope="' + scope + '" title="显示行号" aria-pressed="' + lv.linenos + '">' + ic('hash') + '</button>' +
    '<button class="chip" data-action="log-pause" data-scope="' + scope + '">' + ic(lv.paused ? 'play' : 'pause') + (lv.paused ? '继续' : '暂停') + '</button>' +
    '<button class="chip" data-action="log-copy" data-scope="' + scope + '">' + ic('copy') + '复制</button>' +
    '</div>';
}
function refreshLogView(scope) {
  const lv = state.logView[scope];
  const lines = logScopeLines(scope);
  const view = document.getElementById(scope === 'app' ? 'applog-view' : 'tunnel-log-view');
  if (!view) return;
  const items = filterLogLines(lines, lv);
  const nearBottom = view.scrollHeight - view.scrollTop - view.clientHeight < 48 || !view.firstElementChild;
  view.innerHTML = logLinesHtml(items, lv.linenos, lines.length ? '没有匹配的日志行' : '暂无日志');
  view.classList.toggle('no-ln', !lv.linenos);
  if (nearBottom) view.scrollTop = view.scrollHeight;
  const c = logCounts(lines);
  document.querySelectorAll('[data-action="log-filter"][data-scope="' + scope + '"]').forEach((b) => {
    const cnt = b.querySelector('.cnt');
    if (cnt) cnt.textContent = c[b.dataset.filter];
  });
  const meta = document.getElementById(scope === 'app' ? 'applog-meta' : 'tlog-meta');
  if (meta) {
    meta.textContent = scope === 'app'
      ? '共 ' + lines.length + ' 行 · 更新于 ' + hms(now())
      : '显示 ' + items.length + ' / ' + lines.length + ' 行 · 环形缓冲保留最近 2000 行（界面显示最近 600 行）';
  }
}
/* head.js 已把新行写入 state，这里只负责增量渲染 */
function appendLiveLog(scope, line) {
  const lines = logScopeLines(scope);
  const lv = state.logView[scope];
  const view = document.getElementById(scope === 'app' ? 'applog-view' : 'tunnel-log-view');
  if (!view) return;
  const idx = lines.length - 1;
  const parsed = parseLog(line);
  const q = lv.q.trim().toLowerCase();
  const pass = (lv.filter === 'all' || (lv.filter === 'err' && parsed.cls === 'is-err') || (lv.filter === 'warn' && parsed.cls === 'is-warn')) && (!q || parsed.raw.toLowerCase().includes(q));
  if (pass) {
    const nearBottom = view.scrollHeight - view.scrollTop - view.clientHeight < 48;
    const empty = view.querySelector('.empty-log');
    if (empty) view.innerHTML = '';
    view.insertAdjacentHTML('beforeend', logLineHtml({ line, idx, parsed }, lv.linenos));
    while (view.children.length > 600) view.removeChild(view.firstElementChild);
    if (nearBottom) view.scrollTop = view.scrollHeight;
  }
  const c = logCounts(lines);
  document.querySelectorAll('[data-action="log-filter"][data-scope="' + scope + '"]').forEach((b) => {
    const cnt = b.querySelector('.cnt');
    if (cnt) cnt.textContent = c[b.dataset.filter];
  });
  const meta = document.getElementById(scope === 'app' ? 'applog-meta' : 'tlog-meta');
  if (meta) {
    meta.textContent = scope === 'app'
      ? '共 ' + lines.length + ' 行 · 更新于 ' + hms(now())
      : '显示 ' + view.querySelectorAll('.logline').length + ' / ' + lines.length + ' 行 · 环形缓冲保留最近 2000 行（界面显示最近 600 行）';
  }
}

/* ── sidebar ── */
function sidebarHtml() {
  const r = state.route;
  const active = (name) => (name === 'tunnels' ? (r.name === 'tunnels' || r.name === 'tunnel') : r.name === name);
  const errCount = state.tunnels.filter((t) => t.status === 'error').length;
  const item = (name, href, icon, label, extra = '') =>
    '<a class="nav-item ' + (active(name) ? 'is-active' : '') + '" href="' + href + '"' + (active(name) ? ' aria-current="page"' : '') + '>' + ic(icon) + '<span>' + label + '</span>' + extra + '</a>';
  return '<aside class="sidebar">' +
    '<div class="brand"><img src="icon2.png" alt=""><div><div class="brand-name">Cloudflare Tunnel</div><div class="brand-sub">飞牛 fnOS · 内网穿透</div></div></div>' +
    '<div class="nav-label">工作台</div>' +
    '<nav class="nav" aria-label="主导航">' +
    item('tunnels', '#/tunnels', 'route', '隧道', '<span class="nav-count' + (errCount ? ' is-alert' : '') + '">' + state.tunnels.length + '</span>') +
    item('account', '#/account', 'cloud', '账号') +
    item('logs', '#/logs', 'scroll', '服务日志') +
    item('settings', '#/settings', 'settings', '设置') +
    '</nav>' +
    '<div class="side-foot">' +
    (() => { const b = state.binary || {}; const ver = b.exists ? (b.version || '未知版本') : '未安装'; const sub = !b.exists ? '未找到可执行文件' : (b.updated ? '数据目录更新版' + (b.builtin_version ? ' · 可恢复内置 ' + b.builtin_version : '') : '内置版本' + (b.stale_version ? ' · 已忽略旧副本 ' + b.stale_version : '')); return '<div class="side-card">' + ic('cpu') + '<div><div class="t">cloudflared ' + esc(ver) + '</div><div class="s">' + esc(sub) + '</div></div></div>'; })() +
    '<div class="themeseg" role="group" aria-label="外观">' +
    '<button class="' + (state.theme === 'light' ? 'is-on' : '') + '" data-action="theme" data-theme="light">' + ic('sun') + '浅色</button>' +
    '<button class="' + (state.theme === 'dark' ? 'is-on' : '') + '" data-action="theme" data-theme="dark">' + ic('moon') + '深色</button>' +
    '</div></div></aside>';
}

/* ── view: tunnel list ── */
function tunnelMetaHtml(t) {
  const parts = [];
  if (t.status === 'running' || t.status === 'starting' || t.status === 'stopping') {
    if (t.startedAt) parts.push('<span class="m">' + ic('clock') + '已运行 ' + fmtDur(now() - Date.parse(t.startedAt)) + '</span>');
    if (t.type === 'local') {
      const s = originSummary(t);
      if (s.total) parts.push('<span class="m ' + (s.level === 'ok' ? 'is-ok' : 'is-bad') + '">' + ic(s.level === 'ok' ? 'activity' : 'triangle-alert') + '源站 ' + s.ok + '/' + s.total + ' 可达</span>');
      else parts.push('<span class="m">' + ic('activity') + '源站未探测</span>');
      if (t.dnsStatus === 'ok') parts.push('<span class="m is-ok">' + ic('shield-check') + 'DNS 已生效</span>');
      else if (t.dnsStatus === 'error') parts.push('<span class="m is-bad">' + ic('shield-alert') + 'DNS 待修复</span>');
      else parts.push('<span class="m">' + ic('shield') + '未启用自动 DNS</span>');
    } else if (t.type === 'quick') {
      parts.push('<span class="m">' + ic('activity') + '目标 <span class="mono" style="font-size:11.5px">' + esc(t.target) + '</span></span>');
      if (t.transfer && t.transfer.tooLarge > 0) parts.push('<span class="m is-warn">' + ic('triangle-alert') + t.transfer.tooLarge + ' 次请求体超限</span>');
    } else if (t.type === 'token') {
      if (!t.originError) parts.push('<span class="m">' + ic('activity') + '源站由日志监测</span>');
    }
  } else if (t.status === 'stopped') {
    if (t.stoppedAt) parts.push('<span class="m">' + ic('clock') + rel(t.stoppedAt) + '停止</span>');
    parts.push('<span class="m">' + ic('power') + '开机自启 ' + (t.autoStart ? '开启' : '关闭') + '</span>');
    if (t.type === 'local' && t.ingress && t.ingress[0] && t.ingress[0].hostname) parts.push('<span class="m">' + ic('globe') + esc(t.ingress[0].hostname) + '</span>');
  } else if (t.status === 'error') {
    parts.push('<span class="m is-bad">' + ic('rotate') + '已自动重试 ' + (t.attempts || 0) + ' 次</span>');
    if (t.lastExitAt) parts.push('<span class="m">' + ic('clock') + rel(t.lastExitAt) + '退出 · 退出码 ' + (t.lastExitCode == null ? '—' : t.lastExitCode) + '</span>');
    if (t.autoRestart) parts.push('<span class="m">' + ic('power') + '等待下一次自动重启</span>');
  }
  return '<div class="tunnel-meta">' + parts.join('') + '</div>';
}
function tunnelAddrsHtml(t) {
  if (t.type === 'quick' && t.url) {
    return '<div class="tunnel-addrs"><a class="addr" href="#" data-action="noop" title="临时公网地址"><span>' + esc(t.url.replace(/^https:\/\//, '')) + '</span>' + ic('external') + '</a><span class="badge" style="height:26px">临时地址</span></div>';
  }
  if (t.type === 'token') {
    return '<div class="tunnel-addrs"><span class="addr is-cloud">' + ic('cloud') + '<span>公网主机名由 Cloudflare 云端下发</span></span></div>';
  }
  if (t.type === 'local' || t.type === 'config') {
    const rules = (t.ingress || []).filter((r) => r.hostname);
    if (!rules.length) return '<div class="tunnel-addrs"><span class="addr is-cloud">' + ic('globe') + '<span>尚未配置公网主机名</span></span></div>';
    return '<div class="tunnel-addrs">' + rules.map((r) => '<a class="addr" href="https://' + esc(r.hostname) + '" target="_blank" rel="noopener" title="在浏览器中打开"><span>' + esc(r.hostname) + '</span>' + ic('external') + '</a>').join('') + '</div>';
  }
  return '';
}
function tunnelCalloutHtml(t) {
  if (t.originError) {
    return '<div class="tunnel-callout is-err">' + ic('triangle-alert') + '<div class="cl-text"><b>源站连不上</b> · <code>' + esc(t.originError.service) + '</code> · ' + rel(t.originError.at) + ' — ' + esc(t.originError.message) + '。访问者会看到 502。</div></div>';
  }
  if (t.status === 'error' && t.error) {
    return '<div class="tunnel-callout is-err">' + ic('triangle-alert') + '<div class="cl-text"><b>' + esc(t.error) + '</b>' + (t.autoRestart ? ' · 已重试 ' + (t.attempts || 0) + ' 次，等待下一次自动重启。' : '。') + ' <a class="link" href="#/tunnels/' + t.id + '/logs" style="color:inherit;text-decoration:underline">查看日志</a></div></div>';
  }
  return '';
}
function toggleBtnHtml(t) {
  const cls = 'btn btn-sm ';
  if (t.status === 'running') return '<button class="' + cls + 'btn-outline" data-action="toggle" data-id="' + t.id + '">' + ic('square') + '停止</button>';
  if (t.status === 'stopped' || t.status === 'error') return '<button class="' + cls + 'btn-ink" data-action="toggle" data-id="' + t.id + '">' + ic('play') + (t.status === 'error' ? '重新启动' : '启动') + '</button>';
  return '<button class="' + cls + 'btn-outline" disabled>' + ic('loader', 'spin') + (STATUS_LABEL[t.status] || '处理中') + '…</button>';
}
function tunnelCardHtml(t) {
  return '<article class="tunnel st-' + t.status + '" data-id="' + t.id + '">' +
    '<div class="tunnel-main">' +
    '<div class="tunnel-top"><span class="sdot is-' + t.status + '"></span><h3 class="tunnel-name">' + esc(t.name) + '</h3>' + typeBadge(t) + statusPill(t) + '</div>' +
    tunnelAddrsHtml(t) + tunnelMetaHtml(t) + tunnelCalloutHtml(t) +
    '</div>' +
    '<div class="tunnel-side">' + toggleBtnHtml(t) +
    '<a class="btn btn-ghost btn-sm" href="#/tunnels/' + t.id + '/overview">详情' + ic('chevron-right') + '</a>' +
    '<button class="iconbtn" data-action="menu" data-id="' + t.id + '" aria-label="更多操作" title="更多操作">' + ic('ellipsis') + '</button>' +
    '</div></article>';
}
function needsAttention(t) {
  return t.status === 'error' || (t.status === 'running' && (t.originError || originSummary(t).level === 'bad'));
}
function matchesFilter(t) {
  if (state.filter === 'all') return true;
  if (state.filter === 'running') return t.status === 'running' || t.status === 'starting' || t.status === 'stopping';
  if (state.filter === 'attention') return needsAttention(t);
  if (state.filter === 'stopped') return t.status === 'stopped';
  return true;
}
function viewTunnels() {
  const list = state.tunnels;
  const counts = {
    all: list.length,
    running: list.filter((t) => t.status === 'running' || t.status === 'starting' || t.status === 'stopping').length,
    attention: list.filter(needsAttention).length,
    stopped: list.filter((t) => t.status === 'stopped').length,
  };
  const shown = list.filter(matchesFilter);
  const bad = list.filter((t) => t.status === 'running' && (t.originError || originSummary(t).level === 'bad'));
  const notice = bad.length
    ? '<div class="notice notice-err">' + ic('triangle-alert') + '<div class="notice-text"><b>' + bad.length + ' 个隧道的源站连不上</b> · ' + bad.map((t) => esc(t.name)).join('、') + ' 的访问者会看到 502，请检查本地服务是否在运行。</div><a class="btn btn-outline btn-sm" href="#/tunnels/' + bad[0].id + '/overview">查看 ' + esc(bad[0].name) + '</a></div>'
    : '';
  const filters = [
    ['all', '全部', '', counts.all],
    ['running', '运行中', 'ok', counts.running],
    ['attention', '需关注', 'err', counts.attention],
    ['stopped', '已停止', '', counts.stopped],
  ].map(([key, label, dot, n]) => '<button class="filter ' + (state.filter === key ? 'is-active' : '') + '" data-action="filter" data-filter="' + key + '" aria-pressed="' + (state.filter === key) + '">' + (dot ? '<span class="dot ' + dot + '"></span>' : '') + label + ' <span class="n">' + n + '</span></button>').join('');
  const body = shown.length
    ? '<div class="tlist">' + shown.map(tunnelCardHtml).join('') + '</div>'
    : '<div class="empty"><img src="icon2.png" alt=""><h3>没有符合条件的隧道</h3><p>' + (list.length ? '换个筛选条件看看，或者新建一条隧道。' : '还没有隧道。可以从一条免费、无需账号的快速隧道开始。') + '</p><button class="btn btn-primary" data-action="new-tunnel">' + ic('plus') + '新建隧道</button></div>';
  return '<div class="page-head"><div><div class="eyebrow">工作台</div><h1>隧道</h1><div class="page-sub">管理每条隧道的启停、公网入口与源站健康。状态实时同步，无需手动刷新。</div></div>' +
    '<div class="head-actions"><button class="btn btn-outline btn-sm" data-action="refresh">' + ic('refresh', state.ui.refreshing ? 'spin' : '') + '刷新</button><button class="btn btn-primary btn-sm" data-action="new-tunnel">' + ic('plus') + '新建隧道</button></div></div>' +
    notice +
    '<div class="filters">' + filters + '<span class="spacer"></span><span class="updated">' + ic('check-circle') + '已同步 · ' + state.lastSync + '</span></div>' +
    body;
}

/* ── view: tunnel detail ── */
function detailHeadHtml(t) {
  const subParts = [];
  subParts.push('<span>' + (TYPES[t.type] || TYPES.config).label + '</span>');
  if (t.type === 'local' && t.tunnelName) subParts.push('<span>云端名称 <span class="mono">' + esc(t.tunnelName) + '</span></span>');
  if (t.status === 'running' && t.startedAt) subParts.push('<span>已运行 ' + fmtDur(now() - Date.parse(t.startedAt)) + '</span>');
  if (t.note) subParts.push('<span>' + esc(t.note) + '</span>');
  let actions = '';
  if (t.status === 'running') {
    actions = '<button class="btn btn-outline btn-sm" data-action="restart" data-id="' + t.id + '">' + ic('rotate') + '重启</button>' + toggleBtnHtml(t) + '<button class="iconbtn" data-action="menu" data-id="' + t.id + '" aria-label="更多操作">' + ic('ellipsis') + '</button>';
  } else if (t.status === 'stopped' || t.status === 'error') {
    actions = toggleBtnHtml(t) + '<button class="btn btn-outline btn-sm" data-action="edit" data-id="' + t.id + '">' + ic('pencil') + '编辑配置</button><button class="iconbtn" data-action="menu" data-id="' + t.id + '" aria-label="更多操作">' + ic('ellipsis') + '</button>';
  } else {
    actions = toggleBtnHtml(t);
  }
  return '<a class="back" href="#/tunnels">' + ic('arrow-left') + '全部隧道</a>' +
    '<div class="detail-head"><div><div class="detail-title"><span class="sdot is-' + t.status + '"></span><h1>' + esc(t.name) + '</h1>' + typeBadge(t) + statusPill(t) + '</div><div class="detail-sub">' + subParts.join('') + '</div></div><div class="detail-actions">' + actions + '</div></div>';
}
function detailTabsHtml(t) {
  const tabs = [['overview', '概览', 'gauge'], ['routes', '路由', 'route'], ['logs', '日志', 'terminal'], ['config', '配置', 'sliders']];
  return '<nav class="dtabs" aria-label="隧道详情">' + tabs.map(([key, label, icon]) => {
    const on = state.route.tab === key;
    return '<a class="dtab ' + (on ? 'is-on' : '') + '" href="#/tunnels/' + t.id + '/' + key + '"' + (on ? ' aria-current="page"' : '') + '>' + ic(icon) + label + '</a>';
  }).join('') + '</nav>';
}
function routeStateHtml(stateKey) {
  if (stateKey === 'ok') return '<span class="route-state ok">' + ic('check-circle') + '可达</span>';
  if (stateKey === 'bad') return '<span class="route-state bad">' + ic('triangle-alert') + '不可达</span>';
  return '<span class="route-state unknown">' + ic('help-circle') + '未探测</span>';
}
function publicAccessPanelHtml(t) {
  let body = '';
  let count = '';
  if (t.type === 'quick') {
    count = '<span class="badge">临时</span>';
    body = (t.url
        ? '<div class="quick-url"><span class="u">' + esc(t.url) + '</span><button class="iconbtn" data-action="copy" data-text="' + esc(t.url) + '" title="复制地址">' + ic('copy') + '</button><a class="iconbtn" href="' + esc(t.url) + '" target="_blank" rel="noopener" title="打开">' + ic('external') + '</a></div>'
        : '<div class="quick-url"><span class="u" style="color:var(--text-2)">' + (t.status === 'running' ? '等待 cloudflared 分配临时地址…' : '启动后分配临时地址') + '</span></div>') +
      '<div class="route-row" style="margin-top:6px"><div class="route-ico">' + ic('activity') + '</div><div class="route-main"><div class="route-svc" style="margin:0"><span class="arrow">→</span> ' + esc(t.target) + '</div></div>' + routeStateHtml(originStateOf(t, t.origins[0] && t.origins[0].hostname, t.target)) + '</div>' +
      '<div class="route-note" style="margin-top:6px">' + ic('info') + '<div>这是临时地址，每次重启隧道都会变化，且不能绑定自定义域名或配置 DNS 路由。需要固定入口时请改用 Token 隧道或本地管理隧道。</div></div>';
  } else if (t.type === 'token') {
    count = '<span class="badge">' + ic('cloud') + '云端路由</span>';
    body = '<div class="route-note">' + ic('cloud') + '<div><b style="color:var(--text);font-weight:600">路由由 Cloudflare 云端管理。</b> Token 隧道在 Zero Trust 控制台配置 Public Hostname，本机不保存入站规则，也无法主动探测源站；源站异常会从 cloudflared 日志中识别并显示在概览中。</div></div>';
  } else {
    const rules = (t.ingress || []).filter((r) => r.hostname || r.service);
    count = '<span class="badge">' + rules.length + ' 个域名</span>';
    body = rules.map((r) => {
      const st = originStateOf(t, r.hostname, r.service);
      return '<div class="route-row"><div class="route-ico">' + ic('globe') + '</div><div class="route-main"><div class="route-host">' + esc(r.hostname || '（未填写主机名）') + '</div><div class="route-svc"><span class="arrow">→</span> ' + esc(r.service) + '</div></div>' +
        (r.noTLSVerify ? '<span class="badge" title="noTLSVerify：不回源校验证书">跳过 TLS 校验</span>' : '') + routeStateHtml(st) +
        '<div class="route-actions"><button class="iconbtn" data-action="copy" data-text="https://' + esc(r.hostname) + '" title="复制地址">' + ic('copy') + '</button><a class="iconbtn" href="https://' + esc(r.hostname) + '" target="_blank" rel="noopener" title="打开">' + ic('external') + '</a></div></div>';
    }).join('') || '<div class="route-note">' + ic('info') + '<div>尚未配置入站规则。编辑配置添加主机名与本地服务地址后即可通过公网访问。</div></div>';
  }
  return '<section class="panel"><div class="panel-head"><div class="panel-title">' + ic('globe') + '公网访问</div>' + count + '</div><div class="panel-body">' + body + '</div></section>';
}
function recentLogsPanelHtml(t) {
  const lines = state.logs[t.id] || [];
  const tail = lines.slice(-7);
  const body = tail.length ? '<div class="logpreview">' + tail.map((line) => { const p = parseLog(line); return '<div class="logline ' + p.cls + '"><span class="lt">' + esc(p.time) + '</span><span class="lm"><span class="lvl">' + esc(p.lvl) + '</span>' + esc(p.msg) + '</span></div>'; }).join('') + '</div>' : '<div class="route-note">' + ic('info') + '<div>这条隧道还没有日志输出。启动后 cloudflared 的输出会实时出现在这里。</div></div>';
  return '<section class="panel"><div class="panel-head"><div class="panel-title">' + ic('terminal') + '最近日志</div><a class="link" href="#/tunnels/' + t.id + '/logs" style="font-size:12.5px">查看全部 ' + ic('arrow-right') + '</a></div><div class="panel-body">' + body + '</div></section>';
}
function runtimePanelHtml(t) {
  const rows = [];
  rows.push(['状态', statusPill(t)]);
  if (t.pid) rows.push(['进程 PID', '<span class="mono">' + t.pid + '</span>']);
  if (t.status === 'running' && t.startedAt) {
    rows.push(['已运行', fmtDur(now() - Date.parse(t.startedAt))]);
    rows.push(['启动于', ymdhm(new Date(t.startedAt))]);
  }
  if (t.status === 'stopped' && t.stoppedAt) rows.push(['停止于', ymdhm(new Date(t.stoppedAt))]);
  if (t.type === 'local' || t.type === 'token') {
    rows.push(['自动重启', t.attempts ? '已重试 ' + t.attempts + ' 次' + (t.lastExitCode != null ? ' · 上次退出码 ' + t.lastExitCode : '') : (t.autoRestart ? '已开启 · 尚未重试' : '已关闭')]);
  }
  if (t.type === 'local') {
    const dns = t.dnsStatus === 'ok' ? '<span class="pill pill-ok"><span class="pdot"></span>已生效</span>' : t.dnsStatus === 'error' ? '<span class="pill pill-err"><span class="pdot"></span>待修复</span>' : '<span class="pill pill-neutral">未启用</span>';
    rows.push(['DNS 路由', dns]);
  }
  if (t.type === 'token') rows.push(['Token', '<span class="mono">' + esc(t.tokenPreview || '已保存') + '</span>']);
  let foot = '';
  if (t.type === 'local' && t.originsAt) {
    foot = '<div class="panel-foot"><span>源站探测于 ' + rel(t.originsAt) + '</span><button class="btn btn-ghost btn-sm" data-action="probe" data-id="' + t.id + '">' + ic('refresh', state.ui.probing ? 'spin' : '') + (state.ui.probing ? '探测中…' : '重新探测') + '</button></div>';
  } else if (t.type === 'token') {
    foot = '<div class="panel-foot"><span>源站状态来自 cloudflared 日志' + (t.originError ? ' · ' + rel(t.originError.at) + '报告' : '') + '</span></div>';
  } else if (t.type === 'quick' && t.originsAt) {
    foot = '<div class="panel-foot"><span>源站探测于 ' + rel(t.originsAt) + '</span></div>';
  }
  return '<section class="panel"><div class="panel-head"><div class="panel-title">' + ic('gauge') + '运行状态</div></div><div class="panel-body"><dl class="kv">' + rows.map(([k, v]) => '<dt>' + k + '</dt><dd>' + v + '</dd>').join('') + '</dl></div>' + foot + '</section>';
}
function overviewTabHtml(t) {
  let notices = '';
  if (t.status === 'error') {
    notices += '<div class="notice notice-err">' + ic('triangle-alert') + '<div class="notice-text"><b>启动失败：' + esc(t.error || '未知错误') + '</b>' + (t.lastExitAt ? ' · ' + rel(t.lastExitAt) + '退出（退出码 ' + (t.lastExitCode == null ? '—' : t.lastExitCode) + '）' : '') + (t.autoRestart ? ' · 已自动重试 ' + (t.attempts || 0) + ' 次，等待下一次自动重启。' : '。') + '</div><a class="btn btn-outline btn-sm" href="#/tunnels/' + t.id + '/logs">查看日志</a></div>';
  }
  if (t.status === 'running' && t.originError) {
    notices += '<div class="notice notice-err">' + ic('triangle-alert') + '<div class="notice-text"><b>源站连不上</b> · <span class="mono" style="font-size:12px">' + esc(t.originError.service) + '</span> · ' + rel(t.originError.at) + ' — ' + esc(t.originError.message) + '。访问者会看到 502。</div><a class="btn btn-outline btn-sm" href="#/tunnels/' + t.id + '/logs">查看日志</a></div>';
  }
  if (t.status === 'running' && t.transfer && (t.transfer.tooLarge > 0 || t.transfer.reset > 0)) {
    const bits = [];
    if (t.transfer.tooLarge > 0) bits.push('<b>' + t.transfer.tooLarge + ' 个请求因体积过大被拒绝（413）</b>：Cloudflare 免费/Pro 套餐单次请求体上限 100 MB，Business 为 200 MB。大文件请分片上传，或在局域网内传输。');
    if (t.transfer.reset > 0) bits.push('检测到 ' + t.transfer.reset + ' 次流中断（stream reset / unexpected EOF），常见于大文件上传中途断开。');
    notices += '<div class="notice notice-warn">' + ic('triangle-alert') + '<div class="notice-text">' + bits.join(' ') + '</div></div>';
  }
  return notices + '<div class="grid-2"><div class="stack">' + publicAccessPanelHtml(t) + recentLogsPanelHtml(t) + '</div><div class="stack">' + runtimePanelHtml(t) + '</div></div>';
}
function routesTabHtml(t) {
  if (t.type !== 'local') {
    return '<section class="panel"><div class="panel-body pad"><div class="route-note">' + ic('info') + '<div>' + (t.type === 'quick' ? '快速隧道的公网地址由 cloudflared 随机分配，无法自定义主机名或 DNS 路由。' : t.type === 'token' ? 'Token 隧道的入站规则由 Cloudflare 云端下发，请前往 Zero Trust 控制台编辑。' : '自定义配置的入站规则写在 config.yml 中，请直接编辑该文件后重启隧道。') + '</div></div></div></section>';
  }
  const rules = (t.ingress || []).filter((r) => r.hostname || r.service);
  const ruleRows = rules.map((r) => {
    const st = originStateOf(t, r.hostname, r.service);
    return '<div class="route-row"><div class="route-ico">' + ic('globe') + '</div><div class="route-main"><div class="route-host">' + esc(r.hostname) + '</div><div class="route-svc"><span class="arrow">→</span> ' + esc(r.service) + '</div></div>' + (r.noTLSVerify ? '<span class="badge">跳过 TLS 校验</span>' : '') + routeStateHtml(st) + '</div>';
  }).join('');
  const catchLabel = t.catchAll === 'http_status:404' ? 'HTTP 404' : esc(t.catchAll || 'http_status:404');
  const ingressPanel = '<section class="panel"><div class="panel-head"><div class="panel-title">' + ic('route') + '入站规则</div><span class="badge">' + rules.length + ' 条规则</span></div><div class="panel-body">' +
    (ruleRows || '<div class="route-note">' + ic('info') + '<div>尚未配置入站规则。</div></div>') +
    '<div class="route-row"><div class="route-ico">' + ic('corner-down-right') + '</div><div class="route-main"><div class="route-host" style="font-weight:550;color:var(--text-2)">其余所有请求</div><div class="route-svc"><span class="arrow">→</span> 兜底响应 ' + catchLabel + '</div></div><span class="badge">catch-all</span></div>' +
    '</div><div class="panel-foot"><span>规则按从上到下的顺序匹配，首条命中生效</span><button class="btn btn-outline btn-sm" data-action="edit" data-id="' + t.id + '">' + ic('pencil') + '编辑规则</button></div></section>';
  const target = (t.tunnelId || '') + '.cfargotunnel.com';
  const dnsPill = t.dnsStatus === 'ok' ? '<span class="pill pill-ok"><span class="pdot"></span>已生效</span>' : t.dnsStatus === 'error' ? '<span class="pill pill-err"><span class="pdot"></span>待修复</span>' : '<span class="pill pill-neutral">未启用</span>';
  let dnsBody = '';
  if (t.dnsStatus === 'skipped' || !t.autoDns) {
    dnsBody = '<div class="route-note">' + ic('info') + '<div>未启用自动 DNS 路由。请手动在 Cloudflare 为域名添加指向 <span class="mono">' + esc(target) + '</span> 的 CNAME 记录。</div></div>';
  } else {
    const rows = [];
    ((t.dnsResults && t.dnsResults.alreadyOk) || []).forEach((h) => rows.push({ hostname: h, state: 'ok', text: 'CNAME 已正确指向' }));
    ((t.dnsResults && t.dnsResults.routed) || []).forEach((h) => rows.push({ hostname: h, state: 'ok', text: '已自动创建 CNAME' }));
    ((t.dnsResults && t.dnsResults.failed) || []).forEach((f) => rows.push(typeof f === 'string' ? { hostname: f, state: 'bad', text: '失败' + (t.dnsMessage ? '：' + t.dnsMessage : '') } : { hostname: f.hostname || '—', state: 'bad', text: '失败：' + (f.error || t.dnsMessage || '未知错误') }));
    dnsBody = rows.length ? rows.map((r) => '<div class="route-row"><div class="route-ico">' + ic('link') + '</div><div class="route-main"><div class="route-host">' + esc(r.hostname) + '</div><div class="route-svc"><span class="arrow">→</span> ' + esc(target) + '</div></div><span class="route-state ' + r.state + '">' + ic(r.state === 'ok' ? 'check-circle' : 'triangle-alert') + esc(r.text) + '</span></div>').join('')
      : '<div class="route-note">' + ic('info') + '<div>入站规则里还没有可路由的域名。</div></div>';
  }
  const dnsPanel = '<section class="panel"><div class="panel-head"><div class="panel-title">' + ic('link') + 'DNS 路由</div>' + dnsPill + '</div><div class="panel-body">' + dnsBody + '</div><div class="panel-foot"><span>' + esc(t.dnsMessage || (t.dnsStatus === 'skipped' ? '自动 DNS 路由已关闭' : '尚未检查')) + '</span><button class="btn btn-outline btn-sm" data-action="dns-repair" data-id="' + t.id + '"' + (state.ui.dnsBusy ? ' disabled' : '') + '>' + ic('refresh', state.ui.dnsBusy ? 'spin' : '') + (state.ui.dnsBusy ? '检查中…' : '重新检查并修复') + '</button></div></section>';
  return '<div class="stack">' + ingressPanel + dnsPanel + '</div>';
}
function logsTabHtml(t) {
  const lv = state.logView.tunnel;
  const lines = state.logs[t.id] || [];
  const items = filterLogLines(lines, lv);
  return '<div>' + logToolbarHtml('tunnel') +
    '<div class="logview h-tunnel ' + (lv.linenos ? '' : 'no-ln') + '" id="tunnel-log-view" data-logview="tunnel" tabindex="0" aria-label="隧道运行日志">' + logLinesHtml(items, lv.linenos, lines.length ? '没有匹配的日志行' : '暂无日志') + '</div>' +
    '<div class="log-foot"><span id="tlog-meta">显示 ' + items.length + ' / ' + lines.length + ' 行 · 环形缓冲保留最近 600 行</span><span>时间戳为 cloudflared 原始输出（UTC），错误行自动高亮</span></div></div>';
}
function configTabHtml(t) {
  const rows = [];
  const add = (k, v) => rows.push('<div class="frow" style="grid-template-columns:170px minmax(0,1fr)"><div><div class="flabel">' + k + '</div></div><div style="font-size:13px;overflow-wrap:anywhere">' + v + '</div></div>');
  add('名称', esc(t.name));
  add('备注', t.note ? esc(t.note) : '<span style="color:var(--text-3)">—</span>');
  add('类型', typeBadge(t) + ' <span class="fhelp" style="display:inline;margin-left:6px">创建后不可更改</span>');
  add('隧道 ID', '<span class="mono" style="font-size:12px">' + esc(t.id) + '</span>');
  if (t.type === 'local') {
    add('云端隧道', '<span class="mono" style="font-size:12px">' + esc(t.tunnelName || '—') + '</span> <button class="iconbtn" data-action="copy" data-text="' + esc(t.tunnelId || '') + '" title="复制隧道 UUID">' + ic('copy') + '</button><div class="fhelp mono" style="margin-top:2px">' + esc(t.tunnelId || '') + '</div>');
    add('自动 DNS', t.autoDns ? '开启 · 启动时检查并修复 CNAME 记录' : '关闭');
    add('兜底规则', '<span class="mono" style="font-size:12px">' + esc(t.catchAll || 'http_status:404') + '</span>');
  } else if (t.type === 'token') {
    add('Token', '<span class="mono" style="font-size:12px">' + esc(t.tokenPreview || '已保存') + '</span><div class="fhelp" style="margin-top:4px">Token 只保存在 NAS 本机（0600 权限），不会回显给浏览器。需要更换请直接编辑。</div>');
    add('入站规则', '由 Cloudflare 云端下发');
  } else if (t.type === 'quick') {
    add('本地目标', '<span class="mono" style="font-size:12px">' + esc(t.target) + '</span>');
    add('公网地址', '<span class="mono" style="font-size:12px">' + esc(t.url) + '</span><div class="fhelp" style="margin-top:4px">临时地址，重启后会重新分配。</div>');
  } else if (t.type === 'config') {
    add('配置文件', '<span class="mono" style="font-size:12px">' + esc(t.configFile || '—') + '</span>');
  }
  add('开机自启', t.autoStart ? '开启' : '关闭');
  add('异常自动重启', t.autoRestart ? '开启 · 指数退避，最多 10 次（全局设置）' : '关闭（全局设置）');
  add('额外参数', t.extraArgs ? '<span class="mono" style="font-size:12px">' + esc(t.extraArgs) + '</span>' : '<span style="color:var(--text-3)">—</span>');
  return '<div class="stack"><section class="panel"><div class="panel-head"><div class="panel-title">' + ic('sliders') + '当前配置</div><button class="btn btn-outline btn-sm" data-action="edit" data-id="' + t.id + '">' + ic('pencil') + '编辑配置</button></div><div class="panel-body" style="padding-top:6px">' + rows.join('') + '</div></section></div>';
}
function viewTunnel() {
  const t = findTunnel(state.route.id);
  if (!t) {
    return '<a class="back" href="#/tunnels">' + ic('arrow-left') + '全部隧道</a><div class="empty"><img src="icon2.png" alt=""><h3>找不到这条隧道</h3><p>它可能已被删除。返回列表查看现有隧道。</p><a class="btn btn-primary" href="#/tunnels">返回隧道列表</a></div>';
  }
  const tab = state.route.tab;
  let body = '';
  if (tab === 'routes') body = routesTabHtml(t);
  else if (tab === 'logs') body = logsTabHtml(t);
  else if (tab === 'config') body = configTabHtml(t);
  else body = overviewTabHtml(t);
  return detailHeadHtml(t) + detailTabsHtml(t) + body;
}

/* ── view: account ── */
function checksHtml() {
  const a = state.account;
  if (a.checking) return '<section class="panel" style="margin-bottom:16px"><div class="panel-body pad"><span class="waiting">' + ic('loader', 'spin') + '正在检查网络连通性…</span></div></section>';
  if (!a.checks) return '';
  return '<section class="panel" style="margin-bottom:16px"><div class="panel-head"><div class="panel-title">' + ic('wifi') + '网络自检</div><span class="badge">' + a.checks.filter((c) => c.ok).length + '/' + a.checks.length + ' 项正常</span></div><div class="panel-body" style="padding-bottom:16px"><div class="checks" style="max-width:none;margin:0">' +
    a.checks.map((c) => '<div class="check ' + (c.ok ? 'ok' : 'bad') + '">' + ic(c.ok ? 'check-circle' : 'triangle-alert') + '<span class="ck-name">' + esc(c.name) + '</span><span class="ck-detail">' + esc(c.detail) + '</span></div>').join('') + '</div></div></section>';
}
function remoteRowsHtml() {
  const a = state.account;
  const q = a.query.trim().toLowerCase();
  const list = a.remote.filter((r) => !q || r.name.toLowerCase().includes(q));
  if (!list.length) return '<div class="rrow"><div class="rrow-main" style="color:var(--text-2);font-size:13px;padding:8px 0">没有匹配「' + esc(a.query) + '」的云端隧道。</div></div>';
  return list.map((r) => {
    const imported = state.tunnels.some((t) => t.type === 'local' && t.tunnelName === r.name);
    return '<div class="rrow"><div class="rrow-ico">' + ic('cloud') + '</div><div class="rrow-main"><div class="rrow-name">' + esc(r.name) + '</div><div class="rrow-id">' + esc(r.id) + '</div></div>' +
      '<div class="rrow-meta"><span class="m">' + ic('activity') + (r.connections ? r.connections + ' 个活动连接' : '无连接') + '</span><span class="m">' + ic('clock') + '创建于 ' + r.created + '</span></div>' +
      '<div class="rrow-actions">' + (imported ? '<span class="pill pill-neutral">' + ic('check') + '已导入</span>' : '<button class="btn btn-outline btn-sm" data-action="account-import" data-name="' + esc(r.name) + '">' + ic('arrow-down') + '导入到本地</button>') +
      '<button class="iconbtn is-danger" data-action="account-delete" data-name="' + esc(r.name) + '" title="删除云端隧道" aria-label="删除云端隧道 ' + esc(r.name) + '">' + ic('trash') + '</button></div></div>';
  }).join('');
}
function viewAccount() {
  const a = state.account;
  const head = '<div class="page-head"><div><div class="eyebrow">工作台</div><h1>Cloudflare 账号</h1><div class="page-sub">登录后可在应用内创建隧道、配置路由并自动管理 DNS 记录。授权通过浏览器完成。</div></div><div class="head-actions"><button class="btn btn-outline btn-sm" data-action="netcheck">' + ic('wifi') + '网络自检</button>' + (a.loggedIn ? '<button class="btn btn-outline btn-sm" data-action="account-refresh">' + ic('refresh') + '刷新</button>' : '') + '</div></div>';
  if (!a.loggedIn) {
    let cardBody = '';
    if (a.status === 'waiting') {
      cardBody = '<h2>等待浏览器授权</h2><p>正在启动 cloudflared 登录流程。授权页面会在新窗口打开；如果没有自动打开，请点击下方链接。完成后这里会自动更新。</p>' +
        '<div class="waitbox">' + (a.url
          ? '<a class="linkbox" href="' + esc(a.url) + '" target="_blank" rel="noopener" style="text-decoration:none;color:inherit">' + ic('link') + '<span>' + esc(a.url) + '</span>' + ic('external') + '</a>'
          : '<div class="linkbox">' + ic('loader', 'spin') + '<span>正在获取授权链接…</span></div>') +
        '<span class="waiting">' + ic('loader', 'spin') + '正在等待授权完成…</span><div class="auth-actions" style="margin-top:6px"><button class="btn btn-outline btn-sm" data-action="account-cancel">取消登录</button></div></div>';
    } else {
      cardBody = (a.error ? '<div class="notice notice-err" style="margin-bottom:14px">' + ic('triangle-alert') + '<div class="notice-text"><b>登录未完成</b> · ' + esc(a.error) + '</div></div>' : '') + '<div class="auth-ico">' + ic('cloud') + '</div><h2>登录 Cloudflare 账号</h2><p>授权后即可在应用内直接创建和管理隧道、自动添加 DNS 记录，无需手动复制 Token。凭据只保存在这台 NAS 上。</p>' +
        '<div class="auth-steps"><div class="auth-step"><span class="n">1</span><span>点击下方按钮，应用会启动 cloudflared 登录流程并给出授权链接</span></div><div class="auth-step"><span class="n">2</span><span>在浏览器中登录 Cloudflare，并选择要授权的域名</span></div><div class="auth-step"><span class="n">3</span><span>授权完成后自动返回，证书 cert.pem 保存在本机数据目录</span></div></div>' +
        '<div class="auth-actions"><button class="btn btn-primary" data-action="account-login">' + ic('cloud') + '登录 Cloudflare</button><button class="btn btn-outline" data-action="netcheck">' + ic('wifi') + '网络自检</button></div>';
    }
    return head + '<div class="auth-wrap"><div class="auth-card">' + cardBody + '</div></div>' + (a.checks || a.checking ? '<div style="max-width:640px;margin:18px auto 0">' + checksHtml() + '</div>' : '');
  }
  const imported = state.tunnels.filter((t) => t.type === 'local' && t.tunnelName).length;
  const profile = '<section class="panel" style="margin-bottom:16px"><div class="profile"><div class="avatar">' + ic('cloud') + '</div><div class="profile-main"><div class="profile-name">已登录 Cloudflare <span class="pill pill-ok"><span class="pdot"></span>已授权</span></div><div class="profile-sub">账户证书 <span class="mono" style="font-size:12px">cert.pem</span> · <span class="mono" style="font-size:12px">' + esc(a.certPath) + '</span></div></div><div class="profile-actions"><button class="btn btn-danger-ghost btn-sm" data-action="account-logout">' + ic('logout') + '退出登录</button></div></div></section>';
  const tunnelsPanel = '<section class="panel"><div class="panel-head" style="padding-bottom:14px"><div class="panel-title">' + ic('cloud') + '云端隧道 <span class="badge" style="margin-left:2px">' + a.remote.length + '</span></div><div class="inline-row"><div class="search" style="max-width:230px">' + ic('search') + '<input class="input" id="remote-search" type="search" placeholder="搜索隧道名称…" value="' + esc(a.query) + '" aria-label="搜索云端隧道"></div><button class="iconbtn" data-action="account-refresh" title="刷新云端隧道">' + ic('refresh') + '</button><button class="btn btn-primary btn-sm" data-action="account-new">' + ic('plus') + '新建隧道</button></div></div>' +
    '<div class="rtable" id="remote-list">' + remoteRowsHtml() + '</div>' +
    '<div class="panel-foot" style="border-radius:0 0 var(--r-lg) var(--r-lg)"><span>共 ' + a.remote.length + ' 个云端隧道 · 已导入 ' + imported + ' 个到本地</span><span>删除云端隧道会同时移除其 DNS 路由，且不可恢复</span></div></section>';
  return head + checksHtml() + profile + tunnelsPanel;
}

/* ── view: app logs ── */
function viewLogs() {
  const lv = state.logView.app;
  const items = filterLogLines(state.applog, lv);
  return '<div class="page-head"><div><div class="eyebrow">诊断</div><h1>服务日志</h1><div class="page-sub">fncfd 主进程日志，包含隧道启停、DNS 路由与错误信息。保留最近 300 行，同时落盘轮转。</div></div><div class="head-actions"><button class="btn btn-outline btn-sm" data-action="log-copy" data-scope="app">' + ic('copy') + '复制全部</button></div></div>' +
    logToolbarHtml('app') +
    '<div class="logview h-app ' + (lv.linenos ? '' : 'no-ln') + '" id="applog-view" data-logview="app" tabindex="0" aria-label="服务日志">' + logLinesHtml(items, lv.linenos) + '</div>' +
    '<div class="log-foot"><span id="applog-meta">共 ' + state.applog.length + ' 行 · 更新于 ' + state.lastSync + '</span><span>新日志实时追加到末尾 · 按级别着色</span></div>';
}

/* ── view: settings ── */
function segHtml(key, options) {
  return '<div class="seg" role="group">' + options.map(([val, label]) => '<button type="button" class="' + (String(state.settings[key]) === String(val) ? 'is-on' : '') + '" data-action="set-setting" data-key="' + key + '" data-value="' + esc(val) + '" aria-pressed="' + (String(state.settings[key]) === String(val)) + '">' + label + '</button>').join('') + '</div>';
}
function switchHtml(key, label) {
  return '<label class="switch"><input type="checkbox" data-setting="' + key + '"' + (state.settings[key] ? ' checked' : '') + ' aria-label="' + esc(label) + '"><span class="track"></span></label>';
}
function settingsCardsHtml() {
  const s = state.settings;
  const card1 = '<section class="scard"><div class="scard-head"><div class="ico-tile">' + ic('globe') + '</div><div><div class="scard-title">连接</div><div class="scard-desc">隧道与 Cloudflare 边缘节点的连接方式</div></div></div>' +
    '<div class="frow"><div><div class="flabel">传输协议</div><div class="fhelp">自动会优先尝试 QUIC，失败时回退到 HTTP/2。网络限制 UDP 时建议固定为 HTTP/2。</div></div><div>' + segHtml('protocol', [['auto', '自动'], ['http2', 'HTTP/2'], ['quic', 'QUIC']]) + '</div></div>' +
    '<div class="frow"><div><div class="flabel">边缘 IP 版本</div><div class="fhelp">默认自动选择；仅当网络只有 IPv4 或 IPv6 时手动指定。</div></div><div>' + segHtml('edgeIpVersion', [['', '自动'], ['4', '仅 IPv4'], ['6', '仅 IPv6']]) + '</div></div>' +
    '<div class="frow"><div><div class="flabel">接入区域</div><div class="fhelp">默认自动选择延迟最低的区域，一般无需修改。</div></div><div><div class="selectwrap"><select class="select" data-setting="region" aria-label="接入区域"><option value=""' + (s.region === '' ? ' selected' : '') + '>自动</option><option value="us"' + (s.region === 'us' ? ' selected' : '') + '>美国 · us</option><option value="fed"' + (s.region === 'fed' ? ' selected' : '') + '>联邦 · fed</option></select>' + ic('chevron-down') + '</div></div></div></section>';
  const card2 = '<section class="scard"><div class="scard-head"><div class="ico-tile">' + ic('terminal') + '</div><div><div class="scard-title">日志与监控</div><div class="scard-desc">调整 cloudflared 输出与本地指标端口</div></div></div>' +
    '<div class="frow"><div><div class="flabel">日志级别</div><div class="fhelp">debug 会输出大量调试信息，仅在排查问题时开启。</div></div><div>' + segHtml('logLevel', [['debug', 'Debug'], ['info', 'Info'], ['warn', 'Warn'], ['error', 'Error']]) + '</div></div>' +
    '<div class="frow"><div><div class="flabel">指标端口</div><div class="fhelp">cloudflared 在 127.0.0.1 上暴露 Prometheus 指标（/metrics），填 0 关闭。</div></div><div class="inline-row"><input class="input num" type="number" min="0" max="65535" inputmode="numeric" data-setting="metricsPort" value="' + esc(s.metricsPort) + '" aria-label="指标端口" style="width:130px"><span class="fhelp">0 – 65535</span></div></div></section>';
  const card3 = '<section class="scard"><div class="scard-head"><div class="ico-tile">' + ic('power') + '</div><div><div class="scard-title">运行行为</div><div class="scard-desc">进程托管、开机自启与异常重启策略</div></div></div>' +
    '<div class="frow"><div><div class="flabel">开机自启</div><div class="fhelp">fnOS 启动或应用更新后，自动启动已启用「开机自启」的隧道。</div></div><div>' + switchHtml('autoStart', '开机自启') + '</div></div>' +
    '<div class="frow"><div><div class="flabel">异常自动重启</div><div class="fhelp">进程异常退出时按指数退避重试：5 秒起，最长 60 秒，最多 10 次；稳定运行 2 分钟后重置计数。</div></div><div>' + switchHtml('autoRestart', '异常自动重启') + '</div></div>' +
    '<div class="frow"><div><div class="flabel">额外参数</div><div class="fhelp">追加到每个 cloudflared 启动命令末尾，按空格拆分并支持引号。留空表示不追加。</div></div><div><input class="input is-mono" type="text" data-setting="extraArgs" value="' + esc(s.extraArgs) + '" placeholder="例如 --edge-ip-version 4 --protocol http2" aria-label="额外参数" spellcheck="false"></div></div></section>';
  const bin = state.binary || {};
  const binVer = bin.version || (bin.exists ? '未知' : '未找到');
  const binUpdated = !!bin.updated;
  const binStale = bin.stale_version || '';
  const binSource = !bin.exists ? '未找到可执行文件，请重新安装应用' : (binUpdated ? '数据目录中的更新版本' : '内置（随应用安装）');
  const binPill = !bin.exists ? '<span class="pill pill-err"><span class="pdot"></span>不可用</span>' : (binUpdated ? '<span class="pill pill-warn"><span class="pdot"></span>已更新</span>' : '<span class="pill pill-ok"><span class="pdot"></span>内置版本</span>');
  const card4 = '<section class="scard"><div class="scard-head"><div class="ico-tile is-neutral">' + ic('cpu') + '</div><div><div class="scard-title">cloudflared 程序</div><div class="scard-desc">官方客户端，随应用内置，也可从 GitHub 更新</div></div></div>' +
    '<div class="frow"><div><div class="flabel">当前版本</div><div class="fhelp">来源：' + esc(binSource) + (binUpdated && bin.builtin_version ? '（内置 ' + esc(bin.builtin_version) + '）' : '') + (!binUpdated && binStale ? '；数据目录旧副本 ' + esc(binStale) + ' 已忽略' : '') + '</div></div><div class="bin-row"><span class="bin-ver">' + esc(binVer) + '</span>' + binPill + '</div></div>' +
    '<div class="frow"><div><div class="flabel">可执行文件</div><div class="fhelp">数据目录中的副本只有版本高于内置版本时才会被使用；较旧副本自动忽略。</div></div><div class="pathbox">' + esc(bin.path || '—') + '</div></div>' +
    '<div class="frow"><div><div class="flabel">更新与恢复</div><div class="fhelp">更新会从 GitHub Release 下载（官方与多条加速线路并发，取最快可用的一条），校验 ELF 与可运行性后安装；恢复内置版本会删除数据目录中的副本。</div></div><div class="inline-row"><button class="btn btn-outline btn-sm" data-action="bin-update"' + (state.ui.binBusy ? ' disabled' : '') + '>' + ic('refresh', state.ui.binBusy ? 'spin' : '') + (state.ui.binBusy ? '正在检查…' : '检查更新') + '</button><button class="btn btn-ghost btn-sm" data-action="bin-reset"' + (state.ui.binBusy || (!binUpdated && !binStale) ? ' disabled' : '') + '>' + ic('rotate') + (binStale && !binUpdated ? '清理旧副本' : '恢复内置版本') + '</button></div></div></section>';
  const au = state.appUpdate || {};
  const aui = au.info;
  const aud = au.downloaded;
  const auBusy = !!(au.checking || au.downloading);
  let auPill = '<span class="pill"><span class="pdot"></span>未检查</span>';
  if (au.error && !aui) auPill = '<span class="pill pill-err"><span class="pdot"></span>检查失败</span>';
  else if (aui) auPill = aui.hasUpdate ? '<span class="pill pill-warn"><span class="pdot"></span>有新版本</span>' : '<span class="pill pill-ok"><span class="pdot"></span>已是最新</span>';
  let auDetail = '<div class="fhelp">当前运行 <b>' + esc(state.server.version || '—') + '</b>，点击「检查新版本」查询 GitHub 最新 Release（官方与多条加速线路并发，自动取最快可用的一条）。</div>';
  if (au.error) auDetail += '<div class="fhelp" style="color:var(--err);margin-top:4px">' + esc(au.error) + '</div>';
  if (aui) {
    auDetail = '<div class="fhelp">最新版本 ' + esc(aui.latest || '—') + (aui.publishedAt ? ' · 发布于 ' + esc(aui.publishedAt.slice(0, 10)) : '') + '；' + (aui.hasUpdate ? '可下载安装包后到飞牛应用中心手动安装，配置与隧道会保留。' : '当前运行版本已是最新。') + '</div>';
    if (aui.hasUpdate && aui.notes) auDetail += '<div class="fhelp" style="white-space:pre-wrap;max-height:110px;overflow:auto;margin-top:6px;padding:8px 10px;border-radius:8px;background:var(--surface-2);border:1px solid var(--border)">' + esc(aui.notes) + '</div>';
    if (aui.hasUpdate && !aui.canDownload) auDetail += '<div class="fhelp" style="color:var(--warn);margin-top:4px">该 Release 没有附带 fpk 安装包，请前往发布页手动下载。</div>';
  }
  let auActions = '<button class="btn btn-outline btn-sm" data-action="app-check"' + (auBusy ? ' disabled' : '') + '>' + ic('refresh', au.checking ? 'spin' : '') + (au.checking ? '正在检查…' : '检查新版本') + '</button>';
  if (aui && aui.hasUpdate && aui.canDownload) auActions += '<button class="btn btn-primary btn-sm" data-action="app-download"' + (auBusy ? ' disabled' : '') + '>' + ic('download', au.downloading ? 'spin' : '') + (au.downloading ? '正在下载…' : '下载安装包') + '</button>';
  if (aui && aui.url) auActions += '<a class="btn btn-ghost btn-sm" href="' + esc(aui.url) + '" target="_blank" rel="noopener">' + ic('external') + '发布页</a>';
  if (aud && aud.name) {
    auDetail += '<div class="fhelp" style="margin-top:8px">安装包已保存到：</div><div class="pathbox" style="margin-top:4px">' + esc(aud.path || '') + '</div>' +
      '<div class="fhelp" style="margin-top:6px">打开飞牛应用中心 → 应用安装（手动安装）→ 选择上面的 fpk 覆盖安装；也可以 <a href="' + esc(apiUrl('app/package')) + '" download="' + esc(aud.name) + '">下载到本机</a>。</div>';
  }
  const card5 = '<section class="scard"><div class="scard-head"><div class="ico-tile">' + ic('cloud') + '</div><div><div class="scard-title">应用更新</div><div class="scard-desc">检查 GitHub 最新版本（官方与多条加速线路并发），下载 fpk 后在飞牛应用中心手动安装</div></div><div style="margin-left:auto">' + auPill + '</div></div>' +
    '<div class="frow"><div style="flex:1"><div class="flabel">应用版本</div>' + auDetail + '</div></div>' +
    '<div class="frow"><div><div class="flabel">更新操作</div><div class="fhelp">检查与下载均走官方与多条加速线路并发，校验 gzip 头与文件大小；飞牛不支持第三方应用在应用内直接升级，需手动安装新包。</div></div><div class="inline-row" style="flex-wrap:wrap;justify-content:flex-end">' + auActions + '</div></div></section>';
  return card5 + card1 + card2 + card3 + card4;
}
function savebarHtml() {
  const busy = !!state.ui.saving;
  return '<div class="savebar" role="region" aria-label="未保存的更改"><span class="sb-msg">' + ic('info') + '有未保存的更改</span><button class="btn btn-ghost btn-sm" data-action="discard-settings"' + (busy ? ' disabled' : '') + '>放弃</button><button class="btn btn-primary btn-sm" data-action="save-settings"' + (busy ? ' disabled' : '') + '>' + ic(busy ? 'loader' : 'check', busy ? 'spin' : '') + (busy ? '正在保存…' : '保存设置') + '</button></div>';
}
function viewSettings() {
  const dirty = isDirty();
  return '<div class="page-head"><div><div class="eyebrow">系统</div><h1>设置</h1><div class="page-sub">修改后点击底部「保存设置」。新设置会在下次启动隧道时生效。</div></div><div class="head-actions"><span id="saved-note">' + (dirty ? '<span class="saved-note" style="color:var(--warn)">' + ic('info') + '有未保存的更改</span>' : '<span class="saved-note">' + ic('check-circle') + '所有更改已保存</span>') + '</span></div></div>' +
    '<div class="settings-grid">' + settingsCardsHtml() + '</div>';
}

/* ── modal / wizard ── */
function defaultForm(type) {
  return { name: '', note: '', token: '', target: { protocol: 'http', host: '127.0.0.1', port: '3000' }, tunnelName: '', newTunnelName: '', ingress: [{ hostname: '', service: '', noTLSVerify: false }], catchAll: 'http_status:404', autoDns: true, autoStart: true, extraArgs: '', configFile: '' };
}
function formFromTunnel(t) {
  const f = defaultForm(t.type);
  f.name = t.name; f.note = t.note || ''; f.autoStart = t.autoStart !== false; f.extraArgs = t.extraArgs || ''; f.autoDns = t.autoDns !== false;
  if (t.type === 'local') { f.tunnelName = t.tunnelName || ''; f.ingress = (t.ingress || []).map((r) => ({ ...r })); if (!f.ingress.length) f.ingress = [{ hostname: '', service: '', noTLSVerify: false }]; f.catchAll = t.catchAll || 'http_status:404'; }
  if (t.type === 'quick') f.target = quickTargetParts(t);
  if (t.type === 'config') f.configFile = t.configFile || '';
  if (t.type === 'token') f.tokenPreview = t.tokenPreview || '';
  return f;
}
function openWizard(type, editingId) {
  const editing = editingId ? findTunnel(editingId) : null;
  const t = editing ? editing.type : (type || null);
  const cm = t === 'local' && !editing ? (state.account.loggedIn && state.account.remote.length ? 'existing' : 'new') : null;
  state.ui.menu = null;
  wizardDraft = null;
  state.ui.modal = { kind: 'wizard', step: editing ? 2 : 1, type: t, editingId: editing ? editing.id : null, form: editing ? formFromTunnel(editing) : (type ? defaultForm(type) : defaultForm('token')), errors: {}, cloudMode: cm, submitError: '' };
  renderModal();
}
let wizardDraft = null;
function wizardIsDirty(m) {
  if (!m || m.kind !== 'wizard' || m.editingId || !m.form) return false;
  const f = m.form;
  if (String(f.name || '').trim() || String(f.newTunnelName || '').trim() || String(f.token || '').trim() || String(f.configFile || '').trim() || String(f.note || '').trim() || String(f.extraArgs || '').trim()) return true;
  if ((f.ingress || []).some((r) => String(r.hostname || '').trim() || String(r.service || '').trim())) return true;
  if (m.type === 'quick' && f.target && (String(f.target.host || '') !== '127.0.0.1' || String(f.target.port || '') !== '3000')) return true;
  return false;
}
function dismissModal() {
  const m = state.ui.modal;
  if (!m) return;
  if (m.kind === 'confirm') { if (m.onNo) m.onNo(); else closeModal(); return; }
  if (m.kind === 'wizard') {
    if (m.submitting) return;
    if (wizardIsDirty(m)) {
      const prev = m;
      openConfirm({ title: '放弃未保存的内容？', confirmLabel: '放弃并关闭', danger: true, html: '关闭后，当前填写的隧道配置将丢失。', onYes: () => closeModal(), onNo: () => { state.ui.modal = prev; renderModal(); } });
      return;
    }
  }
  closeModal();
}
function focusWizard(sel) { requestAnimationFrame(() => { const el = document.querySelector('#modal-root ' + (sel || '[data-autofocus]')); if (el && el.focus) el.focus(); }); }
function focusFirstError() {
  requestAnimationFrame(() => {
    const el = document.querySelector('#modal-root .is-invalid') || document.querySelector('#modal-root .ferr') || document.querySelector('#modal-root .form-error');
    if (!el) return;
    const field = el.closest('.field') || el.closest('.cloud-login') || el;
    field.scrollIntoView({ block: 'center', behavior: 'smooth' });
    const inp = field.querySelector('input, select, textarea');
    if (inp && inp.focus) inp.focus({ preventScroll: true });
    else if (field.focus) field.focus({ preventScroll: true });
  });
}
function openConfirm(opts) {
  state.ui.menu = null;
  state.ui.modal = { kind: 'confirm', ...opts };
  renderModal();
}
function closeModal() { state.ui.modal = null; renderModal(); }
function renderModal() {
  const root = document.getElementById('modal-root');
  const m = state.ui.modal;
  if (!m) { root.innerHTML = ''; document.body.style.overflow = ''; return; }
  const wasOpen = !!root.firstElementChild;
  document.body.style.overflow = 'hidden';
  if (m.kind === 'confirm') {
    root.innerHTML = '<div class="modal-backdrop" data-action="backdrop"><div class="modal modal-sm" tabindex="-1" role="alertdialog" aria-modal="true" aria-labelledby="cf-title"><div class="modal-head"><div><div class="modal-title" id="cf-title">' + esc(m.title) + '</div></div><button class="iconbtn" data-action="modal-close" aria-label="关闭">' + ic('x') + '</button></div><div class="modal-body"><div class="confirm-text">' + m.html + '</div></div><div class="modal-foot"><span class="spacer"></span><button class="btn btn-ghost" data-action="modal-close">取消</button><button class="btn ' + (m.danger ? 'btn-danger' : 'btn-primary') + '" data-action="confirm-yes">' + esc(m.confirmLabel || '确定') + '</button></div></div></div>';
    root.querySelectorAll('.is-invalid').forEach((el) => el.setAttribute('aria-invalid', 'true'));
    if (!wasOpen) focusWizard('.modal');
    return;
  }
  root.innerHTML = wizardHtml(m);
  root.querySelectorAll('.is-invalid').forEach((el) => el.setAttribute('aria-invalid', 'true'));
  if (!wasOpen) focusWizard('[data-autofocus]');
}
function wizardStepsHtml(m) {
  const s1 = m.step > 1 ? 'is-done' : 'is-on';
  const s2 = m.step === 2 ? 'is-on' : '';
  return '<div class="steps"><span class="step ' + s1 + '"><span class="step-n">' + (m.step > 1 ? '✓' : '1') + '</span>选择类型</span><span class="step-line"></span><span class="step ' + s2 + '"><span class="step-n">2</span>配置隧道</span></div>';
}
function wizardHtml(m) {
  if (m.step === 1) {
    const types = ['quick', 'token', 'local', 'config'].map((k) => {
      const t = TYPE_META[k];
      return '<button type="button" class="type ' + (m.type === k ? 'is-on' : '') + '" data-action="wizard-type" data-type="' + k + '" aria-pressed="' + (m.type === k) + '"><span class="type-ico">' + ic(t.icon) + '</span><span style="min-width:0"><span class="type-title">' + t.label + '<span class="type-tag">' + t.tag + '</span></span><span class="type-desc" style="display:block">' + t.desc + '</span></span><span class="type-check">' + ic('check') + '</span></button>';
    }).join('');
    return '<div class="modal-backdrop" data-action="backdrop"><div class="modal" tabindex="-1" role="dialog" aria-modal="true" aria-labelledby="wz-title"><div class="modal-head"><div><div class="modal-title" id="wz-title">新建隧道</div><div class="modal-desc">选择隧道类型，创建后不可更改。</div></div><button class="iconbtn" data-action="modal-close" aria-label="关闭">' + ic('x') + '</button></div><div class="modal-body">' + wizardStepsHtml(m) + '<div class="types">' + types + '</div></div><div class="modal-foot"><span class="fhelp">不确定？长期使用选 Token，临时演示选快速隧道。</span><span class="spacer"></span><button class="btn btn-ghost" data-action="modal-close">取消</button><button class="btn btn-primary" data-action="wizard-next"' + (m.type ? '' : ' disabled') + '>下一步' + ic('arrow-right') + '</button></div></div></div>';
  }
  const type = m.type, f = m.form, err = m.errors || {};
  const editing = !!m.editingId;
  const meta = TYPE_META[type];
  const errHtml = (key) => err[key] ? '<div class="ferr" role="alert">' + ic('triangle-alert') + esc(err[key]) + '</div>' : '';
  const inv = (key) => err[key] ? ' is-invalid' : '';
  const label = (text, opt) => '<label class="flabel">' + text + (opt ? '<span class="opt">' + opt + '</span>' : '') + '</label>';
  let fields = '';
  if (type === 'local') {
    const remoteOptions = state.account.remote.map((r) => '<option value="' + esc(r.name) + '"' + (f.tunnelName === r.name ? ' selected' : '') + '>' + esc(r.name) + ' · ' + esc(r.id.slice(0, 8)) + '…</option>').join('');
    const rules = f.ingress.map((r, i) => '<div class="rule"><div class="rule-head"><span class="idx"><span class="n">' + (i + 1) + '</span>入站规则</span><button type="button" class="iconbtn is-danger" data-action="remove-rule" data-idx="' + i + '" title="' + (f.ingress.length > 1 ? '删除规则' : '清空规则') + '" aria-label="' + (f.ingress.length > 1 ? '删除规则 ' : '清空规则 ') + (i + 1) + '">' + ic('trash') + '</button></div>' +
      '<div class="rule-grid"><div class="field">' + label('公网主机名', '必填') + '<input class="input is-mono' + inv('rule' + i + '-hostname') + '" data-wf="rule-host" data-idx="' + i + '" value="' + esc(r.hostname) + '" placeholder="nas.example.com" spellcheck="false" autocomplete="off">' + errHtml('rule' + i + '-hostname') + '</div>' +
      '<div class="field">' + label('本地服务地址', '必填') + '<input class="input is-mono' + inv('rule' + i + '-service') + '" data-wf="rule-service" data-idx="' + i + '" value="' + esc(r.service) + '" placeholder="http://192.168.1.10:5666" spellcheck="false" autocomplete="off">' + errHtml('rule' + i + '-service') + '</div></div></div>').join('');
    let cloudField = '';
    if (editing) {
      cloudField = '<div class="field">' + label('Cloudflare 隧道') + '<input class="input is-mono" value="' + esc(f.tunnelName || '—') + '" disabled>' + '<div class="fhelp">云端隧道创建后不可更换；如需使用其他隧道，请新建一条本地管理隧道。</div></div>';
    } else if (!state.account.loggedIn) {
      cloudField = '<div class="cloud-login' + inv('tunnelName') + '"><div class="cloud-login-ico">' + ic('cloud') + '</div><div class="cloud-login-main"><div class="cloud-login-title">先登录 Cloudflare 账号</div><div class="fhelp">登录后可以选择已有隧道，或新建一条云端隧道。已填写的内容会自动保留。</div>' + errHtml('tunnelName') + '</div><button type="button" class="btn btn-primary btn-sm" data-action="goto-account">' + ic('cloud') + '前往登录</button></div>';
    } else {
      const mode = m.cloudMode === 'new' ? 'new' : 'existing';
      const tabs = '<div class="cloud-mode" role="group" aria-label="Cloudflare 隧道来源"><button type="button" class="' + (mode === 'existing' ? 'is-on' : '') + '" data-action="wizard-cloud-mode" data-mode="existing" aria-pressed="' + (mode === 'existing') + '">使用已有隧道</button><button type="button" class="' + (mode === 'new' ? 'is-on' : '') + '" data-action="wizard-cloud-mode" data-mode="new" aria-pressed="' + (mode === 'new') + '">新建隧道</button></div>';
      let body = '';
      if (mode === 'existing') {
        body = '<div class="selectwrap"><select class="select' + inv('tunnelName') + '" data-wf="tunnelName"><option value=""' + (f.tunnelName ? '' : ' selected') + '>' + (state.account.remote.length ? '选择 Cloudflare 账号下的隧道…' : '账号下暂无隧道，请切换到「新建隧道」') + '</option>' + remoteOptions + '</select>' + ic('chevron-down') + '</div>' + errHtml('tunnelName') + '<div class="fhelp">凭据使用该隧道的 <span class="mono" style="font-size:11.5px">&lt;UUID&gt;.json</span>，创建后不可更换。</div>';
      } else {
        body = '<input class="input is-mono' + inv('newTunnelName') + '" data-wf="newTunnelName" value="' + esc(f.newTunnelName || '') + '" placeholder="例如 nas-home" maxlength="64" spellcheck="false" autocomplete="off">' + errHtml('newTunnelName') + '<div class="fhelp">将在 Cloudflare 账号中自动创建同名隧道，名称最长 64 个字符，创建后不可更换。</div>';
      }
      cloudField = '<div class="field">' + label('Cloudflare 隧道', '必填') + tabs + body + '</div>';
    }
    fields = '<div class="form-grid">' +
      '<div class="field">' + label('本机名称', '必填') + '<input class="input' + inv('name') + '" data-wf="name" data-autofocus value="' + esc(f.name) + '" placeholder="例如 nas-home" maxlength="80" autocomplete="off">' + errHtml('name') + '<div class="fhelp">仅在本机显示，用来区分不同隧道，可随时修改。</div></div>' +
      cloudField +
      '<div class="section-label"><span>入站规则</span><span class="section-count">' + f.ingress.length + ' 条</span></div>' +
      '<div class="rules">' + rules + '</div>' +
      '<button type="button" class="btn-dashed" data-action="add-rule">' + ic('plus') + '添加入站规则</button>' + errHtml('rules') +
      '<div class="form-row"><div class="field">' + label('兜底规则') + '<div class="selectwrap"><select class="select" data-wf="catchAll"><option value="http_status:404"' + (f.catchAll === 'http_status:404' ? ' selected' : '') + '>返回 HTTP 404（推荐）</option><option value="http_status:503"' + (f.catchAll === 'http_status:503' ? ' selected' : '') + '>返回 HTTP 503</option><option value="http_status:502"' + (f.catchAll === 'http_status:502' ? ' selected' : '') + '>返回 HTTP 502</option></select>' + ic('chevron-down') + '</div><div class="fhelp">未命中任何入站规则的请求统一返回此状态码。</div></div>' +
      '<div class="switchrow"><div><div class="flabel">自动 DNS 路由</div><div class="fhelp">保存后在 Cloudflare 创建或修复指向隧道的 CNAME 记录</div></div><label class="switch"><input type="checkbox" data-wf="autoDns"' + (f.autoDns ? ' checked' : '') + ' aria-label="自动 DNS 路由"><span class="track"></span></label></div></div>' +
      '<div class="switchrow"><div><div class="flabel">开机自启</div><div class="fhelp">fnOS 启动或应用更新后自动运行</div></div><label class="switch"><input type="checkbox" data-wf="autoStart"' + (f.autoStart ? ' checked' : '') + ' aria-label="开机自启"><span class="track"></span></label></div>' +
      '<details class="details"' + (f.note || f.extraArgs ? ' open' : '') + '><summary>' + ic('chevron-right') + '高级选项</summary><div class="details-body"><div class="field">' + label('备注') + '<input class="input" data-wf="note" value="' + esc(f.note) + '" placeholder="例如：家庭相册与 NAS 面板" maxlength="80"></div><div class="field">' + label('额外参数') + '<input class="input is-mono" data-wf="extraArgs" value="' + esc(f.extraArgs) + '" placeholder="--edge-ip-version 4" spellcheck="false"></div></div></details>' +
      '</div>';
  } else if (type === 'token') {
    fields = '<div class="form-grid">' +
      '<div class="field">' + label('本机名称', '必填') + '<input class="input' + inv('name') + '" data-wf="name" data-autofocus value="' + esc(f.name) + '" placeholder="例如 mc-server" maxlength="80" autocomplete="off">' + errHtml('name') + '<div class="fhelp">仅在本机显示，用来区分不同隧道，可随时修改。</div></div>' +
      '<div class="field">' + label('隧道 Token', editing ? '已保存' : '必填') + '<textarea class="textarea is-mono' + inv('token') + '" data-wf="token" rows="3" placeholder="' + (editing ? '留空表示不更换 Token' : 'eyJhIjoiNj…（粘贴完整 Token）') + '" spellcheck="false" autocomplete="off">' + (editing ? '' : esc(f.token)) + '</textarea>' + errHtml('token') +
      '<div class="fhelp">在 Cloudflare Zero Trust 控制台 → Networks → Tunnels 创建隧道后复制 Token。Token 只保存在 NAS 本机（<span class="mono" style="font-size:11.5px">0600</span> 权限），不会回显给浏览器。</div>' + (editing && f.tokenPreview ? '<div class="fhelp">当前 Token 预览：<span class="mono" style="font-size:11.5px">' + esc(f.tokenPreview) + '</span></div>' : '') + '</div>' +
      '<div class="route-note">' + ic('info') + '<div>Token 隧道的公网主机名与源站地址在 Cloudflare 云端配置，本机不保存入站规则。应用会根据日志识别源站异常并显示在概览中。</div></div>' +
      '<div class="form-row"><div class="switchrow"><div><div class="flabel">开机自启</div><div class="fhelp">fnOS 启动或应用更新后自动运行</div></div><label class="switch"><input type="checkbox" data-wf="autoStart"' + (f.autoStart ? ' checked' : '') + ' aria-label="开机自启"><span class="track"></span></label></div>' +
      '</div>' +
      '<details class="details"' + (f.note || f.extraArgs ? ' open' : '') + '><summary>' + ic('chevron-right') + '高级选项</summary><div class="details-body"><div class="field">' + label('备注') + '<input class="input" data-wf="note" value="' + esc(f.note) + '" placeholder="例如：Minecraft 联机" maxlength="80"></div><div class="field">' + label('额外参数') + '<input class="input is-mono" data-wf="extraArgs" value="' + esc(f.extraArgs) + '" placeholder="--edge-ip-version 4" spellcheck="false"></div></div></details>' +
      '</div>';
  } else if (type === 'quick') {
    const tg = f.target;
    fields = '<div class="form-grid">' +
      '<div class="field">' + label('本机名称', '必填') + '<input class="input' + inv('name') + '" data-wf="name" data-autofocus value="' + esc(f.name) + '" placeholder="例如 quick-demo" maxlength="80" autocomplete="off">' + errHtml('name') + '</div>' +
      '<div class="field">' + label('本地服务地址', '必填') + '<div class="target-row"><div class="selectwrap"><select class="select" data-wf="target-protocol" aria-label="协议"><option value="http"' + (tg.protocol === 'http' ? ' selected' : '') + '>http://</option><option value="https"' + (tg.protocol === 'https' ? ' selected' : '') + '>https://</option></select>' + ic('chevron-down') + '</div><input class="input is-mono' + inv('targetHost') + '" data-wf="target-host" value="' + esc(tg.host) + '" placeholder="127.0.0.1" spellcheck="false" autocomplete="off" aria-label="主机"><input class="input is-mono num' + inv('targetPort') + '" data-wf="target-port" value="' + esc(tg.port) + '" placeholder="3000" inputmode="numeric" autocomplete="off" aria-label="端口"></div>' + errHtml('targetHost') + errHtml('targetPort') + '<div class="fhelp">cloudflared 会把公网请求转发到这个地址。服务需要监听在 <span class="mono" style="font-size:11.5px">127.0.0.1</span> 或 <span class="mono" style="font-size:11.5px">0.0.0.0</span>。</div></div>' +
      '<div class="route-note">' + ic('zap') + '<div>创建后会立即分配一个 <span class="mono" style="font-size:11.5px">https://*.trycloudflare.com</span> 临时地址，每次重启都会变化，无需 Cloudflare 账号。</div></div>' +
      '<div class="form-row"><div class="switchrow"><div><div class="flabel">开机自启</div><div class="fhelp">fnOS 启动后自动运行（临时地址会变化）</div></div><label class="switch"><input type="checkbox" data-wf="autoStart"' + (f.autoStart ? ' checked' : '') + ' aria-label="开机自启"><span class="track"></span></label></div>' +
      '</div>' +
      '<details class="details"><summary>' + ic('chevron-right') + '高级选项</summary><div class="details-body"><div class="field">' + label('备注') + '<input class="input" data-wf="note" value="' + esc(f.note) + '" placeholder="例如：临时分享" maxlength="80"></div></div></details>' +
      '</div>';
  } else {
    fields = '<div class="form-grid">' +
      '<div class="field">' + label('本机名称', '必填') + '<input class="input' + inv('name') + '" data-wf="name" data-autofocus value="' + esc(f.name) + '" placeholder="例如 custom-tunnel" maxlength="80" autocomplete="off">' + errHtml('name') + '</div>' +
      '<div class="field">' + label('配置文件路径', '必填') + '<input class="input is-mono' + inv('configFile') + '" data-wf="configFile" value="' + esc(f.configFile) + '" placeholder="/var/apps/cloudflared/var/tunnels/xxx/config.yml" spellcheck="false" autocomplete="off">' + errHtml('configFile') + '<div class="fhelp">使用您自己编写的 cloudflared 配置（ingress、originRequest 等）。应用只负责托管进程、开机自启与查看日志。</div></div>' +
      '<div class="form-row"><div class="switchrow"><div><div class="flabel">开机自启</div><div class="fhelp">fnOS 启动或应用更新后自动运行</div></div><label class="switch"><input type="checkbox" data-wf="autoStart"' + (f.autoStart ? ' checked' : '') + ' aria-label="开机自启"><span class="track"></span></label></div>' +
      '</div>' +
      '<details class="details"><summary>' + ic('chevron-right') + '高级选项</summary><div class="details-body"><div class="field">' + label('备注') + '<input class="input" data-wf="note" value="' + esc(f.note) + '" placeholder="例如：自定义反代配置" maxlength="80"></div><div class="field">' + label('额外参数') + '<input class="input is-mono" data-wf="extraArgs" value="' + esc(f.extraArgs) + '" placeholder="--edge-ip-version 4" spellcheck="false"></div></div></details>' +
      '</div>';
  }
  const title = editing ? '编辑隧道' : '新建隧道';
  const desc = editing ? '修改「' + esc(f.name || '') + '」的配置，保存后生效。' : '填写「' + meta.label + '」的配置信息。';
  const picked = editing ? '' : '<div class="wizard-picked">' + ic(meta.icon) + '<span><b>' + meta.label + '</b><span class="picked-tag">' + meta.tag + '</span></span><span class="spacer" style="flex:1"></span><button type="button" class="btn btn-outline btn-sm wizard-change" data-action="wizard-change">更换类型</button></div>';
  const submitErr = m.submitError ? '<div class="form-error" role="alert">' + ic('triangle-alert') + '<div>' + esc(m.submitError) + '</div></div>' : '';
  return '<div class="modal-backdrop" data-action="backdrop"><div class="modal" tabindex="-1" role="dialog" aria-modal="true" aria-labelledby="wz-title"><div class="modal-head"><div><div class="modal-title" id="wz-title">' + title + '</div><div class="modal-desc">' + desc + '</div></div><button class="iconbtn" data-action="modal-close" aria-label="关闭">' + ic('x') + '</button></div><div class="modal-body">' + (editing ? '' : wizardStepsHtml(m)) + picked + submitErr + fields + '</div><div class="modal-foot">' + (editing ? '' : '<button class="btn btn-ghost" data-action="wizard-back">' + ic('arrow-left') + '上一步</button>') + '<span class="spacer"></span><button class="btn btn-ghost" data-action="modal-close">取消</button><button class="btn btn-primary" data-action="wizard-submit"' + (m.submitting ? ' disabled aria-busy="true"' : '') + '>' + ic(m.submitting ? 'loader' : (editing ? 'check' : 'plus'), m.submitting ? 'spin' : '') + (m.submitting ? (editing ? '正在保存…' : '正在创建…') : (editing ? '保存更改' : '创建隧道')) + '</button></div></div></div>';
}


/* ── render ── */
function currentPageHtml() {
  const r = state.route;
  if (r.name === 'tunnel') return viewTunnel();
  if (r.name === 'account') return viewAccount();
  if (r.name === 'logs') return viewLogs();
  if (r.name === 'settings') return viewSettings();
  return viewTunnels();
}
function menuHtml() {
  const m = state.ui.menu;
  if (!m) return '';
  const t = findTunnel(m.id);
  if (!t) return '';
  const items = [];
  if (t.status === 'running') items.push('<button data-action="restart" data-id="' + t.id + '">' + ic('rotate') + '重启</button>');
  items.push('<button data-action="edit" data-id="' + t.id + '">' + ic('pencil') + '编辑配置</button>');
  const addr = t.type === 'quick' ? t.url : (t.ingress && t.ingress[0] && t.ingress[0].hostname ? 'https://' + t.ingress[0].hostname : '');
  if (addr) items.push('<button data-action="copy" data-text="' + esc(addr) + '">' + ic('copy') + '复制公网地址</button>');
  items.push('<div class="menu-sep"></div><button class="is-danger" data-action="delete" data-id="' + t.id + '">' + ic('trash') + '删除隧道</button>');
  return '<div class="menu" style="top:' + m.top + 'px;left:' + m.left + 'px" role="menu">' + items.join('') + '</div>';
}
function render() {
  pendingRender = false;
  const app = document.getElementById('app');
  const focusedLog = document.activeElement && document.activeElement.id;
  app.innerHTML = '<div class="shell">' + sidebarHtml() + '<div class="main"><div class="page">' + currentPageHtml() + '</div></div></div>' +
    '<div class="savebar-wrap" id="savebar-wrap">' + (isDirty() ? savebarHtml() : '') + '</div>' + menuHtml();
  if (!state.ui.modal) renderModal();
  const r = state.route;
  if (r.name === 'logs') { const v = document.getElementById('applog-view'); if (v) v.scrollTop = v.scrollHeight; }
  if (r.name === 'tunnel' && r.tab === 'logs') { const v = document.getElementById('tunnel-log-view'); if (v) v.scrollTop = v.scrollHeight; }
  if (focusedLog && document.getElementById(focusedLog)) { try { document.getElementById(focusedLog).focus({ preventScroll: true }); } catch (_) {} }
}
function updateDirtyUI() {
  const d = isDirty();
  const wrap = document.getElementById('savebar-wrap');
  if (wrap) wrap.innerHTML = d ? savebarHtml() : '';
  const note = document.getElementById('saved-note');
  if (note) note.innerHTML = d ? '<span class="saved-note" style="color:var(--warn)">' + ic('info') + '有未保存的更改</span>' : '<span class="saved-note">' + ic('check-circle') + '所有更改已保存</span>';
}

/* ── actions ── */
function setTheme(theme) {
  state.theme = theme === 'dark' ? 'dark' : 'light';
  document.documentElement.dataset.theme = state.theme;
  try { localStorage.setItem('fncfd-theme', state.theme); } catch (_) {}
  render();
}
function tunnelAction(id, action, busyMsg) {
  const t = findTunnel(id);
  if (!t) return;
  if (action === 'stop' && t.status === 'stopping') return;
  if (action === 'start' && t.status === 'starting') return;
  if (action === 'restart' && (t.status === 'starting' || t.status === 'stopping')) return;
  const prev = t.status;
  if (action === 'stop') t.status = 'stopping';
  else if (action === 'start') t.status = 'starting';
  else t.status = 'starting';
  render();
  api('tunnels/' + enc(id) + '/' + action, { method: 'POST' }).then(async () => {
    await refreshSnapshot().catch(() => {});
    rerender();
    const nt = findTunnel(id);
    if (action === 'stop') toast('已停止「' + t.name + '」');
    else if (action === 'restart') toast('已重启「' + t.name + '」');
    else toast(nt && nt.type === 'quick' && nt.url ? '已启动「' + t.name + '」· ' + nt.url : '已启动「' + t.name + '」');
  }).catch(async (e) => {
    const cur = findTunnel(id);
    if (cur && cur.status === 'starting' && prev !== 'starting') cur.status = prev;
    toast(e.message || busyMsg || '操作失败', 'err');
    await refreshSnapshot().catch(() => {});
    rerender();
  });
}
function deleteTunnel(id) {
  const t = findTunnel(id);
  if (!t) return;
  openConfirm({
    title: '删除隧道', confirmLabel: '删除', danger: true,
    html: '将停止并删除隧道 <b>' + esc(t.name) + '</b>，同时移除它的运行日志与本地配置。此操作不可恢复。<br><span style="color:var(--text-2);font-size:12.5px">本地管理隧道不会删除 Cloudflare 云端隧道与 DNS 记录。</span>',
    onYes: async () => {
      closeModal();
      try {
        await api('tunnels/' + enc(id), { method: 'DELETE' });
        delete state.logs[id]; delete state.logSeq.tunnel[id]; delete state.logInit.tunnel[id];
        if (state.route.name === 'tunnel' && state.route.id === id) { location.hash = '#/tunnels'; await refreshSnapshot().catch(() => {}); rerender(); }
        else { await refreshSnapshot().catch(() => {}); rerender(); }
        toast('已删除「' + t.name + '」');
      } catch (e) { toast(e.message, 'err'); await refreshSnapshot().catch(() => {}); rerender(); }
    },
  });
}
function updateWizardField(el) {
  const m = state.ui.modal;
  if (!m || m.kind !== 'wizard') return;
  const f = m.form, k = el.dataset.wf;
  const v = el.type === 'checkbox' ? el.checked : el.value;
  switch (k) {
    case 'name': f.name = v; break;
    case 'note': f.note = v; break;
    case 'token': f.token = v; break;
    case 'tunnelName': f.tunnelName = v; break;
    case 'newTunnelName': f.newTunnelName = v; break;
    case 'catchAll': f.catchAll = v; break;
    case 'autoDns': f.autoDns = v; break;
    case 'autoStart': f.autoStart = v; break;
    case 'autoRestart': f.autoRestart = v; break;
    case 'extraArgs': f.extraArgs = v; break;
    case 'configFile': f.configFile = v; break;
    case 'rule-host': f.ingress[Number(el.dataset.idx)].hostname = v; break;
    case 'rule-service': f.ingress[Number(el.dataset.idx)].service = v; break;
    case 'target-protocol': f.target.protocol = v; break;
    case 'target-host': f.target.host = v; break;
    case 'target-port': f.target.port = v; break;
  }
  if (m.submitError) m.submitError = '';
  const ek = k === 'rule-host' ? 'rule' + el.dataset.idx + '-hostname' : k === 'rule-service' ? 'rule' + el.dataset.idx + '-service' : k === 'target-host' ? 'targetHost' : k === 'target-port' ? 'targetPort' : k;
  if (m.errors && (k === 'tunnelName' || k === 'newTunnelName')) { delete m.errors.tunnelName; delete m.errors.newTunnelName; }
  if (m.errors && m.errors[ek]) { delete m.errors[ek]; el.classList.remove('is-invalid'); const fe = el.parentElement.querySelector('.ferr'); if (fe) fe.remove(); }
}
function validateWizard(m) {
  const f = m.form, e = {};
  const name = (f.name || '').trim();
  if (!name) e.name = '请填写本机名称';
  else if (name.length > 80) e.name = '本机名称不能超过 80 个字符';
  if (m.type === 'local') {
    const editing = !!m.editingId;
    if (!editing) {
      if (!state.account.loggedIn) e.tunnelName = '请先登录 Cloudflare 账号';
      else if (m.cloudMode === 'new') {
        const nn = (f.newTunnelName || '').trim();
        if (!nn) e.newTunnelName = '请填写新隧道名称';
        else if (!/^[A-Za-z0-9][A-Za-z0-9._-]{0,63}$/.test(nn)) e.newTunnelName = '新隧道名称只能包含字母、数字、点、下划线和短横线，且以字母或数字开头（最多 64 个字符）';
      } else if (!f.tunnelName) e.tunnelName = '请选择 Cloudflare 隧道';
    }
    if (!f.ingress.length) e.rules = '至少需要一条入站规则';
    f.ingress.forEach((r, i) => {
      const host = (r.hostname || '').trim();
      const svc = (r.service || '').trim();
      if (!host) e['rule' + i + '-hostname'] = '请填写公网主机名';
      else if (!/^(\*\.)?([A-Za-z0-9]([A-Za-z0-9-]*[A-Za-z0-9])?\.)+[A-Za-z]{2,}$/.test(host)) e['rule' + i + '-hostname'] = '主机名格式不正确，例如 nas.example.com 或 *.example.com';
      if (!svc) e['rule' + i + '-service'] = '请填写本地服务地址';
      else if (!/^(https?|tcp|ssh|rdp|smb|unix):\/\/.+|^(https?|tcp|ssh|rdp|smb|unix):.+|^(ws|wss):\/\/.+|^[A-Za-z0-9.\-\[\]]+:\d{1,5}(\/.*)?$/i.test(svc)) e['rule' + i + '-service'] = '地址需以 http://、https://、tcp:// 等协议开头，或为 host:port';
    });
    const seen = {};
    f.ingress.forEach((r, i) => { const h = (r.hostname || '').trim().toLowerCase(); if (h && seen[h] !== undefined) e['rule' + i + '-hostname'] = '主机名与第 ' + (seen[h] + 1) + ' 条规则重复'; else if (h) seen[h] = i; });
  }
  if (m.type === 'token' && !m.editingId && !(f.token || '').trim()) e.token = '请粘贴隧道 Token';
  if (m.type === 'quick') {
    const host = (f.target.host || '').trim();
    const port = (f.target.port || '').trim();
    if (!host) e.targetHost = '请填写主机地址';
    else if (!/^[A-Za-z0-9.\-\[\]:]+$/.test(host)) e.targetHost = '主机地址格式不正确，例如 127.0.0.1 或 nas.local';
    if (port && (!/^\d+$/.test(port) || Number(port) < 1 || Number(port) > 65535)) e.targetPort = '端口需为 1–65535，或留空使用默认端口';
  }
  if (m.type === 'config' && !(f.configFile || '').trim()) e.configFile = '请填写 config.yml 的路径';
  return e;
}
function wizardPayload(m) {
  const f = m.form;
  const p = { name: (f.name || '').trim(), note: (f.note || '').trim(), autoStart: !!f.autoStart, extraArgs: (f.extraArgs || '').trim() };
  if (m.type === 'local') {
    p.ingress = f.ingress.map((r) => ({ hostname: (r.hostname || '').trim().toLowerCase(), service: (r.service || '').trim(), noTLSVerify: !!r.noTLSVerify }));
    p.catchAll = f.catchAll || 'http_status:404';
    p.autoDns = !!f.autoDns;
    if (!m.editingId) {
      if (m.cloudMode === 'new') p.tunnelName = (f.newTunnelName || '').trim();
      else {
        p.tunnelName = f.tunnelName;
        const remote = (state.account.remote || []).find((r) => r.name === f.tunnelName);
        if (remote) p.tunnelId = remote.id;
      }
    }
  } else if (m.type === 'token') {
    const tok = (f.token || '').trim();
    if (tok) p.token = tok;
  } else if (m.type === 'quick') {
    const host = (f.target.host || '').trim();
    const port = (f.target.port || '').trim();
    p.target = f.target.protocol + '://' + host + (port ? ':' + port : '');
  } else if (m.type === 'config') {
    p.configFile = (f.configFile || '').trim();
  }
  return p;
}
async function submitWizard() {
  const m = state.ui.modal;
  if (!m || m.kind !== 'wizard' || m.submitting) return;
  const errors = validateWizard(m);
  if (Object.keys(errors).length) { m.errors = errors; m.submitError = ''; renderModal(); focusFirstError(); return; }
  const payload = wizardPayload(m);
  const name = payload.name;
  m.errors = {}; m.submitError = '';
  m.submitting = true;
  renderModal();
  if (m.editingId) {
    const id = m.editingId, type = m.type;
    try {
      await api('tunnels/' + enc(id), { method: 'PUT', body: payload });
      closeModal();
      await refreshSnapshot().catch(() => {});
      rerender();
      if (type === 'local') { api('tunnels/' + enc(id) + '/probe', { method: 'POST' }).then(() => refreshSnapshot().catch(() => {})).catch(() => {}); }
      toast('已保存「' + name + '」的更改');
    } catch (e) {
      m.submitting = false;
      m.submitError = e.message || '保存失败';
      if (state.ui.modal === m) { renderModal(); focusFirstError(); }
      toast(e.message || '保存失败', 'err');
    }
    return;
  }
  let created;
  try {
    created = await api('tunnels', { method: 'POST', body: { ...payload, type: m.type } });
  } catch (e) {
    m.submitting = false;
    m.submitError = e.message || '创建失败';
    if (state.ui.modal === m) { renderModal(); focusFirstError(); }
    toast(e.message || '创建失败', 'err');
    return;
  }
  closeModal();
  let started = false, startErr = '';
  try { await api('tunnels/' + enc(created.id) + '/start', { method: 'POST' }); started = true; } catch (e) { startErr = e.message || '启动失败'; }
  await refreshSnapshot().catch(() => {});
  if (state.route.name !== 'tunnels' && state.route.name !== 'tunnel') location.hash = '#/tunnels'; else rerender();
  const nt = findTunnel(created.id);
  if (started) toast(nt && nt.type === 'quick' && nt.url ? '已创建并启动「' + name + '」· ' + nt.url : '已创建并启动「' + name + '」');
  else toast('已创建隧道「' + name + '」，但启动失败：' + startErr, 'err');
}
const actions = {
  noop() {},
  theme(el) { setTheme(el.dataset.theme); },
  filter(el) { state.filter = el.dataset.filter; render(); },
  refresh() {
    if (state.ui.refreshing) return;
    state.ui.refreshing = true; render();
    refreshSnapshot().then(() => { state.ui.refreshing = false; rerender(); toast('已刷新'); })
      .catch((e) => { state.ui.refreshing = false; rerender(); toast(e.message || '刷新失败', 'err'); });
  },
  'new-tunnel'() { openWizard(null, null); },
  toggle(el) { const t = findTunnel(el.dataset.id); if (t) tunnelAction(el.dataset.id, t.status === 'running' ? 'stop' : 'start'); },
  restart(el) { tunnelAction(el.dataset.id, 'restart'); },
  edit(el) { openWizard(null, el.dataset.id); },
  delete(el) { deleteTunnel(el.dataset.id); },
  menu(el, e) {
    e.stopPropagation();
    const r = el.getBoundingClientRect();
    const same = state.ui.menu && state.ui.menu.id === el.dataset.id;
    state.ui.menu = same ? null : { id: el.dataset.id, top: Math.round(r.bottom + 6), left: Math.round(Math.max(8, r.right - 178)) };
    render();
  },
  copy(el) { copyText(el.dataset.text || ''); toast('已复制到剪贴板'); },
  probe(el) {
    const id = el.dataset.id, t = findTunnel(id);
    if (!t || state.ui.probing) return;
    state.ui.probing = true; render();
    api('tunnels/' + enc(id) + '/probe', { method: 'POST' }).then(async (r) => {
      state.ui.probing = false;
      await refreshSnapshot().catch(() => {});
      rerender();
      const list = (r && r.origins) || (findTunnel(id) || {}).origins || [];
      toast('源站探测完成：' + list.filter((o) => o.ok).length + '/' + list.length + ' 可达');
    }).catch((e) => { state.ui.probing = false; rerender(); toast(e.message || '探测失败', 'err'); });
  },
  'dns-repair'(el) {
    const id = el.dataset.id, t = findTunnel(id);
    if (!t || state.ui.dnsBusy) return;
    state.ui.dnsBusy = true; render();
    api('tunnels/' + enc(id) + '/dns-repair', { method: 'POST' }).then(async () => {
      state.ui.dnsBusy = false;
      await refreshSnapshot().catch(() => {});
      rerender();
      const nt = findTunnel(id);
      toast('DNS 路由检查完成：' + ((nt && nt.dnsMessage) || '已刷新状态'), nt && nt.dnsStatus === 'error' ? 'err' : 'ok');
    }).catch((e) => { state.ui.dnsBusy = false; rerender(); toast(e.message || 'DNS 检查失败', 'err'); });
  },
  'log-filter'(el) { state.logView[el.dataset.scope].filter = el.dataset.filter; render(); },
  'log-linenos'(el) { const lv = state.logView[el.dataset.scope]; lv.linenos = !lv.linenos; render(); },
  'log-pause'(el) {
    const scope = el.dataset.scope, lv = state.logView[scope];
    lv.paused = !lv.paused;
    render();
    if (!lv.paused) {
      if (scope === 'app') { if (state.route.name === 'logs') { refreshLogView('app'); } }
      else if (state.route.name === 'tunnel') {
        loadTunnelLogs(state.route.id, true).then(() => { if (state.route.name === 'tunnel' && state.route.tab === 'logs') refreshLogView('tunnel'); }).catch(() => {});
      }
    }
  },
  'log-copy'(el) {
    const scope = el.dataset.scope, lv = state.logView[scope], lines = logScopeLines(scope);
    const text = filterLogLines(lines, lv).map((x) => x.line).join('\n');
    copyText(text); toast('已复制 ' + (text ? text.split('\n').length : 0) + ' 行日志');
  },
  'set-setting'(el) { const k = el.dataset.key, cur = state.settings[k]; state.settings[k] = typeof cur === 'number' ? Number(el.dataset.value) : el.dataset.value; render(); },
  'discard-settings'() { state.settings = clone(state.savedSettings); render(); toast('已放弃未保存的更改'); },
  'save-settings'() {
    if (state.ui.saving) return;
    const s = state.settings;
    const port = Number(s.metricsPort);
    if (s.metricsPort === '' || !isFinite(port) || port < 0 || port > 65535) { toast('指标端口需在 0–65535 之间', 'err'); return; }
    const payload = { ...s, metricsPort: Math.round(port) };
    state.ui.saving = true; render();
    api('settings', { method: 'PUT', body: payload }).then(async (saved) => {
      state.ui.saving = false;
      state.savedSettings = clone(saved || payload);
      state.settings = clone(saved || payload);
      await refreshSnapshot().catch(() => {});
      rerender();
      toast('设置已保存，下次启动隧道时生效');
    }).catch((e) => { state.ui.saving = false; rerender(); toast(e.message || '保存设置失败', 'err'); });
  },
  'bin-update'() {
    if (state.ui.binBusy) return;
    state.ui.binBusy = true; render();
    api('binary/update', { method: 'POST' }).then(async (r) => {
      state.ui.binBusy = false;
      await refreshSnapshot().catch(() => {});
      rerender();
      const v = (r && (r.version || r.builtin_version)) || state.binary.version || '';
      const changed = r && (r.updated === true || (r.changed && r.changed.length));
      toast(changed ? 'cloudflared 已更新到 ' + (v || '新版本') : '当前已是最新版本 ' + (v || ''));
    }).catch((e) => { state.ui.binBusy = false; rerender(); toast(e.message || '检查更新失败', 'err'); });
  },
  'bin-reset'() {
    const cur = state.binary.version || '—';
    const builtin = state.binary.builtin_version || '—';
    const stale = state.binary.stale_version || '';
    const onlyStale = !!(stale && !state.binary.updated);
    openConfirm({
      title: onlyStale ? '清理旧副本' : '恢复内置版本', confirmLabel: onlyStale ? '清理旧副本' : '恢复内置版本',
      html: onlyStale
        ? '将删除数据目录中已忽略的旧版 cloudflared <b>' + esc(stale) + '</b>，当前使用的是内置 <b>' + esc(builtin) + '</b>，正在运行的隧道不受影响。'
        : '将删除数据目录中更新的 cloudflared 副本，改用应用内置的 <b>' + esc(builtin) + '</b>' + (cur && cur !== builtin ? '（当前使用 <b>' + esc(cur) + '</b>）' : '') + '。正在运行的隧道需要手动重启。',
      onYes: async () => {
        closeModal();
        state.ui.binBusy = true; rerender();
        try { await api('binary/reset', { method: 'POST' }); await refreshSnapshot().catch(() => {}); state.ui.binBusy = false; rerender(); toast(onlyStale ? '已清理旧副本' : '已恢复内置版本 ' + builtin); }
        catch (e) { state.ui.binBusy = false; rerender(); toast(e.message || '恢复失败', 'err'); }
      },
    });
  },
  'app-check'() {
    const au = state.appUpdate;
    if (au.checking || au.downloading) return;
    au.checking = true; au.error = ''; render();
    api('app/update').then((info) => {
      au.checking = false; au.info = info; au.downloaded = null;
      rerender();
      toast(info.hasUpdate ? '发现新版本 ' + (info.latest || '') : '当前已是最新版本 ' + (info.current || ''), info.hasUpdate ? 'ok' : 'ok');
    }).catch((e) => {
      au.checking = false; au.error = e.message || '检查更新失败'; rerender();
      toast(au.error, 'err');
    });
  },
  'app-download'() {
    const au = state.appUpdate;
    if (au.checking || au.downloading) return;
    au.downloading = true; au.error = ''; render();
    api('app/download', { method: 'POST' }).then((r) => {
      au.downloading = false;
      if (r && r.upToDate) { toast('当前已是最新版本 ' + (r.current || '')); }
      else { au.downloaded = r; toast('安装包已下载：' + ((r && r.name) || '')); }
      rerender();
    }).catch((e) => {
      au.downloading = false; au.error = e.message || '下载安装包失败'; rerender();
      toast(au.error, 'err');
    });
  },
  netcheck() {
    const a = state.account; if (a.checking) return;
    a.checking = true; a.checks = null; rerender();
    const poll = (left) => {
      refreshSnapshot().then(() => {
        if (state.account.checking && left > 0) { setTimeout(() => poll(left - 1), 500); return; }
        if (state.account.checks) {
          const list = state.account.checks;
          toast('网络自检完成：' + list.filter((c) => c.ok).length + '/' + list.length + ' 项正常', list.every((c) => c.ok) ? 'ok' : 'err');
        } else if (state.account.checking) { state.account.checking = false; }
        rerender();
      }).catch(() => { setTimeout(() => poll(left - 1), 700); });
    };
    api('account/netcheck', { method: 'POST' }).then(() => { refreshSnapshot().catch(() => {}); poll(20); })
      .catch((e) => { a.checking = false; rerender(); toast(e.message || '网络自检失败', 'err'); });
  },
  'account-login'() {
    const a = state.account; if (a.status === 'waiting') return;
    let win = null;
    try { win = window.open('about:blank', '_blank'); } catch (_) {}
    if (win) { try { win.document.write('<!doctype html><meta charset="utf-8"><title>Cloudflare 授权</title><body style="font-family:system-ui,sans-serif;padding:32px;color:#334"><h3>正在获取 Cloudflare 授权链接…</h3><p>请稍候，页面会自动跳转。</p></body>'); } catch (_) {} }
    a.status = 'waiting'; a.url = ''; a.error = '';
    rerender();
    const iv = setInterval(() => {
      const cur = state.account;
      if (cur.url) {
        clearInterval(iv);
        if (win && !win.closed) { try { win.location.href = cur.url; } catch (_) {} }
        else { try { window.open(cur.url, '_blank', 'noopener'); } catch (_) {} }
      } else if (cur.status !== 'waiting' || cur.loggedIn || !state.ui.modal && cur.status === 'idle') {
        clearInterval(iv);
        if (win && !win.closed && !cur.loggedIn) { try { win.close(); } catch (_) {} }
      }
    }, 400);
    let ticks = 0;
    const guard = setInterval(() => { ticks++; if (ticks > 60 || state.account.status !== 'waiting') { clearInterval(guard); if (state.account.status !== 'waiting' && win && !win.closed && !state.account.loggedIn) { try { win.close(); } catch (_) {} } } }, 500);
    api('account/login', { method: 'POST' }).then((r) => {
      if (r && r.url) { state.account.url = r.url; rerender(); }
      if (r && r.logged_in) { refreshSnapshot().catch(() => {}); }
    }).catch((e) => { clearInterval(iv); clearInterval(guard); state.account.status = 'idle'; state.account.url = ''; rerender(); if (win && !win.closed) { try { win.close(); } catch (_) {} } toast(e.message || '无法启动登录', 'err'); });
  },
  'account-cancel'() {
    api('account/cancel', { method: 'POST' }).then(async () => {
      await refreshSnapshot().catch(() => {});
      rerender();
      toast(state.account.loggedIn ? '登录已完成' : '已取消登录');
    }).catch((e) => toast(e.message || '取消失败', 'err'));
  },
  'account-logout'() {
    openConfirm({
      title: '退出 Cloudflare 登录', confirmLabel: '退出登录', danger: true,
      html: '将删除本机的 <b>cert.pem</b> 账户证书。已创建的隧道与 DNS 记录不受影响，但之后无法在应用内管理云端隧道，直到重新登录。',
      onYes: async () => {
        closeModal();
        try { await api('account/logout', { method: 'POST' }); await refreshSnapshot().catch(() => {}); rerender(); toast('已退出登录，cert.pem 已删除'); }
        catch (e) { toast(e.message || '退出登录失败', 'err'); }
      },
    });
  },
  'account-refresh'() {
    if (state.ui.accountBusy) return;
    state.ui.accountBusy = true; rerender();
    api('account/refresh', { method: 'POST' }).then(async () => {
      state.ui.accountBusy = false;
      await refreshSnapshot().catch(() => {});
      rerender();
      toast('已刷新云端隧道列表');
    }).catch((e) => { state.ui.accountBusy = false; rerender(); toast(e.message || '刷新失败', 'err'); });
  },
  'account-import'(el) {
    const name = el.dataset.name;
    if (state.ui.accountBusy) return;
    state.ui.accountBusy = true; rerender();
    api('account/import', { method: 'POST', body: { name } }).then(async () => {
      state.ui.accountBusy = false;
      await refreshSnapshot().catch(() => {});
      rerender();
      toast('已导入「' + name + '」，请在隧道页点击“编辑配置”添加入站规则');
    }).catch((e) => { state.ui.accountBusy = false; rerender(); toast(e.message || '导入失败', 'err'); });
  },
  'account-delete'(el) {
    const name = el.dataset.name;
    openConfirm({
      title: '删除云端隧道', confirmLabel: '删除', danger: true,
      html: '将从 Cloudflare 账号中删除隧道 <b>' + esc(name) + '</b>，它的 DNS 路由会一并移除，且不可恢复。',
      onYes: async () => {
        closeModal();
        try { await api('account/delete', { method: 'POST', body: { name } }); await refreshSnapshot().catch(() => {}); rerender(); toast('已删除云端隧道「' + name + '」'); }
        catch (e) { toast(e.message || '删除失败', 'err'); await refreshSnapshot().catch(() => {}); rerender(); }
      },
    });
  },
  'account-new'() { openWizard('local', null); },
  'modal-close'() { dismissModal(); },
  backdrop(el, e) { if (e.target === el) dismissModal(); },
  'confirm-yes'() { const m = state.ui.modal; if (m && m.kind === 'confirm') { if (m.onYes) m.onYes(); else closeModal(); } },
  'wizard-type'(el) { const m = state.ui.modal; if (!m || m.kind !== 'wizard' || m.submitting) return; if (m.type !== el.dataset.type) { m.type = el.dataset.type; m.form = defaultForm(m.type); m.errors = {}; m.submitError = ''; m.cloudMode = m.type === 'local' && !m.editingId ? (state.account.loggedIn && state.account.remote.length ? 'existing' : 'new') : null; } renderModal(); },
  'wizard-next'() { const m = state.ui.modal; if (!m || m.kind !== 'wizard' || !m.type) return; m.step = 2; m.errors = {}; m.submitError = ''; renderModal(); focusWizard('[data-wf="name"]'); },
  'wizard-back'() { const m = state.ui.modal; if (!m || m.kind !== 'wizard' || m.submitting) return; m.step = 1; m.errors = {}; m.submitError = ''; renderModal(); focusWizard('.type.is-on'); },
  'wizard-change'() { const m = state.ui.modal; if (!m || m.kind !== 'wizard' || m.submitting) return; m.step = 1; m.errors = {}; m.submitError = ''; renderModal(); focusWizard('.type.is-on'); },
  'wizard-cloud-mode'(el) { const m = state.ui.modal; if (!m || m.kind !== 'wizard' || m.submitting) return; m.cloudMode = el.dataset.mode === 'new' ? 'new' : 'existing'; delete m.errors.tunnelName; delete m.errors.newTunnelName; m.submitError = ''; renderModal(); focusWizard(m.cloudMode === 'new' ? '[data-wf="newTunnelName"]' : '[data-wf="tunnelName"]'); },
  'add-rule'() { const m = state.ui.modal; if (!m || m.kind !== 'wizard' || m.submitting) return; m.form.ingress.push({ hostname: '', service: '', noTLSVerify: false }); m.errors = {}; m.submitError = ''; renderModal(); const inputs = document.querySelectorAll('[data-wf="rule-host"]'); if (inputs.length) inputs[inputs.length - 1].focus(); },
  'remove-rule'(el) { const m = state.ui.modal; if (!m || m.kind !== 'wizard' || m.submitting) return; const i = Number(el.dataset.idx); m.form.ingress.splice(i, 1); if (!m.form.ingress.length) m.form.ingress.push({ hostname: '', service: '', noTLSVerify: false }); m.errors = {}; m.submitError = ''; renderModal(); const inputs = document.querySelectorAll('[data-wf="rule-host"]'); if (inputs[i] ) inputs[i].focus(); else if (inputs.length) inputs[inputs.length - 1].focus(); },
  'wizard-submit'() { submitWizard(); },
  'goto-account'() { const m = state.ui.modal; if (m && m.kind === 'wizard' && m.type === 'local' && !m.editingId) wizardDraft = m; closeModal(); if (state.route.name === 'account') rerender(); else location.hash = '#/account'; },
};
document.addEventListener('click', (e) => {
  const el = e.target.closest('[data-action]');
  if (!el) { if (state.ui.menu) { state.ui.menu = null; render(); } return; }
  if (el.dataset.action === 'backdrop') { const m = state.ui.modal; if (e.target === el && !(m && m.kind === 'wizard' && m.submitting)) closeModal(); return; }
  const fn = actions[el.dataset.action];
  if (!fn) return;
  try { const r = fn(el, e); if (r && typeof r.catch === 'function') r.catch((err) => toast((err && err.message) || '操作失败', 'err')); }
  catch (err) { toast((err && err.message) || '操作失败', 'err'); }
});
function onFieldInput(el) {
  if (!el || !el.dataset) return;
  if (el.dataset.wf !== undefined) { updateWizardField(el); return; }
  if (el.dataset.logq) { const scope = el.dataset.logq; state.logView[scope].q = el.value; refreshLogView(scope); return; }
  if (el.id === 'remote-search') { state.account.query = el.value; const box = document.getElementById('remote-list'); if (box) box.innerHTML = remoteRowsHtml(); return; }
  if (el.dataset.setting !== undefined) {
    const k = el.dataset.setting;
    if (el.type === 'checkbox') state.settings[k] = el.checked;
    else if (k === 'metricsPort') state.settings[k] = el.value === '' ? '' : Number(el.value);
    else state.settings[k] = el.value;
    updateDirtyUI();
  }
}
document.addEventListener('input', (e) => onFieldInput(e.target));
document.addEventListener('change', (e) => { const el = e.target; if (el && (el.tagName === 'SELECT' || (el.type === 'checkbox'))) onFieldInput(el); });
document.addEventListener('focusout', () => { setTimeout(() => { if (pendingRender && !isTyping()) { pendingRender = false; render(); } }, 0); });
window.addEventListener('hashchange', () => {
  state.route = parseRoute();
  state.ui.menu = null;
  if (!/^#\/account/.test(location.hash || '')) wizardDraft = null;
  state.ui.modal = null;
  renderModal();
  render();
  window.scrollTo(0, 0);
  ensureRouteLogs();
});
window.addEventListener('keydown', (e) => {
  const m = state.ui.modal;
  if (e.key === 'Escape') {
    if (m) { if (!(m.kind === 'wizard' && m.submitting)) dismissModal(); }
    else if (state.ui.menu) { state.ui.menu = null; render(); }
    return;
  }
  if (!m) return;
  if (e.key === 'Tab') {
    const box = document.querySelector('#modal-root .modal');
    if (!box) return;
    const list = Array.from(box.querySelectorAll('a[href], button:not([disabled]), input:not([disabled]):not([type="hidden"]), select:not([disabled]), textarea:not([disabled]), summary, [tabindex]:not([tabindex="-1"])')).filter((el) => el.offsetParent !== null);
    if (!list.length) { e.preventDefault(); box.focus(); return; }
    const first = list[0], last = list[list.length - 1];
    if (e.shiftKey && (document.activeElement === first || document.activeElement === box)) { e.preventDefault(); last.focus(); }
    else if (!e.shiftKey && document.activeElement === last) { e.preventDefault(); first.focus(); }
    else if (!box.contains(document.activeElement)) { e.preventDefault(); first.focus(); }
    return;
  }
  if (e.key === 'Enter' && m.kind === 'wizard' && !m.submitting && !e.isComposing) {
    const t = e.target;
    const tag = t && t.tagName;
    if (tag === 'TEXTAREA' || tag === 'BUTTON' || tag === 'A' || tag === 'SELECT' || (t && t.closest && t.closest('button, a, summary'))) return;
    e.preventDefault();
    if (m.step === 1) { if (m.type) { m.step = 2; m.errors = {}; m.submitError = ''; renderModal(); focusWizard('[data-wf="name"]'); } }
    else submitWizard();
  }
});
window.addEventListener('resize', () => { if (state.ui.menu) { state.ui.menu = null; render(); } });
document.addEventListener('visibilitychange', () => { if (!document.hidden && sseOpened) { refreshSnapshot().catch(() => {}); resyncLogs(); } });
setInterval(() => { if (!document.hidden && state.route.name === 'logs') { const meta = document.getElementById('applog-meta'); if (meta) meta.textContent = '共 ' + state.applog.length + ' 行 · 更新于 ' + state.lastSync; } }, 15000);

/* ── boot ── */
async function boot() {
  render();
  try { await refreshSnapshot(); } catch (e) { toast(e.message || '无法加载数据', 'err'); }
  rerender();
  ensureRouteLogs();
  connectSSE();
}
boot();
