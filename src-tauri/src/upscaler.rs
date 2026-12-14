use crate::hardware::{GpuVendor, HardwareInfo};
use crate::vram_budget::{parse_resolution, Preset};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

/// Тип выбранного апскейлера
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum UpscalerKind {
    Dlss,
    Fsr,
    Xess,
    NativeTaa,
}

impl UpscalerKind {
    /// Реальное значение ключа `upscaler` в VODKA 0.7.0 settings.ini
    pub fn as_ini_str(self) -> &'static str {
        match self {
            UpscalerKind::Dlss => "dlss",
            UpscalerKind::Fsr => "fsr",
            UpscalerKind::Xess => "fsr",
            UpscalerKind::NativeTaa => "off",
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            UpscalerKind::Dlss => "DLSS",
            UpscalerKind::Fsr => "FSR 3.1",
            UpscalerKind::Xess => "XeSS",
            UpscalerKind::NativeTaa => "TAAU",
        }
    }
}

/// Режим качества апскейлера
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum UpscalerMode {
    Native,
    Quality,
    Balanced,
    Performance,
}

impl UpscalerMode {
    /// Реальное значение ключа `upscaler_mode` в VODKA 0.7.0 settings.ini
    pub fn as_ini_str(self) -> &'static str {
        match self {
            UpscalerMode::Native => "native",
            UpscalerMode::Quality => "quality",
            UpscalerMode::Balanced => "balanced",
            UpscalerMode::Performance => "performance",
        }
    }

    fn scale_factor(self) -> f64 {
        match self {
            UpscalerMode::Native => 1.0,
            UpscalerMode::Quality => 0.667,
            UpscalerMode::Balanced => 0.58,
            UpscalerMode::Performance => 0.5,
        }
    }
}

/// Выбор генерации кадров пользователем
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum FrameGenChoice {
    #[default]
    Auto,
    Fsr,
    Dlss,
    Off,
}

/// Найденные DLL апскейлеров и рантаймов в папке игры/VODKA
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DetectedUpscalerDlls {
    pub has_dlss_dll: bool,
    pub has_dlss_int8_dll: bool,
    pub has_fsr_dll: bool,
    pub has_streamline_dll: bool,
    pub has_xess_dll: bool,
}

/// Итоговая рекомендация по апскейлеру и генерации кадров
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpscalerRecommendation {
    pub kind: UpscalerKind,
    pub mode: UpscalerMode,
    pub frame_generator: String,
    pub frame_generation: String,
    pub internal_resolution: String,
    pub detected_dlls: DetectedUpscalerDlls,
    pub reason: String,
}

/// Округляет размер до кратности 16 пикселям (требование VODKA 0.7.0 для буферов отражений)
fn round16(value: f64) -> u32 {
    let rounded = ((value / 16.0).round() as u32).saturating_mul(16);
    rounded.max(16)
}

/// Определяет поколение NVIDIA RTX (20, 30, 40, 50) по названию карты
fn nvidia_rtx_series(gpu_name: &str) -> Option<u32> {
    let upper = gpu_name.to_uppercase();
    let idx = upper.find("RTX")?;
    let rest = &upper[idx + 3..];
    let digits: String = rest
        .chars()
        .skip_while(|c| !c.is_ascii_digit())
        .take_while(|c| c.is_ascii_digit())
        .collect();
    if digits.len() >= 4 {
        digits[..2].parse::<u32>().ok()
    } else {
        None
    }
}

/// Читает LARP_FSR_PATH из GTA6-VODKA.cmd, если рантайм FSR лежит в соседней папке
fn extract_fsr_path_from_cmd(root: &Path) -> Option<String> {
    let cmd = root.join("GTA6-VODKA.cmd");
    let text = fs::read_to_string(cmd).ok()?;
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.to_lowercase().starts_with("rem ") {
            continue;
        }
        if let Some(pos) = trimmed.find("LARP_FSR_PATH=") {
            let val = trimmed[pos + "LARP_FSR_PATH=".len()..]
                .trim_matches('"')
                .trim();
            if !val.is_empty() && Path::new(val).is_dir() {
                return Some(val.to_string());
            }
        }
    }
    None
}

/// Ищет DLL апскейлеров в корне папки игры/VODKA и подпапках
pub fn scan_game_dir_dlls(game_dir: Option<&str>) -> DetectedUpscalerDlls {
    let mut detected = DetectedUpscalerDlls::default();
    let Some(dir_str) = game_dir.map(str::trim).filter(|s| !s.is_empty()) else {
        return detected;
    };

    let root = Path::new(dir_str);
    if !root.exists() || !root.is_dir() {
        return detected;
    }

    let mut dirs_to_check = vec![root.to_path_buf()];
    for sub in ["bin", "dlss", "dlss-int8", "fsr", "xess", "streamline", "plugins"] {
        let candidate = root.join(sub);
        if candidate.is_dir() {
            dirs_to_check.push(candidate);
        }
    }
    if let Some(ext_fsr) = extract_fsr_path_from_cmd(root) {
        dirs_to_check.push(Path::new(&ext_fsr).to_path_buf());
    }

    for dir in dirs_to_check {
        let Ok(entries) = fs::read_dir(dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let file_name = entry.file_name().to_string_lossy().to_lowercase();
            if !file_name.ends_with(".dll") {
                continue;
            }
            if file_name == "nvngx_dlss.dll" {
                detected.has_dlss_dll = true;
            } else if file_name == "dlssg_sm86.dll" {
                detected.has_dlss_int8_dll = true;
            } else if file_name.starts_with("amd_fidelityfx_fsr")
                || file_name.starts_with("amd_fidelityfx_upscaler")
                || file_name.starts_with("amd_fidelityfx_loader")
            {
                detected.has_fsr_dll = true;
            } else if file_name == "sl.interposer.dll" {
                detected.has_streamline_dll = true;
            } else if file_name == "libxess.dll" {
                detected.has_xess_dll = true;
            }
        }
    }

    detected
}

