export type Language = "en" | "uk";

type FilterKey = "ALL" | "UNKNOWN" | "PORT-DRIFT" | "LOCKED" | "STANDBY" | "NEW";

function pluralUk(n: number, one: string, few: string, many: string): string {
  const abs = Math.abs(n) % 100;
  const mod10 = abs % 10;
  if (abs > 10 && abs < 20) return many;
  if (mod10 > 1 && mod10 < 5) return few;
  if (mod10 === 1) return one;
  return many;
}

export interface Translations {
  nav: {
    live: string;
    connections: string;
    history: string;
    trust: string;
    settings: string;
  };
  titlebar: {
    searchPlaceholder: string;
    live: string;
    paused: string;
    rustEngine: string;
    engineError: string;
    starting: string;
    hideInspector: string;
    showInspector: string;
    enterFullscreen: (shortcut: string) => string;
    exitFullscreen: (shortcut: string) => string;
    minimize: string;
    maximize: string;
    restore: string;
    close: string;
  };
  sidebar: {
    engineLabel: string;
    online: string;
    idle: string;
    msScan: string;
    engineMethod: string;
    expandSidebar: string;
    collapseSidebar: string;
  };
  header: {
    subtitle: string;
  };
  banners: {
    backendUnavailable: string;
    updateAvailable: (version: string) => string;
    downloadingProgress: (progress: number | null) => string;
    updateFailedWithReason: (error: string) => string;
    updateFailedGeneric: string;
    updateReady: string;
    later: string;
    installing: string;
    updateAndRestart: string;
  };
  metrics: {
    activeSockets: string;
    currentSnapshot: string;
    needsReview: string;
    notTrusted: string;
    portDrift: string;
    nonStandard: string;
    trusted: string;
    standardPorts: string;
    tableRead: string;
    tcpTableRust: string;
    msUnit: string;
  };
  overview: {
    networkActivity: string;
    trace60s: string;
    signalDistribution: string;
    socketsCount: (n: number) => string;
    standby: string;
    chartMinus60s: string;
    chartMinus30s: string;
    chartNow: string;
  };
  filters: Record<FilterKey, string>;
  table: {
    title: string;
    colProcess: string;
    colPid: string;
    colRemoteTarget: string;
    colSockets: string;
    colState: string;
    colSignal: string;
    colPolicy: string;
    noMatchesBadge: string;
    noMatchesTitle: string;
    noMatchesBody: string;
  };
  inspector: {
    eyebrow: string;
    title: string;
    hide: string;
    restrictedNote: string;
    connectionState: string;
    remoteEndpoint: string;
    localPort: string;
    socketCount: string;
    firstSeen: string;
    lastSeen: string;
    executablePath: string;
    pathUnavailable: string;
    removeTrust: string;
    trustProcess: string;
    copyEndpoint: string;
    emptyTitle: string;
    emptyBody: string;
    liveSockets: string;
    scanLatency: string;
  };
  history: {
    title: string;
    recordsCount: (n: number) => string;
    colProcess: string;
    colRemoteTarget: string;
    colSignal: string;
    colObservations: string;
    colFirstSeen: string;
    colLastSeen: string;
    emptyBadge: string;
    emptyTitle: string;
    emptyBody: string;
  };
  trustPage: {
    title: string;
    processesCount: (n: number) => string;
    description: string;
    removeTrust: string;
    emptyBadge: string;
    emptyTitle: string;
    emptyBody: string;
  };
  trustModal: {
    eyebrow: string;
    title: (process: string) => string;
    body: string;
    executablePath: string;
    unavailable: string;
    signature: string;
    sha256: string;
    notChecked: string;
    previouslyObserved: string;
    yes: string;
    no: string;
    cancel: string;
    confirm: string;
  };
  toasts: {
    endpointCopied: string;
    clipboardUnavailable: string;
  };
  splash: {
    starting: string;
  };
  settings: {
    title: string;
    meta: string;
    languageTitle: string;
    languageDesc: string;
    fullscreenTitle: string;
    fullscreenDesc: (shortcut: string) => string;
    updatesTitle: string;
    checking: string;
    upToDate: string;
    readyToInstall: (version: string) => string;
    downloading: string;
    checkErrorWithReason: (error: string) => string;
    checkErrorGeneric: string;
    currentVersion: string;
    checkNow: string;
    checkingBtn: string;
    winterTitle: string;
    winterDesc: string;
    on: string;
    off: string;
    scannerEngineTitle: string;
    scannerEngineDesc: string;
    historyStorageTitle: string;
    historyStorageDesc: string;
    networkPrivacyTitle: string;
    networkPrivacyDesc: string;
    localOnlyBadge: string;
  };
}

