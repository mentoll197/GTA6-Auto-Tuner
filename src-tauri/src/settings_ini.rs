use crate::hardware::{GpuVendor, HardwareInfo};
use crate::upscaler::{select_upscaler, FrameGenChoice, UpscalerRecommendation};
use crate::vram_budget::{calculate_vram_budget, Preset, VramBudgetReport};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

/// Устаревшие ключи VODKA <0.7.0, которые нужно закомментировать
const OBSOLETE_VODKA_KEYS: &[&str] = &["mfg_unlocker", "vehicle_camera", "ray_tracing", "graphics"];

/// Демо-секции из v0.1.0, которые нужно очистить из реального settings.ini VODKA
const LEGACY_DEMO_SECTIONS: &[&str] = &["graphics", "upscaling", "display"];

/// Направление изменения параметра для подсветки в таблице диффа
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ChangeDirection {
    Improved,
    Degraded,
    Neutral,
}

/// Одна строка диффа «было → станет»
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Change {
    pub section: String,
    pub key: String,
    pub label: String,
    pub before: String,
    pub after: String,
    pub direction: ChangeDirection,
}

/// Параметры расчёта пресета от фронтенда
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TuneParams {
    pub resolution: Option<String>,
    pub frame_gen: Option<FrameGenChoice>,
}

/// Рекомендация оптимальной конфигурации под конкретное железо пользователя
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HardwareRecommendation {
    pub tier_label: String,
    pub recommended_preset: Preset,
    pub recommended_resolution: String,
    pub recommended_frame_gen: FrameGenChoice,
    pub summary: String,
    pub tips: Vec<String>,
}

/// Анализирует отсканированное железо и подбирает оптимальную стартовую конфигурацию
pub fn recommend_for_hardware(
    hw: &HardwareInfo,
    game_dir: Option<&str>,
) -> HardwareRecommendation {
    let vram_gb = hw.gpu.vram_total_mb as f64 / 1024.0;
    let ram_gb = (hw.ram.total_mb as f64 / 1024.0).round() as u64;
    let cores = hw.cpu.physical_cores;
    let mon_w = hw.monitor.width;

    let recommended_preset = if vram_gb <= 6.5 || cores <= 4 {
        Preset::MaxFps
    } else if vram_gb >= 15.0 && cores >= 8 && ram_gb >= 24 {
        Preset::Quality
    } else {
        Preset::Balanced
    };

    let tier_label = if vram_gb <= 6.5 {
        "ENTRY · ≤6 GB VRAM".to_string()
    } else if vram_gb <= 8.5 {
        "MID-HIGH · 8 GB VRAM".to_string()
    } else if vram_gb <= 12.5 {
        "HIGH · 10–12 GB VRAM".to_string()
    } else {
        "ENTHUSIAST · 16+ GB VRAM".to_string()
    };

    let recommended_resolution = if vram_gb <= 6.5 {
        "1920x1080".to_string()
    } else if vram_gb >= 15.0 && mon_w >= 3840 {
        "3840x2160".to_string()
    } else if mon_w >= 3440 && vram_gb >= 11.5 {
        "3440x1440".to_string()
    } else if mon_w >= 2560 {
        "2560x1440".to_string()
    } else {
        "1920x1080".to_string()
    };

    // Для устранения двоения снизу экрана на высокой скорости машины:
    // на RTX 40/50 работает нативный DLSS FG; на RTX 20/30 и AMD при езде FSR FG может давать гостинг,
    // поэтому по умолчанию ставим Auto (или Off на слабых картах <=6 GB).
    let recommended_frame_gen = if vram_gb <= 6.5 {
        FrameGenChoice::Off
    } else {
        FrameGenChoice::Auto
    };

    let preset_name = match recommended_preset {
        Preset::MaxFps => "MAX FPS",
        Preset::Balanced => "BALANCED",
        Preset::Quality => "QUALITY",
    };

    let vram_report = calculate_vram_budget(hw, recommended_preset, Some(&recommended_resolution));
    let upscaler = select_upscaler(
        hw,
        recommended_preset,
        game_dir,
        Some(&recommended_resolution),
        recommended_frame_gen,
    );

    let summary = format!(
        "Под {} ({:.0} GB VRAM) + {}C/{}T + {} GB RAM оптимально: {} · {} · {} ({}) · профиль {}, --card-budget {} MB. Анти-гостинг активен (Frame Gen Off для карт без DLSS-G, VRS Off, Aim/Speed Vignette Off, Sharpening 0.2) — убирает двоение быстрых машин.",
        hw.gpu.name,
        vram_gb,
        cores,
        hw.cpu.logical_threads,
        ram_gb,
        preset_name,
        recommended_resolution,
        upscaler.kind.display_name(),
        upscaler.mode.as_ini_str(),
        vram_report.console_profile,
        vram_report.card_budget_mb
    );

    let mut tips = Vec::new();
    if ram_gb <= 16 {
        tips.push("16 GB RAM: держи файл подкачки ≥ 32 ГБ на SSD, чтобы не было вылетов при компиляции.".to_string());
    }
    if vram_gb <= 8.5 {
        tips.push("8 GB VRAM: текстуры «1 level down» и --stream-budget 2000 MB убирают фризы при быстрой езде.".to_string());
    }
    if upscaler.frame_generation == "off" {
        tips.push("Анти-гостинг: FSR Frame Generation отключён по умолчанию, чтобы быстрые машины не двоились снизу экрана (при желании можно включить FSR 2x кнопкой ниже).".to_string());
    }
    if tips.is_empty() {
        tips.push("Запаса VRAM и ОЗУ достаточно для стабильной игры без агрессивного урезания текстур.".to_string());
    }

    HardwareRecommendation {
        tier_label,
        recommended_preset,
        recommended_resolution,
        recommended_frame_gen,
        summary,
        tips,
    }
}

