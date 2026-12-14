use anyhow::Result;
use serde::{Deserialize, Serialize};
use sysinfo::System;

/// Производитель видеокарты
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GpuVendor {
    Nvidia,
    Amd,
    Intel,
    Unknown,
}

/// Информация о видеокарте (DXGI)
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GpuInfo {
    pub name: String,
    pub vendor: GpuVendor,
    pub vram_total_mb: u64,
    pub vram_free_mb: u64,
    pub supports_dlss: bool,
    pub supports_fsr: bool,
    pub supports_xess: bool,
}

/// Информация о процессоре (sysinfo)
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CpuInfo {
    pub model: String,
    pub physical_cores: usize,
    pub logical_threads: usize,
    pub frequency_mhz: u64,
}

/// Информация об оперативной памяти (sysinfo)
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RamInfo {
    pub total_mb: u64,
    pub free_mb: u64,
}

/// Информация об основном мониторе (WinAPI GDI / DXGI)
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MonitorInfo {
    pub width: u32,
    pub height: u32,
    pub refresh_rate: u32,
    pub hdr_enabled: bool,
}

/// Сводная структура железа ПК
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HardwareInfo {
    pub gpu: GpuInfo,
    pub cpu: CpuInfo,
    pub ram: RamInfo,
    pub monitor: MonitorInfo,
}

/// Определяет производителя по PCI Vendor ID
fn vendor_from_pci_id(vendor_id: u32) -> GpuVendor {
    match vendor_id {
        0x10DE => GpuVendor::Nvidia,
        0x1002 | 0x1022 => GpuVendor::Amd,
        0x8086 => GpuVendor::Intel,
        _ => GpuVendor::Unknown,
    }
}

/// Базовое определение поддержки DLSS / FSR / XeSS по вендору и названию модели GPU
fn detect_upscaler_capabilities(vendor: GpuVendor, name: &str) -> (bool, bool, bool) {
    let lower = name.to_lowercase();
    let supports_dlss = vendor == GpuVendor::Nvidia && lower.contains("rtx");
    // FSR 2/3 и XeSS (DP4a-путь) работают практически на любых современных DX12 GPU
    let supports_fsr = matches!(vendor, GpuVendor::Nvidia | GpuVendor::Amd | GpuVendor::Intel);
    let supports_xess = match vendor {
        GpuVendor::Intel => lower.contains("arc") || lower.contains("xe"),
        GpuVendor::Nvidia => lower.contains("rtx") || lower.contains("gtx 16"),
        GpuVendor::Amd => lower.contains("rx 6") || lower.contains("rx 7") || lower.contains("rx 8") || lower.contains("rx 9"),
        GpuVendor::Unknown => false,
    };
    (supports_dlss, supports_fsr, supports_xess)
}

/// Сканирует CPU и RAM через крейт sysinfo (кроссплатформенно)
fn scan_cpu_and_ram() -> (CpuInfo, RamInfo) {
    let mut sys = System::new_all();
    sys.refresh_cpu_all();
    sys.refresh_memory();

    let cpus = sys.cpus();
    let model = cpus
        .first()
        .map(|c| c.brand().trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "Unknown CPU".to_string());

    let frequency_mhz = cpus
        .iter()
        .map(|c| c.frequency())
        .max()
        .unwrap_or(0);

    let logical_threads = cpus.len().max(1);
    let physical_cores = sys.physical_core_count().unwrap_or((logical_threads / 2).max(1));

    // В sysinfo 0.33 total_memory / available_memory возвращают байты
    let total_mb = sys.total_memory() / (1024 * 1024);
    let free_mb = sys.available_memory() / (1024 * 1024);

    (
        CpuInfo {
            model,
            physical_cores,
            logical_threads,
            frequency_mhz,
        },
        RamInfo { total_mb, free_mb },
    )
}

