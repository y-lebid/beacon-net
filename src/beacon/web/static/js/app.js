const SESSION_TOKEN = document.querySelector('meta[name="beacon-token"]')?.content || '';
let leavingPage = false;
let isPaused = false;
let activeFilter = 'ALL';
let latestConnections = [];
let latestScannerError = '';
let latestCounts = { UNKNOWN: 0, 'PORT-DRIFT': 0, LOCKED: 0, STANDBY: 0 };
let lastFocusedConnectionRow = null;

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
  leavingPage = true;
  window.location.assign('/status?mode=paused');
}

function setSignalFilter(filterName, btn) {
  activeFilter = filterName;
  document.querySelectorAll('#filter-group .bn-filter-btn').forEach((b) => b.classList.remove('active'));
  if (btn) btn.classList.add('active');
  renderFilteredTable();
}

function clearLiveFilters() {
  const input = document.getElementById('search-input');
  if (input) input.value = '';
  lastSecretCmd = '';
  setSignalFilter('ALL', document.querySelector('#filter-group .bn-filter-btn'));
  input?.focus();
}

function escapeHtml(str) {
  return String(str)
    .replaceAll('&', '&amp;')
    .replaceAll('<', '&lt;')
    .replaceAll('>', '&gt;')
    .replaceAll('"', '&quot;')
    .replaceAll("'", '&#39;');
}

function showClientStatus(code, title, message, detail = '') {
  let overlay = document.getElementById('bn-client-status');
  if (!overlay) {
    overlay = document.createElement('div');
    overlay.id = 'bn-client-status';
    overlay.className = 'bn-client-status';
    document.body.appendChild(overlay);
  }
  overlay.innerHTML = `
    <main class="bn-status-stage is-error" aria-live="polite">
      <div class="bn-status-backdrop" aria-hidden="true">
        <div class="bn-status-error-backdrop"><span></span><i></i><b></b></div>
        <div class="bn-status-background-code">${escapeHtml(code)}</div>
      </div>
      <section class="bn-status-content">
        <p class="bn-status-brand-name">BEACON</p>
        <p class="bn-status-label">HTTP ${escapeHtml(code)} // SYSTEM ALERT</p>
        <h1>${escapeHtml(title)}</h1>
        <p class="bn-status-message">${escapeHtml(message)}</p>
        ${detail ? `<div class="bn-status-diagnostics"><p><span>CAUSE</span><strong>${escapeHtml(detail)}</strong></p></div>` : ''}
        <button class="bn-status-action" type="button" onclick="window.location.reload()">TRY AGAIN</button>
        <p class="bn-status-footnote">Make sure Beacon is running, then try again.</p>
      </section>
    </main>`;
}

function clearClientStatus() {
  document.getElementById('bn-client-status')?.remove();
}

async function apiFetch(url, options) {
  let response;
  try {
    response = await fetch(url, options);
  } catch {
    showClientStatus(503, 'Beacon is unreachable', 'The local web server is not responding.');
    return null;
  }

  if (!response.ok) {
    let payload = {};
    try {
      payload = await response.json();
    } catch {
      payload = {};
    }
    const detail = typeof payload.detail === 'string'
      ? payload.detail
      : response.status === 422
        ? 'Check the format of the submitted data.'
        : '';
    const query = new URLSearchParams({ code: String(response.status) });
    if (detail) query.set('detail', detail);
    if (payload.reference) query.set('reference', payload.reference);
    leavingPage = true;
    window.location.assign(`/status?${query.toString()}`);
    return null;
  }
  return response;
}

function formatRemoteTarget(hostname, provider, remoteIp, port) {
  const host = hostname || remoteIp || '';
  const providerTag = provider
    ? `<span class="bn-provider-tag">(${escapeHtml(provider)})</span>`
    : '';
  const title = remoteIp && host !== remoteIp ? ` title="IP: ${escapeHtml(remoteIp)}"` : '';
  return `<span${title}>${escapeHtml(host)}${providerTag}:${escapeHtml(port || '')}</span>`;
}

