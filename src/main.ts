import './styles.css';
import { api } from './api.ts';
import {
  animateModalClose,
  animateModalOpen,
  animateTabEntrance,
  animateVramGauge,
  bindLiquidGlassCards,
  initAmbientHudCanvas,
  moveNavIndicator,
  playApplyPulse,
  playEntranceChoreography,
} from './motion.ts';
import { store, type AppState } from './store.ts';
import type { ActiveTab, DiffFilter, FrameGenChoice, Preset } from './types.ts';

// Canvas & Nav
const elHudCanvas = document.getElementById('hud-canvas') as HTMLCanvasElement | null;
const elNavIndicator = document.getElementById('nav-indicator') as HTMLElement | null;
const elNavLinks = Array.from(document.querySelectorAll<HTMLButtonElement>('[data-nav]'));
const elViewTuner = document.getElementById('view-tuner') as HTMLElement;
const elViewDiagnostics = document.getElementById('view-diagnostics') as HTMLElement;
const elViewCompare = document.getElementById('view-compare') as HTMLElement;

// Header
const elGameDirBtn = document.getElementById('btn-game-dir') as HTMLButtonElement;
const elGameDirText = document.getElementById('game-dir-label') as HTMLElement;
const elStatusDot = document.getElementById('status-dot') as HTMLElement;
const elScanStatus = document.getElementById('scan-status') as HTMLElement;
const elRescanBtn = document.getElementById('btn-rescan') as HTMLButtonElement;
const elRescanIco = document.getElementById('rescan-ico') as HTMLElement;
const elPlayNavBtn = document.getElementById('btn-play-nav') as HTMLButtonElement;

// Hardware cards
const elGpuName = document.getElementById('gpu-name') as HTMLElement;
const elGpuMeta = document.getElementById('gpu-meta') as HTMLElement;
const elGpuBadge = document.getElementById('gpu-badge') as HTMLElement;
const elCpuName = document.getElementById('cpu-name') as HTMLElement;
const elCpuMeta = document.getElementById('cpu-meta') as HTMLElement;
const elCpuBadge = document.getElementById('cpu-badge') as HTMLElement;
const elRamName = document.getElementById('ram-name') as HTMLElement;
const elRamMeta = document.getElementById('ram-meta') as HTMLElement;
const elRamBadge = document.getElementById('ram-badge') as HTMLElement;
const elMonName = document.getElementById('mon-name') as HTMLElement;
const elMonMeta = document.getElementById('mon-meta') as HTMLElement;
const elMonBadge = document.getElementById('mon-badge') as HTMLElement;

// VRAM Gauge & Telemetry
const elVramRingWrap = document.getElementById('vram-ring-wrap') as HTMLElement;
const elVramArc = document.getElementById('vram-arc') as SVGCircleElement | null;
const elVramPct = document.getElementById('vram-pct') as HTMLElement;
const elVramBar = document.getElementById('vram-bar-wrap') as HTMLElement;
const elVramFill = document.getElementById('vram-bar-fill') as HTMLElement;
const elVramNumbers = document.getElementById('vram-numbers') as HTMLElement;
const elVramRiskPill = document.getElementById('vram-risk-pill') as HTMLElement;
const elVramExtra = document.getElementById('vram-extra') as HTMLElement;
const elDllChips = document.getElementById('dll-chips') as HTMLElement;

const elChipRender = document.getElementById('chip-render') as HTMLElement;
const elChipUpscaler = document.getElementById('chip-upscaler') as HTMLElement;
const elChipFg = document.getElementById('chip-fg') as HTMLElement;
const elChipBudgets = document.getElementById('chip-budgets') as HTMLElement;

// Controls & Diff
const elPresetButtons = Array.from(document.querySelectorAll<HTMLButtonElement>('[data-preset]'));
const elResButtons = Array.from(document.querySelectorAll<HTMLButtonElement>('[data-res]'));
const elFgButtons = Array.from(document.querySelectorAll<HTMLButtonElement>('[data-fg]'));
const elFilterTabs = Array.from(document.querySelectorAll<HTMLButtonElement>('[data-filter]'));
const elPresetTags = Array.from(document.querySelectorAll<HTMLElement>('[data-preset-tag]'));

const elCountChanged = document.getElementById('count-changed') as HTMLElement;
const elCountAll = document.getElementById('count-all') as HTMLElement;
const elDiffBody = document.getElementById('diff-tbody') as HTMLTableSectionElement;
const elTargetPath = document.getElementById('target-ini-path') as HTMLElement;