/// Итоговый результат расчёта пресета (без записи на диск)
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PresetResult {
    pub preset: Preset,
    pub resolution: String,
    pub vram_budget: VramBudgetReport,
    pub upscaler: UpscalerRecommendation,
    pub changes: Vec<Change>,
    pub changed_count: usize,
    pub generated_ini: String,
    pub target_path: String,
    pub ini_existed: bool,
    pub has_launch_scripts: bool,
}

/// Запись в единой таблице правил генерации реального VODKA 0.7.0 settings.ini
struct SettingRule {
    section: &'static str,
    key: &'static str,
    label: &'static str,
    value: String,
}

/// Строка разобранного INI-файла (сохраняет комментарии, пустые строки и исходный порядок)
#[derive(Debug, Clone)]
enum IniLine {
    Raw(String),
    Section { raw: String, name: String },
    KeyValue {
        section: String,
        key: String,
        value: String,
        inline_comment: Option<String>,
    },
}

/// Документ INI с сохранением структуры и комментариев
#[derive(Debug, Clone)]
pub struct IniDocument {
    lines: Vec<IniLine>,
}

impl IniDocument {
    /// Парсит текст INI-файла, не теряя порядок секций, ключей и комментарии
    pub fn parse(content: &str) -> Self {
        let mut lines = Vec::new();
        let mut current_section = String::new();

        for raw_line in content.lines() {
            let trimmed = raw_line.trim();
            if trimmed.is_empty() || trimmed.starts_with(';') || trimmed.starts_with('#') {
                lines.push(IniLine::Raw(raw_line.to_string()));
                continue;
            }

            if trimmed.starts_with('[') && trimmed.ends_with(']') {
                let name = trimmed[1..trimmed.len() - 1].trim().to_string();
                current_section = name.clone();
                lines.push(IniLine::Section {
                    raw: raw_line.to_string(),
                    name,
                });
                continue;
            }

            if let Some(eq_idx) = raw_line.find('=') {
                let key = raw_line[..eq_idx].trim().to_string();
                let rhs = &raw_line[eq_idx + 1..];
                let (value, inline_comment) = split_inline_comment(rhs);
                lines.push(IniLine::KeyValue {
                    section: current_section.clone(),
                    key,
                    value,
                    inline_comment,
                });
            } else {
                lines.push(IniLine::Raw(raw_line.to_string()));
            }
        }

        Self { lines }
    }