function connectionKey(row) {
  return `${row.pid}:${row.process}:${row.remote_ip}:${row.remote_port}`;
}

function renderConnectionDetails(row) {
  if (!row) return;
  const hostname = row.hostname && row.hostname !== row.remote_ip ? row.hostname : '';
  const provider = row.provider ? ` (${row.provider})` : '';
  const remote = hostname
    ? `${hostname}${provider} · ${row.remote_ip}:${row.remote_port}`
    : `${row.remote_ip}:${row.remote_port}`;
  const localPorts = Array.isArray(row.local_ports) ? row.local_ports.join(', ') : '';
  const fields = [
    ['PROCESS ID', row.pid || '—'],
    ['EXECUTABLE PATH', row.exe_path || 'Unavailable (restricted process or process exited)'],
    ['LOCAL PORT(S)', localPorts || 'Unavailable'],
    ['REMOTE PORT', row.remote_port || '—'],
    ['CONNECTION STATE', row.status || '—'],
    ['OPEN SOCKETS', row.sockets || 1],
    ['FIRST SEEN (UTC)', row.first_seen ? `${row.first_seen} UTC` : 'Not recorded']
  ];

  document.getElementById('detail-process').textContent = row.process || 'Unknown process';
  document.getElementById('detail-target').textContent = remote;
  const signal = document.getElementById('detail-roast');
  const signalLevel = row.signal || 'STANDBY';
  signal.textContent = signalLevel;
  signal.className = `bn-detail-roast val-${String(signalLevel).toLowerCase().replace('_', '-')}`;
  document.getElementById('connection-detail-fields').innerHTML = fields.map(([label, value]) => `
    <div><dt>${escapeHtml(label)}</dt><dd>${escapeHtml(value)}</dd></div>
  `).join('');
  document.getElementById('detail-copy-status').textContent = '';
  document.getElementById('detail-copy-status').classList.remove('is-error');
  const whois = document.getElementById('detail-whois');
  whois.href = `https://rdap.org/ip/${encodeURIComponent(row.remote_ip)}`;
  document.getElementById('detail-copy-ip').dataset.ip = row.remote_ip || '';
}

function openConnectionDetails(key, trigger) {
  const row = latestConnections.find((connection) => connectionKey(connection) === key);
  if (!row) return;
  lastFocusedConnectionRow = trigger;
  renderConnectionDetails(row);
  document.getElementById('connection-detail-overlay').hidden = false;
  document.body.classList.add('bn-detail-open');
  document.getElementById('connection-detail-close').focus();
}

function closeConnectionDetails() {
  const overlay = document.getElementById('connection-detail-overlay');
  if (!overlay || overlay.hidden) return;
  overlay.hidden = true;
  document.body.classList.remove('bn-detail-open');
  if (lastFocusedConnectionRow?.isConnected) lastFocusedConnectionRow.focus();
  lastFocusedConnectionRow = null;
}

