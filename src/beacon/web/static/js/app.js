const SESSION_TOKEN = document.querySelector('meta[name="beacon-token"]')?.content || '';
let isPaused = false;
let activeFilter = 'ALL';
let latestConnections = [];
let latestCounts = { BURNT: 0, CRISPY: 0, SIZZLING: 0, RAW: 0 };

function updateNavLine(btn) {
  const line = document.getElementById('nav-indicator');
  const nav = document.getElementById('bn-nav');
  if (!line || !nav || !btn) return;
  const navRect = nav.getBoundingClientRect();
  const btnRect = btn.getBoundingClientRect();
  if (!btnRect.width) return;
  const offsetLeft = btnRect.left - navRect.left + nav.scrollLeft;
  line.style.width = `${btnRect.width}px`;
  line.style.transform = `translate3d(${offsetLeft}px, 0, 0)`;
}

function switchTab(tabName, btn) {
  document.querySelectorAll('.bn-tab').forEach((t) => t.classList.remove('active'));
  if (btn) {
    btn.classList.add('active');
    updateNavLine(btn);
  }
  document.querySelectorAll('.tab-view').forEach((v) => v.classList.remove('active'));
  const target = document.getElementById(`tab-${tabName}`);
  if (target) target.classList.add('active');

  if (tabName === 'live') {
    requestAnimationFrame(() => drawTelemetryTrace(traceAnim.current));
  }
  if (tabName === 'history') loadHistory(false);
  if (tabName === 'whitelist') loadWhitelist();
}

function setStreamState(state, label) {
  const dot = document.getElementById('conn-dot');
  const text = document.getElementById('conn-label');
  if (!dot || !text) return;

  const colors = {
    live: 'var(--risk-sizzling)',
    paused: 'var(--risk-crispy)',
    offline: 'var(--risk-burnt)'
  };
  const c = colors[state] || colors.offline;
  dot.style.backgroundColor = c;
  dot.style.boxShadow = `0 0 8px ${c}`;
  text.textContent = label;
}

function togglePause() {
  isPaused = !isPaused;
  const label = document.getElementById('pause-label');
  if (isPaused) {
    setStreamState('paused', 'STREAM FROZEN');
    if (label) label.textContent = 'RESUME';
  } else {
    setStreamState('live', 'STREAM LIVE');
    if (label) label.textContent = 'PAUSE';
  }
}

function setRoastFilter(filterName, btn) {
  activeFilter = filterName;
  document.querySelectorAll('#filter-group .bn-filter-btn').forEach((b) => b.classList.remove('active'));
  if (btn) btn.classList.add('active');
  renderFilteredTable();
}

function escapeHtml(str) {
  return String(str)
    .replaceAll('&', '&amp;')
    .replaceAll('<', '&lt;')
    .replaceAll('>', '&gt;')
    .replaceAll('"', '&quot;');
}

function formatRemoteTarget(hostname, provider, remoteIp, port) {
  const host = hostname || remoteIp || '';
  const providerTag = provider
    ? `<span class="bn-provider-tag">(${escapeHtml(provider)})</span>`
    : '';
  const title = remoteIp && host !== remoteIp ? ` title="IP: ${escapeHtml(remoteIp)}"` : '';
  return `<span${title}>${escapeHtml(host)}${providerTag}:${escapeHtml(port || '')}</span>`;
}

const traceAnim = {
  current: [],
  target: [],
  rafId: null,
  lastTime: 0
};

function startTraceInterpolation() {
  if (traceAnim.rafId) return;
  traceAnim.lastTime = performance.now();

  function step(now) {
    const dt = Math.min((now - traceAnim.lastTime) / 1000, 0.05);
    traceAnim.lastTime = now;
    const alpha = 1 - Math.exp(-12 * dt);

    while (traceAnim.current.length < traceAnim.target.length) {
      const idx = traceAnim.current.length;
      const seed = idx > 0 ? traceAnim.current[idx - 1] : traceAnim.target[idx];
      traceAnim.current.push(seed);
    }
    if (traceAnim.current.length > traceAnim.target.length) {
      traceAnim.current.splice(0, traceAnim.current.length - traceAnim.target.length);
    }

    let active = false;
    for (let i = 0; i < traceAnim.target.length; i++) {
      const diff = traceAnim.target[i] - traceAnim.current[i];
      if (Math.abs(diff) > 0.03) {
        traceAnim.current[i] += diff * alpha;
        active = true;
      } else {
        traceAnim.current[i] = traceAnim.target[i];
      }
    }

    drawTelemetryTrace(traceAnim.current);

    if (active) {
      traceAnim.rafId = requestAnimationFrame(step);
    } else {
      traceAnim.rafId = null;
    }
  }

  traceAnim.rafId = requestAnimationFrame(step);
}