const elApplyBtn = document.getElementById('btn-apply') as HTMLButtonElement;
const elPlayFooterBtn = document.getElementById('btn-play-footer') as HTMLButtonElement;
const elPlayFooterLabel = document.getElementById('play-footer-label') as HTMLElement;
const elRollbackBtn = document.getElementById('btn-rollback') as HTMLButtonElement;
const elToasts = document.getElementById('toast-container') as HTMLElement;

// Recommendation
const elRecBand = document.getElementById('rec-band') as HTMLElement;
const elRecTier = document.getElementById('rec-tier') as HTMLElement;
const elRecSummary = document.getElementById('rec-summary') as HTMLElement;
const elRecTips = document.getElementById('rec-tips') as HTMLUListElement;
const elUseRecBtn = document.getElementById('btn-use-rec') as HTMLButtonElement;

// Modals
const elModal = document.getElementById('rollback-modal') as HTMLElement;
const elModalDesc = document.getElementById('modal-desc') as HTMLElement;
const elModalCancel = document.getElementById('modal-cancel') as HTMLButtonElement;
const elModalConfirm = document.getElementById('modal-confirm') as HTMLButtonElement;
const elGuideBtn = document.getElementById('btn-guide') as HTMLButtonElement;
const elGuideModal = document.getElementById('guide-modal') as HTMLElement;
const elGuideClose = document.getElementById('guide-close') as HTMLButtonElement;

// Diagnostics tab
const elDiagLogPath = document.getElementById('diag-log-path') as HTMLElement;
const elDiagHitches = document.getElementById('diag-hitches') as HTMLElement;
const elDiagPeakAvg = document.getElementById('diag-peak-avg') as HTMLElement;
const elDiagFgPauses = document.getElementById('diag-fg-pauses') as HTMLElement;
const elDiagWarnErr = document.getElementById('diag-warn-err') as HTMLElement;
const elBarHLow = document.getElementById('bar-h-low') as HTMLElement;
const elBarHMid = document.getElementById('bar-h-mid') as HTMLElement;
const elBarHHigh = document.getElementById('bar-h-high') as HTMLElement;
const elValHLow = document.getElementById('val-h-low') as HTMLElement;
const elValHMid = document.getElementById('val-h-mid') as HTMLElement;
const elValHHigh = document.getElementById('val-h-high') as HTMLElement;
const elDiagFindings = document.getElementById('diag-findings') as HTMLElement;
const elDiagHitchTbody = document.getElementById('diag-hitch-tbody') as HTMLTableSectionElement;
const elBtnPickLog = document.getElementById('btn-pick-log') as HTMLButtonElement;
const elBtnRefreshLog = document.getElementById('btn-refresh-log') as HTMLButtonElement;
const elBtnCopyReport = document.getElementById('btn-copy-report') as HTMLButtonElement;

// Compare tab
const elInBenchLabel = document.getElementById('in-bench-label') as HTMLInputElement;
const elInBenchFps = document.getElementById('in-bench-fps') as HTMLInputElement;
const elInBenchLow1 = document.getElementById('in-bench-low1') as HTMLInputElement;
const elInBenchVram = document.getElementById('in-bench-vram') as HTMLInputElement;
const elInBenchHitches = document.getElementById('in-bench-hitches') as HTMLInputElement;
const elBtnSaveBefore = document.getElementById('btn-save-before') as HTMLButtonElement;
const elBtnSaveAfter = document.getElementById('btn-save-after') as HTMLButtonElement;
const elBtnFillFromLog = document.getElementById('btn-fill-from-log') as HTMLButtonElement;
const elBtnCopyCompare = document.getElementById('btn-copy-compare') as HTMLButtonElement;
const elBtnClearCompare = document.getElementById('btn-clear-compare') as HTMLButtonElement;
const elCompareCards = document.getElementById('compare-cards') as HTMLElement;

let prevTab: ActiveTab = 'tuner';

function escapeHtml(raw: string): string {
  return raw
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;');
}

function formatGb(mb: number): string {
  return `${(mb / 1024).toFixed(1)} GB`;
}

async function recalculatePreset(
  presetOverride?: Preset,
  resOverride?: string | null,
  fgOverride?: FrameGenChoice
): Promise<void> {
  const s = store.getState();
  if (!s.hardware) return;

  const preset = presetOverride ?? s.preset;
  const resolution = resOverride !== undefined ? resOverride : s.resolution;
  const frameGen = fgOverride ?? s.frameGen;

  store.setState({ preset, resolution, frameGen, isBusy: true });
  try {
    const result = await api.buildPreset(preset, s.hardware, {
      resolution: resolution ?? undefined,
      frameGen,
    });
    store.setState({
      preset,
      resolution: result.resolution,
      frameGen,
      presetResult: result,
      isBusy: false,
    });
  } catch (err) {
    store.setState({ isBusy: false });
    store.notify('error', `Ошибка расчёта пресета: ${String(err)}`);
  }
}

