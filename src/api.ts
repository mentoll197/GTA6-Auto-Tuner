// Типизированные обёртки над IPC-командами Tauri 2.x строго через @tauri-apps/api/core
import { invoke } from '@tauri-apps/api/core';
import type {
  AppConfig,
  BackupMeta,
  BenchmarkSnapshot,
  HardwareInfo,
  HardwareRecommendation,
  LaunchInfo,
  LogDiagnosis,
  Preset,
  PresetResult,
  TuneParams,
} from './types.ts';

export const api = {
  getConfig(): Promise<AppConfig> {
    return invoke<AppConfig>('get_config');
  },

  saveConfig(cfg: AppConfig): Promise<void> {
    return invoke<void>('save_config', { cfg });
  },

  selectGameDir(): Promise<string | null> {
    return invoke<string | null>('select_game_dir');
  },

  scanHardware(): Promise<HardwareInfo> {
    return invoke<HardwareInfo>('scan_hardware');
  },

  recommendHardware(hw: HardwareInfo): Promise<HardwareRecommendation> {
    return invoke<HardwareRecommendation>('recommend_hardware', { hw });
  },

  buildPreset(preset: Preset, hw: HardwareInfo, params?: TuneParams): Promise<PresetResult> {
    return invoke<PresetResult>('build_preset', { preset, hw, params: params ?? null });
  },

  applySettings(payload: {
    ini: string;
    resolution?: string;
    consoleProfile?: string;
    streamBudgetMb?: number;
    cardBudgetMb?: number;
  }): Promise<void> {
    return invoke<void>('apply_settings', payload);
  },

  rollback(): Promise<void> {
    return invoke<void>('rollback');
  },

  listBackups(): Promise<BackupMeta[]> {
    return invoke<BackupMeta[]>('list_backups');
  },

  analyzeLog(logPath?: string | null): Promise<LogDiagnosis> {
    return invoke<LogDiagnosis>('analyze_log', { logPath: logPath ?? null });
  },

  selectLogFile(): Promise<string | null> {
    return invoke<string | null>('select_log_file');
  },

  listBenchmarks(): Promise<BenchmarkSnapshot[]> {
    return invoke<BenchmarkSnapshot[]>('list_benchmarks');
  },

  saveBenchmark(payload: {
    role: 'before' | 'after';
    label: string;
    medianFps: number;
    low1Fps: number;
    peakVramMb: number;
    hitchCount: number;
  }): Promise<BenchmarkSnapshot[]> {
    return invoke<BenchmarkSnapshot[]>('save_benchmark', payload);
  },

  clearBenchmarks(): Promise<void> {
    return invoke<void>('clear_benchmarks');
  },

  getLaunchInfo(): Promise<LaunchInfo> {
    return invoke<LaunchInfo>('get_launch_info');
  },

  launchGame(): Promise<string> {
    return invoke<string>('launch_game');
  },
};