/// Полное сканирование железа ПК
pub fn scan_hardware() -> Result<HardwareInfo> {
    let (cpu, ram) = scan_cpu_and_ram();
    let gpu = scan_gpu()?;
    let monitor = scan_monitor()?;

    Ok(HardwareInfo {
        gpu,
        cpu,
        ram,
        monitor,
    })
}

#[cfg(windows)]
fn scan_gpu() -> Result<GpuInfo> {
    use windows::core::Interface;
    use windows::Win32::Graphics::Dxgi::{
        CreateDXGIFactory1, IDXGIAdapter1, IDXGIAdapter3, IDXGIFactory1,
        DXGI_ADAPTER_FLAG_SOFTWARE, DXGI_MEMORY_SEGMENT_GROUP_LOCAL, DXGI_QUERY_VIDEO_MEMORY_INFO,
    };

    unsafe {
        let factory: IDXGIFactory1 = CreateDXGIFactory1()
            .map_err(|e| anyhow::anyhow!("Не удалось создать DXGI Factory: {e}"))?;

        let mut best_gpu: Option<GpuInfo> = None;
        let mut index: u32 = 0;

        loop {
            let adapter: IDXGIAdapter1 = match factory.EnumAdapters1(index) {
                Ok(a) => a,
                Err(_) => break,
            };
            index += 1;

            let desc = match adapter.GetDesc1() {
                Ok(d) => d,
                Err(_) => continue,
            };

            // Пропускаем программный рендерер Microsoft Basic Render Driver
            if (desc.Flags & (DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32)) != 0 {
                continue;
            }

            let raw_name = &desc.Description;
            let nul_pos = raw_name.iter().position(|&c| c == 0).unwrap_or(raw_name.len());
            let name = String::from_utf16_lossy(&raw_name[..nul_pos]).trim().to_string();
            let vendor = vendor_from_pci_id(desc.VendorId);

            // Точный объём выделенной видеопамяти (64-битный, без 4 ГБ лимита WMI)
            let total_mb = (desc.DedicatedVideoMemory as u64) / (1024 * 1024);

            // Запрашиваем актуальный бюджет и текущее потребление VRAM через IDXGIAdapter3
            let free_mb = if let Ok(adapter3) = adapter.cast::<IDXGIAdapter3>() {
                let mut mem_info = DXGI_QUERY_VIDEO_MEMORY_INFO::default();
                if adapter3
                    .QueryVideoMemoryInfo(0, DXGI_MEMORY_SEGMENT_GROUP_LOCAL, &mut mem_info)
                    .is_ok()
                {
                    let budget_mb = mem_info.Budget / (1024 * 1024);
                    let usage_mb = mem_info.CurrentUsage / (1024 * 1024);
                    budget_mb.saturating_sub(usage_mb)
                } else {
                    total_mb
                }
            } else {
                total_mb
            };

            let (supports_dlss, supports_fsr, supports_xess) =
                detect_upscaler_capabilities(vendor, &name);

            let candidate = GpuInfo {
                name,
                vendor,
                vram_total_mb: total_mb,
                vram_free_mb: free_mb,
                supports_dlss,
                supports_fsr,
                supports_xess,
            };

            // Выбираем дискретную карту с наибольшим объёмом VRAM
            let replace = match &best_gpu {
                None => true,
                Some(prev) => candidate.vram_total_mb > prev.vram_total_mb,
            };
            if replace {
                best_gpu = Some(candidate);
            }
        }

        Ok(best_gpu.unwrap_or(GpuInfo {
            name: "Unknown DXGI Adapter".to_string(),
            vendor: GpuVendor::Unknown,
            vram_total_mb: 4096,
            vram_free_mb: 3072,
            supports_dlss: false,
            supports_fsr: true,
            supports_xess: false,
        }))
    }
}

