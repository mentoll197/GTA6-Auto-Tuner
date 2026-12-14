// Типы данных, синхронизированные с Rust-бэкендом VODKA 0.7.0

export type GpuVendor = 'Nvidia' | 'Amd' | 'Intel' | 'Unknown';

export type Preset = 'MAX_FPS' | 'BALANCED' | 'QUALITY';

export type TextureTier = 'Low' | 'Medium' | 'High' | 'Ultra';

export type UpscalerKind = 'Dlss' | 'Fsr' | 'Xess' | 'NativeTaa';

export type UpscalerMode = 'Native' | 'Quality' | 'Balanced' | 'Performance';

export type FrameGenChoice = 'auto' | 'fsr' | 'dlss' | 'off';

export type ChangeDirection = 'Improved' | 'Degraded' | 'Neutral';

export type DiffFilter = 'changed' | 'all';

export interface AppConfig {
  gameDir: string | null;
  settingsIniPath: string | null;
  detectedPort?: string | null;
}

export interface GpuInfo {
  name: string;
  vendor: GpuVendor;
  vramTotalMb: number;
  vramFreeMb: number;
  supportsDlss: boolean;
  supportsFsr: boolean;
  supportsXess: boolean;
}

export interface CpuInfo {
  model: string;
  physicalCores: number;
  logicalThreads: number;
  frequencyMhz: number;
}

export interface RamInfo {
  totalMb: number;
  freeMb: number;
}

export interface MonitorInfo {
  width: number;
  height: number;
  refreshRate: number;
  hdrEnabled: boolean;
}

export interface HardwareInfo {
  gpu: GpuInfo;
  cpu: CpuInfo;
  ram: RamInfo;
  monitor: MonitorInfo;
}

export interface VramBudgetReport {
  totalVramMb: number;
  osReserveMb: number;
  framebufferMb: number;
  overheadMb: number;
  safeBudgetMb: number;
  estimatedUsageMb: number;
  cardBudgetMb: number;
  streamBudgetMb: number;
  consoleProfile: string;
  textureTier: TextureTier;
  vramOverflowRisk: boolean;
}

export interface DetectedUpscalerDlls {
  hasDlssDll: boolean;
  hasDlssInt8Dll: boolean;
  hasFsrDll: boolean;
  hasStreamlineDll: boolean;
  hasXessDll: boolean;
}

export interface UpscalerRecommendation {
  kind: UpscalerKind;
  mode: UpscalerMode;
  frameGenerator: string;
  frameGeneration: string;
  internalResolution: string;
  detectedDlls: DetectedUpscalerDlls;
  reason: string;
}

export interface Change {
  section: string;
  key: string;
  label: string;
  before: string;
  after: string;
  direction: ChangeDirection;
}

export interface TuneParams {
  resolution?: string;
  frameGen?: FrameGenChoice;
}

export interface HardwareRecommendation {
  tierLabel: string;
  recommendedPreset: Preset;
  recommendedResolution: string;
  recommendedFrameGen: FrameGenChoice;
  summary: string;
  tips: string[];
}

export interface PresetResult {
  preset: Preset;
  resolution: string;
  vramBudget: VramBudgetReport;
  upscaler: UpscalerRecommendation;
  changes: Change[];
  changedCount: number;
  generatedIni: string;
  targetPath: string;
  iniExisted: boolean;
  hasLaunchScripts: boolean;
}

export interface BackupMeta {
  id: string;
  timestamp: string;
  sourcePath: string;
  sizeBytes: number;
  hadExistingFile: boolean;
}

export interface ToastNotice {
  id: number;
  kind: 'success' | 'error' | 'info';
  message: string;
}

export type ActiveTab = 'tuner' | 'diagnostics' | 'compare';

export interface HitchEvent {
  frameMs: number;
  copiesMs: number | null;
  copiesMb: number | null;
  rawExcerpt: string;
}

export interface DiagnosisFinding {
  severity: 'ok' | 'warn' | 'error';
  title: string;
  detail: string;
}

export interface LogDiagnosis {
  logFound: boolean;
  logPath: string | null;
  buildId: string | null;
  gpuName: string | null;
  vramMib: number | null;
  activeUpscaler: string | null;
  activeFg: string | null;
  hitchCount: number;
  maxHitchMs: number;
  avgHitchMs: number;
  hitches65100: number;
  hitches100200: number;
  hitches200Plus: number;
  fgPausedCount: number;
  warningsCount: number;
  errorsCount: number;
  unknownKeys: string[];
  crashSignatures: string[];
  worstHitches: HitchEvent[];
  findings: DiagnosisFinding[];
  shareReport: string;
}

export interface BenchmarkSnapshot {
  id: string;
  role: 'before' | 'after';
  label: string;
  timestamp: string;
  medianFps: number;
  low1Fps: number;
  peakVramMb: number;
  hitchCount: number;
}

export interface LaunchInfo {
  canLaunch: boolean;
  portName: string;
  targetName: string | null;
  targetPath: string | null;
}
