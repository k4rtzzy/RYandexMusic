# RYandexMusic

Лёгкий нативный клиент **Яндекс Музыки** для **Windows, Linux и Android** — **без Electron, без Chromium и без WebView**.

| Оригинал (Electron) | RYandexMusic Desktop (Rust) | RYandexMusic Android (Kotlin + Compose) |
|---|---|---|
| ~350 МБ на диске | **~6.5 МБ** (Windows) / **~3.3–4.2 МБ** (Linux `.deb` / `.tar.gz`) | **~22 МБ** debug APK (`minSdk 26`, `targetSdk 35`) |
| Встроенный Chromium + Node.js | Нативный GPU-рендеринг `eframe` / `egui` | Нативный Jetpack Compose + Material 3 |
| Отдельный браузерный процесс | Прямой клиент `reqwest` (`rustls-tls`) + `rodio` / `symphonia` | OkHttp + Media3 ExoPlayer (`MediaSessionService`) |

> **Платформы:** Windows 10/11 (x64), Linux (x86_64, X11 / Wayland) и Android 8.0+ (API 26+).  
> **Отказ от ответственности:** неофициальный клиент. Не связан с Яндексом. Воспроизводятся только незашифрованные потоки, доступные вашему аккаунту; DRM не обходится. Выгрузка отдельных MP3-файлов вне приложения не поддерживается.

## Скачать