    /// Удаляет старые демо-секции ([Graphics], [Upscaling], [Display]) и комментирует устаревшие ключи
    pub fn clean_legacy_and_obsolete(&mut self) {
        let mut cleaned = Vec::with_capacity(self.lines.len());
        let mut skip_section = false;

        for line in self.lines.drain(..) {
            match &line {
                IniLine::Section { name, .. } => {
                    skip_section = LEGACY_DEMO_SECTIONS.contains(&name.to_lowercase().as_str());
                    if !skip_section {
                        cleaned.push(line);
                    }
                }
                IniLine::KeyValue { key, value, .. } => {
                    if skip_section {
                        continue;
                    }
                    let key_lower = key.to_lowercase();
                    if OBSOLETE_VODKA_KEYS.contains(&key_lower.as_str()) {
                        cleaned.push(IniLine::Raw(format!(
                            "; {key} = {value} (устаревший ключ VODKA 0.7.0)"
                        )));
                    } else {
                        cleaned.push(line);
                    }
                }
                IniLine::Raw(_) => {
                    if !skip_section {
                        cleaned.push(line);
                    }
                }
            }
        }

        // Убираем лишние пустые строки в конце файла
        while matches!(cleaned.last(), Some(IniLine::Raw(s)) if s.trim().is_empty()) {
            cleaned.pop();
        }
        self.lines = cleaned;
    }

    /// Возвращает карту текущих значений (section, key) -> value
    pub fn values_map(&self) -> HashMap<(String, String), String> {
        let mut map = HashMap::new();
        for line in &self.lines {
            if let IniLine::KeyValue {
                section,
                key,
                value,
                ..
            } = line
            {
                map.insert((section.to_lowercase(), key.to_lowercase()), value.clone());
            }
        }
        map
    }

    /// Обновляет значение существующего ключа либо аккуратно вставляет его в нужную секцию
    pub fn set(&mut self, section: &str, key: &str, new_value: &str) {
        let sec_lower = section.to_lowercase();
        let key_lower = key.to_lowercase();

        for line in &mut self.lines {
            if let IniLine::KeyValue {
                section: s,
                key: k,
                value,
                ..
            } = line
            {
                if s.to_lowercase() == sec_lower && k.to_lowercase() == key_lower {
                    *value = new_value.to_string();
                    return;
                }
            }
        }

        let mut section_end_idx: Option<usize> = None;
        let mut in_target_section = false;

        for (idx, line) in self.lines.iter().enumerate() {
            match line {
                IniLine::Section { name, .. } => {
                    if in_target_section {
                        section_end_idx = Some(idx);
                        break;
                    }
                    if name.to_lowercase() == sec_lower {
                        in_target_section = true;
                        section_end_idx = Some(idx + 1);
                    }
                }
                IniLine::KeyValue { .. } if in_target_section => {
                    section_end_idx = Some(idx + 1);
                }
                _ => {}
            }
        }

        let new_entry = IniLine::KeyValue {
            section: section.to_string(),
            key: key.to_string(),
            value: new_value.to_string(),
            inline_comment: None,
        };

        if let Some(insert_at) = section_end_idx {
            self.lines.insert(insert_at, new_entry);
        } else {
            if !self.lines.is_empty() {
                self.lines.push(IniLine::Raw(String::new()));
            }
            self.lines.push(IniLine::Section {
                raw: format!("[{section}]"),
                name: section.to_string(),
            });
            self.lines.push(new_entry);
        }
    }

    /// Сериализует документ обратно в текст settings.ini с сохранением комментариев
    pub fn serialize(&self) -> String {
        let mut out = Vec::with_capacity(self.lines.len());
        for line in &self.lines {
            match line {
                IniLine::Raw(raw) => out.push(raw.clone()),
                IniLine::Section { raw, .. } => out.push(raw.clone()),
                IniLine::KeyValue {
                    key,
                    value,
                    inline_comment,
                    ..
                } => {
                    if let Some(comment) = inline_comment {
                        out.push(format!("{key} = {value} {comment}"));
                    } else {
                        out.push(format!("{key} = {value}"));
                    }
                }
            }
        }
        let mut text = out.join("\r\n");
        if !text.ends_with('\n') {
            text.push_str("\r\n");
        }
        text
    }
}

