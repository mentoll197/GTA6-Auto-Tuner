use crate::config::app_data_dir;
use anyhow::{Context, Result};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

/// Отдельный зафиксированный фриз (hitch) из last-run.log
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HitchEvent {
    pub frame_ms: f64,
    pub copies_ms: Option<f64>,
    pub copies_mb: Option<f64>,
    pub raw_excerpt: String,
}

/// Диагностическая находка (причина лагов/краша + совет)
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiagnosisFinding {
    pub severity: String, // "ok" | "warn" | "error"
    pub title: String,
    pub detail: String,
}

/// Полный результат анализа last-run.log / launch-error.log
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LogDiagnosis {
    pub log_found: bool,
    pub log_path: Option<String>,
    pub build_id: Option<String>,
    pub gpu_name: Option<String>,
    pub vram_mib: Option<u64>,
    pub active_upscaler: Option<String>,
    pub active_fg: Option<String>,
    pub hitch_count: usize,
    pub max_hitch_ms: f64,
    pub avg_hitch_ms: f64,
    pub hitches_65_100: usize,
    pub hitches_100_200: usize,
    pub hitches_200_plus: usize,
    pub fg_paused_count: usize,
    pub warnings_count: usize,
    pub errors_count: usize,
    pub unknown_keys: Vec<String>,
    pub crash_signatures: Vec<String>,
    pub worst_hitches: Vec<HitchEvent>,
    pub findings: Vec<DiagnosisFinding>,
    pub share_report: String,
}

/// Замер FPS / VRAM для сравнения «До / После»
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BenchmarkSnapshot {
    pub id: String,
    pub role: String, // "before" | "after"
    pub label: String,
    pub timestamp: String,
    pub median_fps: f64,
    pub low1_fps: f64,
    pub peak_vram_mb: u64,
    pub hitch_count: usize,
}

/// Убирает ANSI escape-коды из строк лога
fn strip_ansi(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            if chars.peek() == Some(&'[') {
                chars.next();
                for ch in chars.by_ref() {
                    if ch.is_ascii_alphabetic() {
                        break;
                    }
                }
                continue;
            }
        }
        out.push(c);
    }
    out
}

/// Извлекает число с плавающей точкой после указанного префикса (например `copies_ms=12.4`)
fn extract_f64_after(line: &str, needle: &str) -> Option<f64> {
    let pos = line.find(needle)?;
    let rest = &line[pos + needle.len()..];
    let token: String = rest
        .chars()
        .skip_while(|c| !c.is_ascii_digit() && *c != '.')
        .take_while(|c| c.is_ascii_digit() || *c == '.')
        .collect();
    token.parse::<f64>().ok()
}

/// Ищет last-run.log в папке порта или рядом
pub fn find_default_log(game_dir: Option<&str>) -> Option<PathBuf> {
    let dir = game_dir.map(str::trim).filter(|s| !s.is_empty())?;
    let root = Path::new(dir);
    for candidate in ["last-run.log", "vodka.log", "larp.log"] {
        let p = root.join(candidate);
        if p.is_file() {
            return Some(p);
        }
    }
    None
}

