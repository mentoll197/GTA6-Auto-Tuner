# GTA6 Auto-Tuner v1.0.0

<p align="center">
  <img src="src-tauri/icons/icon.png" alt="GTA6 Auto-Tuner Logo" width="112" />
</p>

<p align="center">
  <strong>Десктопная утилита автооптимизации, диагностики фризов и замеров FPS для GTA VI на ПК (VODKA / LarpCity / Darner / GimzzyLarp / OceanDrive / Tequila).</strong><br/>
  Построена на <strong>Tauri 2.x (Rust + Vanilla TypeScript + GSAP)</strong> в стиле <em>APEX Telemetry Liquid Glass HUD</em>.
</p>

> ⚠️ **Дисклеймер / Disclaimer:** Это независимая open-source утилита для настройки конфигурации. Репозиторий и релиз **не содержат** файлов игры, ассетов, исполняемых файлов игры или проприетарных SDK.

---

## ✨ Возможности

### 1. Умный Тюнер (`Тюнер`)
- **Точное сканирование железа без 4 ГБ лимита WMI:**
  - **GPU & VRAM** — строго через Windows **DXGI** (`IDXGIAdapter1::GetDesc1` + `IDXGIAdapter3::QueryVideoMemoryInfo`), определение поддержки DLSS / FSR / XeSS.
  - **CPU & RAM** — модель, физические ядра / потоки, частота и доступная ОЗУ через `sysinfo`.
  - **Монитор** — разрешение, частота обновления (Hz) и проверка **HDR** через WinAPI / `IDXGIOutput6`.
- **Автопоиск портов и конфигов:** автоматически находит установленные порты **VODKA**, **LarpCity / Larp**, **Darner**, **GimzzyLarp**, **OceanDrive**, **Tequila** и актуальный `settings.ini`.
- **Умная авто-рекомендация под комплектующие:** сразу после скана анализирует GPU/VRAM/CPU/RAM и предлагает оптимальный пресет (**MAX FPS / BALANCED / QUALITY**), разрешение и режим генерации кадров.
- **Автомобильный SVG VRAM-тахометр и формула бюджета:**
  - Расчёт безопасного бюджета с учётом резерва ОС (`1228 MB`), двойного фреймбуфера (SDR 4 BPP / HDR 8 BPP) и `10%` overhead.
  - Автоподбор лимитов `--card-budget`, `--stream-budget` и профиля консоли (`series-s` / `series-x`) с синхронизацией скриптов запуска (`GTA6-VODKA.cmd` / `.vbs`).
- **Анти-гостинг на высокой скорости:** отключает `vrs_enabled`, `aim_vignette`, `motion_blur`, снижает `upscaler_sharpening` до `0.2` и по умолчанию держит `FSR Frame Generation = off` на картах без аппаратного DLSS-G (RTX 20/30, AMD), чтобы быстрые машины не двоились снизу экрана.
- **Запуск игры прямо из лаунчера (`▶ Играть` / `▶ Запустить игру`):**
  - Автоматически определяет и запускает точку входа твоего порта (`GTA6-VODKA.cmd`, `GTA6.cmd`, `GTA6-VODKA.vbs`, `vodka-launcher.exe`, `GTA6Launcher.exe`, `AmericasLauncher.exe`, `darner2.exe`, `darner.exe`, `oceandrive.exe`, `tequila.exe`, `bin\larp.exe` и др.) в отдельном независимом процессе — прямо после применения пресета.
- **Безопасное применение и откат в 1 клик:**
  - Сохраняет исходный порядок ключей и все комментарии `settings.ini`, очищает устаревшие ключи VODKA.
  - Перед каждой записью создаёт бэкап в `%APPDATA%\GTA6AutoTuner\backups\{timestamp}\` с автоматической ротацией последних 10 копий.

### 2. Диагност фризов и крашей (`Диагност`)
- Автоматически парсит `last-run.log` и `launch-error.log` (можно также открыть любой `.log` вручную).
- Считает фризы (`>65 ms`), пиковый и средний фреймтайм, гистограмму распределения (`65–100 ms` / `100–200 ms` / `200+ ms`), паузы Frame Generation, `WARN / ERROR` и устаревшие ключи.
- Распознаёт типовые сигнатуры сбоев (`DXGI_ERROR_DEVICE_REMOVED`, `Out of Memory`, ошибки `packs.rpf`, паники рантайма) и выводит понятные рекомендации.
- Таблица **Top Worst Hitches** (`copies_ms` / `copies_mb`) и кнопка **«Копировать отчёт»** для Discord / Telegram.

### 3. Сравнение FPS «До / После» (`До / После`)
- Сохраняет замеры с игрового оверлея `F9` (`Median FPS`, `1% Low`, `Peak VRAM`, число фризов из лога) в `%APPDATA%\GTA6AutoTuner\benchmarks.json`.
- Автоматически считает прирост (`+FPS`, `%`, `ΔVRAM`, `Δфризов`) и формирует готовую текстовую карточку для публикации.

---

## 📦 Скачать готовый `.exe`

Перейди в раздел **[Releases](../../releases)** и скачай автономный **`GTA6-Auto-Tuner.exe`** (Windows x64, не требует установки Node.js или Python — только встроенный в Windows WebView2).

Проверка целостности файла в PowerShell:
```powershell
Get-FileHash -Algorithm SHA256 .\GTA6-Auto-Tuner.exe
```

---

## 🛠️ Сборка из исходников (Windows)

### Требования
- **Node.js 20+** и `npm`
- **Rust** (`rustup`, toolchain `x86_64-pc-windows-msvc` или `x86_64-pc-windows-gnu`)
- **Microsoft Edge WebView2 Runtime** (встроен в Windows 10/11)

### Команды
```powershell
# 1. Установка зависимостей фронтенда
npm install

# 2. Запуск в режиме разработки
npm run tauri dev

# 3. Сборка автономного релизного .exe
npm run tauri build -- --no-bundle
```
Готовый файл появится в `src-tauri/target/release/gta6-auto-tuner.exe`.

---

## 📁 Где хранятся данные утилиты
- Конфигурация: `%APPDATA%\GTA6AutoTuner\config.json`
- Бэкапы (последние 10): `%APPDATA%\GTA6AutoTuner\backups\{timestamp}\`
- Замеры «До / После»: `%APPDATA%\GTA6AutoTuner\benchmarks.json`

## 📄 Лицензия

[MIT](LICENSE)