/// Отделяет inline-комментарий (`;` или `#`) от значения ключа
fn split_inline_comment(rhs: &str) -> (String, Option<String>) {
    for (idx, ch) in rhs.char_indices() {
        if ch == ';' || ch == '#' {
            let val = rhs[..idx].trim().to_string();
            let comment = rhs[idx..].trim().to_string();
            return (val, Some(comment));
        }
    }
    (rhs.trim().to_string(), None)
}

/// Единая таблица правил реального VODKA 0.7.0 settings.ini ([picture] и [untested])
fn build_vodka_rules_table(
    hw: &HardwareInfo,
    preset: Preset,
    vram: &VramBudgetReport,
    upscaler: &UpscalerRecommendation,
) -> Vec<SettingRule> {
    let vram_gb = hw.gpu.vram_total_mb as f64 / 1024.0;
    let is_low_vram = vram_gb <= 8.5;
    let is_high_vram = vram_gb > 12.5;
    let low_ram = hw.ram.total_mb <= 17_000;

    let q_main = match preset {
        Preset::MaxFps => "low",
        Preset::Balanced => {
            if is_low_vram {
                "low"
            } else {
                "medium"
            }
        }
        Preset::Quality => {
            if is_high_vram {
                "high"
            } else {
                "medium"
            }
        }
    };

    let q_shadows = match preset {
        Preset::MaxFps => "low",
        Preset::Balanced => {
            if is_low_vram {
                "low"
            } else {
                "medium"
            }
        }
        Preset::Quality => {
            if is_high_vram {
                "high"
            } else {
                "medium"
            }
        }
    };

    let lod_val = match preset {
        Preset::MaxFps => "0.5",
        Preset::Balanced => {
            if is_low_vram {
                "0.5"
            } else {
                "0.75"
            }
        }
        Preset::Quality => {
            if is_high_vram {
                "1"
            } else {
                "0.75"
            }
        }
    };

    let reflex = if hw.gpu.vendor == GpuVendor::Nvidia {
        "boost"
    } else {
        "off"
    };

    vec![
        // [picture] — основные параметры рендера VODKA 0.7.0
        SettingRule {
            section: "picture",
            key: "frame_rate",
            label: "Лимит FPS движка",
            value: "60".to_string(),
        },
        SettingRule {
            section: "picture",
            key: "upscaler",
            label: "Апскейлер",
            value: upscaler.kind.as_ini_str().to_string(),
        },
        SettingRule {
            section: "picture",
            key: "upscaler_mode",
            label: "Режим апскейлера",
            value: upscaler.mode.as_ini_str().to_string(),
        },
        SettingRule {
            section: "picture",
            key: "upscaler_sharpening",
            label: "Резкость апскейлера (анти-гостинг)",
            value: "0.2".to_string(),
        },
        SettingRule {
            section: "picture",
            key: "frame_generation",
            label: "Генерация кадров",
            value: upscaler.frame_generation.clone(),
        },
        SettingRule {
            section: "picture",
            key: "frame_generator",
            label: "Движок Frame Gen",
            value: upscaler.frame_generator.clone(),
        },
        SettingRule {
            section: "picture",
            key: "reflex",
            label: "NVIDIA Reflex",
            value: reflex.to_string(),
        },
        SettingRule {
            section: "picture",
            key: "texture_detail",
            label: "Детализация текстур (VRAM)",
            value: vram.texture_tier.as_vodka_texture_detail().to_string(),
        },
        SettingRule {
            section: "picture",
            key: "motion_blur",
            label: "Размытие в движении",
            value: "off".to_string(),
        },
        SettingRule {
            section: "picture",
            key: "aim_vignette",
            label: "Виньетка скорости / прицела (фикс двоения)",
            value: "off".to_string(),
        },
        SettingRule {
            section: "picture",
            key: "ray_reconstruction",
            label: "DLSS Ray Reconstruction",
            value: "off".to_string(),
        },
        // [untested] — реальные графические ключи движка RAGE в VODKA 0.7.0
        SettingRule {
            section: "untested",
            key: "directional_shadow_quality",
            label: "Тени от солнца",
            value: q_shadows.to_string(),
        },
        SettingRule {
            section: "untested",
            key: "local_shadow_quality",
            label: "Локальные тени",
            value: q_shadows.to_string(),
        },
        SettingRule {
            section: "untested",
            key: "shadow_soft_shadows",
            label: "Мягкие тени",
            value: q_shadows.to_string(),
        },
        SettingRule {
            section: "untested",
            key: "global_illumination_quality",
            label: "Глобальное освещение (GI)",
            value: q_main.to_string(),
        },
        SettingRule {
            section: "untested",
            key: "lighting_quality",
            label: "Качество освещения",
            value: q_main.to_string(),
        },
        SettingRule {
            section: "untested",
            key: "reflection_quality",
            label: "Отражения",
            value: if preset == Preset::Quality && !is_low_vram {
                "medium"
            } else {
                "low"
            }
            .to_string(),
        },
        SettingRule {
            section: "untested",
            key: "volumetrics_quality",
            label: "Объёмный туман",
            value: q_main.to_string(),
        },
        SettingRule {
            section: "untested",
            key: "volumetrics_lighting_quality",
            label: "Объёмный свет",
            value: q_main.to_string(),
        },
        SettingRule {
            section: "untested",
            key: "volumetrics_raymarch_resolution_unclamped",
            label: "Full-res Raymarch тумана",
            value: "off".to_string(),
        },
        SettingRule {
            section: "untested",
            key: "water_quality",
            label: "Качество воды",
            value: q_main.to_string(),
        },
        SettingRule {
            section: "untested",
            key: "water_lighting_quality",
            label: "Освещение воды",
            value: q_main.to_string(),
        },
        SettingRule {
            section: "untested",
            key: "water_reflection_ssr",
            label: "SSR-отражения воды",
            value: if preset == Preset::Quality && is_high_vram {
                "on"
            } else {
                "off"
            }
            .to_string(),
        },
        SettingRule {
            section: "untested",
            key: "bvh_quality",
            label: "RT-структуры (BVH)",
            value: if preset == Preset::Quality && is_high_vram {
                "medium"
            } else {
                "low"
            }
            .to_string(),
        },
        SettingRule {
            section: "untested",
            key: "rt_directional_shadows",
            label: "RT-тени солнца",
            value: "medium".to_string(),
        },
        SettingRule {
            section: "untested",
            key: "rt_local_shadows",
            label: "RT-локальные тени",
            value: "low".to_string(),
        },
        SettingRule {
            section: "untested",
            key: "rt_dynamic_shadows",
            label: "RT-динамические тени",
            value: "off".to_string(),
        },
        SettingRule {
            section: "untested",
            key: "rt_lod_light_shadows",
            label: "RT-тени дальнего света",
            value: "off".to_string(),
        },
        SettingRule {
            section: "untested",
            key: "lod_scale",
            label: "Дальность объектов (LOD)",
            value: lod_val.to_string(),
        },
        SettingRule {
            section: "untested",
            key: "grass_lod",
            label: "Дальность травы",
            value: lod_val.to_string(),
        },
        SettingRule {
            section: "untested",
            key: "vehicle_hd_count",
            label: "Кол-во HD-авто в VRAM",
            value: if is_low_vram { "0" } else { "2" }.to_string(),
        },
        SettingRule {
            section: "untested",
            key: "max_tex_upgrades_per_frame",
            label: "Апгрейдов текстур / кадр",
            value: if low_ram { "2" } else { "5" }.to_string(),
        },
        SettingRule {
            section: "untested",
            key: "vrs_enabled",
            label: "Variable Rate Shading (выкл = без двоения снизу)",
            value: "off".to_string(),
        },
        SettingRule {
            section: "untested",
            key: "async_compute_enabled",
            label: "Async Compute",
            value: "on".to_string(),
        },
        SettingRule {
            section: "untested",
            key: "transfer_queues_enabled",
            label: "Transfer Queues",
            value: "on".to_string(),
        },
        SettingRule {
            section: "untested",
            key: "tree_tessellation_enabled",
            label: "Тесселяция деревьев",
            value: "off".to_string(),
        },
    ]
}

