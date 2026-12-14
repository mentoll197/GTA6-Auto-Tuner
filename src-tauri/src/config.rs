use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use thiserror::Error;

/// Ошибки работы с конфигурацией приложения
#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("Не удалось определить системную директорию AppData")]
    AppDataNotFound,
    #[error("Ошибка чтения/записи файла конфигурации: {0}")]
    Io(#[from] std::io::Error),
    #[error("Ошибка сериализации/десериализации JSON: {0}")]
    Json(#[from] serde_json::Error),
}

/// Настройки самой утилиты, сохраняемые в %APPDATA%/GTA6AutoTuner/config.json
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct AppConfig {
    /// Путь к корневой папке игры / порта (VODKA, LarpCity, Darner, OceanDrive, Gimzzy)
    pub game_dir: Option<String>,
    /// Явный путь к settings.ini (если не задан, вычисляется автоматически)
    pub settings_ini_path: Option<String>,
    /// Определённое название порта (VODKA / LarpCity / Darner / OceanDrive / Tequila)
    #[serde(default)]
    pub detected_port: Option<String>,
}

/// Возвращает базовую директорию утилиты: %APPDATA%/GTA6AutoTuner
pub fn app_data_dir() -> Result<PathBuf> {
    let base = dirs::config_dir().ok_or(ConfigError::AppDataNotFound)?;
    let dir = base.join("GTA6AutoTuner");
    if !dir.exists() {
        fs::create_dir_all(&dir)
            .with_context(|| format!("Не удалось создать папку конфига: {}", dir.display()))?;
    }
    Ok(dir)
}

/// Полный путь к config.json
pub fn config_file_path() -> Result<PathBuf> {
    Ok(app_data_dir()?.join("config.json"))
}

/// Автоматически ищет папку установки VODKA / Larp / GTA6 на ПК
pub fn auto_detect_game_dir() -> Option<PathBuf> {
    // 1. На Windows мгновенно проверяем MuiCache (все недавно запускавшиеся .exe)
    #[cfg(windows)]
    if let Some(found) = find_from_muicache() {
        return Some(found);
    }

    // 2. Проверяем популярные пути на дисках C..F (глубина до 2 уровней, без системных папок)
    let roots: Vec<PathBuf> = if cfg!(windows) {
        ["C:\\", "D:\\", "E:\\", "F:\\"]
            .into_iter()
            .map(PathBuf::from)
            .filter(|p| p.exists())
            .collect()
    } else {
        dirs::home_dir().into_iter().collect()
    };

    let skip_names = [
        "windows",
        "program files",
        "program files (x86)",
        "programdata",
        "$recycle.bin",
        "system volume information",
        "perflogs",
        "users",
    ];

    for root in roots {
        // Сначала прямые известные подпапки
        for direct in ["VODKA", "GTA6", "GTA 6", "Games\\VODKA", "Games\\GTA6"] {
            let candidate = root.join(direct);
            if is_valid_game_or_vodka_dir(&candidate) {
                return Some(candidate);
            }
        }

        // Поверхностный скан (1–2 уровня) пользовательских папок на диске
        let Ok(entries) = fs::read_dir(&root) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_dir() {
                continue;
            }
            let name_lower = entry.file_name().to_string_lossy().to_lowercase();
            if skip_names.contains(&name_lower.as_str()) || name_lower.starts_with('.') {
                continue;
            }
            if is_valid_game_or_vodka_dir(&path) {
                return Some(path);
            }
            if let Ok(sub_entries) = fs::read_dir(&path) {
                for sub in sub_entries.flatten() {
                    let sub_path = sub.path();
                    if sub_path.is_dir() && is_valid_game_or_vodka_dir(&sub_path) {
                        return Some(sub_path);
                    }
                }
            }
        }
    }

    None
}

