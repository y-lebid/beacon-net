<p align="left">
  <img src="assets/beacon-net-social-preview-v2.1.0.jpeg" alt="Beacon — Outbound Network Telemetry" width="100%">
</p>

# 🥓 Beacon

**Бачиш, куди стукає кожен процес на твоєму комп’ютері.**

Живий радар вихідних з’єднань для терміналу. Один погляд: який процес, куди, на якому порту і наскільки це варто уваги.

[![CI](https://github.com/y-lebid/beacon-net/actions/workflows/ci.yml/badge.svg)](https://github.com/y-lebid/beacon-net/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/y-lebid/beacon-net?label=Release&color=50fa7b)](https://github.com/y-lebid/beacon-net/releases)
[![PyPI](https://img.shields.io/pypi/v/beacon-net?label=PyPI&color=8be9fd)](https://pypi.org/project/beacon-net/)
[![License](https://img.shields.io/github/license/y-lebid/beacon-net?label=License&color=bd93f9)](./LICENSE)
[![Stars](https://img.shields.io/github/stars/y-lebid/beacon-net?style=flat&logo=github&label=Stars&color=ffb86c)](https://github.com/y-lebid/beacon-net/stargazers)

**[English](README.md) · Українська**

<!-- TODO: GIF TUI, 1–2 секунди, з перемиканням вкладок і підсвіченим рядком.
     Коли файл з’явиться, розкоментуй:
<p align="left"><img src="assets/tui-live.gif" alt="Beacon TUI" width="100%"></p>
-->

---

![Features](https://img.shields.io/badge/-FEATURES-ff5555?style=for-the-badge)

- 🔴 **Живий радар.** Назва процесу, PID, віддалений вузол, порт і стан сокета в одному вікні.
- 🟣 **Групування.** Повторювані сокети одного процесу з тією самою ціллю зводяться в один рядок з лічильником `x N`.
- 🔵 **Фоновий зворотний DNS.** Неблокуючі PTR-запити з кешем і приблизним визначенням провайдера.
- 🟢 **Історія SQLite.** Спостереження зберігаються локально. Цілі, які Beacon бачить уперше, позначаються тегом `NEW`.
- 🟡 **Список довіри.** Натисни `T`, щоб додати процес до довірених або прибрати його.

---

![Roast levels](https://img.shields.io/badge/-ROAST_LEVELS-ffb86c?style=for-the-badge)

| Рівень | Умова | Значення |
| :--- | :--- | :--- |
| 🔴 `BURNT` | Недовірений процес, `ESTABLISHED` | Активне зовнішнє з’єднання поза списком довіри |
| 🟡 `CRISPY` | Довірений процес, нестандартний порт, `ESTABLISHED` | Довірений процес використовує незвичний порт |
| 🟢 `SIZZLING` | Довірений процес, порт `80` / `443` / `53`, `ESTABLISHED` | Типова веб- або DNS-активність |
| ⚪ `RAW` | Стан сокета не `ESTABLISHED` | Тимчасовий, очікувальний або залишковий стан |

Повні правила класифікації: [docs/roast-levels.md](docs/roast-levels.md)

> [!WARNING]
> Рівні roast — це **евристика, а не вердикт про шкідливість**. `BURNT` означає лише, що недовірений процес має активне з’єднання. Це не значить, що процес шкідливий. Перш ніж щось робити, перевір його сам: подивись шлях до виконуваного файлу в інспекторі.
>
> Beacon не є антивірусом і нічого не блокує.

---

![Architecture](https://img.shields.io/badge/-ARCHITECTURE-f1fa8c?style=for-the-badge)

```mermaid
flowchart TB
  SOCK["Сокети ОС · psutil"] --> MON["Монітор<br/>фільтрація · групування · класифікація"]
  TRUST["Список довіри"] --> MON
  MON --> DNS["Фоновий PTR-запит"]
  DNS --> MON
  MON --> DB["Історія SQLite"]
  MON --> TUI["Термінальний TUI"]
  MON --> API["Локальний веб-API"]
  DB --> API
  API --> WEB["Вебпанель у браузері"]
  WEB -. за запитом .-> EXT["WHOIS / RDAP"]

  classDef core fill:#1c2333,stroke:#58a6ff,color:#e6edf3
  classDef store fill:#11141d,stroke:#50fa7b,color:#e6edf3
  classDef ui fill:#11141d,stroke:#8be9fd,color:#e6edf3
  classDef ext fill:#1f1212,stroke:#ff5555,color:#e6edf3
  class MON core
  class DB,TRUST store
  class TUI,WEB ui
  class EXT ext
```

- **Монітор.** Збирає публічні мережеві сокети, групує повторювані цілі та визначає рівень roast.
- **Локальні дані.** Список довіри та історія SQLite лишаються на пристрої.
- **Інтерфейси.** TUI показує поточний стан, вебпанель додає історію та деталі. WHOIS/RDAP відкривається лише за твоїм запитом.

---

![Install](https://img.shields.io/badge/-INSTALL-50fa7b?style=for-the-badge)

Для PyPI і вихідного коду потрібен Python **3.10 або новіший**.

**PyPI (CLI/TUI):**

```bash
python -m pip install beacon-net
```

<details>
<summary><b>🟢 Готові бінарні збірки (CLI та вебпанель)</b></summary>

Завантаж збірку для своєї платформи та `SHA256SUMS.txt` зі сторінки [Releases](https://github.com/y-lebid/beacon-net/releases), потім перевір контрольну суму.

```bash
# Linux
sha256sum -c SHA256SUMS.txt
```

```powershell
# Windows PowerShell: порівняй результат із записом у SHA256SUMS.txt
Get-FileHash .\beacon-windows-x64.exe -Algorithm SHA256
```

</details>

<details>
<summary><b>🔵 Вихідний код з вебпанеллю</b></summary>

```bash
git clone https://github.com/y-lebid/beacon-net.git
cd beacon-net
python -m venv .venv

# Linux / macOS
source .venv/bin/activate
python -m pip install -e ".[web]"
```

```powershell
# Windows PowerShell
.venv\Scripts\Activate.ps1
python -m pip install -e ".[web]"
```

</details>

---

![Run](https://img.shields.io/badge/-RUN-8be9fd?style=for-the-badge)

```bash
beacon                  # інтерактивний монітор
beacon --interval 2     # скан кожні 2 секунди
beacon --top 50         # обмежити кількість рядків за скан
beacon --no-dns         # вимкнути зворотний DNS
beacon --history        # вивести історію SQLite і завершити роботу
beacon --clear-history  # очистити історію і завершити роботу
beacon --version        # показати версію
```

<details>
<summary><b>⌨️ Гарячі клавіші TUI</b></summary>

| Клавіша | Дія |
| :--- | :--- |
| `↑` / `↓` | Вибрати рядок |
| `Enter` | Відкрити або закрити інспектор сокета |
| `T` | Довірити процес або зняти довіру |
| `F` | Перемкнути фільтр roast |
| `/` | Пошук за процесом, IP або хостом |
| `Tab` або `1` `2` `3` | Перемикання вкладок: Live, History, Whitelist |
| `Space` | Пауза або продовження сканування |
| `Esc` | Закрити інспектор, завершити пошук або очистити запит |
| `Q` | Вийти |

</details>

**Вебпанель** (після встановлення з вихідного коду з `[web]`):

```bash
python -c "from beacon.web.app import run_web_dashboard; run_web_dashboard()"
```

---

![Privacy](https://img.shields.io/badge/-PRIVACY-bd93f9?style=for-the-badge)

- 🟪 Список довіри та історія зберігаються в `~/.beacon` (`%USERPROFILE%\.beacon` у Windows).
- 🟪 Вебсервер слухає лише `127.0.0.1` і використовує окремий токен для кожного сеансу.
- 🟪 Зворотний DNS працює у фоні. Зовнішній пошук WHOIS/RDAP відкривається лише за твоїм вибором.

---

![Docs](https://img.shields.io/badge/-DOCS-8b949e?style=for-the-badge)

- [Правила рівнів roast](docs/roast-levels.md)
- [Нотатки релізу v2.1.0](docs/releases/v2.1.0.md)
- [Посібник користувача v2.0.0rc1 (UK)](docs/beacon-v2.0.0rc1-uk.md)
- [User Guide v2.0.0rc1 (EN)](docs/beacon-v2.0.0rc1-en.md)
- [CHANGELOG.md](CHANGELOG.md)

---

> [!TIP]
> Знайшов баг або маєш ідею? [Створи issue](https://github.com/y-lebid/beacon-net/issues/new). Підтримати проєкт можна через [Monobank](https://send.monobank.ua/jar/9pR25PQ1MV), а зірка на [GitHub](https://github.com/y-lebid/beacon-net/stargazers) теж допомагає.