/// Числовой ранг для определения направления изменения (Improved / Degraded / Neutral)
fn quality_rank(val: &str) -> Option<f64> {
    match val.trim().to_lowercase().as_str() {
        "off" | "false" | "0" | "2 levels down" => Some(0.0),
        "low" | "performance" | "1 level down" => Some(1.0),
        "medium" | "balanced" => Some(2.0),
        "high" | "quality" | "full" => Some(3.0),
        "ultra" | "native" | "boost" => Some(4.0),
        "on" | "true" | "2x" => Some(1.0),
        other => other.parse::<f64>().ok(),
    }
}

fn evaluate_direction(before: &str, after: &str) -> ChangeDirection {
    if before == "—" || before.eq_ignore_ascii_case(after) {
        return ChangeDirection::Neutral;
    }
    match (quality_rank(before), quality_rank(after)) {
        (Some(b), Some(a)) if (a - b).abs() > f64::EPSILON => {
            if a > b {
                ChangeDirection::Improved
            } else {
                ChangeDirection::Degraded
            }
        }
        _ => ChangeDirection::Neutral,
    }
}

/// Шаблон нового VODKA settings.ini, если файла ещё нет на диске
fn default_ini_template() -> &'static str {
    "; GTA6 Auto-Tuner — сгенерированный конфиг VODKA 0.7.0\r\n\
     \r\n\
     [picture]\r\n\
     \r\n\
     [untested]\r\n"
}