async function performFullScan(): Promise<void> {
  store.setState({
    isScanning: true,
    statusText: 'Сканирование DXGI / CPU / RAM...',
  });

  try {
    const [config, hardware, backups, diagnosis, benchmarks, launchInfo] = await Promise.all([
      api.getConfig(),
      api.scanHardware(),
      api.listBackups(),
      api.analyzeLog().catch(() => null),
      api.listBenchmarks().catch(() => []),
      api.getLaunchInfo().catch(() => null),
    ]);

    const recommendation = await api.recommendHardware(hardware);
    const presetResult = await api.buildPreset(recommendation.recommendedPreset, hardware, {
      resolution: recommendation.recommendedResolution,
      frameGen: recommendation.recommendedFrameGen,
    });

    store.setState({
      config,
      hardware,
      recommendation,
      backups,
      diagnosis,
      benchmarks,
      launchInfo,
      preset: recommendation.recommendedPreset,
      resolution: presetResult.resolution,
      frameGen: recommendation.recommendedFrameGen,
      presetResult,
      isScanning: false,
      statusText: config.gameDir
        ? `Порт ${config.detectedPort ?? 'GTA6'} · оптимальный пресет готов`
        : 'Железо просканировано · выбери папку порта',
    });
  } catch (err) {
    store.setState({
      isScanning: false,
      statusText: 'Ошибка сканирования',
    });
    store.notify('error', `Не удалось просканировать ПК: ${String(err)}`);
  }
}

