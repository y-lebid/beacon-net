<h1 align="center">
  <img src="assets/beacon-banner.png" alt="Beacon — видимість вихідних мережевих з’єднань" width="100%">
</h1>

<p align="center">
  <a href="https://github.com/y-lebid/beacon-net/releases/latest"><img src="https://img.shields.io/badge/Desktop-v1.0.3-4B89FF?style=flat-square&logo=rust&logoColor=white" alt="Desktop v1.0.3"></a>
  <a href="https://pypi.org/project/beacon-net/"><img src="https://img.shields.io/pypi/v/beacon-net?style=flat-square&label=CLI&color=3B82F6" alt="PyPI CLI"></a>
  <img src="https://img.shields.io/badge/UI-100%25%20Rust%20%28Leptos%20%2B%20Tauri%202%29-EA580C?style=flat-square" alt="100% Rust">
  <img src="https://img.shields.io/badge/%D0%9C%D0%BE%D0%B2%D0%B8-14%20%28CJK%20%D1%96%20RTL%29-10B981?style=flat-square" alt="14 мов">
  <img src="https://img.shields.io/badge/%D0%9F%D0%BB%D0%B0%D1%82%D1%84%D0%BE%D1%80%D0%BC%D0%B8-Windows%20%C2%B7%20Linux%20%C2%B7%20macOS-64748B?style=flat-square" alt="Windows, Linux, macOS">
  <a href="LICENSE"><img src="https://img.shields.io/badge/%D0%9B%D1%96%D1%86%D0%B5%D0%BD%D0%B7%D1%96%D1%8F-MIT-A855F7?style=flat-square" alt="MIT License"></a>
</p>

<p align="center">
  <a href="#встановлення"><b>Встановлення</b></a>
  &nbsp;·&nbsp;
  <a href="#термінальна-програма">Термінал</a>
  &nbsp;·&nbsp;
  <a href="#програма-для-компютера">Програма</a>
  &nbsp;·&nbsp;
  <a href="#розробка">Розробка</a>
  &nbsp;·&nbsp;
  <a href="https://github.com/y-lebid/beacon-net/discussions">Discussions</a>
  &nbsp;·&nbsp;
  <a href="README.md">English</a>
</p>

<p align="center">Дізнайтеся, до чого підключаються ваші програми.</p>

Beacon — локальний інструмент для перегляду вихідних мережевих з’єднань за процесом, адресою, портом і станом.

## Встановлення

Встановіть термінальний пакет із PyPI (рекомендовано через `pipx`):

```console
pipx install beacon-net
beacon
```

Або через `pip`:

```console
python -m pip install beacon-net
beacon
```

Виберіть рушій під час запуску Beacon:

```console
beacon --engine python
beacon --engine rust
```

За замовчуванням використовується `auto`: Rust, якщо встановлене нативне розширення, інакше Python. Для PyPI збираються нативні Rust-wheels для Windows і Linux на x64 та ARM64; pip автоматично вибирає сумісний пакет. Під час встановлення з вихідного коду розширення збирається за допомогою Rust і maturin.

Для одноразових знімків або скриптів:

```console
beacon --once
beacon --json
beacon --history --json
```

## Термінальна програма

Beacon CLI (`v2.4.1`) — це швидкий термінальний інтерфейс у стилі Flagship Studio Dark із живим графіком активності, фільтрами сигналів, пошуком, reverse DNS і швидким керуванням довірою. У живому режимі натисніть клавішу `E`, щоб миттєво перемкнутися на нативний рушій **Rust** (або назад на **Python**) — Beacon одразу перезапустить сканування вибраним рушієм.

![Термінал Beacon — Live Radar TUI (перемикання на рушій Rust клавішею E)](assets/terminal.png)

## Програма для комп’ютера

Beacon Desktop (`v1.0.3`) — **100% нативна Rust-програма**, побудована на **Tauri 2** та **Leptos** (Rust → WebAssembly через Trunk), повністю без TypeScript, React і Node.js. Сканування сокетів, класифікація, список довіри, керування вікном, автооновлення й історія SQLite працюють у нативному Rust. Додаток підтримує **14 мов інтерфейсу** (англійська, українська, польська, німецька, іспанська, французька, італійська, португальська, турецька, спрощена китайська, японська, корейська, арабська з підтримкою RTL та гінді), тему Flagship Studio Dark і зимовий режим. Термінальний пакет залишається окремою програмою на Python.

![Beacon Desktop — Live Radar та інспектор з’єднання](assets/desktop.png)

Завантажуйте готові збірки на сторінці [GitHub Releases](https://github.com/y-lebid/beacon-net/releases/latest):

- **Windows (`x64` / `ARM64`):** інсталятор (`-setup.exe`) і портативна версія (`-portable.exe`)
- **Linux (`x64` / `ARM64`):** `.deb` та `.rpm` (рекомендовано для автоярлика та автооновлень), а також портативні `.AppImage` і `.tar.gz`
- **macOS (`Apple Silicon` / `Intel`):** образ `.dmg` (`Beacon-*-macos-arm64.dmg`, `Beacon-*-macos-x64.dmg`). Збірки мають ad-hoc підпис; якщо під час першого запуску Gatekeeper блокує програму, натисніть **Open Anyway** у **System Settings → Privacy & Security** (або виконайте `xattr -cr /Applications/Beacon.app`).

Для локального запуску потрібні Rust (із таргетом `wasm32-unknown-unknown`), `trunk` і `tauri-cli` (та WebView2 у Windows або WebKitGTK 4.1 у Linux):

```console
rustup target add wasm32-unknown-unknown
cargo install --locked trunk tauri-cli
cd desktop
cargo tauri dev
```

Збірка через `cargo tauri build` створює executable та інсталятор для Windows, AppImage, Debian (`.deb`) і RPM (`.rpm`) пакети для Linux, а також `.app` і `.dmg` для macOS. Пакування desktop-програми відокремлене від CLI та PyPI.

## Локальні дані

Список довіри й історія з’єднань зберігаються в `~/.beacon` (у Windows — `%USERPROFILE%\.beacon`). Beacon переглядає метадані сокетів, але не блокує трафік. Позначки сигналів допомагають аналізувати з’єднання, але не визначають наявність шкідливих програм.

## Розробка

```console
python -m pip install -e ".[dev]"
```

Вихідний код нативного сканера Rust розташовано в [`native/rust`](native/rust). Повний список параметрів CLI можна переглянути командою `beacon --help`.

## Ліцензія

MIT. Деталі — у файлі [LICENSE](LICENSE).