/// Анализирует лог VODKA / Larp: находит фризы, паузы FG, устаревшие ключи и признаки крашей
pub fn analyze_log(game_dir: Option<&str>, explicit_log: Option<&str>) -> Result<LogDiagnosis> {
    let log_path = explicit_log
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .filter(|p| p.is_file())
        .or_else(|| find_default_log(game_dir));

    let Some(path) = log_path else {
        return Ok(LogDiagnosis {
            log_found: false,
            log_path: None,
            build_id: None,
            gpu_name: None,
            vram_mib: None,
            active_upscaler: None,
            active_fg: None,
            hitch_count: 0,
            max_hitch_ms: 0.0,
            avg_hitch_ms: 0.0,
            hitches_65_100: 0,
            hitches_100_200: 0,
            hitches_200_plus: 0,
            fg_paused_count: 0,
            warnings_count: 0,
            errors_count: 0,
            unknown_keys: Vec::new(),
            crash_signatures: Vec::new(),
            worst_hitches: Vec::new(),
            findings: vec![DiagnosisFinding {
                severity: "warn".to_string(),
                title: "Лог last-run.log не найден".to_string(),
                detail: "Запусти игру хотя бы один раз или выбери файл лога вручную кнопкой сверху.".to_string(),
            }],
            share_report: "GTA6 Auto-Tuner: лог last-run.log не найден.".to_string(),
        });
    };

    let raw = fs::read_to_string(&path)
        .with_context(|| format!("Не удалось прочитать лог {}", path.display()))?;

    let mut build_id: Option<String> = None;
    let mut gpu_name: Option<String> = None;
    let mut vram_mib: Option<u64> = None;
    let mut active_upscaler: Option<String> = None;
    let mut active_fg: Option<String> = None;

    let mut hitches: Vec<HitchEvent> = Vec::new();
    let mut hitches_65_100 = 0usize;
    let mut hitches_100_200 = 0usize;
    let mut hitches_200_plus = 0usize;
    let mut fg_paused_count = 0usize;
    let mut warnings_count = 0usize;
    let mut errors_count = 0usize;
    let mut unknown_keys_set: HashSet<String> = HashSet::new();
    let mut crash_set: HashSet<String> = HashSet::new();

    for raw_line in raw.lines() {
        let line = strip_ansi(raw_line);
        let lower = line.to_lowercase();

        if build_id.is_none() {
            if let Some(pos) = line.find("VODKA-BUILD-ID:") {
                let tail = &line[pos + "VODKA-BUILD-ID:".len()..];
                let id: String = tail.chars().take_while(|&c| c != ';' && c != '"').collect();
                if !id.is_empty() {
                    build_id = Some(id);
                }
            }
        }

        if gpu_name.is_none() && line.contains("selected hardware adapter") {
            if let Some(pos) = line.find("name=\"") {
                let tail = &line[pos + 6..];
                let name: String = tail.chars().take_while(|&c| c != '"').collect();
                if !name.is_empty() {
                    gpu_name = Some(name);
                }
            }
            if let Some(v) = extract_f64_after(&line, "vram_mib=") {
                vram_mib = Some(v as u64);
            }
        }

        if active_upscaler.is_none() && line.contains("upscaler: the title made its FidelityFX context") {
            if let Some(pos) = line.find("upscaler=\"") {
                let tail = &line[pos + 10..];
                let up: String = tail.chars().take_while(|&c| c != '"').collect();
                if !up.is_empty() {
                    active_upscaler = Some(up);
                }
            }
        }

        if active_fg.is_none() && line.contains("frame generation: on") {
            if line.contains("FSR") {
                active_fg = Some("FSR 2x".to_string());
            } else if line.contains("DLSS") {
                active_fg = Some("DLSS FG".to_string());
            } else {
                active_fg = Some("On".to_string());
            }
        }

        if line.contains(" WARN ") {
            warnings_count += 1;
        }
        if line.contains(" ERROR ") || lower.contains("panicked at") {
            errors_count += 1;
        }

        if let Some(pos) = line.find("unknown key `") {
            let tail = &line[pos + "unknown key `".len()..];
            let key: String = tail.chars().take_while(|&c| c != '`').collect();
            if !key.is_empty() {
                unknown_keys_set.insert(key);
            }
        }

        if lower.contains("frame generation: paused") {
            fg_paused_count += 1;
        }

        if lower.contains("hitch: frame interval") {
            let ms = extract_f64_after(&line, "frame interval")
                .or_else(|| extract_f64_after(&line, "interval="))
                .or_else(|| extract_f64_after(&line, "ms="))
                .unwrap_or(70.0);

            if ms >= 200.0 {
                hitches_200_plus += 1;
            } else if ms >= 100.0 {
                hitches_100_200 += 1;
            } else {
                hitches_65_100 += 1;
            }

            let copies_ms = extract_f64_after(&line, "copies_ms=");
            let copies_mb = extract_f64_after(&line, "copies_mb=");
            let excerpt = if line.len() > 120 {
                format!("{}...", &line[..120])
            } else {
                line.clone()
            };
            hitches.push(HitchEvent {
                frame_ms: (ms * 10.0).round() / 10.0,
                copies_ms,
                copies_mb,
                raw_excerpt: excerpt,
            });
        }

        // Известные сигнатуры крашей D3D12 / VRAM / архивов
        if lower.contains("dxgi_error_device_removed") || lower.contains("device_hung") {
            crash_set.insert("GPU Device Removed / TDR (перегрузка VRAM или разгон GPU)".to_string());
        }
        if lower.contains("e_outofmemory") || lower.contains("out of video memory") || lower.contains("out of memory") {
            crash_set.insert("Нехватка видеопамяти / ОЗУ (Out of Memory)".to_string());
        }
        if lower.contains("packs.rpf") && (lower.contains("fail") || lower.contains("error")) {
            crash_set.insert("Ошибка чтения packs.rpf (проверь целостность файлов игры)".to_string());
        }
        if lower.contains("panicked at") || lower.contains("fatal error") {
            crash_set.insert("Критическая паника рантайма (смотри конец last-run.log)".to_string());
        }
    }

    // Проверяем launch-error.log рядом
    if let Some(parent) = path.parent() {
        let launch_err = parent.join("launch-error.log");
        if let Ok(err_text) = fs::read_to_string(launch_err) {
            let count = err_text.lines().filter(|l| !l.trim().is_empty()).count();
            if count > 0 {
                crash_set.insert(format!("В launch-error.log зафиксировано {count} аварийных выходов"));
            }
        }
    }

    let hitch_count = hitches.len();
    let max_hitch_ms = hitches.iter().map(|h| h.frame_ms).fold(0.0_f64, f64::max);
    let avg_hitch_ms = if hitch_count > 0 {
        ((hitches.iter().map(|h| h.frame_ms).sum::<f64>() / hitch_count as f64) * 10.0).round() / 10.0
    } else {
        0.0
    };

    hitches.sort_by(|a, b| b.frame_ms.partial_cmp(&a.frame_ms).unwrap_or(std::cmp::Ordering::Equal));
    let worst_hitches: Vec<HitchEvent> = hitches.into_iter().take(6).collect();
    let mut unknown_keys: Vec<String> = unknown_keys_set.into_iter().collect();
    unknown_keys.sort();
    let crash_signatures: Vec<String> = crash_set.into_iter().collect();

    // Формируем понятные выводы и советы
    let mut findings: Vec<DiagnosisFinding> = Vec::new();

    if !crash_signatures.is_empty() {
        findings.push(DiagnosisFinding {
            severity: "error".to_string(),
            title: format!("Обнаружены признаки сбоев ({})", crash_signatures.len()),
            detail: crash_signatures.join(" · "),
        });
    }

    if hitch_count == 0 {
        findings.push(DiagnosisFinding {
            severity: "ok".to_string(),
            title: "Долгих фризов (>65 мс) в логе не зафиксировано".to_string(),
            detail: "Фреймтайм последней сессии был ровным без критических просадок.".to_string(),
        });
    } else if hitches_200_plus > 10 || hitch_count > 100 {
        findings.push(DiagnosisFinding {
            severity: "error".to_string(),
            title: format!("Много тяжёлых фризов: {hitch_count} шт. (пик {max_hitch_ms:.0} мс)"),
            detail: "Примени пресет MAX FPS или BALANCED во вкладке «ТЮНЕР» — снижение --card-budget, --stream-budget и текстур убирает статтеры при стриминге.".to_string(),
        });
    } else {
        findings.push(DiagnosisFinding {
            severity: "warn".to_string(),
            title: format!("Умеренное число фризов: {hitch_count} шт. (средний {avg_hitch_ms:.0} мс)"),
            detail: "Обычно это фоновая докомпиляция пайплайнов в новых районах города. После прогрева кэша фризов станет меньше.".to_string(),
        });
    }

    if !unknown_keys.is_empty() {
        findings.push(DiagnosisFinding {
            severity: "warn".to_string(),
            title: format!("Устаревшие ключи в settings.ini: {}", unknown_keys.join(", ")),
            detail: "Нажми «Применить пресет» во вкладке «ТЮНЕР» — утилита автоматически очистит их.".to_string(),
        });
    }

    if fg_paused_count > 5 {
        findings.push(DiagnosisFinding {
            severity: "warn".to_string(),
            title: format!("Frame Generation ставился на паузу {fg_paused_count} раз"),
            detail: "При частых паузах FG картинка дёргается — попробуй отключить Frame Gen (Выкл).".to_string(),
        });
    }

    let share_report = format!(
        "GTA6 Auto-Tuner — Отчёт диагностики\n\
         GPU: {} ({} MB VRAM)\n\
         Build: {}\n\
         Upscaler: {} | FG: {}\n\
         Фризы (>65ms): {} (65–100ms: {}, 100–200ms: {}, 200ms+: {}, пик: {:.1}ms)\n\
         Warnings: {} | Errors: {} | FG Pauses: {}\n\
         Устаревшие ключи: {}",
        gpu_name.as_deref().unwrap_or("—"),
        vram_mib.unwrap_or(0),
        build_id.as_deref().unwrap_or("—"),
        active_upscaler.as_deref().unwrap_or("—"),
        active_fg.as_deref().unwrap_or("Off"),
        hitch_count,
        hitches_65_100,
        hitches_100_200,
        hitches_200_plus,
        max_hitch_ms,
        warnings_count,
        errors_count,
        fg_paused_count,
        if unknown_keys.is_empty() {
            "нет".to_string()
        } else {
            unknown_keys.join(", ")
        }
    );

    Ok(LogDiagnosis {
        log_found: true,
        log_path: Some(path.display().to_string()),
        build_id,
        gpu_name,
        vram_mib,
        active_upscaler,
        active_fg,
        hitch_count,
        max_hitch_ms,
        avg_hitch_ms,
        hitches_65_100,
        hitches_100_200,
        hitches_200_plus,
        fg_paused_count,
        warnings_count,
        errors_count,
        unknown_keys,
        crash_signatures,
        worst_hitches,
        findings,
        share_report,
    })
}

