# Beacon

[![CI](https://github.com/y-lebid/beacon-net/actions/workflows/ci.yml/badge.svg)](https://github.com/y-lebid/beacon-net/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/y-lebid/beacon-net?label=Release)](https://github.com/y-lebid/beacon-net/releases)
[![License](https://img.shields.io/github/license/y-lebid/beacon-net?label=License&color=7CC4B0)](./LICENSE)
[![Stars](https://img.shields.io/github/stars/y-lebid/beacon-net?style=flat&logo=github&label=Stars)](https://github.com/y-lebid/beacon-net/stargazers)
[![Report Bug](https://img.shields.io/badge/Report-a%20bug-2ea44f?logo=github)](https://github.com/y-lebid/beacon-net/issues/new)
[![Monobank](https://img.shields.io/badge/Monobank-Donate%20🐈‍⬛-000000?style=flat&labelColor=1D2026&color=FA5255)](https://send.monobank.ua/jar/9pR25PQ1MV)

[English](README.md) · **Українська**

Beacon — локальний монітор мережі, який показує, які процеси підключаються до публічних інтернет-вузлів. Версія `2.0.0` включає термінальний монітор, локальну вебпанель, фоновий зворотний DNS і журнал з’єднань у SQLite.

Пакет у PyPI (`beacon-net`) містить лише термінальний CLI. Вебпанель доступна після встановлення з вихідного коду з додатковою групою `[web]`, а також у готових бінарних збірках GitHub.

### Документація

- [Посібник користувача українською (PDF)](docs/beacon-v2.0.0rc1-uk.pdf)
- [English user guide (PDF)](docs/beacon-v2.0.0rc1-en.pdf)
- [Джерело українського посібника](docs/beacon-v2.0.0rc1-uk.md) · [English source](docs/beacon-v2.0.0rc1-en.md)
- [Правила рівнів roast](docs/roast-levels.md)

## Панель

![Вебпанель Beacon 2.0 з мережевою телеметрією, рівнями roast і деталями процесу](assets/web-dashboard.png)

*Актуальна панель Beacon. Адреси віддалених вузлів на зображенні розмиті.*

Також доступний термінальний інтерфейс:

![Термінальна панель Beacon зі згрупованими з’єднаннями та рівнями roast](assets/preview.png)

Анімований приклад використовує демонстраційні дані:

![Демонстраційна анімація панелі Beacon](assets/demo.gif)

## Можливості

- Моніторинг публічних IPv4- та IPv6-з’єднань із назвою процесу, віддаленим вузлом, портом і станом сокета.
- Групування однакових сокетів; оновлення термінальної або вебпанелі раз на секунду за замовчуванням.
- Перегляд деталей з’єднання у вебпанелі: шлях до виконуваного файлу, локальний порт і час першого запису в історії. Можна скопіювати IP або відкрити зовнішній пошук WHOIS/RDAP.
- Фонове визначення зворотного DNS із кешем обмеженого розміру. Якщо PTR-запис відповідає відомим доменам, панель розпізнає Google, Cloudflare, Discord і Microsoft.
- Класифікація з’єднань як `RAW`, `SIZZLING`, `CRISPY` або `BURNT` за станом сокета, довірою до процесу та портом призначення ([деталі класифікації](docs/roast-levels.md)).
- Збереження історії з’єднань у локальній базі SQLite та фільтри нових і підозрілих вузлів.
- Керування списком довірених процесів у панелі або через CLI.

Зворотний DNS залежить від мережевого DNS-резолвера та наявності PTR-запису. Позначки провайдерів — це приблизне зіставлення доменного імені, а не підтвердження власника чи безпечності вузла. WHOIS/RDAP відкривається зовнішнім сервісом лише після вибору цієї дії.

## Архітектура

```mermaid
flowchart LR
  OS["Сокети ОС (psutil)"] --> MON["NetworkMonitor"]
  WL["whitelist.json"] --> MON
  MON -->|"Публічні IPv4 / IPv6 + Roast-рівень"| DB["history.db (SQLite)"]
  MON -->|"Фоновий PTR"| DNS["Кеш зворотного DNS"]
  DNS --> MON
  MON -->|"Rich Live UI"| CLI["Термінальний CLI (beacon)"]
  MON -->|"WebSocket /ws + REST /api"| WEB["FastAPI 127.0.0.1:8765"]
  WEB -->|"Токен сесії"| UI["Вебпанель (Браузер)"]
```

## Встановлення

### Пакет PyPI

Встановіть термінальну версію командою:

```bash
pip install beacon-net
```

### Готові бінарні файли

Коли файли релізу будуть опубліковані, завантажте відповідний бінарний файл і `SHA256SUMS.txt` зі сторінки [GitHub Releases](https://github.com/y-lebid/beacon-net/releases). Збірки доступні для Windows x64/ARM64 та Linux x64/ARM64. У Windows запустіть `beacon.bat`; у Linux розпакуйте архів і запустіть `./beacon`.

Перевірка завантажених файлів за контрольними сумами:

```bash
sha256sum -c SHA256SUMS.txt
```

У Windows обчисліть хеш PowerShell і порівняйте його з відповідним записом у файлі контрольних сум:

```powershell
Get-FileHash .\beacon-windows-x64.exe -Algorithm SHA256
```

### Встановлення з вихідного коду (з вебпанеллю)

Потрібен Python версії 3.10 або новішої.

```bash
git clone https://github.com/y-lebid/beacon-net.git
cd beacon-net
git checkout v2.0.0
python -m venv .venv
```

Активуйте середовище та встановіть залежності вебпанелі:

```bash
# Linux / macOS
source .venv/bin/activate

# Windows PowerShell
.venv\Scripts\Activate.ps1

python -m pip install -e ".[web]"
```

## Запуск

Запустити термінальний монітор:

```bash
beacon
```

Запустити локальну вебпанель за адресою `http://127.0.0.1:8765`:

```bash
beacon --web
```

Змінити інтервал оновлення або порт вебпанелі:

```bash
beacon --interval 2
beacon --web --port 9000
```

Інші команди CLI:

```bash
beacon --version
beacon --whitelist
beacon --trust ExampleApp.exe
beacon --history --limit 100
beacon --history --suspicious
```

`--suspicious` показує записи історії з рівнями `BURNT` і `CRISPY`. `--limit` має бути додатним числом; стандартне значення — 30.

Вебсервер прив’язаний до `127.0.0.1` і призначений для локального використання. Доступ до API панелі та WebSocket захищений токеном поточного запуску.

## Дані та приватність

Beacon зберігає список довіри й історію в `~/.beacon` (у Windows — `%USERPROFILE%\.beacon`). У POSIX-системах програма встановлює доступ лише власнику каталогу та файлів і перевіряє захищені шляхи на символічні посилання. У Windows доступ визначається правами користувача й ACL каталогу.

Історія залишається в локальній базі SQLite, якщо користувач окремо не відкриє зовнішній сервіс пошуку. Кількість спостережень накопичує кількість сокетів між скануваннями; це не кількість унікальних TCP-сеансів. Для перегляду сокетів захищених процесів можуть знадобитися підвищені права. Без доступу такий процес може відображатися як обмежений або невідомий.

## Бета-версія сторінок статусу

Окремі заставки паузи й помилок є експериментальними та вимкнені за замовчуванням. Звичайна панель залишається стандартним режимом. Щоб увімкнути попередній перегляд у PowerShell, перед запуском Beacon встановіть `BEACON_STATUS_BETA=1`. Інструкція: [бета сторінок статусу](beta/status-pages/README.md).

## Розробка

Встановлення залежностей для розробки й вебпанелі:

```bash
python -m pip install -e ".[dev,web]"
```

PDF-посібники створюються з Markdown-командою `python scripts/build_user_guides.py` (потрібен Chrome, Chromium або Edge).

Лише для підготовки релізу власником проєкту: `python scripts/build_cli_dist.py` створює термінальні артефакти PyPI у `dist/pypi-cli/`. Користувачам не потрібно збирати ці файли — після публікації пакет встановлюється через pip.

Локальний запуск автоматизованих перевірок: `pytest -v`. GitHub Actions запускає набір перевірок на Python 3.10–3.14, а також Bandit і `pip-audit`. Релізні збірки створюються для Windows і Linux x64/ARM64 з тегів версій.

## Статус версії

`2.0.0` — стабільний реліз Beacon 2.0. Повний список змін дивіться в [CHANGELOG.md](CHANGELOG.md). Будемо раді відгукам і повідомленням про помилки.
