<h1 align="center">
  <img src="assets/beacon-banner.png" alt="Beacon — видимість вихідних мережевих з’єднань" width="100%">
</h1>

<p align="center">
  <a href="#встановлення"><b>Встановлення</b></a>
  &nbsp;·&nbsp;
  <a href="#перемикання-рушія">Рушії</a>
  &nbsp;·&nbsp;
  <a href="#програма-для-компютера">Програма</a>
  &nbsp;·&nbsp;
  <a href="#розробка">Розробка</a>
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

## Перемикання рушія

У живому термінальному інтерфейсі натисніть `E`, щоб перемкнутися між Python і Rust. Після перемикання Beacon одразу запускає сканування вибраним рушієм. Для Rust потрібне нативне розширення.

![Перемикання рушіїв Python і Rust у терміналі Beacon; IP-адреси приховано](assets/engine-switch-python-rust.gif)

## Програма для комп’ютера

Beacon Desktop — окрема програма з інтерфейсом React у Tauri 2. Сканування сокетів, класифікація, список довіри й історія SQLite працюють на Rust. Термінальний пакет залишається окремою програмою на Python.

![Beacon Desktop: live radar та інспектор з’єднання](assets/desktop.png)

Завантажуйте готові збірки на сторінці [GitHub Releases](https://github.com/y-lebid/beacon-net/releases/latest):

- **Windows (`x64` / `ARM64`):** інсталятор (`-setup.exe`) і портативна версія (`-portable.exe`)
- **Linux (`x64` / `ARM64`):** `.deb` та `.rpm` (рекомендовано для автоярлика та автооновлень), а також портативні `.AppImage` і `.tar.gz`
- **macOS (`Apple Silicon` / `Intel`):** образ `.dmg` (`Beacon-*-macos-arm64.dmg`, `Beacon-*-macos-x64.dmg`). Збірки мають ad-hoc підпис; якщо під час першого запуску Gatekeeper блокує програму, натисніть **Open Anyway** у **System Settings → Privacy & Security** (або виконайте `xattr -cr /Applications/Beacon.app`).

Для локального запуску потрібні Node.js LTS, Rust і WebView2 у Windows:

```console
cd desktop
npm install
npm run tauri dev
```

Збірка для Windows створює executable та інсталятор. Linux-збірка створює AppImage, Debian (`.deb`) та RPM (`.rpm`) пакети. macOS-збірка створює `.app` та `.dmg` інсталятори. Пакування desktop-програми відокремлене від CLI та PyPI.

## Локальні дані

Список довіри й історія з’єднань зберігаються в `~/.beacon` (у Windows — `%USERPROFILE%\.beacon`). Beacon переглядає метадані сокетів, але не блокує трафік. Позначки сигналів допомагають аналізувати з’єднання, але не визначають наявність шкідливих програм.

## Розробка

```console
python -m pip install -e ".[dev]"
```

Вихідний код нативного сканера Rust розташовано в [`native/rust`](native/rust). Повний список параметрів CLI можна переглянути командою `beacon --help`.

## Ліцензія

MIT. Деталі — у файлі [LICENSE](LICENSE).