/// Путь к %APPDATA%/GTA6AutoTuner/benchmarks.json
fn benchmarks_file_path() -> Result<PathBuf> {
    Ok(app_data_dir()?.join("benchmarks.json"))
}

/// Загружает сохранённые замеры «До / После»
pub fn list_benchmarks() -> Result<Vec<BenchmarkSnapshot>> {
    let path = benchmarks_file_path()?;
    if !path.is_file() {
        return Ok(Vec::new());
    }
    let raw = fs::read_to_string(&path)?;
    let list: Vec<BenchmarkSnapshot> = serde_json::from_str(&raw).unwrap_or_default();
    Ok(list)
}

/// Сохраняет новый замер (заменяет предыдущий с той же ролью before/after, чтобы сравнение было чистым)
pub fn save_benchmark(
    role: String,
    label: String,
    median_fps: f64,
    low1_fps: f64,
    peak_vram_mb: u64,
    hitch_count: usize,
) -> Result<Vec<BenchmarkSnapshot>> {
    let mut list = list_benchmarks()?;
    let now = Utc::now();
    let snap = BenchmarkSnapshot {
        id: now.format("%Y%m%d-%H%M%S-%3f").to_string(),
        role: role.clone(),
        label,
        timestamp: now.to_rfc3339(),
        median_fps: (median_fps * 10.0).round() / 10.0,
        low1_fps: (low1_fps * 10.0).round() / 10.0,
        peak_vram_mb,
        hitch_count,
    };

    // Оставляем последний замер «before» и последний «after» + историю (макс 12)
    list.retain(|item| item.role != role);
    list.push(snap);

    let path = benchmarks_file_path()?;
    fs::write(&path, serde_json::to_string_pretty(&list)?)?;
    Ok(list)
}

/// Очищает все замеры «До / После»
pub fn clear_benchmarks() -> Result<()> {
    let path = benchmarks_file_path()?;
    if path.is_file() {
        fs::remove_file(path)?;
    }
    Ok(())
}
