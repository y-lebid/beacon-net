export const APP_VERSION = "0.4.0";

export type Language = "en" | "uk" | "pl" | "de" | "es" | "fr";

export const LANGUAGE_OPTIONS: { id: Language; label: string; code: string }[] = [
  { id: "en", label: "English", code: "EN" },
  { id: "uk", label: "Українська", code: "UK" },
  { id: "pl", label: "Polski", code: "PL" },
  { id: "de", label: "Deutsch", code: "DE" },
  { id: "es", label: "Español", code: "ES" },
  { id: "fr", label: "Français", code: "FR" },
];

export function isLanguage(value: string | null): value is Language {
  return value === "en" || value === "uk" || value === "pl" || value === "de" || value === "es" || value === "fr";
}

type FilterKey = "ALL" | "UNKNOWN" | "PORT-DRIFT" | "LOCKED" | "STANDBY" | "NEW";

function pluralUk(n: number, one: string, few: string, many: string): string {
  const abs = Math.abs(n) % 100;
  const mod10 = abs % 10;
  if (abs > 10 && abs < 20) return many;
  if (mod10 > 1 && mod10 < 5) return few;
  if (mod10 === 1) return one;
  return many;
}

function pluralPl(n: number, one: string, few: string, many: string): string {
  const abs = Math.abs(n);
  if (abs === 1) return one;
  const mod100 = abs % 100;
  const mod10 = abs % 10;
  if (mod10 >= 2 && mod10 <= 4 && (mod100 < 12 || mod100 > 14)) return few;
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
      socketsCount: (n) => `${n} ${n === 1 ? "socket" : "sockets"}`,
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
      recordsCount: (n) => `${n} ${n === 1 ? "RECORD" : "RECORDS"}`,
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
      processesCount: (n) => `${n} ${n === 1 ? "PROCESS" : "PROCESSES"}`,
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
      signature: "Code signature",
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
      upToDate: `You are on the latest version (v${APP_VERSION})`,
      readyToInstall: (v) => `Version v${v} is ready to install`,
      downloading: "Downloading and installing update...",
      checkErrorWithReason: (e) => `Could not check for updates: ${e}`,
      checkErrorGeneric: "Could not check for updates right now",
      currentVersion: `Current version v${APP_VERSION}`,
      checkNow: "Check now",
      checkingBtn: "Checking...",
      winterTitle: "Winter mode",
      winterDesc: "Gentle snowfall overlay and frosted ice surfaces (off by default)",
      on: "On",
      off: "Off",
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
      live: "Live Radar",
      connections: "З'єднання",
      history: "Історія",
      trust: "Довірені",
      settings: "Налаштування",
    },
    titlebar: {
      searchPlaceholder: "Пошук процесів, сокетів, IP...",
      live: "Live",
      paused: "Пауза",
      rustEngine: "Rust Engine",
      engineError: "Engine Error",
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
      engineLabel: "Engine // Rust",
      online: "Online",
      idle: "Idle",
      msScan: "ms scan",
      engineMethod: "TCP-таблиця · лише локально",
      expandSidebar: "Розгорнути меню",
      collapseSidebar: "Згорнути меню",
    },
    header: {
      subtitle: "Локальний моніторинг вихідних з'єднань на базі Rust-сканера.",
    },
    banners: {
      backendUnavailable: "Бекенд моніторингу недоступний",
      updateAvailable: (v) => `Доступне оновлення: v${v}`,
      downloadingProgress: (p) => `Завантаження оновлення${p !== null ? ` (${p}%)` : "..."}`,
      updateFailedWithReason: (e) => `Помилка оновлення: ${e}`,
      updateFailedGeneric: "Не вдалося оновити. Спробуйте ще раз або завантажте з GitHub Releases.",
      updateReady: "Нова версія Beacon Desktop готова до встановлення.",
      later: "Пізніше",
      installing: "Встановлення...",
      updateAndRestart: "Оновити й перезапустити",
    },
    metrics: {
      activeSockets: "Активні сокети",
      currentSnapshot: "Поточний знімок",
      needsReview: "На перевірку",
      notTrusted: "Недовірені",
      portDrift: "Port drift",
      nonStandard: "Нестандартні порти",
      trusted: "Довірені",
      standardPorts: "Стандартні порти",
      tableRead: "Час скану",
      tcpTableRust: "TCP table · Rust",
      msUnit: "ms",
    },
    overview: {
      networkActivity: "Мережева активність",
      trace60s: "Останні 60 с",
      signalDistribution: "Розподіл сигналів",
      socketsCount: (n) => `${n} ${pluralUk(n, "сокет", "сокети", "сокетів")}`,
      standby: "Standby",
      chartMinus60s: "−60s",
      chartMinus30s: "−30s",
      chartNow: "NOW",
    },
    filters: {
      ALL: "Усі",
      UNKNOWN: "Невідомі",
      "PORT-DRIFT": "Port drift",
      LOCKED: "Довірені",
      STANDBY: "Standby",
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
      colPolicy: "Статус",
      noMatchesBadge: "НЕМАЄ ЗБІГІВ",
      noMatchesTitle: "За цими фільтрами з'єднань немає",
      noMatchesBody: "Спробуйте інший запит або перемкніть фільтр.",
    },
    inspector: {
      eyebrow: "ДЕТАЛІ",
      title: "Інспектор",
      hide: "Сховати інспектор",
      restrictedNote: "Доступ до шляху обмежено. Запустіть Beacon із відповідними правами.",
      connectionState: "СТАН З'ЄДНАННЯ",
      remoteEndpoint: "ВІДДАЛЕНА АДРЕСА",
      localPort: "ЛОКАЛЬНИЙ ПОРТ",
      socketCount: "СОКЕТІВ",
      firstSeen: "ПЕРШИЙ РАЗ",
      lastSeen: "ОСТАННІЙ РАЗ",
      executablePath: "ШЛЯХ ДО ФАЙЛУ",
      pathUnavailable: "Шлях недоступний для цього процесу",
      removeTrust: "Прибрати з довірених",
      trustProcess: "Довіряти процесу",
      copyEndpoint: "Копіювати адресу",
      emptyTitle: "Оберіть з'єднання",
      emptyBody: "Натисніть на рядок, щоб переглянути процес, адресу, стан і статус довіри.",
      liveSockets: "АКТИВНІ СОКЕТИ",
      scanLatency: "ЧАС СКАНУ",
    },
    history: {
      title: "ІСТОРІЯ З'ЄДНАНЬ",
      recordsCount: (n) => `${n} ${pluralUk(n, "ЗАПИС", "ЗАПИСИ", "ЗАПИСІВ")}`,
      colProcess: "ПРОЦЕС",
      colRemoteTarget: "АДРЕСА",
      colSignal: "СИГНАЛ",
      colObservations: "ЗНАХОДЖЕНЬ",
      colFirstSeen: "ПЕРШИЙ РАЗ",
      colLastSeen: "ОСТАННІЙ РАЗ",
      emptyBadge: "ІСТОРІЯ ПОРОЖНЯ",
      emptyTitle: "Записи з'єднань з'являться тут",
      emptyBody: "Залиште моніторинг увімкненим, щоб зібрати локальну історію.",
    },
    trustPage: {
      title: "ДОВІРЕНІ ПРОЦЕСИ",
      processesCount: (n) => `${n} ${pluralUk(n, "ПРОЦЕС", "ПРОЦЕСИ", "ПРОЦЕСІВ")}`,
      description: "Список довірених процесів зберігається локально й використовується класифікатором сигналів.",
      removeTrust: "Прибрати",
      emptyBadge: "СПИСОК ПОРОЖНІЙ",
      emptyTitle: "Довірених процесів ще немає",
      emptyBody: "Додайте процес у довірені через інспектор з'єднань.",
    },
    trustModal: {
      eyebrow: "СПІЛЬНИЙ WHITELIST ІЗ CLI",
      title: (p) => `Довіряти ${p}?`,
      body: "Ім'я процесу буде додано до спільного whitelist. Поточний формат не прив'язує довіру до шляху чи хешу файлу.",
      executablePath: "Шлях до файлу",
      unavailable: "Недоступно для цього процесу",
      signature: "Підпис коду",
      sha256: "SHA-256",
      notChecked: "Не перевірено",
      previouslyObserved: "Фіксувався раніше",
      yes: "Так",
      no: "Ні",
      cancel: "Скасувати",
      confirm: "Довіряти процесу",
    },
    toasts: {
      endpointCopied: "Адресу скопійовано",
      clipboardUnavailable: "Буфер обміну недоступний",
    },
    splash: {
      starting: "Запуск локального монітора",
    },
    settings: {
      title: "НАЛАШТУВАННЯ",
      meta: "ЛОКАЛЬНА КОНФІГУРАЦІЯ",
      languageTitle: "Мова інтерфейсу",
      languageDesc: "Оберіть мову інтерфейсу Beacon Desktop",
      fullscreenTitle: "Повноекранний режим",
      fullscreenDesc: (s) => `Розгорнути вікно на весь екран (${s})`,
      updatesTitle: "Оновлення",
      checking: "Перевірка GitHub Releases...",
      upToDate: `У вас найновіша версія (v${APP_VERSION})`,
      readyToInstall: (v) => `Версія v${v} готова до встановлення`,
      downloading: "Завантаження та встановлення оновлення...",
      checkErrorWithReason: (e) => `Помилка перевірки оновлень: ${e}`,
      checkErrorGeneric: "Зараз не вдалося перевірити оновлення",
      currentVersion: `Поточна версія v${APP_VERSION}`,
      checkNow: "Перевірити",
      checkingBtn: "Перевірка...",
      winterTitle: "Зимовий режим",
      winterDesc: "Легкий снігопад і зимова тема інтерфейсу (вимкнено за замовчуванням)",
      on: "Увімк",
      off: "Вимк",
      scannerEngineTitle: "Сканер",
      scannerEngineDesc: "Нативний Rust-сканер TCP-таблиці",
      historyStorageTitle: "Сховище історії",
      historyStorageDesc: "Локальна база SQLite у теці Beacon",
      networkPrivacyTitle: "Приватність",
      networkPrivacyDesc: "Усі дані обробляються виключно локально",
      localOnlyBadge: "LOCAL ONLY",
    },
  },
  pl: {
    nav: {
      live: "Live Radar",
      connections: "Połączenia",
      history: "Historia",
      trust: "Zaufane",
      settings: "Ustawienia",
    },
    titlebar: {
      searchPlaceholder: "Szukaj procesów, gniazd, adresów...",
      live: "Live",
      paused: "Pauza",
      rustEngine: "Rust Engine",
      engineError: "Engine Error",
      starting: "Start",
      hideInspector: "Ukryj inspektor",
      showInspector: "Pokaż inspektor",
      enterFullscreen: (s) => `Pełny ekran (${s})`,
      exitFullscreen: (s) => `Wyjdź z pełnego ekranu (${s})`,
      minimize: "Minimalizuj",
      maximize: "Maksymalizuj",
      restore: "Przywróć",
      close: "Zamknij",
    },
    sidebar: {
      engineLabel: "Engine // Rust",
      online: "Online",
      idle: "Idle",
      msScan: "ms scan",
      engineMethod: "Natywna tabela TCP · lokalnie",
      expandSidebar: "Rozwiń panel",
      collapseSidebar: "Zwiń panel",
    },
    header: {
      subtitle: "Lokalny podgląd połączeń wychodzących napędzany skanerem Rust.",
    },
    banners: {
      backendUnavailable: "Backend monitora jest niedostępny",
      updateAvailable: (v) => `Dostępna aktualizacja: v${v}`,
      downloadingProgress: (p) => `Pobieranie aktualizacji${p !== null ? ` (${p}%)` : "..."}`,
      updateFailedWithReason: (e) => `Błąd aktualizacji: ${e}`,
      updateFailedGeneric: "Nie udało się zaktualizować. Spróbuj ponownie lub pobierz z GitHub Releases.",
      updateReady: "Nowa wersja Beacon Desktop jest gotowa do instalacji.",
      later: "Później",
      installing: "Instalowanie...",
      updateAndRestart: "Zaktualizuj i uruchom ponownie",
    },
    metrics: {
      activeSockets: "Aktywne gniazda",
      currentSnapshot: "Bieżący stan",
      needsReview: "Do sprawdzenia",
      notTrusted: "Niezaufane",
      portDrift: "Port drift",
      nonStandard: "Niestandardowe",
      trusted: "Zaufane",
      standardPorts: "Standardowe porty",
      tableRead: "Czas skanu",
      tcpTableRust: "TCP table · Rust",
      msUnit: "ms",
    },
    overview: {
      networkActivity: "Aktywność sieci",
      trace60s: "Ostatnie 60 s",
      signalDistribution: "Rozkład sygnałów",
      socketsCount: (n) => `${n} ${pluralPl(n, "gniazdo", "gniazda", "gniazd")}`,
      standby: "Standby",
      chartMinus60s: "−60s",
      chartMinus30s: "−30s",
      chartNow: "NOW",
    },
    filters: {
      ALL: "Wszystkie",
      UNKNOWN: "Nieznane",
      "PORT-DRIFT": "Port drift",
      LOCKED: "Zaufane",
      STANDBY: "Standby",
      NEW: "Nowe",
    },
    table: {
      title: "Połączenia",
      colProcess: "Proces",
      colPid: "PID",
      colRemoteTarget: "Cel zdalny",
      colSockets: "Gniazda",
      colState: "Stan",
      colSignal: "Sygnał",
      colPolicy: "Polityka",
      noMatchesBadge: "BRAK WYNIKÓW",
      noMatchesTitle: "Brak połączeń pasujących do filtrów",
      noMatchesBody: "Spróbuj innego zapytania lub filtra.",
    },
    inspector: {
      eyebrow: "SZCZEGÓŁY",
      title: "Inspektor",
      hide: "Ukryj inspektor",
      restrictedNote: "Brak dostępu do ścieżki. Uruchom Beacon z odpowiednimi uprawnieniami.",
      connectionState: "STAN POŁĄCZENIA",
      remoteEndpoint: "ZDALNY ENDPOINT",
      localPort: "PORT LOKALNY",
      socketCount: "LICZBA GNIAZD",
      firstSeen: "PIERWSZE WYKRYCIE",
      lastSeen: "OSTATNIE WYKRYCIE",
      executablePath: "ŚCIEŻKA PLIKU",
      pathUnavailable: "Ścieżka niedostępna dla tego procesu",
      removeTrust: "Usuń z zaufanych",
      trustProcess: "Zaufaj procesowi",
      copyEndpoint: "Kopiuj endpoint",
      emptyTitle: "Wybierz połączenie",
      emptyBody: "Kliknij wiersz, aby sprawdzić proces, endpoint, stan i politykę zaufania.",
      liveSockets: "AKTYWNE GNIAZDA",
      scanLatency: "CZAS SKANU",
    },
    history: {
      title: "HISTORIA POŁĄCZEŃ",
      recordsCount: (n) => `${n} ${pluralPl(n, "WPIS", "WPISY", "WPISÓW")}`,
      colProcess: "PROCES",
      colRemoteTarget: "CEL ZDALNY",
      colSignal: "SYGNAŁ",
      colObservations: "WYSTĄPIENIA",
      colFirstSeen: "PIERWSZE",
      colLastSeen: "OSTATNIE",
      emptyBadge: "BRAK HISTORII",
      emptyTitle: "Historia połączeń pojawi się tutaj",
      emptyBody: "Pozostaw monitoring włączony, aby zbudować lokalną historię.",
    },
    trustPage: {
      title: "ZAUFANE PROCESY",
      processesCount: (n) => `${n} ${pluralPl(n, "PROCES", "PROCESY", "PROCESÓW")}`,
      description: "Nazwy zaufanych procesów są zapisywane lokalnie i używane przez klasyfikator sygnałów.",
      removeTrust: "Usuń",
      emptyBadge: "LISTA PUSTA",
      emptyTitle: "Brak zaufanych procesów",
      emptyBody: "Dodaj proces do zaufanych w inspektorze połączeń.",
    },
    trustModal: {
      eyebrow: "WSPÓLNA WHITELIST Z CLI",
      title: (p) => `Zaufać ${p}?`,
      body: "Nazwa procesu zostanie dodana do wspólnej whitelist. Obecny format nie wiąże zaufania ze ścieżką ani sumą kontrolną pliku.",
      executablePath: "Ścieżka pliku",
      unavailable: "Niedostępna dla tego procesu",
      signature: "Podpis kodu",
      sha256: "SHA-256",
      notChecked: "Niesprawdzony",
      previouslyObserved: "Wcześniej wykryty",
      yes: "Tak",
      no: "Nie",
      cancel: "Anuluj",
      confirm: "Zaufaj procesowi",
    },
    toasts: {
      endpointCopied: "Skopiowano endpoint",
      clipboardUnavailable: "Schowek jest niedostępny",
    },
    splash: {
      starting: "Uruchamianie lokalnego monitora",
    },
    settings: {
      title: "USTAWIENIA",
      meta: "KONFIGURACJA LOKALNA",
      languageTitle: "Język interfejsu",
      languageDesc: "Wybierz język wyświetlania Beacon Desktop",
      fullscreenTitle: "Tryb pełnoekranowy",
      fullscreenDesc: (s) => `Rozwiń okno na cały ekran (${s})`,
      updatesTitle: "Aktualizacje",
      checking: "Sprawdzanie GitHub Releases...",
      upToDate: `Masz najnowszą wersję (v${APP_VERSION})`,
      readyToInstall: (v) => `Wersja v${v} jest gotowa do instalacji`,
      downloading: "Pobieranie i instalowanie aktualizacji...",
      checkErrorWithReason: (e) => `Błąd sprawdzania aktualizacji: ${e}`,
      checkErrorGeneric: "Nie udało się teraz sprawdzić aktualizacji",
      currentVersion: `Aktualna wersja v${APP_VERSION}`,
      checkNow: "Sprawdź",
      checkingBtn: "Sprawdzanie...",
      winterTitle: "Tryb zimowy",
      winterDesc: "Subtelny śnieg i zimowy motyw interfejsu (domyślnie wyłączony)",
      on: "Wł.",
      off: "Wył.",
      scannerEngineTitle: "Silnik skanera",
      scannerEngineDesc: "Natywny skaner tabeli TCP w Rust",
      historyStorageTitle: "Pamięć historii",
      historyStorageDesc: "Lokalna baza SQLite w katalogu danych Beacon",
      networkPrivacyTitle: "Prywatność",
      networkPrivacyDesc: "Dane o połączeniach są przetwarzane wyłącznie lokalnie",
      localOnlyBadge: "LOCAL ONLY",
    },
  },
  de: {
    nav: {
      live: "Live Radar",
      connections: "Verbindungen",
      history: "Verlauf",
      trust: "Vertrauensliste",
      settings: "Einstellungen",
    },
    titlebar: {
      searchPlaceholder: "Prozesse, Sockets, Endpunkte suchen...",
      live: "Live",
      paused: "Pausiert",
      rustEngine: "Rust Engine",
      engineError: "Engine Error",
      starting: "Startet",
      hideInspector: "Inspektor ausblenden",
      showInspector: "Inspektor einblenden",
      enterFullscreen: (s) => `Vollbild (${s})`,
      exitFullscreen: (s) => `Vollbild beenden (${s})`,
      minimize: "Minimieren",
      maximize: "Maximieren",
      restore: "Wiederherstellen",
      close: "Schließen",
    },
    sidebar: {
      engineLabel: "Engine // Rust",
      online: "Online",
      idle: "Idle",
      msScan: "ms scan",
      engineMethod: "Native TCP-Tabelle · lokal",
      expandSidebar: "Seitenleiste erweitern",
      collapseSidebar: "Seitenleiste einklappen",
    },
    header: {
      subtitle: "Lokale Übersicht ausgehender Verbindungen mit dem Rust-Scanner.",
    },
    banners: {
      backendUnavailable: "Monitor-Backend nicht verfügbar",
      updateAvailable: (v) => `Update verfügbar: v${v}`,
      downloadingProgress: (p) => `Update wird heruntergeladen${p !== null ? ` (${p}%)` : "..."}`,
      updateFailedWithReason: (e) => `Update fehlgeschlagen: ${e}`,
      updateFailedGeneric: "Update fehlgeschlagen. Erneut versuchen oder über GitHub Releases laden.",
      updateReady: "Eine neue Version von Beacon Desktop ist bereit zur Installation.",
      later: "Später",
      installing: "Wird installiert...",
      updateAndRestart: "Aktualisieren & Neustart",
    },
    metrics: {
      activeSockets: "Aktive Sockets",
      currentSnapshot: "Aktueller Stand",
      needsReview: "Prüfen",
      notTrusted: "Nicht vertraut",
      portDrift: "Port drift",
      nonStandard: "Nicht-Standard",
      trusted: "Vertraut",
      standardPorts: "Standard-Ports",
      tableRead: "Scan-Zeit",
      tcpTableRust: "TCP table · Rust",
      msUnit: "ms",
    },
    overview: {
      networkActivity: "Netzwerkaktivität",
      trace60s: "Letzte 60 s",
      signalDistribution: "Signalverteilung",
      socketsCount: (n) => `${n} ${n === 1 ? "Socket" : "Sockets"}`,
      standby: "Standby",
      chartMinus60s: "−60s",
      chartMinus30s: "−30s",
      chartNow: "NOW",
    },
    filters: {
      ALL: "Alle",
      UNKNOWN: "Unbekannt",
      "PORT-DRIFT": "Port drift",
      LOCKED: "Vertraut",
      STANDBY: "Standby",
      NEW: "Neu",
    },
    table: {
      title: "Verbindungen",
      colProcess: "Prozess",
      colPid: "PID",
      colRemoteTarget: "Zieladresse",
      colSockets: "Sockets",
      colState: "Status",
      colSignal: "Signal",
      colPolicy: "Richtlinie",
      noMatchesBadge: "KEINE TREFFER",
      noMatchesTitle: "Keine passenden Verbindungen",
      noMatchesBody: "Anderen Suchbegriff oder Filter ausprobieren.",
    },
    inspector: {
      eyebrow: "DETAILS",
      title: "Inspektor",
      hide: "Inspektor ausblenden",
      restrictedNote: "Pfadzugriff eingeschränkt. Beacon mit passenden Rechten starten.",
      connectionState: "VERBINDUNGSSTATUS",
      remoteEndpoint: "REMOTE-ENDPUNKT",
      localPort: "LOKALER PORT",
      socketCount: "SOCKETS",
      firstSeen: "ZUERST GESEHEN",
      lastSeen: "ZULETZT GESEHEN",
      executablePath: "PROGRAMMPFAD",
      pathUnavailable: "Pfad für diesen Prozess nicht verfügbar",
      removeTrust: "Vertrauen entziehen",
      trustProcess: "Prozess vertrauen",
      copyEndpoint: "Endpunkt kopieren",
      emptyTitle: "Verbindung auswählen",
      emptyBody: "Wähle eine Zeile für Prozess, Endpunkt, Status und Vertrauensrichtlinie.",
      liveSockets: "AKTIVE SOCKETS",
      scanLatency: "SCAN-LATENZ",
    },
    history: {
      title: "VERBINDUNGSVERLAUF",
      recordsCount: (n) => `${n} ${n === 1 ? "EINTRAG" : "EINTRÄGE"}`,
      colProcess: "PROZESS",
      colRemoteTarget: "ZIELADRESSE",
      colSignal: "SIGNAL",
      colObservations: "TREFFER",
      colFirstSeen: "ZUERST",
      colLastSeen: "ZULETZT",
      emptyBadge: "KEIN VERLAUF",
      emptyTitle: "Verbindungseinträge erscheinen hier",
      emptyBody: "Lasse die Überwachung aktiv, um einen lokalen Verlauf aufzubauen.",
    },
    trustPage: {
      title: "VERTRAUENSLISTE",
      processesCount: (n) => `${n} ${n === 1 ? "PROZESS" : "PROZESSE"}`,
      description: "Vertrauenswürdige Prozessnamen werden lokal gespeichert und vom Signalklassifizierer genutzt.",
      removeTrust: "Entfernen",
      emptyBadge: "LISTE LEER",
      emptyTitle: "Noch keine vertrauten Prozesse",
      emptyBody: "Markiere einen Prozess im Verbindungsinspektor als vertraut.",
    },
    trustModal: {
      eyebrow: "GETEILTE CLI-WHITELIST",
      title: (p) => `${p} vertrauen?`,
      body: "Fügt den Prozessnamen zur geteilten Whitelist hinzu. Das aktuelle Format bindet Vertrauen nicht an Pfad oder Datei-Hash.",
      executablePath: "Programmpfad",
      unavailable: "Für diesen Prozess nicht verfügbar",
      signature: "Codesignatur",
      sha256: "SHA-256",
      notChecked: "Nicht geprüft",
      previouslyObserved: "Bereits beobachtet",
      yes: "Ja",
      no: "Nein",
      cancel: "Abbrechen",
      confirm: "Prozess vertrauen",
    },
    toasts: {
      endpointCopied: "Endpunkt kopiert",
      clipboardUnavailable: "Zwischenablage nicht verfügbar",
    },
    splash: {
      starting: "Lokaler Monitor startet",
    },
    settings: {
      title: "EINSTELLUNGEN",
      meta: "LOKALE KONFIGURATION",
      languageTitle: "Sprache",
      languageDesc: "Anzeigesprache für Beacon Desktop wählen",
      fullscreenTitle: "Vollbildmodus",
      fullscreenDesc: (s) => `Fenster auf den gesamten Bildschirm erweitern (${s})`,
      updatesTitle: "Updates",
      checking: "Prüfe GitHub Releases...",
      upToDate: `Aktuellste Version installiert (v${APP_VERSION})`,
      readyToInstall: (v) => `Version v${v} bereit zur Installation`,
      downloading: "Update wird heruntergeladen und installiert...",
      checkErrorWithReason: (e) => `Update-Prüfung fehlgeschlagen: ${e}`,
      checkErrorGeneric: "Updates konnten derzeit nicht geprüft werden",
      currentVersion: `Aktuelle Version v${APP_VERSION}`,
      checkNow: "Prüfen",
      checkingBtn: "Prüft...",
      winterTitle: "Wintermodus",
      winterDesc: "Sanfter Schneefall und eisiges Farbschema (standardmäßig aus)",
      on: "Ein",
      off: "Aus",
      scannerEngineTitle: "Scanner-Engine",
      scannerEngineDesc: "Nativer Rust-Scanner für TCP-Tabellen",
      historyStorageTitle: "Verlaufsspeicher",
      historyStorageDesc: "Lokale SQLite-Datenbank im Beacon-Datenordner",
      networkPrivacyTitle: "Datenschutz",
      networkPrivacyDesc: "Alle Verbindungsdaten werden rein lokal verarbeitet",
      localOnlyBadge: "LOCAL ONLY",
    },
  },
  es: {
    nav: {
      live: "Live Radar",
      connections: "Conexiones",
      history: "Historial",
      trust: "Confianza",
      settings: "Ajustes",
    },
    titlebar: {
      searchPlaceholder: "Buscar procesos, sockets, direcciones...",
      live: "Live",
      paused: "Pausa",
      rustEngine: "Rust Engine",
      engineError: "Engine Error",
      starting: "Iniciando",
      hideInspector: "Ocultar inspector",
      showInspector: "Mostrar inspector",
      enterFullscreen: (s) => `Pantalla completa (${s})`,
      exitFullscreen: (s) => `Salir de pantalla completa (${s})`,
      minimize: "Minimizar",
      maximize: "Maximizar",
      restore: "Restaurar",
      close: "Cerrar",
    },
    sidebar: {
      engineLabel: "Engine // Rust",
      online: "Online",
      idle: "Idle",
      msScan: "ms scan",
      engineMethod: "Tabla TCP nativa · solo local",
      expandSidebar: "Expandir barra lateral",
      collapseSidebar: "Contraer barra lateral",
    },
    header: {
      subtitle: "Visibilidad local de conexiones salientes con el escáner en Rust.",
    },
    banners: {
      backendUnavailable: "Backend del monitor no disponible",
      updateAvailable: (v) => `Actualización disponible: v${v}`,
      downloadingProgress: (p) => `Descargando actualización${p !== null ? ` (${p}%)` : "..."}`,
      updateFailedWithReason: (e) => `Error al actualizar: ${e}`,
      updateFailedGeneric: "No se pudo actualizar. Inténtalo de nuevo o descarga desde GitHub Releases.",
      updateReady: "Hay una nueva versión de Beacon Desktop lista para instalar.",
      later: "Luego",
      installing: "Instalando...",
      updateAndRestart: "Actualizar y reiniciar",
    },
    metrics: {
      activeSockets: "Sockets activos",
      currentSnapshot: "Instantánea actual",
      needsReview: "Por revisar",
      notTrusted: "Sin confianza",
      portDrift: "Port drift",
      nonStandard: "No estándar",
      trusted: "Confiables",
      standardPorts: "Puertos estándar",
      tableRead: "Lectura",
      tcpTableRust: "TCP table · Rust",
      msUnit: "ms",
    },
    overview: {
      networkActivity: "Actividad de red",
      trace60s: "Últimos 60 s",
      signalDistribution: "Distribución de señales",
      socketsCount: (n) => `${n} ${n === 1 ? "socket" : "sockets"}`,
      standby: "Standby",
      chartMinus60s: "−60s",
      chartMinus30s: "−30s",
      chartNow: "NOW",
    },
    filters: {
      ALL: "Todas",
      UNKNOWN: "Desconocidas",
      "PORT-DRIFT": "Port drift",
      LOCKED: "Confiables",
      STANDBY: "Standby",
      NEW: "Nuevas",
    },
    table: {
      title: "Conexiones",
      colProcess: "Proceso",
      colPid: "PID",
      colRemoteTarget: "Destino remoto",
      colSockets: "Sockets",
      colState: "Estado",
      colSignal: "Señal",
      colPolicy: "Política",
      noMatchesBadge: "SIN RESULTADOS",
      noMatchesTitle: "Ninguna conexión coincide con los filtros",
      noMatchesBody: "Prueba con otra búsqueda o cambia el filtro.",
    },
    inspector: {
      eyebrow: "DETALLES",
      title: "Inspector",
      hide: "Ocultar inspector",
      restrictedNote: "Acceso a la ruta restringido. Ejecuta Beacon con permisos adecuados.",
      connectionState: "ESTADO DE CONEXIÓN",
      remoteEndpoint: "ENDPOINT REMOTO",
      localPort: "PUERTO LOCAL",
      socketCount: "SOCKETS",
      firstSeen: "PRIMERA VEZ",
      lastSeen: "ÚLTIMA VEZ",
      executablePath: "RUTA DEL EJECUTABLE",
      pathUnavailable: "Ruta no disponible para este proceso",
      removeTrust: "Quitar confianza",
      trustProcess: "Confiar en proceso",
      copyEndpoint: "Copiar endpoint",
      emptyTitle: "Selecciona una conexión",
      emptyBody: "Elige una fila para ver su proceso, endpoint, estado y política de confianza.",
      liveSockets: "SOCKETS ACTIVOS",
      scanLatency: "LATENCIA DE ESCANEO",
    },
    history: {
      title: "HISTORIAL DE CONEXIONES",
      recordsCount: (n) => `${n} ${n === 1 ? "REGISTRO" : "REGISTROS"}`,
      colProcess: "PROCESO",
      colRemoteTarget: "DESTINO REMOTO",
      colSignal: "SEÑAL",
      colObservations: "DETECCIONES",
      colFirstSeen: "PRIMERA VEZ",
      colLastSeen: "ÚLTIMA VEZ",
      emptyBadge: "SIN HISTORIAL",
      emptyTitle: "Los registros aparecerán aquí",
      emptyBody: "Mantén activo el monitor para registrar historial local.",
    },
    trustPage: {
      title: "PROCESOS CONFIABLES",
      processesCount: (n) => `${n} ${n === 1 ? "PROCESO" : "PROCESOS"}`,
      description: "Los nombres de procesos confiables se guardan localmente para el clasificador de señales.",
      removeTrust: "Quitar",
      emptyBadge: "LISTA VACÍA",
      emptyTitle: "Aún no hay procesos confiables",
      emptyBody: "Marca un proceso como confiable desde el inspector.",
    },
    trustModal: {
      eyebrow: "WHITELIST COMPARTIDA CON CLI",
      title: (p) => `¿Confiar en ${p}?`,
      body: "Añade el nombre del proceso a la whitelist compartida. El formato actual no vincula la confianza a la ruta ni al hash.",
      executablePath: "Ruta del ejecutable",
      unavailable: "No disponible para este proceso",
      signature: "Firma de código",
      sha256: "SHA-256",
      notChecked: "Sin comprobar",
      previouslyObserved: "Observado antes",
      yes: "Sí",
      no: "No",
      cancel: "Cancelar",
      confirm: "Confiar en el proceso",
    },
    toasts: {
      endpointCopied: "Endpoint copiado",
      clipboardUnavailable: "Portapapeles no disponible",
    },
    splash: {
      starting: "Iniciando monitor local",
    },
    settings: {
      title: "AJUSTES",
      meta: "CONFIGURACIÓN LOCAL",
      languageTitle: "Idioma",
      languageDesc: "Elige el idioma de la interfaz de Beacon Desktop",
      fullscreenTitle: "Pantalla completa",
      fullscreenDesc: (s) => `Expandir Beacon a toda la pantalla (${s})`,
      updatesTitle: "Actualizaciones",
      checking: "Comprobando GitHub Releases...",
      upToDate: `Tienes la última versión (v${APP_VERSION})`,
      readyToInstall: (v) => `Versión v${v} lista para instalar`,
      downloading: "Descargando e instalando actualización...",
      checkErrorWithReason: (e) => `Error al buscar actualizaciones: ${e}`,
      checkErrorGeneric: "No se pudieron comprobar actualizaciones ahora",
      currentVersion: `Versión actual v${APP_VERSION}`,
      checkNow: "Comprobar",
      checkingBtn: "Comprobando...",
      winterTitle: "Modo invierno",
      winterDesc: "Nieve suave y tema invernal helado (desactivado por defecto)",
      on: "Sí",
      off: "No",
      scannerEngineTitle: "Motor del escáner",
      scannerEngineDesc: "Escáner nativo de tabla TCP en Rust",
      historyStorageTitle: "Almacenamiento",
      historyStorageDesc: "Base SQLite local en la carpeta de datos de Beacon",
      networkPrivacyTitle: "Privacidad",
      networkPrivacyDesc: "Los datos de conexión se procesan solo en local",
      localOnlyBadge: "LOCAL ONLY",
    },
  },
  fr: {
    nav: {
      live: "Live Radar",
      connections: "Connexions",
      history: "Historique",
      trust: "Confiance",
      settings: "Paramètres",
    },
    titlebar: {
      searchPlaceholder: "Rechercher processus, sockets, adresses...",
      live: "Live",
      paused: "Pause",
      rustEngine: "Rust Engine",
      engineError: "Engine Error",
      starting: "Démarrage",
      hideInspector: "Masquer l'inspecteur",
      showInspector: "Afficher l'inspecteur",
      enterFullscreen: (s) => `Plein écran (${s})`,
      exitFullscreen: (s) => `Quitter le plein écran (${s})`,
      minimize: "Réduire",
      maximize: "Agrandir",
      restore: "Restaurer",
      close: "Fermer",
    },
    sidebar: {
      engineLabel: "Engine // Rust",
      online: "Online",
      idle: "Idle",
      msScan: "ms scan",
      engineMethod: "Table TCP native · local",
      expandSidebar: "Déplier le menu",
      collapseSidebar: "Replier le menu",
    },
    header: {
      subtitle: "Visibilité locale des connexions sortantes via le scanner Rust.",
    },
    banners: {
      backendUnavailable: "Backend de surveillance indisponible",
      updateAvailable: (v) => `Mise à jour disponible : v${v}`,
      downloadingProgress: (p) => `Téléchargement de la mise à jour${p !== null ? ` (${p}%)` : "..."}`,
      updateFailedWithReason: (e) => `Échec de la mise à jour : ${e}`,
      updateFailedGeneric: "Échec de la mise à jour. Réessayez ou téléchargez depuis GitHub Releases.",
      updateReady: "Une nouvelle version de Beacon Desktop est prête à être installée.",
      later: "Plus tard",
      installing: "Installation...",
      updateAndRestart: "Mettre à jour et redémarrer",
    },
    metrics: {
      activeSockets: "Sockets actifs",
      currentSnapshot: "Instantané actuel",
      needsReview: "À vérifier",
      notTrusted: "Non approuvés",
      portDrift: "Port drift",
      nonStandard: "Non standard",
      trusted: "Approuvés",
      standardPorts: "Ports standard",
      tableRead: "Lecture",
      tcpTableRust: "TCP table · Rust",
      msUnit: "ms",
    },
    overview: {
      networkActivity: "Activité réseau",
      trace60s: "60 dernières s",
      signalDistribution: "Répartition des signaux",
      socketsCount: (n) => `${n} ${n <= 1 ? "socket" : "sockets"}`,
      standby: "Standby",
      chartMinus60s: "−60s",
      chartMinus30s: "−30s",
      chartNow: "NOW",
    },
    filters: {
      ALL: "Tout",
      UNKNOWN: "Inconnus",
      "PORT-DRIFT": "Port drift",
      LOCKED: "Approuvés",
      STANDBY: "Standby",
      NEW: "Nouveaux",
    },
    table: {
      title: "Connexions",
      colProcess: "Processus",
      colPid: "PID",
      colRemoteTarget: "Cible distante",
      colSockets: "Sockets",
      colState: "État",
      colSignal: "Signal",
      colPolicy: "Règle",
      noMatchesBadge: "AUCUN RÉSULTAT",
      noMatchesTitle: "Aucune connexion ne correspond",
      noMatchesBody: "Essayez un autre terme ou un autre filtre.",
    },
    inspector: {
      eyebrow: "DÉTAILS",
      title: "Inspecteur",
      hide: "Masquer l'inspecteur",
      restrictedNote: "Accès au chemin restreint. Lancez Beacon avec les droits appropriés.",
      connectionState: "ÉTAT DE CONNEXION",
      remoteEndpoint: "ENDPOINT DISTANT",
      localPort: "PORT LOCAL",
      socketCount: "SOCKETS",
      firstSeen: "PREMIÈRE VUE",
      lastSeen: "DERNIÈRE VUE",
      executablePath: "CHEMIN DE L'EXÉCUTABLE",
      pathUnavailable: "Chemin indisponible pour ce processus",
      removeTrust: "Retirer la confiance",
      trustProcess: "Approuver le processus",
      copyEndpoint: "Copier l'endpoint",
      emptyTitle: "Sélectionnez une connexion",
      emptyBody: "Choisissez une ligne pour inspecter le processus, l'endpoint, l'état et la règle.",
      liveSockets: "SOCKETS ACTIFS",
      scanLatency: "LATENCE DU SCAN",
    },
    history: {
      title: "HISTORIQUE DES CONNEXIONS",
      recordsCount: (n) => `${n} ${n <= 1 ? "ENTRÉE" : "ENTRÉES"}`,
      colProcess: "PROCESSUS",
      colRemoteTarget: "CIBLE DISTANTE",
      colSignal: "SIGNAL",
      colObservations: "OBSERVATIONS",
      colFirstSeen: "PREMIÈRE VUE",
      colLastSeen: "DERNIÈRE VUE",
      emptyBadge: "HISTORIQUE VIDE",
      emptyTitle: "L'historique apparaîtra ici",
      emptyBody: "Gardez la surveillance active pour constituer un historique local.",
    },
    trustPage: {
      title: "PROCESSUS APPROUVÉS",
      processesCount: (n) => `${n} PROCESSUS`,
      description: "Les noms de processus approuvés sont stockés localement pour le classificateur de signaux.",
      removeTrust: "Retirer",
      emptyBadge: "LISTE VIDE",
      emptyTitle: "Aucun processus approuvé",
      emptyBody: "Approuvez un processus depuis l'inspecteur de connexions.",
    },
    trustModal: {
      eyebrow: "WHITELIST PARTAGÉE AVEC CLI",
      title: (p) => `Approuver ${p} ?`,
      body: "Ajoute le nom du processus à la whitelist partagée. Le format actuel ne lie pas la confiance au chemin ou au hash.",
      executablePath: "Chemin de l'exécutable",
      unavailable: "Indisponible pour ce processus",
      signature: "Signature de code",
      sha256: "SHA-256",
      notChecked: "Non vérifié",
      previouslyObserved: "Déjà observé",
      yes: "Oui",
      no: "Non",
      cancel: "Annuler",
      confirm: "Approuver le processus",
    },
    toasts: {
      endpointCopied: "Endpoint copié",
      clipboardUnavailable: "Presse-papiers indisponible",
    },
    splash: {
      starting: "Démarrage du moniteur local",
    },
    settings: {
      title: "PARAMÈTRES",
      meta: "CONFIGURATION LOCALE",
      languageTitle: "Langue",
      languageDesc: "Choisissez la langue de l'interface Beacon Desktop",
      fullscreenTitle: "Mode plein écran",
      fullscreenDesc: (s) => `Afficher Beacon en plein écran (${s})`,
      updatesTitle: "Mises à jour",
      checking: "Vérification sur GitHub Releases...",
      upToDate: `Vous utilisez la dernière version (v${APP_VERSION})`,
      readyToInstall: (v) => `La version v${v} est prête à être installée`,
      downloading: "Téléchargement et installation...",
      checkErrorWithReason: (e) => `Erreur de vérification : ${e}`,
      checkErrorGeneric: "Impossible de vérifier les mises à jour pour l'instant",
      currentVersion: `Version actuelle v${APP_VERSION}`,
      checkNow: "Vérifier",
      checkingBtn: "Vérification...",
      winterTitle: "Mode hiver",
      winterDesc: "Neige légère et thème glacé (désactivé par défaut)",
      on: "Oui",
      off: "Non",
      scannerEngineTitle: "Moteur de scan",
      scannerEngineDesc: "Scanner natif de table TCP en Rust",
      historyStorageTitle: "Stockage de l'historique",
      historyStorageDesc: "Base SQLite locale dans le dossier Beacon",
      networkPrivacyTitle: "Confidentialité",
      networkPrivacyDesc: "Les données de connexion restent 100 % locales",
      localOnlyBadge: "LOCAL ONLY",
    },
  },
};

