# RYandexMusic for Android

Нативный клиент **Яндекс Музыки** для **Android** (Kotlin + Jetpack Compose + Material 3 + Media3 ExoPlayer) — **без WebView и Electron**.

## Возможности

- **Моя волна и 104 режима** — персональный поток (`/rotor/station/.../tracks`), все 104 пресета станций, станции из `/rotor/stations/dashboard`, автоподбор под стиль текущего трека и обратная связь (`radioStarted`, `trackStarted`, `trackFinished`, `skip`)
- **Живые тексты песен** — синхронизированные LRC-тексты через **LRCLIB** (с fallback на Яндекс `/tracks/{id}/supplement`), автопрокрутка и перемотка по тапу на строку
- **10-полосный эквалайзер и нормализация** — `32 Гц … 16 кГц`, `±12 дБ`, 6 пресетов (`Flat`, `Bass`, `Rock`, `Electronic`, `Vocal`, `Acoustic`), системный `LoudnessEnhancer` и перцептивная кривая громкости (`v^2.5`)
- **Фоновое воспроизведение и MediaSession** — сервис `PlaybackService` (`Media3 ExoPlayer`), управление с экрана блокировки, в шторке уведомлений и с Bluetooth-гарнитуры
- **Учёт Android-нюансов** — Audio Focus (звонки, навигация), пауза при отключении наушников (`setHandleAudioBecomingNoisy`), `WakeLock`, запрос `POST_NOTIFICATIONS` на Android 13+, Scoped Storage / SAF (`OpenDocument`) для локальных файлов, `enableEdgeToEdge()`, учёт `WindowInsets` и системной кнопки «Назад»
- **Коллекция, поиск, плейлисты и история** — загрузка всей коллекции чанками по 200 треков, поиск по трекам/артистам/альбомам, создание и удаление плейлистов, добавление треков, меню `⋮`, история «Недавно» (до 50 треков)
- **LRU-кэш треков** — до 500 МБ во внутреннем кэше приложения с вытеснением по времени последнего чтения и ручной очисткой
- **Темы оформления** — **«Графит»** и **«OLED чёрная»** + адаптивный градиент фона под доминантный цвет текущей обложки
- **Вход** — по коду через `ya.ru/device` или вставкой OAuth-токена / ссылки редиректа с `#access_token=`

## Сборка

Требуется JDK 17 и Android SDK (`compileSdk 36`, `targetSdk 35`, `minSdk 26`).

```powershell
cd ryandex-android
.\gradlew.bat assembleDebug
```

Готовый APK появится в `app/build/outputs/apk/debug/app-debug.apk`.

## Установка через ADB

```powershell
adb install -r app/build/outputs/apk/debug/app-debug.apk
```