function render(state: Readonly<AppState>): void {
  const dirLabel = state.config.gameDir
    ? state.config.gameDir.split(/[\\/]/).filter(Boolean).slice(-2).join('\\')
    : 'Папка игры';
  elGameDirText.textContent = dirLabel;
  elGameDirBtn.title = state.config.gameDir ?? 'Нажмите, чтобы указать папку порта GTA6';

  elScanStatus.textContent = state.statusText;
  elStatusDot.classList.toggle('is-scanning', state.isScanning);
  elRescanIco.classList.toggle('spin-icon', state.isScanning);
  elRescanBtn.disabled = state.isScanning || state.isBusy;

  if (state.hardware) {
    const { gpu, cpu, ram, monitor } = state.hardware;
    elGpuName.textContent = gpu.name;
    elGpuMeta.textContent = `${formatGb(gpu.vramTotalMb)} (${formatGb(gpu.vramFreeMb)} своб.)`;
    elGpuBadge.textContent = gpu.vendor;

    elCpuName.textContent = cpu.model;
    elCpuMeta.textContent = `${cpu.physicalCores}C / ${cpu.logicalThreads}T · ${cpu.frequencyMhz} MHz`;
    elCpuBadge.textContent = `${cpu.logicalThreads}T`;

    elRamName.textContent = `${formatGb(ram.totalMb)} RAM`;
    elRamMeta.textContent = `${formatGb(ram.freeMb)} свободно`;
    elRamBadge.textContent = ram.totalMb <= 17000 ? '16 GB' : `${Math.round(ram.totalMb / 1024)} GB`;

    elMonName.textContent = `${monitor.width}×${monitor.height}`;
    elMonMeta.textContent = `${monitor.refreshRate} Hz · ${monitor.hdrEnabled ? 'HDR' : 'SDR'}`;
    elMonBadge.textContent = monitor.hdrEnabled ? 'HDR' : 'SDR';
  }

  // VRAM Tachometer Ring + Linear bar
  elVramBar.classList.toggle('scanning', state.isScanning);
  if (state.presetResult) {
    const { vramBudget, upscaler, targetPath, iniExisted, changes, changedCount } = state.presetResult;
    const ratio =
      vramBudget.cardBudgetMb > 0
        ? Math.min(100, Math.round((vramBudget.estimatedUsageMb / vramBudget.cardBudgetMb) * 100))
        : 100;

    elVramFill.style.width = `${ratio}%`;
    elVramFill.classList.remove('level-safe', 'level-warn', 'level-danger');
    if (elVramArc) {
      elVramArc.classList.remove('arc-safe', 'arc-warn', 'arc-danger');
    }

    if (vramBudget.vramOverflowRisk || ratio >= 95) {
      elVramFill.classList.add('level-danger');
      elVramArc?.classList.add('arc-danger');
      elVramRiskPill.textContent = '⚠ Overflow';
      elVramRiskPill.className = 'risk-pill risk-danger';
    } else if (ratio >= 78) {
      elVramFill.classList.add('level-warn');
      elVramArc?.classList.add('arc-warn');
      elVramRiskPill.textContent = 'Плотный';
      elVramRiskPill.className = 'risk-pill risk-ok';
    } else {
      elVramFill.classList.add('level-safe');
      elVramArc?.classList.add('arc-safe');
      elVramRiskPill.textContent = 'Безопасно';
      elVramRiskPill.className = 'risk-pill risk-ok';
    }

    animateVramGauge(
      elVramArc,
      elVramPct,
      elVramNumbers,
      vramBudget.estimatedUsageMb,
      vramBudget.cardBudgetMb,
      ratio
    );

    elChipRender.textContent = upscaler.internalResolution;
    elChipUpscaler.textContent = `${upscaler.kind} (${upscaler.mode})`;
    elChipFg.textContent =
      upscaler.frameGeneration === 'off'
        ? 'Выкл'
        : `${upscaler.frameGenerator.toUpperCase()} ${upscaler.frameGeneration}`;
    elChipBudgets.textContent = `${vramBudget.consoleProfile} · ${vramBudget.streamBudgetMb}/${vramBudget.cardBudgetMb}`;
    elVramExtra.textContent = `Текстуры: ${vramBudget.textureTier} · ОС: ${vramBudget.osReserveMb} MB · FB: ${vramBudget.framebufferMb} MB`;

    const dlls = upscaler.detectedDlls;
    const chipList = [
      { label: 'DLSS', ok: dlls.hasDlssDll },
      { label: 'INT8', ok: dlls.hasDlssInt8Dll },
      { label: 'FSR 3.1', ok: dlls.hasFsrDll },
      { label: 'Streamline', ok: dlls.hasStreamlineDll },
      { label: 'XeSS', ok: dlls.hasXessDll },
    ];
    elDllChips.innerHTML = chipList
      .map((c) => `<span class="dll-chip ${c.ok ? 'found' : ''}">${c.label}</span>`)
      .join('');

    elTargetPath.textContent = `${targetPath}${iniExisted ? '' : ' (новый файл)'}`;
    elCountChanged.textContent = String(changedCount);
    elCountAll.textContent = String(changes.length);

    const visibleChanges =
      state.diffFilter === 'changed'
        ? changes.filter((c) => c.before.toLowerCase() !== c.after.toLowerCase())
        : changes;

    if (visibleChanges.length === 0) {
      elDiffBody.innerHTML = `<tr class="empty-row"><td colspan="3">✓ Твой settings.ini уже полностью соответствует пресету ${state.preset}</td></tr>`;
    } else {
      elDiffBody.innerHTML = visibleChanges
        .map((c) => {
          const rowClass =
            c.direction === 'Improved'
              ? 'diff-improved'
              : c.direction === 'Degraded'
                ? 'diff-degraded'
                : 'diff-neutral';
          return `
            <tr class="${rowClass}">
              <td>
                <span class="param-label">${escapeHtml(c.label)}</span>
                <span class="param-key">[${escapeHtml(c.section)}] ${escapeHtml(c.key)}</span>
              </td>
              <td class="col-mono col-before">${escapeHtml(c.before)}</td>
              <td class="col-mono col-after">${escapeHtml(c.after)}</td>
            </tr>
          `;
        })
        .join('');
    }
  }

  // Рекомендация
  if (state.recommendation) {
    const rec = state.recommendation;
    elRecBand.classList.remove('hidden');
    elRecTier.textContent = rec.tierLabel;
    elRecSummary.textContent = rec.summary;
    elRecTips.innerHTML = rec.tips.map((tip) => `<li>${escapeHtml(tip)}</li>`).join('');

    const isUsingRec =
      state.preset === rec.recommendedPreset &&
      state.resolution === rec.recommendedResolution &&
      state.frameGen === rec.recommendedFrameGen;
    elUseRecBtn.textContent = isUsingRec ? '✓ Оптимально' : 'Выбрать оптимальное';
    elUseRecBtn.disabled = isUsingRec || state.isBusy;

    for (const tagEl of elPresetTags) {
      const p = tagEl.dataset.presetTag as Preset;
      if (p === rec.recommendedPreset) {
        tagEl.textContent = '★ РЕКОМЕНДУЕМ';
      } else {
        tagEl.textContent = p === 'MAX_FPS' ? '1% LOW' : p === 'BALANCED' ? 'BALANCED' : 'VISUAL';
      }
    }
  } else {
    elRecBand.classList.add('hidden');
  }

  for (const btn of elPresetButtons) {
    const isActive = btn.dataset.preset === state.preset;
    btn.classList.toggle('active', isActive);
    btn.setAttribute('aria-pressed', String(isActive));
    btn.disabled = state.isScanning || state.isBusy;
  }

  for (const btn of elResButtons) {
    btn.classList.toggle('active', btn.dataset.res === state.resolution);
  }

  for (const btn of elFgButtons) {
    btn.classList.toggle('active', btn.dataset.fg === state.frameGen);
  }

  for (const tab of elFilterTabs) {
    tab.classList.toggle('active', tab.dataset.filter === state.diffFilter);
  }

  elApplyBtn.disabled = state.isScanning || state.isBusy || !state.presetResult;
  const canLaunch = Boolean(state.launchInfo?.canLaunch);
  const launchTooltip = canLaunch
    ? `Запустить ${state.launchInfo?.portName ?? 'GTA6'} через ${state.launchInfo?.targetName ?? 'лаунчер'}`
    : 'Укажи папку порта (VODKA / Larp), чтобы запускать игру прямо отсюда';
  elPlayNavBtn.disabled = state.isScanning || state.isBusy || !canLaunch;
  elPlayNavBtn.title = launchTooltip;
  elPlayFooterBtn.disabled = state.isScanning || state.isBusy || !canLaunch;
  elPlayFooterBtn.title = launchTooltip;
  elPlayFooterLabel.textContent = canLaunch && state.launchInfo?.portName
    ? `▶ Запустить ${state.launchInfo.portName}`
    : '▶ Запустить игру';

  const backupCount = state.backups.length;
  elRollbackBtn.textContent = `↺ Откат (${backupCount})`;
  elRollbackBtn.disabled = state.isScanning || state.isBusy || backupCount === 0;

  if (state.showRollbackModal && state.backups[0]) {
    const latest = state.backups[0];
    elModalDesc.textContent = `Восстановить settings.ini из бэкапа ${latest.id}?\nПуть: ${latest.sourcePath}`;
  }

  elToasts.innerHTML = state.notices
    .map((n) => `<div class="toast toast-${n.kind}">${escapeHtml(n.message)}</div>`)
    .join('');

  // Вкладки + GSAP-слайдер и вход
  let activeNavBtn: HTMLElement | null = null;
  for (const link of elNavLinks) {
    const isAct = link.dataset.nav === state.activeTab;
    link.classList.toggle('active', isAct);
    if (isAct) activeNavBtn = link;
  }
  moveNavIndicator(elNavIndicator, activeNavBtn);

  elViewTuner.classList.toggle('hidden', state.activeTab !== 'tuner');
  elViewDiagnostics.classList.toggle('hidden', state.activeTab !== 'diagnostics');
  elViewCompare.classList.toggle('hidden', state.activeTab !== 'compare');

  if (prevTab !== state.activeTab) {
    prevTab = state.activeTab;
    const currentView =
      state.activeTab === 'tuner'
        ? elViewTuner
        : state.activeTab === 'diagnostics'
          ? elViewDiagnostics
          : elViewCompare;
    animateTabEntrance(currentView);
  }

  // Вкладка ДИАГНОСТ
  if (state.diagnosis) {
    const d = state.diagnosis;
    elDiagLogPath.textContent = d.logPath ?? 'last-run.log не найден';
    elDiagHitches.textContent = String(d.hitchCount);
    elDiagPeakAvg.textContent = `${d.maxHitchMs.toFixed(0)} / ${d.avgHitchMs.toFixed(0)} ms`;
    elDiagFgPauses.textContent = String(d.fgPausedCount);
    elDiagWarnErr.textContent = `${d.warningsCount} / ${d.errorsCount}`;

    const totalH = Math.max(1, d.hitchCount);
    elBarHLow.style.width = `${Math.round((d.hitches65100 / totalH) * 100)}%`;
    elBarHMid.style.width = `${Math.round((d.hitches100200 / totalH) * 100)}%`;
    elBarHHigh.style.width = `${Math.round((d.hitches200Plus / totalH) * 100)}%`;
    elValHLow.textContent = String(d.hitches65100);
    elValHMid.textContent = String(d.hitches100200);
    elValHHigh.textContent = String(d.hitches200Plus);

    elDiagFindings.innerHTML = d.findings
      .map(
        (f) => `
        <div class="finding-row sev-${f.severity}">
          <div class="finding-title">${escapeHtml(f.title)}</div>
          <div class="finding-detail">${escapeHtml(f.detail)}</div>
        </div>`
      )
      .join('');

    if (d.worstHitches.length === 0) {
      elDiagHitchTbody.innerHTML = `<tr class="empty-row"><td colspan="3">Фризов (>65 мс) в логе не найдено</td></tr>`;
    } else {
      elDiagHitchTbody.innerHTML = d.worstHitches
        .map(
          (h) => `
          <tr>
            <td class="col-mono">${h.frameMs.toFixed(1)} ms</td>
            <td class="col-mono col-before">${h.copiesMs !== null ? `${h.copiesMs.toFixed(1)} ms` : '—'} / ${h.copiesMb !== null ? `${h.copiesMb.toFixed(1)} MB` : '—'}</td>
            <td class="param-key">${escapeHtml(h.rawExcerpt)}</td>
          </tr>`
        )
        .join('');
    }
  }

  // Вкладка ДО / ПОСЛЕ
  const before = state.benchmarks.find((b) => b.role === 'before');
  const after = state.benchmarks.find((b) => b.role === 'after');
  const renderCard = (title: string, snap: typeof before) => {
    if (!snap) {
      return `
        <div class="compare-card">
          <span class="hud-label">${title}</span>
          <div class="finding-detail">Пока нет замера. Введи данные с оверлея F9 сверху.</div>
        </div>`;
    }
    return `
      <div class="compare-card">
        <span class="hud-label">${title} · ${escapeHtml(snap.label)}</span>
        <div class="compare-metric-row"><span>Median FPS</span><strong>${snap.medianFps.toFixed(1)}</strong></div>
        <div class="compare-metric-row"><span>1% Low FPS</span><strong>${snap.low1Fps.toFixed(1)}</strong></div>
        <div class="compare-metric-row"><span>Peak VRAM</span><strong>${snap.peakVramMb} MB</strong></div>
        <div class="compare-metric-row"><span>Фризов (&gt;65ms)</span><strong>${snap.hitchCount}</strong></div>
      </div>`;
  };

  let deltaHtml = `
    <div class="compare-card delta-card">
      <span class="hud-label">✦ ПРИРОСТ (DELTA)</span>
      <div class="finding-detail">Сохрани оба замера («ДО» и «ПОСЛЕ»), чтобы увидеть разницу.</div>
    </div>`;

  if (before && after) {
    const dFps = after.medianFps - before.medianFps;
    const dFpsPct = before.medianFps > 0 ? Math.round((dFps / before.medianFps) * 100) : 0;
    const dLow1 = after.low1Fps - before.low1Fps;
    const dVram = after.peakVramMb - before.peakVramMb;
    const dHitch = after.hitchCount - before.hitchCount;
    const fmt = (n: number) => `${n > 0 ? '+' : ''}${n.toFixed(1)}`;
    deltaHtml = `
      <div class="compare-card delta-card">
        <span class="hud-label">✦ ПРИРОСТ (DELTA)</span>
        <div class="compare-metric-row"><span>Median FPS</span><strong class="${dFps >= 0 ? 'delta-positive' : ''}">${fmt(dFps)} (${dFpsPct >= 0 ? '+' : ''}${dFpsPct}%)</strong></div>
        <div class="compare-metric-row"><span>1% Low FPS</span><strong class="${dLow1 >= 0 ? 'delta-positive' : ''}">${fmt(dLow1)}</strong></div>
        <div class="compare-metric-row"><span>Peak VRAM</span><strong class="${dVram <= 0 ? 'delta-positive' : ''}">${dVram > 0 ? '+' : ''}${dVram} MB</strong></div>
        <div class="compare-metric-row"><span>Фризы</span><strong class="${dHitch <= 0 ? 'delta-positive' : ''}">${dHitch > 0 ? '+' : ''}${dHitch}</strong></div>
      </div>`;
  }

  elCompareCards.innerHTML = `${renderCard('01 · ДО', before)}${renderCard('02 · ПОСЛЕ', after)}${deltaHtml}`;
}