/// Подбирает оптимальный апскейлер, режим и генерацию кадров под реальную VODKA 0.7.0
pub fn select_upscaler(
    hw: &HardwareInfo,
    preset: Preset,
    game_dir: Option<&str>,
    target_resolution: Option<&str>,
    frame_gen_choice: FrameGenChoice,
) -> UpscalerRecommendation {
    let dlls = scan_game_dir_dlls(game_dir);
    let game_dir_set = game_dir.map(|s| !s.trim().is_empty()).unwrap_or(false);

    let dlss_ok = hw.gpu.supports_dlss && (!game_dir_set || dlls.has_dlss_dll);
    let fsr_ok = hw.gpu.supports_fsr && (!game_dir_set || dlls.has_fsr_dll);
    let xess_ok = hw.gpu.supports_xess && (!game_dir_set || dlls.has_xess_dll);

    let (kind, reason) = if dlss_ok {
        (
            UpscalerKind::Dlss,
            if dlls.has_dlss_int8_dll {
                "DLSS (Preset K + INT8 Accelerator) — лучший вариант для RTX".to_string()
            } else if game_dir_set {
                "Найден nvngx_dlss.dll и подтверждена поддержка NVIDIA RTX".to_string()
            } else {
                "Выбран DLSS по аппаратной поддержке NVIDIA RTX".to_string()
            },
        )
    } else if fsr_ok {
        (
            UpscalerKind::Fsr,
            "Найден модуль AMD FidelityFX FSR 3.1".to_string(),
        )
    } else if xess_ok {
        (
            UpscalerKind::Xess,
            "Найден libxess.dll в папке игры".to_string(),
        )
    } else {
        (
            UpscalerKind::NativeTaa,
            "DLL апскейлеров не найдены — используется встроенный TAAU".to_string(),
        )
    };

    let (width, height) = match target_resolution {
        Some(res) => parse_resolution(res, hw.monitor.width, hw.monitor.height),
        None => (hw.monitor.width, hw.monitor.height),
    };
    let is_low_vram = (hw.gpu.vram_total_mb as f64 / 1024.0) <= 8.5;

    let mode = if kind == UpscalerKind::NativeTaa {
        UpscalerMode::Native
    } else {
        match preset {
            Preset::MaxFps => {
                if width >= 2560 {
                    UpscalerMode::Performance
                } else {
                    UpscalerMode::Balanced
                }
            }
            Preset::Balanced => {
                if width >= 3840 || (is_low_vram && width >= 2560) {
                    UpscalerMode::Performance
                } else if width >= 2560 {
                    UpscalerMode::Balanced
                } else {
                    UpscalerMode::Quality
                }
            }
            Preset::Quality => {
                if width >= 3840 || (is_low_vram && width >= 2560) {
                    UpscalerMode::Balanced
                } else {
                    UpscalerMode::Quality
                }
            }
        }
    };

    // Выбор генерации кадров:
    // На RTX 40/50 работает нативный DLSS FG (аппаратный Optical Flow, без двоения авто).
    // На RTX 20/30 и AMD программный FSR 3.1 FG вызывает двоение быстрых машин/бампера на скорости,
    // поэтому в режиме Auto отключаем FG (при желании пользователь может включить FSR 2x вручную).
    let rtx_gen = nvidia_rtx_series(&hw.gpu.name);
    let (frame_generator, frame_generation) = match frame_gen_choice {
        FrameGenChoice::Off => ("fsr".to_string(), "off".to_string()),
        FrameGenChoice::Fsr => ("fsr".to_string(), "2x".to_string()),
        FrameGenChoice::Dlss => ("dlss".to_string(), "2x".to_string()),
        FrameGenChoice::Auto => {
            if hw.gpu.vendor == GpuVendor::Nvidia
                && rtx_gen.map(|g| g >= 40).unwrap_or(false)
                && dlls.has_streamline_dll
            {
                ("dlss".to_string(), "2x".to_string())
            } else {
                ("fsr".to_string(), "off".to_string())
            }
        }
    };

    let internal_w = round16(width as f64 * mode.scale_factor());
    let internal_h = round16(height as f64 * mode.scale_factor());
    let internal_resolution = format!("{internal_w}x{internal_h}");

    UpscalerRecommendation {
        kind,
        mode,
        frame_generator,
        frame_generation,
        internal_resolution,
        detected_dlls: dlls,
        reason,
    }
}