/// Читает текущее разрешение из GTA6-VODKA.cmd (LARP_RESOLUTION), если скрипт найден
pub fn detect_cmd_resolution(game_dir: Option<&str>) -> Option<String> {
    let dir = game_dir.map(str::trim).filter(|s| !s.is_empty())?;
    let cmd = Path::new(dir).join("GTA6-VODKA.cmd");
    let text = fs::read_to_string(cmd).ok()?;
    for line in text.lines() {
        let t = line.trim();
        if t.to_lowercase().starts_with("rem ") {
            continue;
        }
        if let Some(pos) = t.find("LARP_RESOLUTION=") {
            let val = t[pos + "LARP_RESOLUTION=".len()..].trim_matches('"').trim();
            if val.contains('x') {
                return Some(val.to_string());
            }
        }
    }
    None
}

/// Строит полный пресет, вычисляет diff «было → станет» и генерирует итоговый текст settings.ini
pub fn generate_preset(
    preset: Preset,
    hw: &HardwareInfo,
    game_dir: Option<&str>,
    ini_path: &Path,
    params: &TuneParams,
) -> PresetResult {
    let resolution = params
        .resolution
        .clone()
        .filter(|s| s.contains('x'))
        .or_else(|| detect_cmd_resolution(game_dir))
        .unwrap_or_else(|| {
            if hw.monitor.width >= 2560 {
                "2560x1440".to_string()
            } else {
                "1920x1080".to_string()
            }
        });

    let frame_gen = params.frame_gen.unwrap_or(FrameGenChoice::Auto);
    let vram_budget = calculate_vram_budget(hw, preset, Some(&resolution));
    let upscaler = select_upscaler(hw, preset, game_dir, Some(&resolution), frame_gen);
    let rules = build_vodka_rules_table(hw, preset, &vram_budget, &upscaler);

    let ini_existed = ini_path.exists();
    let base_content = if ini_existed {
        fs::read_to_string(ini_path).unwrap_or_else(|_| default_ini_template().to_string())
    } else {
        default_ini_template().to_string()
    };

    let mut doc = IniDocument::parse(&base_content);
    doc.clean_legacy_and_obsolete();
    let existing_values = doc.values_map();

    let mut changes = Vec::with_capacity(rules.len());
    let mut changed_count = 0usize;

    for rule in rules {
        let lookup_key = (rule.section.to_lowercase(), rule.key.to_lowercase());
        let before = if ini_existed {
            existing_values
                .get(&lookup_key)
                .cloned()
                .unwrap_or_else(|| "—".to_string())
        } else {
            "—".to_string()
        };

        if !before.eq_ignore_ascii_case(&rule.value) {
            changed_count += 1;
        }

        let direction = evaluate_direction(&before, &rule.value);
        doc.set(rule.section, rule.key, &rule.value);

        changes.push(Change {
            section: rule.section.to_string(),
            key: rule.key.to_string(),
            label: rule.label.to_string(),
            before,
            after: rule.value,
            direction,
        });
    }

    let has_launch_scripts = game_dir
        .map(|d| Path::new(d).join("GTA6-VODKA.cmd").is_file())
        .unwrap_or(false);

    PresetResult {
        preset,
        resolution,
        vram_budget,
        upscaler,
        changes,
        changed_count,
        generated_ini: doc.serialize(),
        target_path: ini_path.display().to_string(),
        ini_existed,
        has_launch_scripts,
    }
}