const tweens = new Map();

function animateNumber(elId, targetValue) {
  const el = document.getElementById(elId);
  if (!el) return;
  const target = Number(targetValue) || 0;
  const start = Number(el.dataset.numVal ?? el.textContent) || 0;
  el.dataset.numVal = String(target);

  if (start === target) {
    el.textContent = String(target);
    return;
  }
  if (tweens.has(elId)) cancelAnimationFrame(tweens.get(elId));

  const duration = 240;
  const startTime = performance.now();

  function tick(now) {
    const p = Math.min((now - startTime) / duration, 1);
    const eased = 1 - Math.pow(1 - p, 3);
    el.textContent = String(Math.round(start + (target - start) * eased));
    if (p < 1) {
      tweens.set(elId, requestAnimationFrame(tick));
    } else {
      el.textContent = String(target);
      tweens.delete(elId);
    }
  }
  tweens.set(elId, requestAnimationFrame(tick));
}

function renderSnapshot(data) {
  if (isPaused) return;

  latestConnections = data.connections || [];
  const counts = data.counts || { BURNT: 0, CRISPY: 0, SIZZLING: 0, RAW: 0 };
  const total = data.total_sockets || 0;
  const safeTotal = Math.max(total, 1);

  const riskBar = document.getElementById('risk-bar');
  const headerMascot = document.getElementById('header-mascot-btn');
  [riskBar, headerMascot].forEach((el) => {
    if (!el) return;
    el.classList.remove('state-crispy', 'state-burnt');
    if (counts.BURNT > 0) el.classList.add('state-burnt');
    else if (counts.CRISPY > 0) el.classList.add('state-crispy');
  });
  latestCounts = counts;

  animateNumber('hero-burnt-val', counts.BURNT);
  animateNumber('kpi-total', total);
  animateNumber('kpi-sizzling', counts.SIZZLING);
  animateNumber('kpi-crispy', counts.CRISPY);
  animateNumber('leg-burnt', counts.BURNT);
  animateNumber('leg-crispy', counts.CRISPY);
  animateNumber('leg-sizzling', counts.SIZZLING);
  animateNumber('leg-raw', counts.RAW);

  document.getElementById('tab-live-count').textContent = String(total);
  document.getElementById('kpi-new-targets').textContent = String(data.new_targets || 0);
  document.getElementById('kpi-grouped').textContent = String(latestConnections.length);
  document.getElementById('donut-total').textContent = `${total} SOCKETS`;

  const burntDelta = document.getElementById('burnt-delta');
  if (burntDelta) {
    burntDelta.textContent = counts.BURNT > 0
      ? `${counts.BURNT} UNTRUSTED ACTIVE`
      : 'ALL CLEAR';
    burntDelta.style.color = counts.BURNT > 0 ? 'var(--risk-burnt)' : 'var(--risk-sizzling)';
  }

  document.getElementById('pct-sizzling').textContent =
    `${total ? Math.round((counts.SIZZLING / safeTotal) * 100) : 0}% SHARE`;
  document.getElementById('pct-crispy').textContent =
    `${total ? Math.round((counts.CRISPY / safeTotal) * 100) : 0}% SHARE`;

  const ratios = {
    'bar-burnt': total ? counts.BURNT / safeTotal : 0,
    'bar-crispy': total ? counts.CRISPY / safeTotal : 0,
    'bar-sizzling': total ? counts.SIZZLING / safeTotal : 0,
    'bar-raw': total ? counts.RAW / safeTotal : 0
  };
  for (const [id, r] of Object.entries(ratios)) {
    const bar = document.getElementById(id);
    if (bar) bar.style.transform = `scaleX(${Math.max(0, Math.min(1, r)).toFixed(4)})`;
  }

  const series = data.series || [];
  const peak = series.length ? Math.max(...series) : 0;
  document.getElementById('chart-current-meta').textContent = `PEAK: ${peak} | NOW: ${total}`;

  const tops = (data.top_processes || []).map((p) => `${p.name} (${p.count})`).join('  //  ');
  document.getElementById('top-processes-line').textContent = `TOP PROCESSES: ${tops || '—'}`;

  traceAnim.target = [...series];
  startTraceInterpolation();

  renderFilteredTable();
}

