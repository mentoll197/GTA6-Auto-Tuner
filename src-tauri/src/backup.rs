use crate::config::app_data_dir;
use anyhow::{Context, Result};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use thiserror::Error;

/// Максимальное количество хранимых бэкапов (ротация)
const MAX_BACKUPS: usize = 10;

/// Ошибки системы резервного копирования и отката
#[derive(Debug, Error)]
pub enum BackupError {
    #[error("Нет доступных резервных копий для отката")]
    NoBackupsAvailable,
    #[error("Файл settings.ini в резервной копии отсутствует: {0}")]
    MissingBackupFile(String),
}

/// Метаданные резервной копии (%APPDATA%/GTA6AutoTuner/backups/{timestamp}/meta.json)
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupMeta {
    pub id: String,
    pub timestamp: String,
    pub source_path: String,
    pub size_bytes: u64,
    pub had_existing_file: bool,
}

/// Возвращает директорию %APPDATA%/GTA6AutoTuner/backups
fn backups_root_dir() -> Result<PathBuf> {
    let dir = app_data_dir()?.join("backups");
    if !dir.exists() {
        fs::create_dir_all(&dir)
            .with_context(|| format!("Не удалось создать папку бэкапов: {}", dir.display()))?;
    }
    Ok(dir)
}

/// Создаёт резервную копию текущего settings.ini перед записью и выполняет ротацию (последние 10)
pub fn create_backup(source_ini: &Path) -> Result<BackupMeta> {
    let root = backups_root_dir()?;
    let now = Utc::now();
    // Уникальный идентификатор папки с миллисекундами для строгой сортировки
    let id = now.format("%Y%m%d-%H%M%S-%3f").to_string();
    let backup_dir = root.join(&id);
    fs::create_dir_all(&backup_dir)
        .with_context(|| format!("Не удалось создать папку бэкапа: {}", backup_dir.display()))?;

    let backup_ini = backup_dir.join("settings.ini");
    let (had_existing_file, size_bytes) = if source_ini.exists() {
        fs::copy(source_ini, &backup_ini).with_context(|| {
            format!(
                "Не удалось скопировать {} в {}",
                source_ini.display(),
                backup_ini.display()
            )
        })?;
        let meta = fs::metadata(&backup_ini)?;
        (true, meta.len())
    } else {
        // Фиксируем пустой файл-маркер, если до применения settings.ini не существовал
        fs::write(&backup_ini, "")?;
        (false, 0)
    };

    let meta = BackupMeta {
        id: id.clone(),
        timestamp: now.to_rfc3339(),
        source_path: source_ini.display().to_string(),
        size_bytes,
        had_existing_file,
    };

    let meta_json = serde_json::to_string_pretty(&meta)?;
    fs::write(backup_dir.join("meta.json"), meta_json)?;

    // Удаляем самые старые бэкапы, оставляя последние MAX_BACKUPS
    rotate_backups(&root)?;

    Ok(meta)
}

/// Удаляет старые бэкапы сверх лимита MAX_BACKUPS
fn rotate_backups(root: &Path) -> Result<()> {
    let mut dirs: Vec<PathBuf> = fs::read_dir(root)?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();

    // Имена папок в формате YYYYMMDD-HHMMSS-mmm сортируются лексикографически по времени
    dirs.sort();

    if dirs.len() > MAX_BACKUPS {
        let to_remove = dirs.len() - MAX_BACKUPS;
        for old_dir in dirs.into_iter().take(to_remove) {
            let _ = fs::remove_dir_all(old_dir);
        }
    }

    Ok(())
}

/// Возвращает список всех доступных бэкапов (от новых к старым)
pub fn list_backups() -> Result<Vec<BackupMeta>> {
    let root = backups_root_dir()?;
    let mut result = Vec::new();

    for entry in fs::read_dir(&root)?.flatten() {
        let dir = entry.path();
        if !dir.is_dir() {
            continue;
        }
        let meta_path = dir.join("meta.json");
        if !meta_path.exists() {
            continue;
        }
        if let Ok(raw) = fs::read_to_string(&meta_path) {
            if let Ok(meta) = serde_json::from_str::<BackupMeta>(&raw) {
                result.push(meta);
            }
        }
    }

    // Новейшие бэкапы идут первыми
    result.sort_by(|a, b| b.id.cmp(&a.id));
    Ok(result)
}

/// Восстанавливает последний бэкап в 1 клик
pub fn rollback_latest(fallback_target: &Path) -> Result<BackupMeta> {
    let backups = list_backups()?;
    let latest = backups
        .into_iter()
        .next()
        .ok_or(BackupError::NoBackupsAvailable)?;

    let root = backups_root_dir()?;
    let backup_dir = root.join(&latest.id);
    let backup_ini = backup_dir.join("settings.ini");

    if !backup_ini.exists() {
        return Err(BackupError::MissingBackupFile(backup_ini.display().to_string()).into());
    }

    let target_path = if !latest.source_path.trim().is_empty() {
        PathBuf::from(&latest.source_path)
    } else {
        fallback_target.to_path_buf()
    };

    if latest.had_existing_file {
        if let Some(parent) = target_path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::copy(&backup_ini, &target_path).with_context(|| {
            format!(
                "Не удалось восстановить {} из {}",
                target_path.display(),
                backup_ini.display()
            )
        })?;
    } else if target_path.exists() {
        // Если файла не было до применения утилиты — удаляем созданный файл при откате
        fs::remove_file(&target_path).with_context(|| {
            format!("Не удалось удалить созданный файл {}", target_path.display())
        })?;
    }

    // Удаляем использованный бэкап, чтобы повторный откат откатывался на шаг раньше
    let _ = fs::remove_dir_all(&backup_dir);

    Ok(latest)
}