store.subscribe(render);

// Инициализация GSAP, Liquid Glass бликов и HUD-холста
initAmbientHudCanvas(elHudCanvas);
bindLiquidGlassCards('.glass-interactive', true);
playEntranceChoreography();
window.addEventListener('resize', () => {
  const activeBtn = document.querySelector<HTMLElement>('.nav-link.active');
  moveNavIndicator(elNavIndicator, activeBtn);
});

// Обработчики событий
elRescanBtn.addEventListener('click', () => void performFullScan());

elUseRecBtn.addEventListener('click', () => {
  const rec = store.getState().recommendation;
  if (!rec) return;
  void recalculatePreset(rec.recommendedPreset, rec.recommendedResolution, rec.recommendedFrameGen);
  store.notify('info', 'Выбрана оптимальная конфигурация под твоё железо');
});

elGameDirBtn.addEventListener('click', async () => {
  try {
    const picked = await api.selectGameDir();
    if (!picked) return;
    const [config, launchInfo] = await Promise.all([
      api.getConfig(),
      api.getLaunchInfo().catch(() => null),
    ]);
    store.setState({ config, launchInfo });
    store.notify('info', `Папка выбрана: ${picked}`);
    await recalculatePreset();
  } catch (err) {
    store.notify('error', `Ошибка выбора папки: ${String(err)}`);
  }
});

