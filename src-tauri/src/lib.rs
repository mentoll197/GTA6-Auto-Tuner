mod backup;
mod config;
mod diagnostics;
mod hardware;
mod launcher;
mod settings_ini;
mod upscaler;
mod vram_budget;

use backup::BackupMeta;
use config::AppConfig;
use diagnostics::{BenchmarkSnapshot, LogDiagnosis};
use hardware::HardwareInfo;
use launcher::LaunchInfo;
use settings_ini::{HardwareRecommendation, PresetResult, TuneParams};
use std::fs;
use std::path::Path;
use tauri_plugin_dialog::DialogExt;
use vram_budget::Preset;

/// Унифицированный конвертер ошибок anyhow -> String для IPC Tauri
fn err_to_string(err: anyhow::Error) -> String {
    format!("{err:#}")
}

/// Загружает конфиг утилиты (%APPDATA%/GTA6AutoTuner/config.json) с автопоиском путей
#[tauri::command]
fn get_config() -> Result<AppConfig, String> {
    config::load_config().map_err(err_to_string)
}

/// Сохраняет конфиг утилиты
#[tauri::command]
fn save_config(cfg: AppConfig) -> Result<(), String> {
    config::save_config(&cfg).map_err(err_to_string)
}

/// Открывает нативный диалог выбора папки игры (tauri-plugin-dialog 2.x) и сохраняет путь в конфиг
#[tauri::command]
async fn select_game_dir(app: tauri::AppHandle) -> Result<Option<String>, String> {
    let (tx, rx) = std::sync::mpsc::channel();
    app.dialog().file().pick_folder(move |folder| {
        let _ = tx.send(folder);
    });

    let picked = tauri::async_runtime::spawn_blocking(move || rx.recv())
        .await
        .map_err(|e| format!("Ошибка ожидания диалога выбора папки: {e}"))?
        .map_err(|e| format!("Диалог выбора папки был прерван: {e}"))?;

    let Some(file_path) = picked else {
        return Ok(None);
    };

    let path_str = file_path
        .into_path()
        .map_err(|e| format!("Некорректный путь папки: {e}"))?
        .to_string_lossy()
        .to_string();

    let mut cfg = config::load_config().map_err(err_to_string)?;
    cfg.game_dir = Some(path_str.clone());
    // Переопределяем settings.ini с учётом новой папки
    cfg.settings_ini_path = config::auto_detect_settings_ini(Some(&path_str))
        .map(|p| p.to_string_lossy().to_string());
    config::save_config(&cfg).map_err(err_to_string)?;

    Ok(Some(path_str))
}

/// Сканирует железо ПК (DXGI GPU/VRAM, sysinfo CPU/RAM, WinAPI Monitor/HDR)
#[tauri::command]
async fn scan_hardware() -> Result<HardwareInfo, String> {
    tauri::async_runtime::spawn_blocking(hardware::scan_hardware)
        .await
        .map_err(|e| format!("Ошибка потока сканирования железа: {e}"))?
        .map_err(err_to_string)
}

/// Возвращает оптимальную рекомендацию под отсканированное железо
#[tauri::command]
fn recommend_hardware(hw: HardwareInfo) -> Result<HardwareRecommendation, String> {
    let cfg = config::load_config().map_err(err_to_string)?;
    Ok(settings_ini::recommend_for_hardware(&hw, cfg.game_dir.as_deref()))
}

/// Рассчитывает пресет, бюджет VRAM, апскейлер и diff без записи на диск
#[tauri::command]
fn build_preset(
    preset: Preset,
    hw: HardwareInfo,
    params: Option<TuneParams>,
) -> Result<PresetResult, String> {
    let cfg = config::load_config().map_err(err_to_string)?;
    let ini_path = config::resolve_settings_ini_path(&cfg).map_err(err_to_string)?;
    Ok(settings_ini::generate_preset(
        preset,
        &hw,
        cfg.game_dir.as_deref(),
        &ini_path,
        &params.unwrap_or_default(),
    ))
}