export const translations: Record<Language, Translations> = {
  en: {
    nav: {
      live: "Live Radar",
      connections: "Connections",
      history: "History",
      trust: "Trust Ledger",
      settings: "Settings",
    },
    titlebar: {
      searchPlaceholder: "Search processes, sockets, endpoints...",
      live: "Live",
      paused: "Paused",
      rustEngine: "Rust Engine",
      engineError: "Engine Error",
      starting: "Starting",
      hideInspector: "Hide Inspector",
      showInspector: "Show Inspector",
      enterFullscreen: (s) => `Fullscreen (${s})`,
      exitFullscreen: (s) => `Exit fullscreen (${s})`,
      minimize: "Minimize",
      maximize: "Maximize",
      restore: "Restore",
      close: "Close",
    },
    sidebar: {
      engineLabel: "Engine // Rust",
      online: "Online",
      idle: "Idle",
      msScan: "ms scan",
      engineMethod: "Native TCP table · local only",
      expandSidebar: "Expand sidebar",
      collapseSidebar: "Collapse sidebar",
    },
    header: {
      subtitle: "Local outbound connection visibility, powered by the Rust scanner.",
    },
    banners: {
      backendUnavailable: "Monitor backend unavailable",
      updateAvailable: (v) => `Update available: v${v}`,
      downloadingProgress: (p) => `Downloading update${p !== null ? ` (${p}%)` : "..."}`,
      updateFailedWithReason: (e) => `Update failed: ${e}`,
      updateFailedGeneric: "Update failed. Try again or download from GitHub Releases.",
      updateReady: "A new Beacon Desktop release is ready to install.",
      later: "Later",
      installing: "Installing...",
      updateAndRestart: "Update & Restart",
    },
    metrics: {
      activeSockets: "Active sockets",
      currentSnapshot: "Current snapshot",
      needsReview: "Needs review",
      notTrusted: "Not trusted",
      portDrift: "Port drift",
      nonStandard: "Non-standard",
      trusted: "Trusted",
      standardPorts: "Standard ports",
      tableRead: "Table read",
      tcpTableRust: "TCP table · Rust",
      msUnit: "ms",
    },
    overview: {
      networkActivity: "Network activity",
      trace60s: "60 second trace",
      signalDistribution: "Signal distribution",
      socketsCount: (n) => `${n} sockets`,
      standby: "Standby",
      chartMinus60s: "−60s",
      chartMinus30s: "−30s",
      chartNow: "NOW",
    },
    filters: {
      ALL: "All",
      UNKNOWN: "Unknown",
      "PORT-DRIFT": "Port drift",
      LOCKED: "Locked",
      STANDBY: "Standby",
      NEW: "New",
    },
    table: {
      title: "Connections",
      colProcess: "Process",
      colPid: "PID",
      colRemoteTarget: "Remote target",
      colSockets: "Sockets",
      colState: "State",
      colSignal: "Signal",
      colPolicy: "Policy",
      noMatchesBadge: "NO MATCHES",
      noMatchesTitle: "No connections match these filters",
      noMatchesBody: "Try another search term or signal filter.",
    },
    inspector: {
      eyebrow: "DETAILS",
      title: "Inspector",
      hide: "Hide inspector",
      restrictedNote: "Path access restricted. Run Beacon with suitable permissions to inspect it.",
      connectionState: "CONNECTION STATE",
      remoteEndpoint: "REMOTE ENDPOINT",
      localPort: "LOCAL PORT",
      socketCount: "SOCKET COUNT",
      firstSeen: "FIRST SEEN",
      lastSeen: "LAST SEEN",
      executablePath: "EXECUTABLE PATH",
      pathUnavailable: "Path unavailable for this process",
      removeTrust: "Remove trust",
      trustProcess: "Trust process",
      copyEndpoint: "Copy endpoint",
      emptyTitle: "Select a connection",
      emptyBody: "Choose a row to inspect its process, endpoint, state and trust policy.",
      liveSockets: "LIVE SOCKETS",
      scanLatency: "SCAN LATENCY",
    },
    history: {
      title: "CONNECTION HISTORY",
      recordsCount: (n) => `${n} RECORDS`,
      colProcess: "PROCESS",
      colRemoteTarget: "REMOTE TARGET",
      colSignal: "SIGNAL",
      colObservations: "OBSERVATIONS",
      colFirstSeen: "FIRST SEEN",
      colLastSeen: "LAST SEEN",
      emptyBadge: "NO HISTORY YET",
      emptyTitle: "Connection records will appear here",
      emptyBody: "Keep monitoring active to build a local history.",
    },
    trustPage: {
      title: "TRUST LEDGER",
      processesCount: (n) => `${n} PROCESSES`,
      description: "Trusted process names are stored locally and used by the signal classifier.",
      removeTrust: "Remove trust",
      emptyBadge: "LEDGER EMPTY",
      emptyTitle: "No trusted processes yet",
      emptyBody: "Trust a process from the connection inspector.",
    },
    trustModal: {
      eyebrow: "SHARED WITH TERMINAL WHITELIST",
      title: (p) => `Trust ${p}?`,
      body: "This adds the process name to the shared whitelist. The current whitelist format does not bind trust to an executable path or hash.",
      executablePath: "Executable path",
      unavailable: "Unavailable for this process",
      signature: "Authenticode signature",
      sha256: "SHA-256 hash",
      notChecked: "Not checked",
      previouslyObserved: "Previously observed",
      yes: "Yes",
      no: "No",
      cancel: "Cancel",
      confirm: "Trust process name",
    },
    toasts: {
      endpointCopied: "Endpoint copied",
      clipboardUnavailable: "Clipboard is unavailable",
    },
    splash: {
      starting: "Starting local monitor",
    },
    settings: {
      title: "APPLICATION SETTINGS",
      meta: "LOCAL CONFIGURATION",
      languageTitle: "Language",
      languageDesc: "Choose the display language for Beacon Desktop",
      fullscreenTitle: "Fullscreen mode",
      fullscreenDesc: (s) => `Expand Beacon to fill the entire screen (shortcut: ${s})`,
      updatesTitle: "Application updates",
      checking: "Checking GitHub Releases...",
      upToDate: "You are on the latest version (v0.3.0-beta.1)",
      readyToInstall: (v) => `Version v${v} is ready to install`,
      downloading: "Downloading and installing update...",
      checkErrorWithReason: (e) => `Could not check for updates: ${e}`,
      checkErrorGeneric: "Could not check for updates right now",
      currentVersion: "Current version v0.3.0-beta.1",
      checkNow: "Check now",
      checkingBtn: "Checking...",
      winterTitle: "Winter mode",
      winterDesc: "Gentle snowfall overlay and frosted ice surfaces (off by default)",
      on: "ON",
      off: "OFF",
      scannerEngineTitle: "Scanner engine",
      scannerEngineDesc: "Rust native TCP table scanner",
      historyStorageTitle: "History storage",
      historyStorageDesc: "SQLite database in the local Beacon data directory",
      networkPrivacyTitle: "Network privacy",
      networkPrivacyDesc: "Connection data is processed locally",
      localOnlyBadge: "LOCAL ONLY",
    },
  },
  uk: {
    nav: {
      live: "Живий радар",
      connections: "З'єднання",
      history: "Історія",
      trust: "Реєстр довіри",
      settings: "Налаштування",
    },
    titlebar: {
      searchPlaceholder: "Пошук процесів, сокетів, адрес...",
      live: "Наживо",
      paused: "Пауза",
      rustEngine: "Рушій Rust",
      engineError: "Помилка рушія",
      starting: "Запуск",
      hideInspector: "Сховати інспектор",
      showInspector: "Показати інспектор",
      enterFullscreen: (s) => `На весь екран (${s})`,
      exitFullscreen: (s) => `Вийти з повноекранного режиму (${s})`,
      minimize: "Згорнути",
      maximize: "Розгорнути",
      restore: "Відновити",
      close: "Закрити",
    },
    sidebar: {
      engineLabel: "Рушій // Rust",
      online: "Активний",
      idle: "Очікування",
      msScan: "мс скан",
      engineMethod: "Таблиця TCP · лише локально",
      expandSidebar: "Розгорнути бічну панель",
      collapseSidebar: "Згорнути бічну панель",
    },
    header: {
      subtitle: "Локальний моніторинг вихідних з'єднань на базі Rust-сканера.",
    },
    banners: {
      backendUnavailable: "Бекенд моніторингу недоступний",
      updateAvailable: (v) => `Доступне оновлення: v${v}`,
      downloadingProgress: (p) => `Завантаження оновлення${p !== null ? ` (${p}%)` : "..."}`,
      updateFailedWithReason: (e) => `Помилка оновлення: ${e}`,
      updateFailedGeneric: "Помилка оновлення. Спробуйте ще раз або завантажте з GitHub Releases.",
      updateReady: "Нова версія Beacon Desktop готова до встановлення.",
      later: "Пізніше",
      installing: "Встановлення...",
      updateAndRestart: "Оновити й перезапустити",
    },
    metrics: {
      activeSockets: "Активні сокети",
      currentSnapshot: "Поточний знімок",
      needsReview: "На перевірку",
      notTrusted: "Без довіри",
      portDrift: "Дрейф портів",
      nonStandard: "Нестандартний",
      trusted: "Довірені",
      standardPorts: "Стандартні порти",
      tableRead: "Час скану",
      tcpTableRust: "TCP · Rust",
      msUnit: "мс",
    },
    overview: {
      networkActivity: "Мережева активність",
      trace60s: "Останні 60 секунд",
      signalDistribution: "Розподіл сигналів",
      socketsCount: (n) => `${n} ${pluralUk(n, "сокет", "сокети", "сокетів")}`,
      standby: "Очікування",
      chartMinus60s: "−60с",
      chartMinus30s: "−30с",
      chartNow: "ЗАРАЗ",
    },
    filters: {
      ALL: "Усі",
      UNKNOWN: "Невідомі",
      "PORT-DRIFT": "Нестанд. порт",
      LOCKED: "Довірені",
      STANDBY: "Очікування",
      NEW: "Нові",
    },
    table: {
      title: "З'єднання",
      colProcess: "Процес",
      colPid: "PID",
      colRemoteTarget: "Адреса",
      colSockets: "Сокети",
      colState: "Стан",
      colSignal: "Сигнал",
      colPolicy: "Політика",
      noMatchesBadge: "НЕМАЄ ЗБІГІВ",
      noMatchesTitle: "Немає з'єднань за цими фільтрами",
      noMatchesBody: "Спробуйте інший пошуковий запит або фільтр сигналів.",
    },
    inspector: {
      eyebrow: "ДЕТАЛІ",
      title: "Інспектор",
      hide: "Сховати інспектор",
      restrictedNote: "Доступ до шляху обмежено. Запустіть Beacon із відповідними правами для перегляду.",
      connectionState: "СТАН З'ЄДНАННЯ",
      remoteEndpoint: "ВІДДАЛЕНА АДРЕСА",
      localPort: "ЛОКАЛЬНИЙ ПОРТ",
      socketCount: "КІЛЬКІСТЬ СОКЕТІВ",
      firstSeen: "ПЕРШЕ ВИЯВЛЕННЯ",
      lastSeen: "ОСТАННЄ ВИЯВЛЕННЯ",
      executablePath: "ШЛЯХ ДО ВИКОНУВАНОГО ФАЙЛУ",
      pathUnavailable: "Шлях недоступний для цього процесу",
      removeTrust: "Зняти довіру",
      trustProcess: "Довіряти процесу",
      copyEndpoint: "Копіювати адресу",
      emptyTitle: "Оберіть з'єднання",
      emptyBody: "Виберіть рядок, щоб переглянути процес, адресу, стан і політику довіри.",
      liveSockets: "АКТИВНІ СОКЕТИ",
      scanLatency: "ЗАТРИМКА СКАНУ",
    },
    history: {
      title: "ІСТОРІЯ З'ЄДНАНЬ",
      recordsCount: (n) => `${n} ${pluralUk(n, "ЗАПИС", "ЗАПИСИ", "ЗАПИСІВ")}`,
      colProcess: "ПРОЦЕС",
      colRemoteTarget: "ВІДДАЛЕНА АДРЕСА",
      colSignal: "СИГНАЛ",
      colObservations: "СПОСТЕРЕЖЕНЬ",
      colFirstSeen: "ПЕРШЕ ВИЯВЛЕННЯ",
      colLastSeen: "ОСТАННЄ ВИЯВЛЕННЯ",
      emptyBadge: "ІСТОРІЯ ПОРОЖНЯ",
      emptyTitle: "Записи з'єднань з'являться тут",
      emptyBody: "Залиште моніторинг активним, щоб накопичити локальну історію.",
    },
    trustPage: {
      title: "РЕЄСТР ДОВІРИ",
      processesCount: (n) => `${n} ${pluralUk(n, "ПРОЦЕС", "ПРОЦЕСИ", "ПРОЦЕСІВ")}`,
      description: "Імена довірених процесів зберігаються локально та використовуються класифікатором сигналів.",
      removeTrust: "Зняти довіру",
      emptyBadge: "РЕЄСТР ПОРОЖНІЙ",
      emptyTitle: "Ще немає довірених процесів",
      emptyBody: "Додайте процес у довірені через інспектор з'єднань.",
    },
    trustModal: {
      eyebrow: "СПІЛЬНИЙ ІЗ КОНСОЛЬНИМ БІЛИМ СПИСКОМ",
      title: (p) => `Довіряти ${p}?`,
      body: "Це додасть назву процесу до спільного білого списку. Поточний формат білого списку не прив'язує довіру до шляху чи хешу виконуваного файлу.",
      executablePath: "Шлях до виконуваного файлу",
      unavailable: "Недоступно для цього процесу",
      signature: "Цифровий підпис",
      sha256: "Хеш SHA-256",
      notChecked: "Не перевірено",
      previouslyObserved: "Раніше спостерігався",
      yes: "Так",
      no: "Ні",
      cancel: "Скасувати",
      confirm: "Довіряти імені процесу",
    },
    toasts: {
      endpointCopied: "Адресу скопійовано",
      clipboardUnavailable: "Буфер обміну недоступний",
    },
    splash: {
      starting: "Запуск локального монітора",
    },
    settings: {
      title: "НАЛАШТУВАННЯ ЗАСТОСУНКУ",
      meta: "ЛОКАЛЬНА КОНФІГУРАЦІЯ",
      languageTitle: "Мова інтерфейсу",
      languageDesc: "Оберіть мову інтерфейсу Beacon Desktop",
      fullscreenTitle: "Повноекранний режим",
      fullscreenDesc: (s) => `Розгорнути Beacon на весь екран (клавіша: ${s})`,
      updatesTitle: "Оновлення застосунку",
      checking: "Перевірка GitHub Releases...",
      upToDate: "Встановлено останню версію (v0.3.0-beta.1)",
      readyToInstall: (v) => `Версія v${v} готова до встановлення`,
      downloading: "Завантаження та встановлення оновлення...",
      checkErrorWithReason: (e) => `Не вдалося перевірити оновлення: ${e}`,
      checkErrorGeneric: "Зараз не вдалося перевірити оновлення",
      currentVersion: "Поточна версія v0.3.0-beta.1",
      checkNow: "Перевірити",
      checkingBtn: "Перевірка...",
      winterTitle: "Зимовий режим",
      winterDesc: "Легкий снігопад та крижане оформлення інтерфейсу (вимкнено за замовчуванням)",
      on: "УВІМК",
      off: "ВИМК",
      scannerEngineTitle: "Рушій сканера",
      scannerEngineDesc: "Нативний Rust-сканер TCP-таблиці",
      historyStorageTitle: "Сховище історії",
      historyStorageDesc: "База даних SQLite у локальній теці даних Beacon",
      networkPrivacyTitle: "Приватність мережі",
      networkPrivacyDesc: "Дані про з'єднання обробляються лише локально",
      localOnlyBadge: "ЛОКАЛЬНО",
    },
  },
};