function buildTableRowHtml(row, idx) {
  const roastLower = row.roast.toLowerCase();
  const canTrust = row.pid > 0 && !row.process.startsWith('Restricted');
  const newTag = row.is_new ? '<span class="bn-new-tag">NEW</span>' : '';

  let actionHtml = '<span style="color: var(--text-muted);">SYSTEM</span>';
  if (canTrust) {
    actionHtml = row.trusted
      ? `<button class="bn-action-btn untrust" onclick="sendTrustAction('/api/untrust', '${escapeHtml(row.process)}')">UNTRUST</button>`
      : `<button class="bn-action-btn trust" onclick="sendTrustAction('/api/trust', '${escapeHtml(row.process)}')">+ TRUST</button>`;
  }

  return `
    <td class="bn-idx-cell">${String(idx + 1).padStart(2, '0')}</td>
    <td><span class="bn-proc-title">${escapeHtml(row.process)} ${newTag}</span></td>
    <td data-label="PID" style="color: var(--text-secondary);">${row.pid}</td>
    <td data-label="REMOTE TARGET" class="bn-cell-target">${formatRemoteTarget(row.hostname, row.provider, row.remote_ip, row.remote_port)}</td>
    <td data-label="SOCKETS">×${row.sockets}</td>
    <td data-label="STATE" style="color: var(--text-secondary);">${escapeHtml(row.status)}</td>
    <td><span class="bn-roast-badge val-${roastLower}">${row.roast}</span></td>
    <td style="text-align: right;">${actionHtml}</td>
  `;
}

function renderFilteredTable() {
  const tbody = document.getElementById('sockets-tbody');
  const emptyWrap = document.getElementById('empty-state-wrap');
  const query = (document.getElementById('search-input')?.value || '').trim().toLowerCase();

  const filtered = latestConnections.filter((row) => {
    if (activeFilter === 'NEW' && !row.is_new) return false;
    if (['BURNT', 'CRISPY', 'SIZZLING', 'RAW'].includes(activeFilter) && row.roast !== activeFilter) {
      return false;
    }
    if (!query) return true;
    return (
      row.process.toLowerCase().includes(query) ||
      row.remote_ip.toLowerCase().includes(query) ||
      (row.hostname || '').toLowerCase().includes(query) ||
      (row.provider || '').toLowerCase().includes(query) ||
      String(row.remote_port).includes(query) ||
      String(row.pid).includes(query)
    );
  });

  if (filtered.length === 0) {
    tbody.innerHTML = '';
    if (emptyWrap) emptyWrap.style.display = 'flex';
    return;
  }
  if (emptyWrap) emptyWrap.style.display = 'none';

  const existing = new Map();
  tbody.querySelectorAll('tr[data-key]').forEach((tr) => existing.set(tr.dataset.key, tr));
  const nextKeys = new Set();

  filtered.forEach((row, idx) => {
    const key = `${row.pid}:${row.process}:${row.remote_ip}:${row.remote_port}`;
    nextKeys.add(key);
    const fp = `${idx}|${row.sockets}|${row.status}|${row.roast}|${row.trusted}|${row.is_new}|${row.hostname}|${row.provider}`;
    let tr = existing.get(key);

    if (!tr) {
      tr = document.createElement('tr');
      tr.dataset.key = key;
      tr.dataset.roast = row.roast;
      tr.dataset.fp = fp;
      tr.innerHTML = buildTableRowHtml(row, idx);
    } else if (tr.dataset.fp !== fp) {
      tr.dataset.roast = row.roast;
      tr.dataset.fp = fp;
      tr.innerHTML = buildTableRowHtml(row, idx);
    }

    if (tbody.children[idx] !== tr) {
      tbody.insertBefore(tr, tbody.children[idx] || null);
    }
  });

  existing.forEach((tr, key) => {
    if (!nextKeys.has(key)) tr.remove();
  });
}