async function handleLaunchGame(triggerBtn: HTMLButtonElement): Promise<void> {
  if (!store.getState().launchInfo?.canLaunch) return;
  store.setState({ isBusy: true });
  try {
    const launchedTarget = await api.launchGame();
    store.setState({ isBusy: false });
    playApplyPulse(elVramRingWrap, triggerBtn);
    store.notify('success', `Запускаю игру через ${launchedTarget}`);
  } catch (err) {
    store.setState({ isBusy: false });
    store.notify('error', `Не удалось запустить игру: ${String(err)}`);
  }
}

elPlayNavBtn.addEventListener('click', () => void handleLaunchGame(elPlayNavBtn));
elPlayFooterBtn.addEventListener('click', () => void handleLaunchGame(elPlayFooterBtn));

for (const btn of elPresetButtons) {
  btn.addEventListener('click', () => {
    const nextPreset = btn.dataset.preset as Preset | undefined;
    if (nextPreset) void recalculatePreset(nextPreset);
  });
}

for (const btn of elResButtons) {
  btn.addEventListener('click', () => {
    const nextRes = btn.dataset.res;
    if (nextRes) void recalculatePreset(undefined, nextRes);
  });
}

for (const btn of elFgButtons) {
  btn.addEventListener('click', () => {
    const nextFg = btn.dataset.fg as FrameGenChoice | undefined;
    if (nextFg) void recalculatePreset(undefined, undefined, nextFg);
  });
}