const SIGNAL_REASON_BY_LANG: Record<Exclude<Language, "en">, Record<string, string>> = {
  uk: {
    "Connection is not established": "З'єднання не встановлено",
    "Process is not in the local trust ledger": "Процес відсутній у локальному списку довірених",
    "Trusted process uses a non-standard remote port": "Довірений процес використовує нестандартний віддалений порт",
    "Trusted process uses a standard remote port": "Довірений процес використовує стандартний віддалений порт",
  },
  pl: {
    "Connection is not established": "Połączenie nie zostało nawiązane",
    "Process is not in the local trust ledger": "Proces nie znajduje się na lokalnej liście zaufanych",
    "Trusted process uses a non-standard remote port": "Zaufany proces korzysta z niestandardowego portu zdalnego",
    "Trusted process uses a standard remote port": "Zaufany proces korzysta ze standardowego portu zdalnego",
  },
  de: {
    "Connection is not established": "Verbindung ist nicht hergestellt",
    "Process is not in the local trust ledger": "Prozess steht nicht in der lokalen Vertrauensliste",
    "Trusted process uses a non-standard remote port": "Vertrauter Prozess nutzt einen nicht standardmäßigen Zielport",
    "Trusted process uses a standard remote port": "Vertrauter Prozess nutzt einen Standard-Zielport",
  },
  es: {
    "Connection is not established": "La conexión no está establecida",
    "Process is not in the local trust ledger": "El proceso no está en la lista local de confianza",
    "Trusted process uses a non-standard remote port": "Proceso confiable usando un puerto remoto no estándar",
    "Trusted process uses a standard remote port": "Proceso confiable usando un puerto remoto estándar",
  },
  fr: {
    "Connection is not established": "La connexion n'est pas établie",
    "Process is not in the local trust ledger": "Le processus n'est pas dans la liste locale de confiance",
    "Trusted process uses a non-standard remote port": "Processus approuvé utilisant un port distant non standard",
    "Trusted process uses a standard remote port": "Processus approuvé utilisant un port distant standard",
  },
};

export function translateSignal(signal: string, _lang: Language): string {
  return signal;
}

export function translatePolicy(policy: string, _lang: Language): string {
  return policy;
}

export function translateSignalReason(reason: string, lang: Language): string {
  if (lang === "en") return reason;
  return SIGNAL_REASON_BY_LANG[lang][reason] ?? reason;
}