const SIGNAL_UK: Record<string, string> = {
  UNKNOWN: "НЕВІДОМИЙ",
  "PORT-DRIFT": "НЕСТ. ПОРТ",
  LOCKED: "ДОВІРЕНИЙ",
  STANDBY: "ОЧІКУВАННЯ",
};

const POLICY_UK: Record<string, string> = {
  TRUST: "ДОВІРА",
  REVIEW: "ПЕРЕВІРКА",
};

const SIGNAL_REASON_UK: Record<string, string> = {
  "Connection is not established": "З'єднання не встановлено",
  "Process is not in the local trust ledger": "Процес відсутній у локальному реєстрі довіри",
  "Trusted process uses a non-standard remote port": "Довірений процес використовує нестандартний віддалений порт",
  "Trusted process uses a standard remote port": "Довірений процес використовує стандартний віддалений порт",
};

export function translateSignal(signal: string, lang: Language): string {
  return lang === "uk" ? (SIGNAL_UK[signal] ?? signal) : signal;
}

export function translatePolicy(policy: string, lang: Language): string {
  return lang === "uk" ? (POLICY_UK[policy] ?? policy) : policy;
}

export function translateSignalReason(reason: string, lang: Language): string {
  return lang === "uk" ? (SIGNAL_REASON_UK[reason] ?? reason) : reason;
}