for (const tab of elFilterTabs) {
  tab.addEventListener('click', () => {
    const nextFilter = tab.dataset.filter as DiffFilter | undefined;
    if (nextFilter) store.setState({ diffFilter: nextFilter });
  });
}

for (const link of elNavLinks) {
  link.addEventListener('click', () => {
    const tab = link.dataset.nav as ActiveTab | undefined;
    if (tab) store.setState({ activeTab: tab });
  });
}

elApplyBtn.addEventListener('click', async () => {
  const result = store.getState().presetResult;
  if (!result) return;

  store.setState({ isBusy: true });
  try {
    await api.applySettings({
      ini: result.generatedIni,
      resolution: result.resolution,
      consoleProfile: result.vramBudget.consoleProfile,
      streamBudgetMb: result.vramBudget.streamBudgetMb,
      cardBudgetMb: result.vramBudget.cardBudgetMb,
    });
    const backups = await api.listBackups();
    store.setState({ backups, isBusy: false });
    playApplyPulse(elVramRingWrap, elApplyBtn);
    const extra = result.hasLaunchScripts ? ' + обновлены скрипты запуска' : '';
    store.notify('success', `Применено в settings.ini${extra}`);
    await recalculatePreset();
  } catch (err) {
    store.setState({ isBusy: false });
    store.notify('error', `Не удалось применить настройки: ${String(err)}`);
  }
});

elRollbackBtn.addEventListener('click', () => {
  if (store.getState().backups.length === 0) return;
  store.setState({ showRollbackModal: true });
  animateModalOpen(elModal);
});

elModalCancel.addEventListener('click', () => {
  store.setState({ showRollbackModal: false });
  animateModalClose(elModal);
});

elModal.addEventListener('click', (e) => {
  if (e.target === elModal) {
    store.setState({ showRollbackModal: false });
    animateModalClose(elModal);
  }
});

elModalConfirm.addEventListener('click', async () => {
  store.setState({ showRollbackModal: false, isBusy: true });
  animateModalClose(elModal);
  try {
    await api.rollback();
    const updatedBackups = await api.listBackups();
    store.setState({ backups: updatedBackups, isBusy: false });
    store.notify('success', 'Настройки успешно восстановлены из бэкапа');
    await recalculatePreset();
  } catch (err) {
    store.setState({ isBusy: false });
    store.notify('error', `Ошибка отката: ${String(err)}`);
  }
});

elGuideBtn.addEventListener('click', () => animateModalOpen(elGuideModal));
elGuideClose.addEventListener('click', () => animateModalClose(elGuideModal));
elGuideModal.addEventListener('click', (e) => {
  if (e.target === elGuideModal) animateModalClose(elGuideModal);
});

window.addEventListener('keydown', (e) => {
  if (e.key === 'Escape') {
    if (!elGuideModal.classList.contains('hidden')) animateModalClose(elGuideModal);
    if (!elModal.classList.contains('hidden')) {
      store.setState({ showRollbackModal: false });
      animateModalClose(elModal);
    }
  }
});

// Диагност
elBtnRefreshLog.addEventListener('click', async () => {
  try {
    const diagnosis = await api.analyzeLog();
    store.setState({ diagnosis });
    store.notify('info', 'Лог перепроверен');
  } catch (err) {
    store.notify('error', `Ошибка анализа лога: ${String(err)}`);
  }
});