function drawTelemetryTrace(series) {
  const canvas = document.getElementById('trafficChart');
  if (!canvas || !canvas.parentElement) return;
  const dpr = window.devicePixelRatio || 1;
  const rect = canvas.parentElement.getBoundingClientRect();
  if (!rect.width || !rect.height) return;

  canvas.width = Math.round(rect.width * dpr);
  canvas.height = Math.round(rect.height * dpr);

  const ctx = canvas.getContext('2d');
  ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
  const w = rect.width;
  const h = rect.height;

  const compact = w < 340;
  const padLeft = compact ? 30 : 36;
  const padRight = compact ? 10 : 14;
  const padTop = 14;
  const padBottom = 24;
  const plotW = w - padLeft - padRight;
  const plotH = h - padTop - padBottom;
  if (plotW <= 10 || plotH <= 10) return;

  ctx.clearRect(0, 0, w, h);

  const bandW = plotW / 3;
  ctx.fillStyle = 'rgba(255, 255, 255, 0.015)';
  ctx.fillRect(padLeft + bandW, padTop, bandW, plotH);

  const maxVal = Math.max(20, ...series, 10);
  const midVal = Math.round(maxVal / 2);

  ctx.font = `${compact ? 10 : 11}px "JetBrains Mono", monospace`;
  ctx.textAlign = 'right';
  ctx.textBaseline = 'middle';
  ctx.fillStyle = '#a3aec2';

  [0, midVal, maxVal].forEach((val) => {
    const y = padTop + plotH - (val / maxVal) * plotH;
    ctx.fillText(String(val), padLeft - 8, y);
    ctx.strokeStyle = '#232b38';
    ctx.lineWidth = 1;
    ctx.beginPath();
    ctx.moveTo(padLeft, y);
    ctx.lineTo(padLeft + plotW, y);
    ctx.stroke();
  });

  [1, 2].forEach((s) => {
    const x = padLeft + bandW * s;
    ctx.strokeStyle = 'rgba(52, 63, 82, 0.5)';
    ctx.setLineDash([3, 3]);
    ctx.beginPath();
    ctx.moveTo(x, padTop);
    ctx.lineTo(x, padTop + plotH);
    ctx.stroke();
    ctx.setLineDash([]);
  });

  ctx.textBaseline = 'top';
  ctx.textAlign = 'left';
  ctx.fillText('-30s', padLeft, padTop + plotH + 7);
  ctx.textAlign = 'center';
  ctx.fillText('-15s', padLeft + plotW / 2, padTop + plotH + 7);
  ctx.textAlign = 'right';
  ctx.fillText('NOW', padLeft + plotW, padTop + plotH + 7);

  if (series.length < 2) return;

  const stepX = plotW / 29;
  const startOffset = (30 - series.length) * stepX;
  const points = series.map((val, idx) => ({
    x: padLeft + startOffset + idx * stepX,
    y: padTop + plotH - (val / maxVal) * plotH
  }));

  ctx.beginPath();
  ctx.moveTo(points[0].x, points[0].y);
  for (let i = 1; i < points.length - 1; i++) {
    const midX = (points[i].x + points[i + 1].x) / 2;
    const midY = (points[i].y + points[i + 1].y) / 2;
    ctx.quadraticCurveTo(points[i].x, points[i].y, midX, midY);
  }
  const last = points[points.length - 1];
  ctx.lineTo(last.x, last.y);

  ctx.strokeStyle = '#3fb950';
  ctx.lineWidth = 2.2;
  ctx.stroke();

  const grad = ctx.createLinearGradient(0, padTop, 0, padTop + plotH);
  grad.addColorStop(0, 'rgba(63, 185, 80, 0.18)');
  grad.addColorStop(1, 'rgba(63, 185, 80, 0.0)');

  ctx.lineTo(last.x, padTop + plotH);
  ctx.lineTo(points[0].x, padTop + plotH);
  ctx.closePath();
  ctx.fillStyle = grad;
  ctx.fill();

  ctx.beginPath();
  ctx.arc(last.x, last.y, 3.5, 0, Math.PI * 2);
  ctx.fillStyle = '#3fb950';
  ctx.fill();
}