#[cfg(windows)]
fn scan_monitor() -> Result<MonitorInfo> {
    use windows::core::{Interface, PCWSTR};
    use windows::Win32::Graphics::Dxgi::Common::DXGI_COLOR_SPACE_RGB_FULL_G2084_NONE_P2020;
    use windows::Win32::Graphics::Dxgi::{CreateDXGIFactory1, IDXGIFactory1, IDXGIOutput6};
    use windows::Win32::Graphics::Gdi::{
        EnumDisplayDevicesW, EnumDisplaySettingsW, DEVMODEW, DISPLAY_DEVICEW,
        DISPLAY_DEVICE_PRIMARY_DEVICE, ENUM_CURRENT_SETTINGS,
    };

    unsafe {
        let mut width: u32 = 1920;
        let mut height: u32 = 1080;
        let mut refresh_rate: u32 = 60;
        let mut bpp: u32 = 32;

        // Ищем основной дисплей через EnumDisplayDevicesW + EnumDisplaySettingsW
        let mut dev_idx: u32 = 0;
        loop {
            let mut dd = DISPLAY_DEVICEW {
                cb: std::mem::size_of::<DISPLAY_DEVICEW>() as u32,
                ..Default::default()
            };
            if !EnumDisplayDevicesW(PCWSTR::null(), dev_idx, &mut dd, 0).as_bool() {
                break;
            }
            dev_idx += 1;

            if (dd.StateFlags & DISPLAY_DEVICE_PRIMARY_DEVICE) != 0 {
                let mut dm = DEVMODEW {
                    dmSize: std::mem::size_of::<DEVMODEW>() as u16,
                    ..Default::default()
                };
                if EnumDisplaySettingsW(
                    PCWSTR(dd.DeviceName.as_ptr()),
                    ENUM_CURRENT_SETTINGS,
                    &mut dm,
                )
                .as_bool()
                {
                    if dm.dmPelsWidth > 0 && dm.dmPelsHeight > 0 {
                        width = dm.dmPelsWidth;
                        height = dm.dmPelsHeight;
                    }
                    if dm.dmDisplayFrequency > 1 {
                        refresh_rate = dm.dmDisplayFrequency;
                    }
                    bpp = dm.dmBitsPerPel;
                }
                break;
            }
        }

        // Базовая проверка HDR: проверяем DXGI_COLOR_SPACE_RGB_FULL_G2084_NONE_P2020 на выходе
        let mut hdr_enabled = bpp > 32;
        if let Ok(factory) = CreateDXGIFactory1::<IDXGIFactory1>() {
            if let Ok(adapter) = factory.EnumAdapters1(0) {
                if let Ok(output) = adapter.EnumOutputs(0) {
                    if let Ok(output6) = output.cast::<IDXGIOutput6>() {
                        if let Ok(desc1) = output6.GetDesc1() {
                            if desc1.ColorSpace == DXGI_COLOR_SPACE_RGB_FULL_G2084_NONE_P2020 {
                                hdr_enabled = true;
                            }
                        }
                    }
                }
            }
        }

        Ok(MonitorInfo {
            width,
            height,
            refresh_rate,
            hdr_enabled,
        })
    }
}

/// Fallback-реализация сканирования GPU для non-Windows сборки (Linux/macOS)
#[cfg(not(windows))]
fn scan_gpu() -> Result<GpuInfo> {
    Ok(GpuInfo {
        name: "Simulated GPU (Non-Windows Build)".to_string(),
        vendor: GpuVendor::Nvidia,
        vram_total_mb: 8192,
        vram_free_mb: 7168,
        supports_dlss: true,
        supports_fsr: true,
        supports_xess: true,
    })
}

/// Fallback-реализация сканирования монитора для non-Windows сборки (Linux/macOS)
#[cfg(not(windows))]
fn scan_monitor() -> Result<MonitorInfo> {
    Ok(MonitorInfo {
        width: 2560,
        height: 1440,
        refresh_rate: 144,
        hdr_enabled: false,
    })
}