elBtnPickLog.addEventListener('click', async () => {
  try {
    const picked = await api.selectLogFile();
    if (!picked) return;
    const diagnosis = await api.analyzeLog(picked);
    store.setState({ diagnosis });
    store.notify('success', 'Выбранный лог проанализирован');
  } catch (err) {
    store.notify('error', `Ошибка чтения лога: ${String(err)}`);
  }
});

elBtnCopyReport.addEventListener('click', async () => {
  const report = store.getState().diagnosis?.shareReport;
  if (!report) return;
  try {
    await navigator.clipboard.writeText(report);
    store.notify('success', 'Отчёт скопирован в буфер обмена');
  } catch {
    store.notify('error', 'Не удалось скопировать отчёт');
  }
});

// До / После
elBtnFillFromLog.addEventListener('click', () => {
  const d = store.getState().diagnosis;
  const s = store.getState();
  elInBenchLabel.value = `${s.preset} (${s.resolution ?? 'auto'})`;
  if (d) {
    elInBenchHitches.value = String(d.hitchCount);
    if (d.vramMib) elInBenchVram.value = String(d.vramMib);
  }
  store.notify('info', 'Данные из last-run.log подставлены (впиши FPS с F9)');
});

async function handleSaveBenchmark(role: 'before' | 'after') {
  const medianFps = Number.parseFloat(elInBenchFps.value);
  const low1Fps = Number.parseFloat(elInBenchLow1.value || '0');
  const peakVramMb = Number.parseInt(elInBenchVram.value || '0', 10);
  const hitchCount = Number.parseInt(elInBenchHitches.value || '0', 10);
  const label = elInBenchLabel.value.trim() || (role === 'before' ? 'До оптимизации' : 'После оптимизации');

  if (Number.isNaN(medianFps) || medianFps <= 0) {
    store.notify('error', 'Введи корректный Median FPS (например, 45.2)');
    return;
  }

  try {
    const benchmarks = await api.saveBenchmark({
      role,
      label,
      medianFps,
      low1Fps: Number.isNaN(low1Fps) ? 0 : low1Fps,
      peakVramMb: Number.isNaN(peakVramMb) ? 0 : peakVramMb,
      hitchCount: Number.isNaN(hitchCount) ? 0 : hitchCount,
    });
    store.setState({ benchmarks });
    store.notify('success', role === 'before' ? 'Замер «ДО» сохранён' : 'Замер «ПОСЛЕ» сохранён');
  } catch (err) {
    store.notify('error', `Ошибка сохранения замера: ${String(err)}`);
  }
}

elBtnSaveBefore.addEventListener('click', () => void handleSaveBenchmark('before'));
elBtnSaveAfter.addEventListener('click', () => void handleSaveBenchmark('after'));

elBtnClearCompare.addEventListener('click', async () => {
  await api.clearBenchmarks();
  store.setState({ benchmarks: [] });
  store.notify('info', 'Замеры очищены');
});

elBtnCopyCompare.addEventListener('click', async () => {
  const list = store.getState().benchmarks;
  const b = list.find((x) => x.role === 'before');
  const a = list.find((x) => x.role === 'after');
  if (!b || !a) {
    store.notify('error', 'Сначала сохрани оба замера («ДО» и «ПОСЛЕ»)');
    return;
  }
  const dFps = a.medianFps - b.medianFps;
  const pct = b.medianFps > 0 ? Math.round((dFps / b.medianFps) * 100) : 0;
  const hw = store.getState().hardware;
  const text =
    `GTA6 Auto-Tuner — Сравнение ДО / ПОСЛЕ\n` +
    `ПК: ${hw ? `${hw.gpu.name} · ${hw.cpu.model}` : '—'}\n` +
    `ДО (${b.label}): ${b.medianFps} FPS (1% low: ${b.low1Fps}) | VRAM: ${b.peakVramMb} MB | Фризов: ${b.hitchCount}\n` +
    `ПОСЛЕ (${a.label}): ${a.medianFps} FPS (1% low: ${a.low1Fps}) | VRAM: ${a.peakVramMb} MB | Фризов: ${a.hitchCount}\n` +
    `Прирост: ${dFps >= 0 ? '+' : ''}${dFps.toFixed(1)} FPS (${pct >= 0 ? '+' : ''}${pct}%)`;
  try {
    await navigator.clipboard.writeText(text);
    store.notify('success', 'Карточка сравнения скопирована для ТГ / Discord');
  } catch {
    store.notify('error', 'Не удалось скопировать карточку');
  }
});

void performFullScan();