const MASCOT_TIPS = [
  {
    badge: 'RADAR CLEAR',
    title: 'Зовнішніх публічних з’єднань не виявлено',
    desc: 'Як тільки будь-який процес відкриє вихідний сокет у мережу, він миттєво з’явиться в таблиці вище.'
  },
  {
    badge: '127.0.0.1 BOUND',
    title: 'Телеметрія працює виключно локально',
    desc: 'Дані скануються через psutil і не покидають твою машину. Захищено токеном сесії.'
  }
];

const BYTE_QUOTES = [
  'Сокети під наглядом. Жоден підозрілий пакет не прослизне.',
  'Підказка: введи "?" або "matrix" або "bacon" у рядок фільтра >_',
  '127.0.0.1 — мій дім. Все сканується локально, без хмар.',
  'Порада: клікни 3 рази по логотипу BEACON або 5 разів по мені.',
  'SIZZLING — ок, CRISPY — нестандартний порт, BURNT — час перевірити!'
];

let tipIdx = 0;
let pokeCount = 0;
let logoClicks = 0;
let logoTimer = null;
let toastTimer = null;
let lastSecretCmd = '';

function showMascotToast(badge, msg, duration = 4500) {
  const toast = document.getElementById('mascot-toast');
  const badgeEl = document.getElementById('toast-badge');
  const msgEl = document.getElementById('toast-msg');
  if (!toast || !badgeEl || !msgEl) return;

  badgeEl.textContent = badge;
  msgEl.textContent = msg;
  toast.classList.add('visible');

  if (toastTimer) clearTimeout(toastTimer);
  toastTimer = setTimeout(() => {
    toast.classList.remove('visible');
  }, duration);
}

function hideMascotToast() {
  const toast = document.getElementById('mascot-toast');
  if (toast) toast.classList.remove('visible');
  if (toastTimer) clearTimeout(toastTimer);
}

function animateMascot(cls) {
  ['header-mascot-btn', 'beacon-mascot'].forEach((id) => {
    const el = document.getElementById(id);
    if (!el) return;
    el.classList.remove('is-poked', 'is-disco');
    void el.offsetWidth;
    el.classList.add(cls);
  });
}

function pokeMascot() {
  pokeCount += 1;
  tipIdx = (tipIdx + 1) % MASCOT_TIPS.length;
  const t = MASCOT_TIPS[tipIdx];
  const emptyBadge = document.getElementById('mascot-badge');
  const emptyTitle = document.getElementById('mascot-title');
  const emptyDesc = document.getElementById('mascot-desc');
  if (emptyBadge) emptyBadge.textContent = t.badge;
  if (emptyTitle) emptyTitle.textContent = t.title;
  if (emptyDesc) emptyDesc.textContent = t.desc;

  if (pokeCount % 5 === 0) {
    animateMascot('is-disco');
    document.body.classList.toggle('ee-sizzle');
    const active = document.body.classList.contains('ee-sizzle');
    showMascotToast(
      `ACHIEVEMENT // x${pokeCount} POKES`,
      active
        ? 'BACON WHISPERER! Увімкнено режим EXTRA CRISPY SIZZLE.'
        : 'Повернуто стандартний графітовий режим.',
      5000
    );
    return;
  }

  animateMascot('is-poked');
  if (latestCounts.BURNT > 0 && pokeCount % 2 === 1) {
    showMascotToast(
      'BYTE // ALERT',
      `Обережно: бачу ${latestCounts.BURNT} неперевірених BURNT-сокетів! Перевір таблицю.`
    );
  } else {
    const quote = BYTE_QUOTES[(pokeCount - 1) % BYTE_QUOTES.length];
    showMascotToast('BYTE // HACKER BACON', quote);
  }
}

function pokeLogo() {
  logoClicks += 1;
  clearTimeout(logoTimer);
  logoTimer = setTimeout(() => {
    logoClicks = 0;
  }, 1100);

  if (logoClicks >= 3) {
    logoClicks = 0;
    const logo = document.getElementById('bn-logo');
    const ver = document.getElementById('bn-ver');
    if (!logo) return;
    const isBacon = logo.classList.toggle('is-bacon');
    logo.textContent = isBacon ? 'BACON' : 'BEACON';
    if (ver) ver.textContent = isBacon ? 'OUTBOUND SIZZLE // v2.0' : 'OUTBOUND TELEMETRY // v2.0';
    animateMascot('is-disco');
    showMascotToast(
      isBacon ? '*TSSSSH!*' : 'BACK TO RADAR',
      isBacon ? 'Режим BACON активовано. Пора смажити підозрілі пакети!' : 'Класичний логотип BEACON повернуто.'
    );
  }
}