/// Проверяет, является ли папка директорией любого популярного порта GTA6
/// (VODKA, LarpCity/Larp, Darner, GimzzyLarp, OceanDrive, Tequila)
fn is_valid_game_or_vodka_dir(dir: &Path) -> bool {
    if !dir.is_dir() {
        return false;
    }
    dir.join("vodka.exe").is_file()
        || dir.join("vodka-launcher.exe").is_file()
        || dir.join("larp.exe").is_file()
        || dir.join("bin").join("larp.exe").is_file()
        || dir.join("darner.exe").is_file()
        || dir.join("darner2.exe").is_file()
        || dir.join("oceandrive.exe").is_file()
        || dir.join("tequila.exe").is_file()
        || dir.join("game_scarlett_master.exe").is_file()
}

/// Определяет название порта по файлам в найденной директории
pub fn identify_port_name(dir: &Path) -> String {
    if dir.join("vodka.exe").is_file() || dir.join("vodka-launcher.exe").is_file() {
        return "VODKA".to_string();
    }
    if dir.join("darner.exe").is_file() || dir.join("darner2.exe").is_file() {
        return "Darner".to_string();
    }
    if dir.join("oceandrive.exe").is_file() {
        return "OceanDrive".to_string();
    }
    if dir.join("tequila.exe").is_file() {
        return "Tequila".to_string();
    }
    let dir_lower = dir.to_string_lossy().to_lowercase();
    if dir_lower.contains("gimzzy") {
        return "GimzzyLarp".to_string();
    }
    if dir.join("larp.exe").is_file() || dir.join("bin").join("larp.exe").is_file() {
        return "LarpCity".to_string();
    }
    "GTA6 Port".to_string()
}

