![Beacon — Outbound Network Telemetry](assets/beacon-net-social-preview-v2.1.0.jpeg)

# Beacon

[![CI](https://github.com/y-lebid/beacon-net/actions/workflows/ci.yml/badge.svg)](https://github.com/y-lebid/beacon-net/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/y-lebid/beacon-net?label=Release)](https://github.com/y-lebid/beacon-net/releases)
[![PyPI](https://img.shields.io/pypi/v/beacon-net?label=PyPI)](https://pypi.org/project/beacon-net/)
[![License](https://img.shields.io/github/license/y-lebid/beacon-net?label=License&color=7CC4B0)](./LICENSE)
[![Stars](https://img.shields.io/github/stars/y-lebid/beacon-net?style=flat&logo=github&label=Stars)](https://github.com/y-lebid/beacon-net/stargazers)
[![Report Bug](https://img.shields.io/badge/Report-a%20bug-2ea44f?logo=github)](https://github.com/y-lebid/beacon-net/issues/new)
[![Monobank](https://img.shields.io/badge/Monobank-Donate%20🐈‍⬛-000000?style=flat&labelColor=1D2026&color=FA5255)](https://send.monobank.ua/jar/9pR25PQ1MV)

[English](README.md) · **Українська**

**Beacon** — локальний монітор вихідної мережевої активності. Він показує процеси, що підключаються до публічних вузлів IPv4 та IPv6, групує повторювані сокети, у фоновому режимі визначає зворотний DNS, класифікує з’єднання за рівнями `roast` і зберігає активність у локальній базі SQLite.

> [!NOTE]
> Пакет `beacon-net` на PyPI надає термінальний інтерфейс (CLI/TUI). Локальна вебпанель доступна при встановленні з вихідного коду з додатковою групою `[web]` або в бінарних збірках зі сторінки релізів.

## Можливості

- **Моніторинг у реальному часі:** назва процесу, PID, віддалений вузол, порт і стан сокета.
- **Групування сокетів:** об’єднання повторюваних з’єднань того самого процесу з тією самою ціллю.
- **Фоновий зворотний DNS:** неблокуючі PTR-запити з кешем і приблизним визначенням відомих провайдерів.
- **Інтерактивний термінальний інтерфейс і вебпанель:** перегляд активних з’єднань, історії та списку довіри; деталі сокетів і керування довірою.
- **Історія SQLite:** збереження спостережень і виявлення цілей, уперше побачених Beacon.

### Рівні класифікації (Roast Levels)

| Рівень | Умова | Значення |
| :--- | :--- | :--- |
| `RAW` | Стан сокета не `ESTABLISHED` | Тимчасовий, очікувальний або залишковий стан сокета |
| `SIZZLING` | Довірений процес, порт `80` / `443` / `53`, `ESTABLISHED` | Типова веб- або DNS-активність |
| `CRISPY` | Довірений процес, інший порт, `ESTABLISHED` | Довірений процес використовує нестандартний порт |
| `BURNT` | Недовірений процес, `ESTABLISHED` | Активне зовнішнє з’єднання поза списком довіри |

Правила класифікації докладніше описано в [docs/roast-levels.md](docs/roast-levels.md).

## Архітектура

```mermaid
flowchart TB
  subgraph OS["Операційна система та мережа"]
    SOCK["Сокети ОС (psutil.net_connections)"]
    PTR["Фоновий PTR-резолвер"]
    EXT["Зовнішній WHOIS / RDAP (за запитом)"]
  end

  subgraph CORE["Ядро Beacon (src/beacon)"]
    MON["NetworkMonitor: публічні IP, групування, roast"]
    CFG["Список довірених процесів"]
    SEC["Захищені локальні шляхи"]
    DB["ConnectionHistoryDB (SQLite WAL)"]
  end

  subgraph UI["Інтерфейси користувача"]
    TUI["Термінальний TUI"]
    WEB["FastAPI на 127.0.0.1:8765"]
    BROWSER["Вебпанель"]
  end

  SOCK --> MON
  MON -->|"Асинхронний пошук IP"| PTR
  PTR -->|"Hostname та провайдер"| MON
  CFG --> MON
  SEC --> CFG
  SEC --> DB
  MON -->|"Спостереження"| DB
  MON --> TUI
  DB -->|"Історія та NEW-позначки"| TUI
  CFG <-->|"Довірити / скасувати довіру"| TUI
  MON --> WEB
  DB -->|"API історії"| WEB
  CFG <-->|"API з токеном сесії"| WEB
  WEB <-->|"WebSocket і JSON API"| BROWSER
  BROWSER -.->|"Необов’язковий пошук"| EXT
```

- **Монітор:** збирає публічні мережеві сокети, групує повторювані цілі та визначає рівень `roast`.
- **Локальні дані:** список довіри й історія SQLite залишаються на пристрої; для захищених шляхів застосовуються обмежені права доступу, де це підтримується.
- **Інтерфейси:** термінальний TUI та додаткова локальна вебпанель показують поточні знімки й історію. Зовнішній WHOIS/RDAP відкривається лише за запитом користувача.

## Встановлення

Для встановлення пакета або з вихідного коду потрібен Python **3.10 або новішої версії**.

### Пакет PyPI (CLI/TUI)

```bash
python -m pip install beacon-net
```

### Готові бінарні збірки (CLI та вебпанель)

Завантажте збірку для своєї платформи та `SHA256SUMS.txt` зі сторінки [GitHub Releases](https://github.com/y-lebid/beacon-net/releases). Перед запуском перевірте контрольну суму:

```bash
# Linux
sha256sum -c SHA256SUMS.txt
```

```powershell
# Windows PowerShell: порівняйте результат із відповідним записом у SHA256SUMS.txt
Get-FileHash .\beacon-windows-x64.exe -Algorithm SHA256
```

### Встановлення з вихідного коду (з вебпанеллю)

```bash
git clone https://github.com/y-lebid/beacon-net.git
cd beacon-net
python -m venv .venv
```

Активуйте віртуальне середовище та встановіть додаткову групу `[web]`:

```bash
# Linux / macOS
source .venv/bin/activate
python -m pip install -e ".[web]"
```

```powershell
# Windows PowerShell
.venv\Scripts\Activate.ps1
python -m pip install -e ".[web]"
```

## Запуск Beacon

Запустіть інтерактивний термінальний монітор:

```bash
beacon
```

Поширені параметри:

```bash
beacon --interval 2          # Сканувати кожні 2 секунди
beacon --top 50              # Обмежити кількість рядків за скан
beacon --no-dns              # Вимкнути зворотний DNS
beacon --history             # Вивести історію SQLite і завершити роботу
beacon --clear-history       # Очистити історію з’єднань і завершити роботу
beacon --version             # Показати версію
```

Після встановлення з вихідного коду з `[web]` запустіть локальну вебпанель:

```bash
python -c "from beacon.web.app import run_web_dashboard; run_web_dashboard()"
```

## Дані та приватність

- Список довіри й база історії зберігаються у `~/.beacon` (`%USERPROFILE%\.beacon` у Windows).
- Вебсервер прив’язаний до `127.0.0.1` і використовує токен для кожного сеансу.
- Зворотний DNS працює у фоновому режимі. Зовнішній пошук WHOIS/RDAP відкривається лише за вибором користувача.

## Документація

- [Правила рівнів roast](docs/roast-levels.md)
- [Посібник користувача v2.0.0rc1 (UK, Markdown)](docs/beacon-v2.0.0rc1-uk.md)
- [User Guide v2.0.0rc1 (EN, Markdown)](docs/beacon-v2.0.0rc1-en.md)
- [Нотатки релізу v2.1.0](docs/releases/v2.1.0.md)
- [CHANGELOG.md](CHANGELOG.md)