Готовые сборки публикуются в [GitHub Releases](https://github.com/k4rtzzy/RYandexMusic/releases/latest):

- **Windows (x64):** `RYandexMusic-Setup.exe` — автономный установщик без прав администратора
- **Linux (Ubuntu / Debian / Kali / Mint):** `RYandexMusic-Linux-x86_64.deb` — `sudo apt install ./RYandexMusic-Linux-x86_64.deb`
- **Linux (универсальный архив):** `RYandexMusic-Linux-x86_64.tar.gz` — распакуйте и запустите `./install.sh` (устанавливает в `~/.local/bin` без root)
- **Android (8.0+):** `RYandexMusic-Android.apk` — нативный APK с фоновым воспроизведением (`Media3 ExoPlayer`), экраном блокировки, эквалайзером и всеми 104 режимами «Моей волны»

## Возможности

- **Моя волна и 104 режима** — бесконечный поток (`/rotor/station/.../tracks`) с обратной связью (`radioStarted`, `trackStarted`, `trackFinished`, `skip`), `batchId`, `timestamp`, официальными режимами **«Любимое» / «Незнакомое» / «Популярное»** (`settings2` diversity), персональными станциями из `/rotor/stations/dashboard` и **плавной каруселью из 104 пресетов**, автоматически подбираемых под стиль текущего трека
- **Живые тексты песен** — синхронизированные LRC-тексты через **LRCLIB** (с fallback на Яндекс `/tracks/{id}/supplement`); активная строка подсвечивается и прокручивается, клик/тап по любой строке перематывает трек
- **10-полосный эквалайзер и звук** — `32 Гц … 16 кГц`, `±12 дБ`, пресеты (`Flat`, `Bass`, `Rock`, `Electronic`, `Vocal`, `Acoustic`) и нормализация громкости (biquad-фильтры + лимитер на Desktop, системные `Equalizer` / `LoudnessEnhancer` на Android)
- **Системная интеграция:**
  - **Windows:** SMTC (оверлей, **Wallpaper Engine**, Lively Wallpaper, Rainmeter), трей и Discord Rich Presence (Named Pipe)
  - **Linux:** MPRIS2 (D-Bus / `zbus`: `playerctl`, Waybar, KDE/GNOME), трей (GTK3 / AppIndicator) и Discord Rich Presence (Unix-сокет, включая Flatpak и Snap)
  - **Android:** `MediaSessionService` (фон, экран блокировки, шторка уведомлений, Bluetooth/гарнитура), Audio Focus (звонки/навигация), пауза при отключении наушников, `WakeLock`, Android 13+ `POST_NOTIFICATIONS`, Scoped Storage / SAF (`OpenDocument`) и edge-to-edge UI
- **Полная коллекция, поиск, плейлисты и история** — загрузка всей коллекции без лимита (чанками по 200 треков), поиск по трекам/артистам/альбомам, создание/удаление плейлистов, меню `⋮` на треках, локальная история «Недавно» (до 50 треков) и воспроизведение локальных файлов
- **Умный LRU-кэш треков** на диске (`%LOCALAPPDATA%\ryandex-native\cache` на Windows, `~/.cache/ryandex-native/cache` на Linux или внутренний `cacheDir` на Android, лимит 500 МБ, вытеснение по времени последнего прослушивания + ручная очистка)
- **Ограниченный кэш обложек** в памяти (до 250 текстур на Desktop / 20% RAM + 64 МБ на диске через Coil на Android)
- **Темы оформления и настройки** — темы **«Графит»** и **«OLED чёрная»**, отображение текущей версии (`v0.5.4`), проверка и **автоматическая установка обновлений прямо из приложения**
- **Плавный градиент фона** — адаптированный под приглушённый доминантный цвет текущей обложки
- **Перцептивная регулировка громкости** (`v^2.5`) и шкала громкости прямо на экране «Моя волна»
- **Горячие клавиши в окне (Desktop):** `Space` (пауза), `←`/`→` (перемотка ±5 с), `↑`/`↓` (громкость ±5%), `M` (mute), `Ctrl+F` (поиск)
- **Удобный вход** — по коду через `ya.ru/device` или вставкой OAuth-токена / ссылки редиректа с `#access_token=`

## Структура репозитория

```text
ryandex-native/      # Нативный Desktop-клиент (Rust: eframe/egui, reqwest, rodio, symphonia, souvlaki)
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
ryandex-android/     # Нативный Android-клиент (Kotlin, Jetpack Compose, Material 3, Media3 ExoPlayer)
  app/src/main/kotlin/com/ryandexmusic/app/
    data/            # YandexMusicApi, Stations (104 режима), LyricsApi, TrackCache, ConfigStore, Updater
    playback/        # PlaybackService (MediaSessionService), AudioEffectsController (EQ + LoudnessEnhancer)
    ui/              # WaveScreen, Search/Collection/Lyrics/Account Screens, Components, Theme, MusicViewModel
    MainActivity.kt  # Edge-to-edge UI, POST_NOTIFICATIONS, SAF OpenDocument, BackHandler
packaging/linux/     # Скрипты сборки (.tar.gz / .deb), .desktop и пользовательский install.sh
ryandex-installer/   # Автономный однофайловый установщик RYandexMusic-Setup.exe (Rust + Win32)
```

## Сборка из исходников

### Windows (x64)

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

### Linux (x86_64)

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

На Linux клиент использует **MPRIS2 (D-Bus)** через `souvlaki` (`use_zbus`), **Discord Rich Presence** через Unix-сокет (`$XDG_RUNTIME_DIR/discord-ipc-*`, включая Flatpak/Snap), системный трей через `tray-icon` + GTK3 / AppIndicator и пути XDG (`~/.config/ryandex-native/config.json`, `~/.cache/ryandex-native/cache`).

### Android (API 26+)

Требуется JDK 17 и Android SDK (`compileSdk 36`, `targetSdk 35`, `minSdk 26`). Подробнее — в [ryandex-android/README.md](ryandex-android/README.md).

```powershell
cd ryandex-android
.\gradlew.bat assembleDebug
# Установка на устройство/эмулятор
adb install -r app/build/outputs/apk/debug/app-debug.apk
```

## Безопасность и приватность

- OAuth-токен хранится **только локально**: `%APPDATA%\ryandex-native\config.json` (Windows), `~/.config/ryandex-native/config.json` (Linux) или приватные `SharedPreferences` приложения (Android).
- Токен не логируется и не встраивается в бинарники, установщик или APK.
- Бинарные файлы (`*.exe`, `*.deb`, `*.tar.gz`, `*.apk`, `*.aab`), локальные логи и пользовательские данные исключены из репозитория через `.gitignore`.

## Авторы

- **[@k4rtzzy](https://github.com/k4rtzzy)** — идея, тестирование, дизайн-направление и публикация
- **Google Gemini ([Antigravity](https://github.com/google-antigravity))** — реверс-инжиниринг Electron-оболочки, архитектура и разработка на Rust и Android (Kotlin / Compose)

## Лицензия

[MIT](LICENSE)