function handleSearchInput() {
  const input = document.getElementById('search-input');
  const raw = (input?.value || '').trim().toLowerCase();

  if (!raw) {
    lastSecretCmd = '';
    renderFilteredTable();
    return;
  }

  if (raw !== lastSecretCmd) {
    if (raw === '?' || raw === 'help') {
      lastSecretCmd = raw;
      showMascotToast(
        'SECRET COMMANDS // >_',
        'Введи: "matrix" (CRT-режим), "bacon" (sizzle-тема), "who" (про маскота), "reset" (скинути). Або натисни Konami-код!',
        6500
      );
    } else if (raw === 'matrix' || raw === 'hack') {
      lastSecretCmd = raw;
      document.body.classList.remove('ee-sizzle');
      const on = document.body.classList.toggle('ee-matrix');
      animateMascot('is-disco');
      showMascotToast(
        'MATRIX // ROOT',
        on ? 'WE ARE IN. Активовано зелений CRT-термінал.' : 'Matrix-режим вимкнено.'
      );
    } else if (raw === 'bacon' || raw === 'sizzle') {
      lastSecretCmd = raw;
      document.body.classList.remove('ee-matrix');
      const on = document.body.classList.toggle('ee-sizzle');
      animateMascot('is-disco');
      showMascotToast(
        'EXTRA CRISPY',
        on ? 'SIZZLE OVERDRIVE активовано!' : 'Sizzle-режим вимкнено.'
      );
    } else if (raw === 'who' || raw === 'whoami') {
      lastSecretCmd = raw;
      animateMascot('is-poked');
      showMascotToast(
        'BYTE // ID',
        'Я Byte — кібер-бекон у худі. Пильную твої вихідні з’єднання на 127.0.0.1.'
      );
    } else if (raw === 'reset' || raw === 'clear') {
      lastSecretCmd = raw;
      document.body.classList.remove('ee-matrix', 'ee-sizzle');
      showMascotToast('SYSTEM RESET', 'Стандартну палітру відновлено.');
    }
  }

  renderFilteredTable();
}

const KONAMI_SEQ = ['ArrowUp', 'ArrowUp', 'ArrowDown', 'ArrowDown', 'ArrowLeft', 'ArrowRight', 'ArrowLeft', 'ArrowRight', 'b', 'a'];
let konamiPos = 0;

document.addEventListener('keydown', (e) => {
  const key = e.key.length === 1 ? e.key.toLowerCase() : e.key;
  if (key === KONAMI_SEQ[konamiPos]) {
    konamiPos += 1;
    if (konamiPos === KONAMI_SEQ.length) {
      konamiPos = 0;
      document.body.classList.toggle('ee-matrix');
      animateMascot('is-disco');
      showMascotToast('KONAMI // UNLOCKED', '30 життів для твоїх сокетів! +100 до кібер-захисту.', 5500);
    }
  } else {
    konamiPos = key === KONAMI_SEQ[0] ? 1 : 0;
  }
});

async function sendTrustAction(endpoint, processName) {
  await fetch(endpoint, {
    method: 'POST',
    headers: {
      'Content-Type': 'application/json',
      'X-Beacon-Token': SESSION_TOKEN
    },
    body: JSON.stringify({ process: processName })
  });
  if (document.getElementById('tab-whitelist')?.classList.contains('active')) {
    loadWhitelist();
  }
}

