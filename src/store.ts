// Легковесный реактивный Pub/Sub store на чистом TypeScript
import type {
  ActiveTab,
  AppConfig,
  BackupMeta,
  BenchmarkSnapshot,
  DiffFilter,
  FrameGenChoice,
  HardwareInfo,
  HardwareRecommendation,
  LaunchInfo,
  LogDiagnosis,
  Preset,
  PresetResult,
  ToastNotice,
} from './types.ts';

export interface AppState {
  activeTab: ActiveTab;
  config: AppConfig;
  hardware: HardwareInfo | null;
  recommendation: HardwareRecommendation | null;
  preset: Preset;
  resolution: string | null;
  frameGen: FrameGenChoice;
  diffFilter: DiffFilter;
  presetResult: PresetResult | null;
  backups: BackupMeta[];
  diagnosis: LogDiagnosis | null;
  benchmarks: BenchmarkSnapshot[];
  launchInfo: LaunchInfo | null;
  isScanning: boolean;
  isBusy: boolean;
  showRollbackModal: boolean;
  statusText: string;
  notices: ToastNotice[];
}

type Listener = (state: Readonly<AppState>) => void;

const initialState: AppState = {
  activeTab: 'tuner',
  config: { gameDir: null, settingsIniPath: null },
  hardware: null,
  recommendation: null,
  preset: 'BALANCED',
  resolution: null,
  frameGen: 'auto',
  diffFilter: 'changed',
  presetResult: null,
  backups: [],
  diagnosis: null,
  benchmarks: [],
  launchInfo: null,
  isScanning: false,
  isBusy: false,
  showRollbackModal: false,
  statusText: 'Инициализация...',
  notices: [],
};

class Store {
  private state: AppState = { ...initialState };
  private listeners = new Set<Listener>();
  private nextNoticeId = 1;

  getState(): Readonly<AppState> {
    return this.state;
  }

  subscribe(listener: Listener): () => void {
    this.listeners.add(listener);
    listener(this.state);
    return () => {
      this.listeners.delete(listener);
    };
  }

  setState(patch: Partial<AppState>): void {
    this.state = { ...this.state, ...patch };
    for (const listener of this.listeners) {
      listener(this.state);
    }
  }

  notify(kind: ToastNotice['kind'], message: string, durationMs = 3800): void {
    const id = this.nextNoticeId++;
    const next = [...this.state.notices, { id, kind, message }];
    this.setState({ notices: next });

    window.setTimeout(() => {
      this.setState({
        notices: this.state.notices.filter((n) => n.id !== id),
      });
    }, durationMs);
  }
}

export const store = new Store();
