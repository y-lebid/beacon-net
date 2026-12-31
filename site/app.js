(() => {
  const REPO = "y-lebid/beacon-net";
  const FALLBACK_DESKTOP = "1.0.4";
  const FALLBACK_CLI = "2.4.1";

  const I18N = {
    en: {
      nav_preview: "Preview",
      nav_features: "Features",
      nav_download: "Download",
      winter_btn: "Winter",
      hero_pill: "100% Pure Rust · Free & Open Source (MIT)",
      hero_title: "See what your applications connect to.",
      hero_subtitle:
        "Local outbound network visibility for Windows, Linux, and macOS. Native Rust TCP scanning, reverse DNS, 16-provider detection, and SQLite history — with zero cloud, zero accounts, and zero subscriptions.",
      download_desktop: "Download Beacon Desktop",
      download_for: (os) => `Download for ${os}`,
      copy: "Copy",
      copied: "Copied!",
      hero_meta: "Windows · Linux · macOS (x64 & ARM64)",
      all_downloads: "All packages & installers",
      release_notes: "Release notes",
      tab_desktop: "Desktop App · 100% Rust",
      tab_terminal: "Terminal TUI · Rust / Python",
      stat_rust: "Tauri 2 + Leptos WASM · zero Node.js",
      stat_speed: "Native TCP table scan latency",
      stat_langs: "Languages incl. CJK & Arabic RTL",
      stat_privacy: "Telemetry sent · strictly local",
      feat_eyebrow: "ARCHITECTURE & CRAFT",
      feat_title: "Built for speed, clarity, and privacy.",
      feat_sub:
        "No heavy Electron runtime. No cloud dashboard. Just native OS socket inspection in a calm, studio-grade interface.",
      f1_title: "100% Pure Rust Desktop",
      f1_body:
        "Rewritten from the ground up with Tauri 2 and Leptos compiled to WebAssembly (~735 KB). Direct native OS calls via Netlink SOCK_DIAG (Linux), IP Helper API (Windows), and libproc (macOS).",
      f2_title: "100% Local & Free",
      f2_body:
        "All connection data, SQLite history, and your Trust Ledger live exclusively in ~/.beacon. Open-source MIT — no telemetry, no accounts, no paywalls.",
      f3_title: "Reverse DNS & 16 Providers",
      f3_body:
        "Non-blocking PTR lookups resolve raw IPs into real hostnames and automatically tag Google, Cloudflare, GitHub, AWS, Steam, Discord, Apple, Meta, Telegram, and more.",
      f4_title: "14 Languages + Arabic RTL",
      f4_body:
        "English, Ukrainian, Polish, German, Spanish, French, Italian, Portuguese, Turkish, Simplified Chinese, Japanese, Korean, Arabic (full RTL), and Hindi.",
      f5_title: "Desktop + CLI Parity",
      f5_body:
        "Both apps share live whitelist.json and SQLite history. Use the TUI over SSH, export with --once --json, or press E to toggle Rust ↔ Python engines live.",
      f6_title: "Native OS Craft & Arctic Winter Mode",
      f6_body:
        "GNOME/Adwaita circular controls on Linux, native Overlay titlebar on macOS, NSIS + portable on Windows, built-in signed auto-updater, and an optional Winter Mode with physics-based snowfall (try the toggle in the top bar!).",
      dl_eyebrow: "DOWNLOAD",
      dl_title: "Get Beacon for your platform.",
      dl_sub:
        "Direct downloads from GitHub Releases. Built-in auto-updater keeps Beacon Desktop up to date automatically.",
      linux_note:
        ".deb (Debian/Ubuntu) and .rpm (Fedora/Nobara/RHEL) recommended for desktop shortcuts & auto-updates.",
      windows_note:
        "Signed NSIS installer with in-app auto-updates, plus standalone portable executable.",
      macos_note:
        "Native Overlay titlebar & system menu. Ad-hoc signed — allow via Privacy & Security on first launch.",
      cli_title: "Prefer the terminal?",
      cli_sub:
        "Install the standalone terminal radar with prebuilt native Rust wheels for Windows and Linux (x64 & ARM64).",
      footer_copy: "MIT License · 100% local network visibility · Built with Rust.",
      footer_releases: "Releases",
    },
    uk: {
      nav_preview: "Огляд",
      nav_features: "Можливості",
      nav_download: "Завантажити",
      winter_btn: "Зима",
      hero_pill: "100% Pure Rust · Безкоштовно та Open Source (MIT)",
      hero_title: "Дізнайтеся, до чого підключаються ваші програми.",
      hero_subtitle:
        "Локальний моніторинг вихідних мережевих з’єднань для Windows, Linux і macOS. Нативний Rust TCP-сканер, Reverse DNS, 16 провайдерів і SQLite-історія — без хмари, акаунтів та підписок.",
      download_desktop: "Завантажити Beacon Desktop",
      download_for: (os) => `Завантажити для ${os}`,
      copy: "Копіювати",
      copied: "Скопійовано!",
      hero_meta: "Windows · Linux · macOS (x64 та ARM64)",
      all_downloads: "Усі пакети та інсталятори",
      release_notes: "Історія релізів",
      tab_desktop: "Desktop · 100% Rust",
      tab_terminal: "Термінал TUI · Rust / Python",
      stat_rust: "Tauri 2 + Leptos WASM · без Node.js",
      stat_speed: "Швидкість сканування TCP-таблиці",
      stat_langs: "Мов включно з CJK та арабською RTL",
      stat_privacy: "Телеметрії назовні · лише локально",
      feat_eyebrow: "АРХІТЕКТУРА ТА ЯКІСТЬ",
      feat_title: "Створено для швидкості, ясності й приватності.",
      feat_sub:
        "Жодного важкого Electron чи хмарних панелей. Лише нативна інспекція сокетів ОС у чистому студійному інтерфейсі.",
      f1_title: "100% чистий Rust Desktop",
      f1_body:
        "Повністю переписаний на Tauri 2 та Leptos у WebAssembly (~735 KB). Прямі нативні виклики ОС через Netlink SOCK_DIAG (Linux), IP Helper API (Windows) та libproc (macOS).",
      f2_title: "100% локально й безкоштовно",
      f2_body:
        "Усі дані з’єднань, база SQLite та список довіри зберігаються виключно в ~/.beacon. Відкритий код (MIT) — без телеметрії, реєстрацій і платних тарифів.",
      f3_title: "Reverse DNS і 16 провайдерів",
      f3_body:
        "Фонові PTR-запити перетворюють IP у реальні хостнейми та автоматично позначають Google, Cloudflare, GitHub, AWS, Steam, Discord, Apple, Meta, Telegram тощо.",
      f4_title: "14 мов інтерфейсу + RTL",
      f4_body:
        "Англійська, українська, польська, німецька, іспанська, французька, італійська, португальська, турецька, китайська, японська, корейська, арабська (RTL) та гінді.",
      f5_title: "Повний паритет Desktop + CLI",
      f5_body:
        "Спільний живий whitelist.json та історія SQLite. Запускайте TUI по SSH, експортуйте через --once --json або натискайте E для перемикання рушіїв Rust ↔ Python.",
      f6_title: "Нативний вигляд ОС і зимовий режим",
      f6_body:
        "Системні кнопки GNOME/Adwaita на Linux, Overlay-заголовок на macOS, NSIS + portable на Windows, вбудоване підписане автооновлення та зимовий режим із реалістичним снігом (спробуйте перемикач угорі!).",
      dl_eyebrow: "ЗАВАНТАЖЕННЯ",
      dl_title: "Оберіть Beacon для вашої системи.",
      dl_sub:
        "Прямі файли з GitHub Releases. Вбудоване автооновлення автоматично тримає Beacon Desktop в актуальному стані.",
      linux_note:
        ".deb (Debian/Ubuntu) та .rpm (Fedora/Nobara/RHEL) рекомендовані для ярликів та автооновлень.",
      windows_note:
        "Підписаний NSIS-інсталятор із вбудованим автооновленням + портативний .exe.",
      macos_note:
        "Нативний Overlay-заголовок і меню системи. Ad-hoc підпис — при першому запуску дозвольте в Privacy & Security.",
      cli_title: "Любите термінал?",
      cli_sub:
        "Встановіть окремий термінальний радар із готовими нативними Rust-wheels для Windows і Linux (x64 та ARM64).",
      footer_copy: "Ліцензія MIT · 100% локальний моніторинг · Написано на Rust.",
      footer_releases: "Релізи",
    },
  };

  function detectOS() {
    const ua = (navigator.userAgent || "").toLowerCase();
    const plat = (navigator.platform || "").toLowerCase();
    if (ua.includes("mac") || plat.includes("mac")) return "macos";
    if (ua.includes("win") || plat.includes("win")) return "windows";
    if (ua.includes("linux") || plat.includes("linux")) return "linux";
    return "linux";
  }

  let currentLang = (() => {
    const saved = localStorage.getItem("beacon.site.lang");
    if (saved === "en" || saved === "uk") return saved;
    return (navigator.language || "").toLowerCase().startsWith("uk") ? "uk" : "en";
  })();

  const visitorOS = detectOS();
  let desktopVersion = FALLBACK_DESKTOP;
  let cliVersion = FALLBACK_CLI;
  let releaseAssets = [];

  function releaseBase(ver) {
    return `https://github.com/${REPO}/releases/download/desktop-v${ver}`;
  }

  function findAssetUrl(pattern, fallbackName) {
    const match = releaseAssets.find((a) => pattern.test(a.name));
    return match ? match.browser_download_url : `${releaseBase(desktopVersion)}/${fallbackName}`;
  }

  function renderDownloadCards() {
    const v = desktopVersion;
    const osLabelMap = { linux: "Linux", windows: "Windows", macos: "macOS" };

    document.querySelectorAll(".platform-card").forEach((card) => {
      card.classList.toggle("is-current-os", card.dataset.platform === visitorOS);
    });

    const linuxItems = [
      { label: "Debian / Ubuntu (.deb)", arch: "x64", url: findAssetUrl(/linux-x64\.deb$/, `Beacon-${v}-linux-x64.deb`) },
      { label: "Fedora / Nobara / RHEL (.rpm)", arch: "x64", url: findAssetUrl(/linux-x64\.rpm$/, `Beacon-${v}-linux-x64.rpm`) },
      { label: "Portable (.AppImage)", arch: "x64", url: findAssetUrl(/linux-x64\.AppImage$/, `Beacon-${v}-linux-x64.AppImage`) },
      { label: "ARM64 (.deb / .rpm)", arch: "ARM64", url: findAssetUrl(/linux-arm64\.deb$/, `Beacon-${v}-linux-arm64.deb`) },
    ];

    const winItems = [
      { label: "Windows Installer (.exe)", arch: "x64", url: findAssetUrl(/windows-x64-setup\.exe$/, `Beacon-${v}-windows-x64-setup.exe`) },
      { label: "Windows Portable (.exe)", arch: "x64", url: findAssetUrl(/windows-x64-portable\.exe$/, `Beacon-${v}-windows-x64-portable.exe`) },
      { label: "Windows Installer (.exe)", arch: "ARM64", url: findAssetUrl(/windows-arm64-setup\.exe$/, `Beacon-${v}-windows-arm64-setup.exe`) },
    ];

    const macItems = [
      { label: "Apple Silicon (M1–M4)", arch: ".dmg", url: findAssetUrl(/macos-arm64\.dmg$/, `Beacon-${v}-macos-arm64.dmg`) },
      { label: "Intel Mac (x64)", arch: ".dmg", url: findAssetUrl(/macos-x64\.dmg$/, `Beacon-${v}-macos-x64.dmg`) },
    ];

    const fill = (id, items) => {
      const root = document.getElementById(id);
      if (!root) return;
      root.innerHTML = items
        .map(
          (item) =>
            `<a class="dl-link" href="${item.url}"><span>${item.label}</span><small>${item.arch}</small></a>`
        )
        .join("");
    };

    fill("dl-linux", linuxItems);
    fill("dl-windows", winItems);
    fill("dl-macos", macItems);

    const primaryBtn = document.getElementById("primary-download-btn");
    const primaryLabel = document.getElementById("primary-download-label");
    if (primaryBtn && primaryLabel) {
      const tr = I18N[currentLang];
      primaryLabel.textContent = tr.download_for(osLabelMap[visitorOS]);
      if (visitorOS === "windows") {
        primaryBtn.href = winItems[0].url;
      } else if (visitorOS === "macos") {
        primaryBtn.href = macItems[0].url;
      } else {
        primaryBtn.href = "#download";
      }
    }

    const navVer = document.getElementById("nav-version");
    if (navVer) navVer.textContent = `v${v}`;
    const cliBadge = document.getElementById("cli-version-badge");
    if (cliBadge) cliBadge.textContent = `BEACON CLI v${cliVersion} · PYPI`;
  }

  function applyLanguage(lang) {
    currentLang = lang;
    localStorage.setItem("beacon.site.lang", lang);
    document.documentElement.lang = lang;
    const tr = I18N[lang];
    document.querySelectorAll("[data-i18n]").forEach((el) => {
      const key = el.getAttribute("data-i18n");
      if (typeof tr[key] === "string") {
        el.textContent = tr[key];
      }
    });
    document.querySelectorAll(".lang-btn").forEach((btn) => {
      btn.classList.toggle("active", btn.dataset.lang === lang);
    });
    renderDownloadCards();
  }

  // Fetch latest Desktop & CLI releases from GitHub API (no auth required)
  async function loadLatestReleases() {
    try {
      const res = await fetch(`https://api.github.com/repos/${REPO}/releases?per_page=15`, {
        headers: { Accept: "application/vnd.github+json" },
      });
      if (!res.ok) return;
      const list = await res.json();
      const latestDesktop = list.find(
        (r) => !r.draft && !r.prerelease && /^desktop-v\d/.test(r.tag_name)
      );
      const latestCli = list.find(
        (r) => !r.draft && !r.prerelease && /^v\d/.test(r.tag_name)
      );
      if (latestDesktop) {
        desktopVersion = latestDesktop.tag_name.replace(/^desktop-v/, "");
        releaseAssets = latestDesktop.assets || [];
      }
      if (latestCli) {
        cliVersion = latestCli.tag_name.replace(/^v/, "");
      }
      renderDownloadCards();
    } catch {
      // Fallback versions remain active
    }
  }

  // Preview tabs
  document.querySelectorAll(".seg-tab").forEach((tab) => {
    tab.addEventListener("click", () => {
      const target = tab.dataset.tab;
      document.querySelectorAll(".seg-tab").forEach((t) => {
        const active = t.dataset.tab === target;
        t.classList.toggle("active", active);
        t.setAttribute("aria-selected", active ? "true" : "false");
      });
      document.querySelectorAll(".showcase-panel").forEach((p) => {
        p.classList.toggle("active", p.dataset.panel === target);
      });
    });
  });

  // Language switcher
  document.querySelectorAll(".lang-btn").forEach((btn) => {
    btn.addEventListener("click", () => applyLanguage(btn.dataset.lang));
  });

  // Copy CLI buttons
  async function wireCopy(btn, labelEl) {
    const cmd = btn.getAttribute("data-cmd");
    if (!cmd) return;
    try {
      await navigator.clipboard.writeText(cmd);
      const target = labelEl || btn;
      target.textContent = I18N[currentLang].copied;
      setTimeout(() => {
        target.textContent = I18N[currentLang].copy;
      }, 1500);
    } catch {
      // ignore
    }
  }

  const heroCopyBtn = document.getElementById("copy-cli-btn");
  if (heroCopyBtn) {
    heroCopyBtn.addEventListener("click", () =>
      wireCopy(heroCopyBtn, document.getElementById("cli-copy-label"))
    );
  }
  document.querySelectorAll(".cmd-copy").forEach((btn) => {
    btn.addEventListener("click", () => wireCopy(btn));
  });

  // Realistic 4-layer physics snowfall (matching Beacon Desktop's Rust snow engine)
  const snowCanvas = document.getElementById("snow-canvas");
  let snowRaf = 0;
  let snowRunning = false;

  function makeSprite(size, stops) {
    const c = document.createElement("canvas");
    c.width = c.height = size;
    const g = c.getContext("2d");
    const half = size / 2;
    const grad = g.createRadialGradient(half, half, 0, half, half, half);
    stops.forEach(([o, col]) => grad.addColorStop(o, col));
    g.fillStyle = grad;
    g.fillRect(0, 0, size, size);
    return c;
  }

  function makeCrystalSprite(size) {
    const c = document.createElement("canvas");
    c.width = c.height = size;
    const g = c.getContext("2d");
    const half = size / 2;
    const arm = half * 0.8;
    const grad = g.createRadialGradient(half, half, 0, half, half, half);
    grad.addColorStop(0, "rgba(235,248,255,0.5)");
    grad.addColorStop(0.5, "rgba(186,230,255,0.14)");
    grad.addColorStop(1, "rgba(186,230,255,0)");
    g.fillStyle = grad;
    g.fillRect(0, 0, size, size);
    g.save();
    g.translate(half, half);
    g.strokeStyle = "rgba(242,250,255,0.9)";
    g.lineCap = "round";
    g.lineWidth = 1.25;
    for (let i = 0; i < 6; i++) {
      g.save();
      g.rotate((i * Math.PI) / 3);
      g.beginPath();
      g.moveTo(0, 0);
      g.lineTo(0, -arm);
      const b1 = arm * 0.64, bl1 = arm * 0.28;
      g.moveTo(0, -b1); g.lineTo(-bl1 * 0.72, -(b1 + bl1 * 0.72));
      g.moveTo(0, -b1); g.lineTo(bl1 * 0.72, -(b1 + bl1 * 0.72));
      const b2 = arm * 0.38, bl2 = arm * 0.22;
      g.moveTo(0, -b2); g.lineTo(-bl2 * 0.76, -(b2 + bl2 * 0.65));
      g.moveTo(0, -b2); g.lineTo(bl2 * 0.76, -(b2 + bl2 * 0.65));
      g.stroke();
      g.restore();
    }
    g.beginPath();
    g.arc(0, 0, 1.8, 0, Math.PI * 2);
    g.fillStyle = "rgba(255,255,255,0.95)";
    g.fill();
    g.restore();
    return c;
  }

  let sprites = null;
  let flakes = [];
  let lastT = 0;
  const mouse = { x: -1000, y: -1000, vx: 0, vy: 0, active: false };

  window.addEventListener("mousemove", (ev) => {
    if (!snowRunning) return;
    if (mouse.active) {
      mouse.vx = Math.max(-160, Math.min(160, (ev.clientX - mouse.x) * 2.2));
      mouse.vy = Math.max(-120, Math.min(120, (ev.clientY - mouse.y) * 2.2));
    }
    mouse.x = ev.clientX;
    mouse.y = ev.clientY;
    mouse.active = true;
  });

  function spawnFlake(w, h, kind, randomY) {
    const rr = (a, b) => a + Math.random() * (b - a);
    const specs = {
      far: [rr(0.16, 0.38), rr(2.2, 4.4), rr(16, 32), rr(0.2, 0.42), rr(4, 10), rr(0.5, 1.0)],
      mid: [rr(0.38, 0.72), rr(4.5, 8.2), rr(34, 62), rr(0.42, 0.74), rr(10, 22), rr(0.7, 1.35)],
      bokeh: [rr(0.75, 1.0), rr(11, 20), rr(58, 92), rr(0.18, 0.34), rr(14, 28), rr(0.55, 1.05)],
      crystal: [rr(0.56, 0.92), rr(10, 16.5), rr(28, 52), rr(0.32, 0.58), rr(14, 26), rr(0.65, 1.2)],
    }[kind];
    const [z, size, baseVy, alpha, flutterAmp, flutterFreq] = specs;
    return {
      x: Math.random() * w,
      y: randomY ? Math.random() * h : -size - rr(4, 36),
      z, size, baseVy, baseVx: rr(-7, 7) * z, wakeVx: 0, wakeVy: 0,
      phase: Math.random() * Math.PI * 2,
      flutterFreq, flutterAmp, alpha,
      shimmer: Math.random() * Math.PI * 2,
      rot: Math.random() * Math.PI * 2,
      spin: rr(-0.9, 0.9),
      kind,
    };
  }

  function startSnow() {
    if (snowRunning || !snowCanvas) return;
    if (window.matchMedia("(prefers-reduced-motion: reduce)").matches) return;
    snowRunning = true;
    const ctx = snowCanvas.getContext("2d");
    if (!sprites) {
      sprites = {
        far: makeSprite(16, [[0, "rgba(232,245,255,0.95)"], [0.42, "rgba(205,232,252,0.55)"], [1, "rgba(186,224,250,0)"]]),
        mid: makeSprite(24, [[0, "rgba(255,255,255,1)"], [0.32, "rgba(232,246,255,0.85)"], [0.65, "rgba(180,224,252,0.28)"], [1, "rgba(160,215,250,0)"]]),
        bokeh: makeSprite(40, [[0, "rgba(240,249,255,0.65)"], [0.45, "rgba(210,236,255,0.42)"], [0.76, "rgba(175,220,252,0.14)"], [1, "rgba(155,210,250,0)"]]),
        crystal: makeCrystalSprite(40),
      };
    }
    const w = window.innerWidth, h = window.innerHeight;
    flakes = [];
    for (let i = 0; i < 45; i++) flakes.push(spawnFlake(w, h, "far", true));
    for (let i = 0; i < 38; i++) flakes.push(spawnFlake(w, h, "mid", true));
    for (let i = 0; i < 11; i++) flakes.push(spawnFlake(w, h, "crystal", true));
    for (let i = 0; i < 12; i++) flakes.push(spawnFlake(w, h, "bokeh", true));
    lastT = 0;

    const frame = (tMs) => {
      if (!snowRunning) return;
      const dpr = Math.min(2, Math.max(1, window.devicePixelRatio || 1));
      const cw = window.innerWidth, ch = window.innerHeight;
      const tw = Math.round(cw * dpr), th = Math.round(ch * dpr);
      if (snowCanvas.width !== tw || snowCanvas.height !== th) {
        snowCanvas.width = tw;
        snowCanvas.height = th;
      }
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
      ctx.clearRect(0, 0, cw, ch);

      const dt = lastT ? Math.min(0.05, Math.max(0.001, (tMs - lastT) / 1000)) : 1 / 60;
      lastT = tMs;
      const t = tMs * 0.001;
      const breeze = 10 + 14 * Math.sin(t * 0.17) + 7 * Math.sin(t * 0.41 + 1.3);
      const gust = Math.pow(Math.max(0, Math.sin(t * 0.23 - 0.6)), 3);
      const windX = breeze + gust * 46;
      const drag = Math.exp(-dt * 2.8);
      const mDecay = Math.exp(-dt * 8);
      const mvx = mouse.vx, mvy = mouse.vy;
      mouse.vx *= mDecay;
      mouse.vy *= mDecay;

      for (let i = 0; i < flakes.length; i++) {
        const f = flakes[i];
        const fx = Math.sin(t * f.flutterFreq + f.phase) * f.flutterAmp +
          Math.cos(t * f.flutterFreq * 2.13 + f.phase * 1.7) * (f.flutterAmp * 0.35);
        const fy = Math.cos(t * f.flutterFreq * 1.35 + f.phase) * (f.flutterAmp * 0.22);

        if (mouse.active && f.z > 0.35 && (Math.abs(mvx) > 3 || Math.abs(mvy) > 3)) {
          const dx = f.x - mouse.x, dy = f.y - mouse.y;
          const d2 = dx * dx + dy * dy, rad = 105 * f.z;
          if (d2 < rad * rad && d2 > 1) {
            const fall = 1 - Math.sqrt(d2) / rad;
            const imp = fall * fall * f.z * dt * 2.6;
            f.wakeVx = Math.max(-110, Math.min(110, f.wakeVx + mvx * imp));
            f.wakeVy = Math.max(-70, Math.min(70, f.wakeVy + mvy * imp));
          }
        }
        f.wakeVx *= drag;
        f.wakeVy *= drag;

        f.x += (f.baseVx + windX * (0.28 + 0.85 * f.z) + fx + f.wakeVx) * dt;
        f.y += Math.max(8, f.baseVy - gust * 8 * (1 - f.z * 0.4) + fy + f.wakeVy) * dt;
        f.rot += (f.spin + windX * 0.008 * f.z) * dt;

        const m = f.size + 18;
        if (f.y > ch + m) {
          flakes[i] = spawnFlake(cw, ch, f.kind, false);
          continue;
        }
        if (f.x > cw + m) f.x = -m;
        else if (f.x < -m) f.x = cw + m;

        const fade = Math.min(1, Math.max(0, f.y / 36)) * Math.min(1, Math.max(0, (ch - f.y) / 48));
        const shim = f.kind === "crystal"
          ? 0.82 + 0.18 * Math.sin(t * 2.1 + f.shimmer)
          : 0.92 + 0.08 * Math.sin(t * 1.4 + f.shimmer);
        const alpha = f.alpha * fade * shim;
        if (alpha <= 0.01) continue;

        ctx.globalAlpha = alpha;
        const half = f.size / 2;
        if (f.kind === "crystal") {
          ctx.save();
          ctx.translate(f.x, f.y);
          ctx.rotate(f.rot);
          ctx.drawImage(sprites.crystal, -half, -half, f.size, f.size);
          ctx.restore();
        } else {
          ctx.drawImage(sprites[f.kind], f.x - half, f.y - half, f.size, f.size);
        }
      }
      ctx.globalAlpha = 1;
      snowRaf = requestAnimationFrame(frame);
    };
    snowRaf = requestAnimationFrame(frame);
  }

  function stopSnow() {
    snowRunning = false;
    if (snowRaf) cancelAnimationFrame(snowRaf);
    snowRaf = 0;
  }

  const winterBtn = document.getElementById("winter-toggle");
  function setWinter(enabled) {
    document.body.classList.toggle("winter-mode", enabled);
    if (winterBtn) winterBtn.setAttribute("aria-pressed", enabled ? "true" : "false");
    localStorage.setItem("beacon.site.winter", enabled ? "true" : "false");
    if (enabled) startSnow();
    else stopSnow();
  }

  if (winterBtn) {
    winterBtn.addEventListener("click", () => {
      setWinter(!document.body.classList.contains("winter-mode"));
    });
  }

  applyLanguage(currentLang);
  setWinter(localStorage.getItem("beacon.site.winter") === "true");
  loadLatestReleases();
})();
