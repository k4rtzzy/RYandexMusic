# RYandexMusic

Лёгкий нативный клиент **Яндекс Музыки** для **Windows и Linux**, написанный на **Rust** — **без Electron, без Chromium и без WebView2**.

| Оригинал (Electron) | RYandexMusic (Native Rust) |
|---|---|
| ~350 МБ на диске | **~6.5 МБ** (Windows) / **~3.3–4.2 МБ** (Linux `.deb` / `.tar.gz`) |
| Встроенный Chromium + Node.js | Нативный GPU-рендеринг `eframe` / `egui` + системные шрифты (Segoe UI / Noto Sans / DejaVu Sans) |
| Отдельный браузерный процесс | Прямой клиент `reqwest` (`rustls-tls`) + `rodio` / `symphonia` |

> **Платформы:** Windows 10/11 (x64) и Linux (x86_64, X11 / Wayland).  
> **Отказ от ответственности:** неофициальный клиент. Не связан с Яндексом. Воспроизводятся только незашифрованные потоки, доступные вашему аккаунту; DRM не обходится. Выгрузка отдельных MP3-файлов вне приложения не поддерживается.

## Скачать

Готовые сборки публикуются в [GitHub Releases](https://github.com/k4rtzzy/RYandexMusic/releases/latest):

- **Windows (x64):** `RYandexMusic-Setup.exe` — автономный установщик без прав администратора
- **Linux (Ubuntu / Debian / Kali / Mint):** `RYandexMusic-Linux-x86_64.deb` — `sudo apt install ./RYandexMusic-Linux-x86_64.deb`
- **Linux (универсальный архив):** `RYandexMusic-Linux-x86_64.tar.gz` — распакуйте и запустите `./install.sh` (устанавливает в `~/.local/bin` без root)

## Возможности

- **Моя волна и 104 режима** — бесконечный поток (`/rotor/station/.../tracks`) с обратной связью (`radioStarted`, `trackStarted`, `trackFinished`, `skip`), `batchId`, `timestamp`, персональными станциями из `/rotor/stations/dashboard` и **плавной каруселью из 104 пресетов** (3–5 видимых пилюль с прокруткой колесиком мыши и стрелками `‹` / `›`, автоматически подбираемых под стиль текущего трека)
- **Живые тексты песен** — синхронизированные LRC-тексты через **LRCLIB** (с fallback на Яндекс `/tracks/{id}/supplement`); активная строка подсвечивается и прокручивается, клик по любой строке перематывает трек
- **10-полосный эквалайзер и звук** — кастомные вертикальные ползунки, biquad-фильтры в реальном времени (`32 Гц … 16 кГц`, `±12 дБ`), пресеты (`Flat`, `Bass`, `Rock`, `Electronic`, `Vocal`, `Acoustic`), выбор устройства вывода и мягкий лимитер нормализации громкости
- **Системная интеграция (SMTC / MPRIS2) и Discord Rich Presence** — передаёт название, артиста, альбом, обложку, длительность и позицию в оверлей Windows (SMTC, **Wallpaper Engine**, Lively Wallpaper, Rainmeter), **MPRIS2 (D-Bus)** на Linux (`playerctl`, Waybar, KDE/GNOME) и Discord (Named Pipe на Windows / Unix-сокет на Linux, включая Flatpak и Snap)
- **Полная коллекция, поиск, плейлисты и история** — загрузка всей коллекции без лимита (чанками по 200 треков), создание/удаление плейлистов, плоское меню `⋮` на треках, локальная история «Недавно» (до 50 треков) и воспроизведение локальных файлов
- **Умный LRU-кэш треков** на диске (`%LOCALAPPDATA%\ryandex-native\cache` на Windows или `~/.cache/ryandex-native/cache` на Linux, лимит 500 МБ, вытеснение по времени последнего прослушивания + ручная очистка)
- **Ограниченный LRU-кэш обложек** в памяти (до 250 текстур, ленивая загрузка только видимых строк) и экономичный режим перерисовки в свёрнутом состоянии
- **Темы оформления и настройки** — темы **«Графит»** и **«OLED чёрная»**, отображение текущей версии (`v0.5.2`) и проверка обновлений на GitHub
- **Векторные иконки** — собственные линейные иконки через `egui::Painter` (без эмодзи и шрифтовых артефактов)
- **Плавный градиент фона** — GPU-текстура, адаптированная под приглушённый доминантный цвет текущей обложки
- **Перцептивная регулировка громкости** (`v^2.5`) и шкала громкости прямо на экране «Моя волна» и в нижней панели
- **Системный трей и автозакрытие зависших копий** при повторном запуске
- **Горячие клавиши в окне:** `Space` (пауза), `←`/`→` (перемотка ±5 с), `↑`/`↓` (громкость ±5%), `M` (mute), `Ctrl+F` (поиск)
- **Удобный вход** — по коду через `ya.ru/device` или вставкой OAuth-токена / ссылки редиректа с `#access_token=`

## Структура репозитория

```text
ryandex-native/      # Нативный клиент (eframe/egui, reqwest, rodio, symphonia, souvlaki, tray-icon)
  assets/            # Многоразмерная иконка приложения (icon.ico, icon_64.png, app.rc)
  src/
    api.rs           # Клиент Яндекс Музыки API (OAuth, поиск, плейлисты, Моя волна, Rotor dashboard, лайки)
    audio.rs         # Аудиодвижок rodio/symphonia + 10-полосный эквалайзер + кривая громкости v^2.5
    cache.rs         # LRU-кэш треков на диске (500 МБ)
    config.rs        # Локальный конфиг, темы, EQ и история прослушивания
    discord.rs       # Discord Rich Presence (Named Pipe на Windows, Unix-сокет на Linux)
    icons.rs         # Векторные иконки через egui::Painter
    lyrics.rs        # Парсер LRC и клиент LRCLIB
    media_keys.rs    # Резервный слушатель глобальных медиа-клавиш (Windows RegisterHotKey)
    smtc.rs          # Интеграция с Windows SMTC и Linux MPRIS2 (D-Bus / zbus)
    stations.rs      # 104 пресета станций «Моей волны» и подбор под текущий трек
    tray.rs          # Системный трей (Windows / Linux GTK3 + AppIndicator)
    updater.rs       # Проверка обновлений через GitHub Releases API
    main.rs          # UI, маршрутизация событий, горячие клавиши
packaging/linux/     # Скрипты сборки (.tar.gz / .deb), .desktop и пользовательский install.sh
ryandex-installer/   # Автономный однофайловый установщик RYandexMusic-Setup.exe (Rust + Win32)
```

## Сборка из исходников

Требуется Rust (`stable-x86_64-pc-windows-gnu` или `msvc`) и `windres` (при сборке через MinGW для встраивания `icon.ico`).

```powershell
# 1. Сборка клиента и прогон тестов
cd ryandex-native
cargo test
cargo build --release

# 2. (Опционально) сборка автономного установщика RYandexMusic-Setup.exe
cd ..\ryandex-installer
cargo build --release
```

Готовый `RYandexMusic-Setup.exe` устанавливает приложение в `%LOCALAPPDATA%\Programs\RYandexMusic` без прав администратора, создаёт ярлыки на Рабочем столе и в меню «Пуск» и регистрирует `Uninstall.exe` в параметрах Windows.

### Сборка и установка на Linux (x86_64)

```bash
# Ubuntu / Debian / Kali / Mint
sudo apt install pkg-config libasound2-dev libgtk-3-dev libayatana-appindicator3-dev \
  libxkbcommon-dev libwayland-dev libx11-dev libxcursor-dev libxrandr-dev libxi-dev libgl1-mesa-dev

# Сборка архива .tar.gz и/или .deb пакета
./packaging/linux/build-linux.sh
./packaging/linux/build-deb.sh

# Установка для текущего пользователя (без root) в ~/.local/bin + ярлык в меню приложений
./packaging/linux/install.sh
```

На Linux клиент использует:
- **MPRIS2 (D-Bus)** через `souvlaki` (`use_zbus`) — полная замена Windows SMTC (медиа-клавиши, `playerctl`, Waybar, KDE/GNOME оверлеи)
- **Discord Rich Presence** через Unix-сокет (`$XDG_RUNTIME_DIR/discord-ipc-*`, включая Flatpak/Snap)
- **Системный трей** через `tray-icon` + GTK3 / AppIndicator
- **Пути XDG:** конфиг в `~/.config/ryandex-native/config.json`, LRU-кэш треков в `~/.cache/ryandex-native/cache`

## Безопасность и приватность

- OAuth-токен хранится **только локально** в `%APPDATA%\ryandex-native\config.json` (Windows) или `~/.config/ryandex-native/config.json` (Linux).
- Токен не логируется и не встраивается в бинарники или установщик.
- Бинарные файлы `*.exe`, локальные логи и пользовательские данные исключены из репозитория через `.gitignore`.

## Авторы

- **[@k4rtzzy](https://github.com/k4rtzzy)** — идея, тестирование, дизайн-направление и публикация
- **Google Gemini ([Antigravity](https://github.com/google-antigravity))** — реверс-инжиниринг Electron-оболочки, архитектура и разработка на Rust

## Лицензия

[MIT](LICENSE)