/// Создаёт бэкап текущего settings.ini, записывает конфиг и синхронизирует скрипты запуска VODKA
#[tauri::command]
fn apply_settings(
    ini: String,
    resolution: Option<String>,
    console_profile: Option<String>,
    stream_budget_mb: Option<u64>,
    card_budget_mb: Option<u64>,
) -> Result<(), String> {
    let cfg = config::load_config().map_err(err_to_string)?;
    let ini_path = config::resolve_settings_ini_path(&cfg).map_err(err_to_string)?;

    if let Some(parent) = ini_path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Не удалось создать директорию для settings.ini: {e}"))?;
    }

    // Перед записью всегда делаем бэкап (с ротацией последних 10)
    backup::create_backup(&ini_path).map_err(err_to_string)?;

    fs::write(&ini_path, ini)
        .map_err(|e| format!("Не удалось записать {}: {e}", ini_path.display()))?;

    // Если найдена папка VODKA и переданы лимиты — обновляем GTA6-VODKA.cmd/.vbs
    if let (Some(game_dir), Some(res), Some(profile), Some(stream_mb), Some(card_mb)) = (
        cfg.game_dir.as_deref(),
        resolution.as_deref(),
        console_profile.as_deref(),
        stream_budget_mb,
        card_budget_mb,
    ) {
        settings_ini::update_launch_scripts(
            Path::new(game_dir),
            res,
            profile,
            stream_mb,
            card_mb,
        );
    }

    Ok(())
}

/// Откатывает settings.ini к последнему сохранённому бэкапу
#[tauri::command]
fn rollback() -> Result<(), String> {
    let cfg = config::load_config().map_err(err_to_string)?;
    let ini_path = config::resolve_settings_ini_path(&cfg).map_err(err_to_string)?;
    backup::rollback_latest(&ini_path).map_err(err_to_string)?;
    Ok(())
}

/// Возвращает список всех доступных бэкапов
#[tauri::command]
fn list_backups() -> Result<Vec<BackupMeta>, String> {
    backup::list_backups().map_err(err_to_string)
}

/// Анализирует last-run.log (или выбранный пользователем файл лога)
#[tauri::command]
fn analyze_log(log_path: Option<String>) -> Result<LogDiagnosis, String> {
    let cfg = config::load_config().map_err(err_to_string)?;
    diagnostics::analyze_log(cfg.game_dir.as_deref(), log_path.as_deref()).map_err(err_to_string)
}

/// Открывает нативный диалог выбора файла .log для диагностики
#[tauri::command]
async fn select_log_file(app: tauri::AppHandle) -> Result<Option<String>, String> {
    let (tx, rx) = std::sync::mpsc::channel();
    app.dialog()
        .file()
        .add_filter("Log files", &["log", "txt"])
        .pick_file(move |file| {
            let _ = tx.send(file);
        });

    let picked = tauri::async_runtime::spawn_blocking(move || rx.recv())
        .await
        .map_err(|e| format!("Ошибка диалога выбора лога: {e}"))?
        .map_err(|e| format!("Диалог выбора лога прерван: {e}"))?;

    let Some(fp) = picked else {
        return Ok(None);
    };
    let path_str = fp
        .into_path()
        .map_err(|e| format!("Некорректный путь лога: {e}"))?
        .to_string_lossy()
        .to_string();
    Ok(Some(path_str))
}

/// Загружает сохранённые замеры FPS «До / После»
#[tauri::command]
fn list_benchmarks() -> Result<Vec<BenchmarkSnapshot>, String> {
    diagnostics::list_benchmarks().map_err(err_to_string)
}

/// Сохраняет замер «До» или «После»
#[tauri::command]
fn save_benchmark(
    role: String,
    label: String,
    median_fps: f64,
    low1_fps: f64,
    peak_vram_mb: u64,
    hitch_count: usize,
) -> Result<Vec<BenchmarkSnapshot>, String> {
    diagnostics::save_benchmark(role, label, median_fps, low1_fps, peak_vram_mb, hitch_count)
        .map_err(err_to_string)
}

/// Сбрасывает сохранённые замеры «До / После»
#[tauri::command]
fn clear_benchmarks() -> Result<(), String> {
    diagnostics::clear_benchmarks().map_err(err_to_string)
}

/// Возвращает информацию о доступном способе запуска игры из папки порта
#[tauri::command]
fn get_launch_info() -> Result<LaunchInfo, String> {
    let cfg = config::load_config().map_err(err_to_string)?;
    Ok(launcher::resolve_launch_target(cfg.game_dir.as_deref()))
}

/// Запускает GTA VI напрямую через найденный скрипт/лаунчер порта
#[tauri::command]
fn launch_game() -> Result<String, String> {
    let cfg = config::load_config().map_err(err_to_string)?;
    launcher::launch_game(cfg.game_dir.as_deref()).map_err(err_to_string)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            get_config,
            save_config,
            select_game_dir,
            scan_hardware,
            recommend_hardware,
            build_preset,
            apply_settings,
            rollback,
            list_backups,
            analyze_log,
            select_log_file,
            list_benchmarks,
            save_benchmark,
            clear_benchmarks,
            get_launch_info,
            launch_game,
        ])
        .run(tauri::generate_context!())
        .expect("Ошибка запуска Tauri-приложения GTA6 Auto-Tuner");
}
