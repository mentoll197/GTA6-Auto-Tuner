use crate::hardware::HardwareInfo;
use serde::{Deserialize, Serialize};

/// Резерв операционной системы (1.2 ГБ = 1228 МБ)
pub const OS_RESERVE_MB: u64 = 1228;

/// Выбираемый пользователем пресет оптимизации
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Preset {
    MaxFps,
    Balanced,
    Quality,
}

/// Классификация качества текстур по доступному бюджету VRAM
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TextureTier {
    Low,
    Medium,
    High,
    Ultra,
}

impl TextureTier {
    /// Маппинг тира текстур в реальный ключ VODKA 0.7.0 `texture_detail`
    pub fn as_vodka_texture_detail(self) -> &'static str {
        match self {
            TextureTier::Low => "2 levels down",
            TextureTier::Medium => "1 level down",
            TextureTier::High | TextureTier::Ultra => "full",
        }
    }
}

/// Результат расчёта безопасного бюджета VRAM и лимитов VODKA
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VramBudgetReport {
    pub total_vram_mb: u64,
    pub os_reserve_mb: u64,
    pub framebuffer_mb: u64,
    pub overhead_mb: u64,
    pub safe_budget_mb: u64,
    pub estimated_usage_mb: u64,
    pub card_budget_mb: u64,
    pub stream_budget_mb: u64,
    pub console_profile: String,
    pub texture_tier: TextureTier,
    pub vram_overflow_risk: bool,
}

/// Парсит строку разрешения вида "2560x1440" в (width, height)
pub fn parse_resolution(res: &str, fallback_w: u32, fallback_h: u32) -> (u32, u32) {
    let parts: Vec<&str> = res.split('x').collect();
    if parts.len() == 2 {
        if let (Ok(w), Ok(h)) = (parts[0].trim().parse::<u32>(), parts[1].trim().parse::<u32>()) {
            if w >= 640 && h >= 360 {
                return (w, h);
            }
        }
    }
    (fallback_w, fallback_h)
}

/// Рассчитывает безопасный бюджет VRAM, лимиты VODKA (--card-budget / --stream-budget),
/// тир текстур и риск переполнения видеопамяти.
pub fn calculate_vram_budget(
    hw: &HardwareInfo,
    preset: Preset,
    target_resolution: Option<&str>,
) -> VramBudgetReport {
    let total_vram_mb = hw.gpu.vram_total_mb;
    let (width, height) = match target_resolution {
        Some(res) => parse_resolution(res, hw.monitor.width, hw.monitor.height),
        None => (hw.monitor.width, hw.monitor.height),
    };

    let bpp_bytes: u64 = if hw.monitor.hdr_enabled { 8 } else { 4 };
    let pixels: u64 = (width as u64) * (height as u64);
    let framebuffer_bytes = pixels.saturating_mul(bpp_bytes).saturating_mul(2);
    let framebuffer_mb = (framebuffer_bytes / (1024 * 1024)).max(1);
    let overhead_mb = (total_vram_mb as f64 * 0.10).round() as u64;

    let reserved_total = OS_RESERVE_MB
        .saturating_add(framebuffer_mb)
        .saturating_add(overhead_mb);
    let safe_budget_mb = total_vram_mb.saturating_sub(reserved_total);

    let vram_gb = total_vram_mb as f64 / 1024.0;
    let is_low_vram = vram_gb <= 8.5;
    let is_mid_vram = vram_gb > 8.5 && vram_gb <= 12.5;

    // Реальные лимиты VODKA: оставляем 800–1200 МБ системе Windows/DWM
    let sys_reserve = if is_low_vram {
        800
    } else if is_mid_vram {
        1000
    } else {
        1200
    };
    let card_budget_mb = ((total_vram_mb.saturating_sub(sys_reserve)) / 100 * 100).max(4000);

    let console_profile = if !is_low_vram && !is_mid_vram && preset != Preset::MaxFps {
        "series-x".to_string()
    } else {
        "series-s".to_string()
    };

    let stream_budget_mb = if is_low_vram {
        match preset {
            Preset::MaxFps => 1800,
            Preset::Balanced | Preset::Quality => 2000,
        }
    } else if is_mid_vram {
        match preset {
            Preset::MaxFps => 2400,
            Preset::Balanced => 2800,
            Preset::Quality => 3200,
        }
    } else {
        match preset {
            Preset::MaxFps => 3000,
            Preset::Balanced | Preset::Quality => 3800,
        }
    };

    // Тир текстур под объём VRAM и пресет
    let texture_tier = if total_vram_mb < 6500 {
        TextureTier::Low
    } else if is_low_vram {
        match preset {
            Preset::MaxFps | Preset::Balanced => TextureTier::Medium, // 1 level down
            Preset::Quality => TextureTier::High,                     // full (с риском overflow на 1440p+)
        }
    } else if is_mid_vram {
        match preset {
            Preset::MaxFps => TextureTier::Medium,
            Preset::Balanced | Preset::Quality => TextureTier::High,
        }
    } else {
        match preset {
            Preset::MaxFps => TextureTier::High,
            Preset::Balanced | Preset::Quality => TextureTier::Ultra,
        }
    };

    // Оценка пикового потребления VRAM в открытом мире VODKA
    let texture_footprint_mb: u64 = match texture_tier {
        TextureTier::Low => 2800,
        TextureTier::Medium => 3900,
        TextureTier::High => 5400,
        TextureTier::Ultra => 7400,
    };
    let preset_extra_mb: u64 = match preset {
        Preset::MaxFps => 950,
        Preset::Balanced => 1350,
        Preset::Quality => 2100,
    };
    let res_extra_mb: u64 = if width >= 3840 {
        950
    } else if width >= 2560 {
        450
    } else {
        0
    };

    let estimated_usage_mb = texture_footprint_mb
        .saturating_add(preset_extra_mb)
        .saturating_add(res_extra_mb);

    let vram_overflow_risk = estimated_usage_mb > card_budget_mb;

    VramBudgetReport {
        total_vram_mb,
        os_reserve_mb: OS_RESERVE_MB,
        framebuffer_mb,
        overhead_mb,
        safe_budget_mb,
        estimated_usage_mb,
        card_budget_mb,
        stream_budget_mb,
        console_profile,
        texture_tier,
        vram_overflow_risk,
    }
}