async function copyConnectionIp() {
  const ip = document.getElementById('detail-copy-ip')?.dataset.ip;
  const status = document.getElementById('detail-copy-status');
  if (!ip || !status) return;
  try {
    await navigator.clipboard.writeText(ip);
    status.textContent = 'IP ADDRESS COPIED';
  } catch {
    status.textContent = 'Clipboard access is unavailable';
    status.classList.add('is-error');
  }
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
  const enginePill = document.getElementById('engine-pill');
  if (enginePill && data.engine) {
    const engineLabel = String(data.engine).toUpperCase();
    const scanMs = typeof data.scan_ms === 'number' && data.scan_ms > 0
      ? ` // ${data.scan_ms.toFixed(1)}ms`
      : '';
    enginePill.textContent = `ENGINE: ${engineLabel}${scanMs}`;
    latestConnections = data.connections || [];
    latestScannerError = typeof data.scanner_error === 'string' ? data.scanner_error : '';
    const counts = data.counts || { UNKNOWN: 0, 'PORT-DRIFT': 0, LOCKED: 0, STANDBY: 0 };
    const total = data.total_sockets || 0;
    const safeTotal = Math.max(total, 1);

    if (latestScannerError) setStreamState('offline', 'MONITOR ERROR');
    else if (!isPaused) setStreamState('live', 'STREAM LIVE');

    const riskBar = document.getElementById('risk-bar');
    const headerMascot = document.getElementById('header-mascot-btn');
    [riskBar, headerMascot].forEach((el) => {
      if (!el) return;
      el.classList.remove('state-crispy', 'state-burnt');
      if (counts.UNKNOWN > 0) el.classList.add('state-burnt');
      else if (counts['PORT-DRIFT'] > 0) el.classList.add('state-crispy');
    });
    latestCounts = counts;

    animateNumber('hero-burnt-val', counts.UNKNOWN);
    animateNumber('kpi-total', total);
    animateNumber('kpi-sizzling', counts.LOCKED);
    animateNumber('kpi-crispy', counts['PORT-DRIFT']);
    animateNumber('leg-burnt', counts.UNKNOWN);
    animateNumber('leg-crispy', counts['PORT-DRIFT']);
    animateNumber('leg-sizzling', counts.LOCKED);
    animateNumber('leg-raw', counts.STANDBY);

    document.getElementById('tab-live-count').textContent = String(total);
    document.getElementById('kpi-new-targets').textContent = String(data.new_targets || 0);
    document.getElementById('kpi-grouped').textContent = String(latestConnections.length);
    document.getElementById('donut-total').textContent = `${total} SOCKETS`;

    const burntDelta = document.getElementById('burnt-delta');
    if (burntDelta) {
      burntDelta.textContent = counts.UNKNOWN > 0
        ? `${counts.UNKNOWN} UNTRUSTED ACTIVE`
        : 'ALL CLEAR';
      burntDelta.style.color = counts.UNKNOWN > 0 ? 'var(--risk-burnt)' : 'var(--risk-sizzling)';
    }

    document.getElementById('pct-sizzling').textContent =
      `${total ? Math.round((counts.LOCKED / safeTotal) * 100) : 0}% SHARE`;
    document.getElementById('pct-crispy').textContent =
      `${total ? Math.round((counts['PORT-DRIFT'] / safeTotal) * 100) : 0}% SHARE`;

    const ratios = {
      'bar-burnt': total ? counts.UNKNOWN / safeTotal : 0,
      'bar-crispy': total ? counts['PORT-DRIFT'] / safeTotal : 0,
      'bar-sizzling': total ? counts.LOCKED / safeTotal : 0,
      'bar-raw': total ? counts.STANDBY / safeTotal : 0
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
    const signalLevel = row.signal || 'STANDBY';
    const signalClass = signalLevel.toLowerCase().replace('_', '-');
    const canTrust = row.pid > 0 && !row.process.startsWith('Restricted');
    const newTag = row.is_new ? '<span class="bn-new-tag">NEW</span>' : '';

    let actionHtml = '<span style="color: var(--text-muted);">SYSTEM</span>';
    if (canTrust) {
      actionHtml = row.trusted
        ? `<button class="bn-action-btn untrust" data-trust-endpoint="/api/untrust" data-process="${escapeHtml(row.process)}">UNTRUST</button>`
        : `<button class="bn-action-btn trust" data-trust-endpoint="/api/trust" data-process="${escapeHtml(row.process)}">+ TRUST</button>`;
    }

    return `
    <td class="bn-idx-cell">${String(idx + 1).padStart(2, '0')}</td>
    <td><span class="bn-proc-title">${escapeHtml(row.process)} ${newTag}</span></td>
    <td data-label="PID" style="color: var(--text-secondary);">${row.pid}</td>
    <td data-label="REMOTE TARGET" class="bn-cell-target">${formatRemoteTarget(row.hostname, row.provider, row.remote_ip, row.remote_port)}</td>
    <td data-label="SOCKETS">×${row.sockets}</td>
    <td data-label="STATE" style="color: var(--text-secondary);">${escapeHtml(row.status)}</td>
    <td><span class="bn-roast-badge val-${signalClass}">${signalLevel}</span></td>
    <td style="text-align: right;">${actionHtml}</td>
  `;
  }

  function loadEmptyStateMascot() {
    const mascot = document.getElementById('beacon-mascot');
    if (mascot && !mascot.hasAttribute('src') && mascot.dataset.src) {
      mascot.src = mascot.dataset.src;
    }
  }

  function renderFilteredTable() {
    const tbody = document.getElementById('sockets-tbody');
    const emptyWrap = document.getElementById('empty-state-wrap');
    const query = (document.getElementById('search-input')?.value || '').trim().toLowerCase();

    const filtered = latestConnections.filter((row) => {
      if (activeFilter === 'NEW' && !row.is_new) return false;
      if (['UNKNOWN', 'PORT-DRIFT', 'LOCKED', 'STANDBY'].includes(activeFilter) && (row.signal || 'STANDBY') !== activeFilter) {
        return false;
      }
      if (!query) return true;
      const process = String(row.process || '').toLowerCase();
      const remoteIp = String(row.remote_ip || '').toLowerCase();
      const hostname = String(row.hostname || '').toLowerCase();
      const provider = String(row.provider || '').toLowerCase();
      const remotePort = String(row.remote_port ?? '').toLowerCase();
      const remoteTarget = `${hostname || remoteIp}:${remotePort} ${remoteIp}:${remotePort}`;
      const compactQuery = query.replace(/[\s:]+/g, '');
      const compactTarget = remoteTarget.replace(/[\s:]+/g, '');
      return (
        process.includes(query) ||
        remoteTarget.includes(query) ||
        compactTarget.includes(compactQuery) ||
        remoteIp.includes(query) ||
        hostname.includes(query) ||
        provider.includes(query) ||
        remotePort.includes(query) ||
        String(row.pid ?? '').includes(query)
      );
    });

    if (filtered.length === 0) {
      tbody.innerHTML = '';
      if (emptyWrap) {
        const badge = document.getElementById('mascot-badge');
        const title = document.getElementById('mascot-title');
        const description = document.getElementById('mascot-desc');
        const scannerFailed = Boolean(latestScannerError);
        const noConnections = latestConnections.length === 0 && !scannerFailed;
        const noMatches = !noConnections && !scannerFailed;

        if (badge) {
          badge.textContent = scannerFailed ? 'SCAN ERROR' : noConnections ? 'RADAR CLEAR' : 'NO MATCHES';
        }
        if (title) {
          title.textContent = scannerFailed
            ? 'Network monitor unavailable'
            : noConnections
              ? 'No public outbound connections detected'
              : 'No connections match these filters';
        }
        if (description) {
          description.textContent = scannerFailed
            ? latestScannerError
            : noConnections
              ? 'When a process opens an outbound network socket, it will appear in the table above.'
              : 'Try another search term or select a different roast filter.';
        }

        const mascot = document.getElementById('beacon-mascot');
        if (mascot) mascot.hidden = !noConnections && !scannerFailed;
        if (noConnections || scannerFailed) loadEmptyStateMascot();
        emptyWrap.classList.toggle('is-filter-empty', noMatches);
        const clearButton = document.getElementById('clear-live-filters');
        if (clearButton) clearButton.hidden = !noMatches;
        emptyWrap.hidden = false;
      }
      return;
    }
    if (emptyWrap) emptyWrap.hidden = true;

    const existing = new Map();
    tbody.querySelectorAll('tr[data-key]').forEach((tr) => existing.set(tr.dataset.key, tr));
    const nextKeys = new Set();

    filtered.forEach((row, idx) => {
      const key = connectionKey(row);
      nextKeys.add(key);
      const fp = `${idx}|${row.sockets}|${row.status}|${row.signal}|${row.trusted}|${row.is_new}|${row.hostname}|${row.provider}|${row.exe_path}|${(row.local_ports || []).join(',')}|${row.first_seen}`;
      let tr = existing.get(key);

      if (!tr) {
        tr = document.createElement('tr');
        tr.dataset.key = key;
        tr.dataset.roast = row.signal || 'STANDBY';
        tr.dataset.detailKey = key;
        tr.tabIndex = 0;
        tr.title = 'Open connection details';
        tr.setAttribute('aria-label', `View connection details for ${row.process} at ${row.remote_ip}:${row.remote_port}`);
        tr.dataset.fp = fp;
        tr.innerHTML = buildTableRowHtml(row, idx);
      } else if (tr.dataset.fp !== fp) {
        tr.dataset.roast = row.signal || 'STANDBY';
        tr.dataset.detailKey = key;
        tr.title = 'Open connection details';
        tr.setAttribute('aria-label', `View connection details for ${row.process} at ${row.remote_ip}:${row.remote_port}`);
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
      title: 'No public outbound connections detected',
      desc: 'When a process opens an outbound network socket, it will appear in the table above.'
    },
    {
      badge: '127.0.0.1 BOUND',
      title: 'Telemetry runs locally',
      desc: 'Connections are scanned with psutil and stay on your machine. The session is protected by a token.'
    }
  ];

  const BYTE_QUOTES = [
    'Sockets monitored. No suspicious packet gets by.',
    'Tip: enter "?", "matrix", or "bacon" in the filter prompt >_',
    '127.0.0.1 is home. Everything is scanned locally, with no cloud.',
    'Tip: click the BEACON logo 3 times or click me 5 times.',
    'LOCKED is standard, PORT-DRIFT is a custom port, UNKNOWN needs a closer look!'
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
          ? 'BACON WHISPERER! EXTRA PORT-DRIFT mode enabled.'
          : 'Standard graphite theme restored.',
        5000
      );
      return;
    }

    animateMascot('is-poked');
    if (latestCounts.UNKNOWN > 0 && pokeCount % 2 === 1) {
      showMascotToast(
        'BYTE // ALERT',
        `Careful: ${latestCounts.UNKNOWN} untrusted UNKNOWN sockets detected. Check the table.`,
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
      if (ver) {
        const verSuffix = ver.textContent.split('//')[1]?.trim() || 'v2.1';
        ver.textContent = isBacon
          ? `OUTBOUND SIZZLE // ${verSuffix}`
          : `OUTBOUND TELEMETRY // ${verSuffix}`;
      }
      animateMascot('is-disco');
      showMascotToast(
        isBacon ? '*TSSSSH!*' : 'BACK TO RADAR',
        isBacon ? 'BACON mode enabled. Time to sizzle those suspicious packets!' : 'The classic BEACON logo is back.'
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
          'Enter "matrix" (CRT mode), "bacon" (sizzle theme), "who" (mascot info), or "reset". Or try the Konami code!',
          6500
        );
      } else if (raw === 'matrix' || raw === 'hack') {
        lastSecretCmd = raw;
        document.body.classList.remove('ee-sizzle');
        const on = document.body.classList.toggle('ee-matrix');
        animateMascot('is-disco');
        showMascotToast(
          'MATRIX // ROOT',
          on ? 'WE ARE IN. Green CRT terminal enabled.' : 'Matrix mode disabled.'
        );
      } else if (raw === 'bacon' || raw === 'sizzle') {
        lastSecretCmd = raw;
        document.body.classList.remove('ee-matrix');
        const on = document.body.classList.toggle('ee-sizzle');
        animateMascot('is-disco');
        showMascotToast(
          'PORT-DRIFT',
          on ? 'SIZZLE OVERDRIVE enabled!' : 'Sizzle mode disabled.'
        );
      } else if (raw === 'who' || raw === 'whoami') {
        lastSecretCmd = raw;
        animateMascot('is-poked');
        showMascotToast(
          'BYTE // ID',
          'I’m Byte, the hacker bacon in a hoodie. I watch your outbound connections on 127.0.0.1.'
        );
      } else if (raw === 'reset' || raw === 'clear') {
        lastSecretCmd = raw;
        document.body.classList.remove('ee-matrix', 'ee-sizzle');
        showMascotToast('SYSTEM RESET', 'Default color palette restored.');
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
        showMascotToast('KONAMI // UNLOCKED', '30 lives for your sockets! +100 cyber defense.', 5500);
      }
    } else {
      konamiPos = key === KONAMI_SEQ[0] ? 1 : 0;
    }
  });

  async function sendTrustAction(endpoint, processName) {
    const response = await apiFetch(endpoint, {
      method: 'POST',
      headers: {
        'Content-Type': 'application/json',
        'X-Beacon-Token': SESSION_TOKEN
      },
      body: JSON.stringify({ process: processName })
    });
    if (!response || !response.ok) return false;
    if (document.getElementById('tab-whitelist')?.classList.contains('active')) {
      loadWhitelist();
    }
    return true;
  }

  async function loadHistory(suspiciousOnly = false, btn = null) {
    if (btn) {
      btn.parentElement.querySelectorAll('.bn-filter-btn').forEach((b) => b.classList.remove('active'));
      btn.classList.add('active');
    }
    const res = await apiFetch(`/api/history?suspicious=${suspiciousOnly}&limit=100`, {
      headers: { 'X-Beacon-Token': SESSION_TOKEN }
    });
    if (!res || !res.ok) return;
    const data = await res.json();
    const tbody = document.getElementById('history-tbody');
    if (!tbody) return;

    if (!data.records || data.records.length === 0) {
      tbody.innerHTML = '<tr class="bn-empty-tr"><td colspan="5" class="bn-empty-td">NO RECORDS IN ~/.beacon/history.db</td></tr>';
      return;
    }

    tbody.innerHTML = data.records.map((r) => {
      const requestedLevel = String(r.signal_level || 'STANDBY').toUpperCase();
      const level = ['UNKNOWN', 'PORT-DRIFT', 'LOCKED', 'STANDBY'].includes(requestedLevel)
        ? requestedLevel
        : 'STANDBY';
      const observations = Number.isFinite(Number(r.hit_count || r.observation_count))
        ? Math.max(0, Number(r.hit_count || r.observation_count))
        : 1;
      return `
      <tr data-roast="${level}">
        <td class="bn-idx-cell"><strong>${escapeHtml(r.process || r.process_name || 'Unknown')}</strong></td>
        <td data-label="REMOTE TARGET" class="bn-cell-target">${formatRemoteTarget(r.hostname || r.remote_host, r.provider, r.remote_ip, r.remote_port)}</td>
        <td><span class="bn-roast-badge val-${level.toLowerCase()}">${level}</span></td>
        <td data-label="OBSERVATIONS">${observations}</td>
        <td data-label="LAST SEEN" style="color:var(--text-secondary);">${escapeHtml(r.last_seen || '—')}</td>
      </tr>
    `;
    }).join('');
  }

  async function loadWhitelist() {
    const res = await apiFetch('/api/whitelist', {
      headers: { 'X-Beacon-Token': SESSION_TOKEN }
    });
    if (!res || !res.ok) return;
    const data = await res.json();
    const tbody = document.getElementById('whitelist-tbody');
    if (!tbody) return;

    if (!data.trusted || data.trusted.length === 0) {
      tbody.innerHTML = '<tr class="bn-empty-tr"><td colspan="2" class="bn-empty-td">WHITELIST IS EMPTY</td></tr>';
      return;
    }

    tbody.innerHTML = data.trusted.map((proc) => `
    <tr data-roast="LOCKED">
      <td class="bn-idx-cell"><strong>${escapeHtml(proc)}</strong></td>
      <td style="text-align:right;">
        <button class="bn-action-btn untrust" data-trust-endpoint="/api/untrust" data-process="${escapeHtml(proc)}">REMOVE</button>
      </td>
    </tr>
  `).join('');
  }

  async function addWhitelistFromInput() {
    const input = document.getElementById('new-trust-input');
    const val = (input?.value || '').trim();
    if (!val) return;
    if (await sendTrustAction('/api/trust', val)) {
      input.value = '';
      loadWhitelist();
    }
  }

  function connectTelemetryStream() {
    const proto = window.location.protocol === 'https:' ? 'wss:' : 'ws:';
    const wsUrl = `${proto}//${window.location.host}/ws?token=${encodeURIComponent(SESSION_TOKEN)}`;
    const ws = new WebSocket(wsUrl);

    ws.onopen = () => {
      clearClientStatus();
      if (!isPaused) setStreamState('live', 'STREAM LIVE');
    };

    ws.onmessage = (event) => {
      try {
        renderSnapshot(JSON.parse(event.data));
      } catch {
        // ignore malformed frame
      }
    };

    ws.onclose = (event) => {
      if (leavingPage || document.visibilityState === 'hidden') return;
      if (event.code === 4401) {
        leavingPage = true;
        const query = new URLSearchParams({
          code: '401',
          detail: 'The dashboard session is no longer valid. Reload Beacon to start a fresh session.'
        });
        window.location.assign(`/status?${query.toString()}`);
        return;
      }
      setStreamState('offline', 'DISCONNECTED');
      const closeDetail = `WebSocket closed with code ${event.code}${event.reason ? `: ${event.reason}` : '.'}`;
      showClientStatus(503, 'Telemetry stream interrupted', 'Beacon is not sending updates. The dashboard will try to reconnect.', closeDetail);
      setTimeout(connectTelemetryStream, 2000);
    };
  }

  window.addEventListener('pagehide', () => {
    leavingPage = true;
  });

  function syncResponsiveUI() {
    drawTelemetryTrace(traceAnim.current);
    updateNavLine(document.querySelector('.bn-tab.active'));
  }

  window.addEventListener('resize', syncResponsiveUI);

  document.addEventListener('DOMContentLoaded', () => {
    syncResponsiveUI();
    connectTelemetryStream();

    const socketsTable = document.getElementById('sockets-tbody');
    socketsTable?.addEventListener('click', (event) => {
      const trustButton = event.target.closest('button[data-trust-endpoint][data-process]');
      if (trustButton) {
        sendTrustAction(trustButton.dataset.trustEndpoint, trustButton.dataset.process);
        return;
      }
      if (event.target.closest('button, a')) return;
      const row = event.target.closest('tr[data-detail-key]');
      if (row) openConnectionDetails(row.dataset.detailKey, row);
    });
    socketsTable?.addEventListener('keydown', (event) => {
      if (!['Enter', ' '].includes(event.key) || event.target.closest('button, a')) return;
      const row = event.target.closest('tr[data-detail-key]');
      if (!row) return;
      event.preventDefault();
      openConnectionDetails(row.dataset.detailKey, row);
    });
    document.getElementById('whitelist-tbody')?.addEventListener('click', (event) => {
      const trustButton = event.target.closest('button[data-trust-endpoint][data-process]');
      if (trustButton) {
        sendTrustAction(trustButton.dataset.trustEndpoint, trustButton.dataset.process);
      }
    });
    document.getElementById('connection-detail-close')?.addEventListener('click', closeConnectionDetails);
    document.getElementById('connection-detail-scrim')?.addEventListener('click', closeConnectionDetails);
    document.getElementById('detail-copy-ip')?.addEventListener('click', copyConnectionIp);
    document.addEventListener('keydown', (event) => {
      const overlay = document.getElementById('connection-detail-overlay');
      if (!overlay || overlay.hidden) return;
      if (event.key === 'Escape') {
        closeConnectionDetails();
        return;
      }
      if (event.key !== 'Tab') return;
      const focusable = [...overlay.querySelectorAll('button:not([disabled]), a[href]')];
      const first = focusable[0];
      const last = focusable[focusable.length - 1];
      if (!first || !last) return;
      if (event.shiftKey && document.activeElement === first) {
        event.preventDefault();
        last.focus();
      } else if (!event.shiftKey && document.activeElement === last) {
        event.preventDefault();
        first.focus();
      }
    });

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