/// Ищет путь к VODKA / GTA6 в реестре Windows MuiCache (быстро и без скана всего диска)
#[cfg(windows)]
fn find_from_muicache() -> Option<PathBuf> {
    use std::os::windows::process::CommandExt;
    use std::process::Command;

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    let output = Command::new("reg")
        .args([
            "query",
            r"HKCU\Software\Classes\Local Settings\Software\Microsoft\Windows\Shell\MuiCache",
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .ok()?;

    if !output.status.success() {
        return None;
    }

    let text = String::from_utf8_lossy(&output.stdout);
    let mut vodka_candidates: Vec<PathBuf> = Vec::new();
    let mut game_candidates: Vec<PathBuf> = Vec::new();

    for line in text.lines() {
        let trimmed = line.trim();
        let Some(exe_pos) = trimmed.to_lowercase().find(".exe") else {
            continue;
        };
        let raw_exe = trimmed[..exe_pos + 4].trim();
        let lower = raw_exe.to_lowercase();

        if lower.ends_with("vodka.exe") || lower.ends_with("vodka-launcher.exe") {
            let p = Path::new(raw_exe);
            if p.is_file() {
                if let Some(parent) = p.parent() {
                    vodka_candidates.push(parent.to_path_buf());
                }
            }
        } else if lower.ends_with("larp.exe")
            || lower.ends_with("darner.exe")
            || lower.ends_with("darner2.exe")
            || lower.ends_with("oceandrive.exe")
            || lower.ends_with("tequila.exe")
            || lower.ends_with("game_scarlett_master.exe")
            || (lower.contains("vodka") && lower.ends_with("gta6.exe"))
        {
            let p = Path::new(raw_exe);
            if p.is_file() {
                if let Some(parent) = p.parent() {
                    // Если exe лежит внутри подпапки bin\, берём родительскую папку порта
                    let port_dir = if parent
                        .file_name()
                        .map(|n| n.to_string_lossy().eq_ignore_ascii_case("bin"))
                        .unwrap_or(false)
                    {
                        parent.parent().unwrap_or(parent)
                    } else {
                        parent
                    };
                    game_candidates.push(port_dir.to_path_buf());
                }
            }
        }
    }

    // Приоритет: папка VODKA (там лежат dlss/, fsr/, streamline/, mfg/), иначе папка игры
    vodka_candidates
        .into_iter()
        .next()
        .or_else(|| game_candidates.into_iter().next())
}

/// Автоматически находит реальный settings.ini (портативный VODKA или %LOCALAPPDATA%/larp/data/*)
pub fn auto_detect_settings_ini(game_dir: Option<&str>) -> Option<PathBuf> {
    // 1. Портативная папка data рядом с vodka.exe или settings.ini прямо в папке игры
    if let Some(dir_str) = game_dir.map(str::trim).filter(|s| !s.is_empty()) {
        let dir = Path::new(dir_str);
        let portable = dir.join("data").join("7952987A").join("settings.ini");
        if portable.is_file() {
            return Some(portable);
        }
        let direct = dir.join("settings.ini");
        if direct.is_file() {
            return Some(direct);
        }
    }

    // 2. Стандартный путь VODKA / Larp: %LOCALAPPDATA%\larp\data\7952987A\settings.ini
    if let Some(local_data) = dirs::data_local_dir() {
        let larp_data = local_data.join("larp").join("data");
        let known = larp_data.join("7952987A").join("settings.ini");
        if known.is_file() {
            return Some(known);
        }
        if let Ok(entries) = fs::read_dir(&larp_data) {
            for entry in entries.flatten() {
                let candidate = entry.path().join("settings.ini");
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
        }
    }

    None
}

/// Загружает конфиг утилиты; если пути не заданы или устарели — автоматически находит и сохраняет их
pub fn load_config() -> Result<AppConfig> {
    let path = config_file_path()?;
    let mut cfg = if path.exists() {
        let raw = fs::read_to_string(&path)
            .with_context(|| format!("Не удалось прочитать {}", path.display()))?;
        serde_json::from_str::<AppConfig>(&raw).unwrap_or_default()
    } else {
        AppConfig::default()
    };

    let mut changed = false;

    // Автопоиск папки игры/VODKA, если не задана или больше не существует
    let game_dir_valid = cfg
        .game_dir
        .as_deref()
        .map(|s| !s.trim().is_empty() && Path::new(s).is_dir())
        .unwrap_or(false);

    if !game_dir_valid {
        if let Some(found_dir) = auto_detect_game_dir() {
            cfg.game_dir = Some(found_dir.to_string_lossy().to_string());
            changed = true;
        }
    }

    // Автопоиск settings.ini, если не задан или больше не существует
    let ini_valid = cfg
        .settings_ini_path
        .as_deref()
        .map(|s| !s.trim().is_empty() && Path::new(s).is_file())
        .unwrap_or(false);

    if !ini_valid {
        if let Some(found_ini) = auto_detect_settings_ini(cfg.game_dir.as_deref()) {
            cfg.settings_ini_path = Some(found_ini.to_string_lossy().to_string());
            changed = true;
        }
    }

    // Определяем имя порта (VODKA / LarpCity / Darner / OceanDrive / GimzzyLarp)
    if let Some(ref gd) = cfg.game_dir {
        let port = identify_port_name(Path::new(gd));
        if cfg.detected_port.as_deref() != Some(port.as_str()) {
            cfg.detected_port = Some(port);
            changed = true;
        }
    }

    if changed {
        let _ = save_config(&cfg);
    }

    Ok(cfg)
}

/// Сохраняет конфиг утилиты в %APPDATA%/GTA6AutoTuner/config.json
pub fn save_config(cfg: &AppConfig) -> Result<()> {
    let path = config_file_path()?;
    let json = serde_json::to_string_pretty(cfg).map_err(ConfigError::Json)?;
    fs::write(&path, json)
        .with_context(|| format!("Не удалось записать {}", path.display()))?;
    Ok(())
}

/// Определяет целевой путь к settings.ini на основе конфига пользователя.
/// Приоритет: явный settings_ini_path -> автопоиск VODKA/Larp -> {game_dir}/settings.ini -> AppData
pub fn resolve_settings_ini_path(cfg: &AppConfig) -> Result<PathBuf> {
    if let Some(ref explicit) = cfg.settings_ini_path {
        let trimmed = explicit.trim();
        if !trimmed.is_empty() {
            return Ok(PathBuf::from(trimmed));
        }
    }

    if let Some(detected) = auto_detect_settings_ini(cfg.game_dir.as_deref()) {
        return Ok(detected);
    }

    if let Some(ref game_dir) = cfg.game_dir {
        let trimmed = game_dir.trim();
        if !trimmed.is_empty() {
            return Ok(PathBuf::from(trimmed).join("settings.ini"));
        }
    }

    Ok(app_data_dir()?.join("settings.ini"))
}