async function loadHistory(suspiciousOnly = false, btn = null) {
  if (btn) {
    btn.parentElement.querySelectorAll('.bn-filter-btn').forEach((b) => b.classList.remove('active'));
    btn.classList.add('active');
  }
  const res = await fetch(`/api/history?suspicious=${suspiciousOnly}&limit=100`, {
    headers: { 'X-Beacon-Token': SESSION_TOKEN }
  });
  if (!res.ok) return;
  const data = await res.json();
  const tbody = document.getElementById('history-tbody');
  if (!tbody) return;

  if (!data.records || data.records.length === 0) {
    tbody.innerHTML = '<tr class="bn-empty-tr"><td colspan="5" class="bn-empty-td">NO RECORDS IN ~/.beacon/history.db</td></tr>';
    return;
  }

  tbody.innerHTML = data.records.map((r) => {
    const level = (r.roast_level || 'RAW').toUpperCase();
    return `
      <tr data-roast="${level}">
        <td class="bn-idx-cell"><strong>${escapeHtml(r.process || r.process_name || 'Unknown')}</strong></td>
        <td data-label="REMOTE TARGET" class="bn-cell-target">${formatRemoteTarget(r.hostname || r.remote_host, r.provider, r.remote_ip, r.remote_port)}</td>
        <td><span class="bn-roast-badge val-${level.toLowerCase()}">${level}</span></td>
        <td data-label="OBSERVATIONS">${r.hit_count || r.observation_count || 1}</td>
        <td data-label="LAST SEEN" style="color:var(--text-secondary);">${escapeHtml(r.last_seen || '—')}</td>
      </tr>
    `;
  }).join('');
}

async function loadWhitelist() {
  const res = await fetch('/api/whitelist', {
    headers: { 'X-Beacon-Token': SESSION_TOKEN }
  });
  if (!res.ok) return;
  const data = await res.json();
  const tbody = document.getElementById('whitelist-tbody');
  if (!tbody) return;

  if (!data.trusted || data.trusted.length === 0) {
    tbody.innerHTML = '<tr class="bn-empty-tr"><td colspan="2" class="bn-empty-td">WHITELIST IS EMPTY</td></tr>';
    return;
  }

  tbody.innerHTML = data.trusted.map((proc) => `
    <tr data-roast="SIZZLING">
      <td class="bn-idx-cell"><strong>${escapeHtml(proc)}</strong></td>
      <td style="text-align:right;">
        <button class="bn-action-btn untrust" onclick="sendTrustAction('/api/untrust', '${escapeHtml(proc)}')">REMOVE</button>
      </td>
    </tr>
  `).join('');
}

async function addWhitelistFromInput() {
  const input = document.getElementById('new-trust-input');
  const val = (input?.value || '').trim();
  if (!val) return;
  await sendTrustAction('/api/trust', val);
  input.value = '';
  loadWhitelist();
}

function connectTelemetryStream() {
  const proto = window.location.protocol === 'https:' ? 'wss:' : 'ws:';
  const wsUrl = `${proto}//${window.location.host}/ws?token=${encodeURIComponent(SESSION_TOKEN)}`;
  const ws = new WebSocket(wsUrl);

  ws.onopen = () => {
    if (!isPaused) setStreamState('live', 'STREAM LIVE');
  };

  ws.onmessage = (event) => {
    try {
      renderSnapshot(JSON.parse(event.data));
    } catch {
      // ignore malformed frame
    }
  };

  ws.onclose = () => {
    setStreamState('offline', 'DISCONNECTED');
    setTimeout(connectTelemetryStream, 2000);
  };
}

function syncResponsiveUI() {
  drawTelemetryTrace(traceAnim.current);
  updateNavLine(document.querySelector('.bn-tab.active'));
}

window.addEventListener('resize', syncResponsiveUI);

document.addEventListener('DOMContentLoaded', () => {
  syncResponsiveUI();
  connectTelemetryStream();

  const trustInput = document.getElementById('new-trust-input');
  if (trustInput) {
    trustInput.addEventListener('keydown', (e) => {
      if (e.key === 'Enter') addWhitelistFromInput();
    });
  }

  if (typeof ResizeObserver !== 'undefined') {
    const ro = new ResizeObserver(() => syncResponsiveUI());
    const canvasBox = document.getElementById('trafficChart')?.parentElement;
    const nav = document.getElementById('bn-nav');
    if (canvasBox) ro.observe(canvasBox);
    if (nav) ro.observe(nav);
  }

  if (document.fonts && document.fonts.ready) {
    document.fonts.ready.then(() => syncResponsiveUI());
  }

  console.log(
    '%c BEACON // BYTE THE HACKER BACON ',
    'background:#141922;color:#3fb950;font-family:monospace;font-weight:bold;padding:4px 8px;border:1px solid #3fb950;',
    '\nTip: Type "?" in the >_ filter bar, click Byte 5x, or click BEACON 3x!'
  );
});
