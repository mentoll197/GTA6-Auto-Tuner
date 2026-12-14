use crate::config::identify_port_name;
use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Информация о доступной точке запуска игры
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LaunchInfo {
    pub can_launch: bool,
    pub port_name: String,
    pub target_name: Option<String>,
    pub target_path: Option<String>,
}

/// Определяет лучший файл запуска внутри папки порта (приоритет: .cmd -> лаунчер -> .exe)
pub fn resolve_launch_target(game_dir: Option<&str>) -> LaunchInfo {
    let Some(dir_str) = game_dir.map(str::trim).filter(|s| !s.is_empty()) else {
        return LaunchInfo {
            can_launch: false,
            port_name: "Не выбран".to_string(),
            target_name: None,
            target_path: None,
        };
    };

    let root = Path::new(dir_str);
    if !root.is_dir() {
        return LaunchInfo {
            can_launch: false,
            port_name: "Не найден".to_string(),
            target_name: None,
            target_path: None,
        };
    }

    let port_name = identify_port_name(root);

    // Приоритетный список скриптов/лаунчеров/бинарников популярных портов GTA6
    let candidates: &[&str] = &[
        "GTA6-VODKA.cmd",
        "GTA6.cmd",
        "GTA6-VODKA.vbs",
        "vodka-launcher.exe",
        "GTA6Launcher.exe",
        "AmericasLauncher.exe",
        "darner2.exe",
        "darner.exe",
        "oceandrive.exe",
        "tequila.exe",
        "bin\\larp.exe",
        "larp.exe",
        "vodka.exe",
    ];

    for rel in candidates {
        let candidate = root.join(rel);
        if candidate.is_file() {
            let name = candidate
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| (*rel).to_string());
            return LaunchInfo {
                can_launch: true,
                port_name,
                target_name: Some(name),
                target_path: Some(candidate.to_string_lossy().to_string()),
            };
        }
    }

    LaunchInfo {
        can_launch: false,
        port_name,
        target_name: None,
        target_path: None,
    }
}

/// Запускает найденный скрипт или лаунчер игры в отдельном независимом процессе
pub fn launch_game(game_dir: Option<&str>) -> Result<String> {
    let info = resolve_launch_target(game_dir);
    let Some(target_str) = info.target_path else {
        return Err(anyhow!(
            "Не найден файл запуска в папке порта. Выбери папку VODKA / Larp в верхнем меню."
        ));
    };

    let target = PathBuf::from(&target_str);
    let work_dir = target
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from(game_dir.unwrap_or(".")));

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        use std::process::Command;

        const CREATE_NEW_CONSOLE: u32 = 0x0000_0010;
        const DETACHED_PROCESS: u32 = 0x0000_0008;

        let ext = target
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_lowercase();

        if ext == "cmd" || ext == "bat" {
            // Запускаем .cmd/.bat в отдельном окне консоли из рабочей папки порта
            // (корректно обрабатывает пробелы в пути папки и имени файла)
            let file_name = target
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| target.to_string_lossy().to_string());
            let escaped = file_name.replace('"', "");
            Command::new("cmd.exe")
                .raw_arg(format!("/C call \"{escaped}\""))
                .current_dir(&work_dir)
                .creation_flags(CREATE_NEW_CONSOLE)
                .spawn()
                .map_err(|e| anyhow!("Не удалось запустить скрипт {}: {e}", target.display()))?;
        } else if ext == "vbs" {
            Command::new("wscript.exe")
                .arg(&target)
                .current_dir(&work_dir)
                .creation_flags(DETACHED_PROCESS)
                .spawn()
                .map_err(|e| anyhow!("Не удалось запустить {}: {e}", target.display()))?;
        } else {
            // Нативный .exe (vodka-launcher.exe, darner.exe и т.д.)
            Command::new(&target)
                .current_dir(&work_dir)
                .creation_flags(DETACHED_PROCESS)
                .spawn()
                .map_err(|e| anyhow!("Не удалось запустить {}: {e}", target.display()))?;
        }
    }

    #[cfg(not(windows))]
    {
        let _ = work_dir;
        return Err(anyhow!("Прямой запуск игры поддерживается только на Windows."));
    }

    Ok(info.target_name.unwrap_or(target_str))
}