/// Синхронизирует параметры запуска в GTA6-VODKA.cmd и GTA6-VODKA.vbs (если найдены в папке VODKA)
pub fn update_launch_scripts(
    game_dir: &Path,
    resolution: &str,
    console_profile: &str,
    stream_budget_mb: u64,
    card_budget_mb: u64,
) {
    let cmd_path = game_dir.join("GTA6-VODKA.cmd");
    if cmd_path.is_file() {
        if let Ok(content) = fs::read_to_string(&cmd_path) {
            let mut out = Vec::new();
            for line in content.lines() {
                let trimmed = line.trim();
                if trimmed.starts_with("set \"LARP_RESOLUTION=") {
                    out.push(format!("set \"LARP_RESOLUTION={resolution}\""));
                } else if line.contains("--execute") {
                    let mut next = replace_cli_flag(line, "--console", console_profile);
                    next = replace_cli_flag(&next, "--stream-budget", &stream_budget_mb.to_string());
                    next = replace_cli_flag(&next, "--card-budget", &card_budget_mb.to_string());
                    out.push(next);
                } else {
                    out.push(line.to_string());
                }
            }
            let _ = fs::write(&cmd_path, out.join("\r\n") + "\r\n");
        }
    }

    let vbs_path = game_dir.join("GTA6-VODKA.vbs");
    if vbs_path.is_file() {
        if let Ok(content) = fs::read_to_string(&vbs_path) {
            let mut out = Vec::new();
            for line in content.lines() {
                if line.contains("env(\"LARP_RESOLUTION\")") {
                    out.push(format!("env(\"LARP_RESOLUTION\")                = \"{resolution}\""));
                } else if line.contains("--execute") {
                    let mut next = replace_cli_flag(line, "--console", console_profile);
                    next = replace_cli_flag(&next, "--stream-budget", &stream_budget_mb.to_string());
                    next = replace_cli_flag(&next, "--card-budget", &card_budget_mb.to_string());
                    out.push(next);
                } else {
                    out.push(line.to_string());
                }
            }
            let _ = fs::write(&vbs_path, out.join("\r\n") + "\r\n");
        }
    }
}

/// Заменяет значение флага вида `--flag value` в командной строке (или добавляет в конец)
fn replace_cli_flag(line: &str, flag: &str, new_val: &str) -> String {
    if let Some(pos) = line.find(flag) {
        let after_flag = &line[pos + flag.len()..];
        let trimmed_start = after_flag.trim_start();
        let spaces_len = after_flag.len() - trimmed_start.len();
        let val_end = trimmed_start
            .find(|c: char| c.is_whitespace() || c == '"')
            .unwrap_or(trimmed_start.len());
        let prefix = &line[..pos + flag.len() + spaces_len];
        let suffix = &trimmed_start[val_end..];
        format!("{prefix}{new_val}{suffix}")
    } else if line.trim_end().ends_with('"') {
        let trimmed = line.trim_end();
        format!("{} {flag} {new_val}\"", &trimmed[..trimmed.len() - 1])
    } else {
        format!("{line} {flag} {new_val}")
    }
}
