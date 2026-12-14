// Выделенный движок анимаций GSAP 60 FPS (master-motion-interaction)
// Использует только GPU-свойства (transform, opacity, strokeDashoffset) и уважает prefers-reduced-motion.
import gsap from 'gsap';

const prefersReducedMotion = () =>
  window.matchMedia('(prefers-reduced-motion: reduce)').matches;

/** Запускает фоновый HUD-холст с тонкой сеткой и мягкими световыми частицами (DPR <= 2, 60 FPS) */
export function initAmbientHudCanvas(canvas: HTMLCanvasElement | null): void {
  if (!canvas || prefersReducedMotion()) return;
  const ctx = canvas.getContext('2d');
  if (!ctx) return;

  interface Particle {
    x: number;
    y: number;
    vx: number;
    vy: number;
    r: number;
    alpha: number;
    hue: number;
  }

  let width = 0;
  let height = 0;
  let rafId = 0;
  const particles: Particle[] = [];
  const COUNT = 34;

  const resize = () => {
    const dpr = Math.min(window.devicePixelRatio || 1, 2);
    width = window.innerWidth;
    height = window.innerHeight;
    canvas.width = Math.floor(width * dpr);
    canvas.height = Math.floor(height * dpr);
    canvas.style.width = `${width}px`;
    canvas.style.height = `${height}px`;
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
  };

  resize();
  window.addEventListener('resize', resize);

  for (let i = 0; i < COUNT; i++) {
    particles.push({
      x: Math.random() * width,
      y: Math.random() * height,
      vx: (Math.random() - 0.5) * 0.28,
      vy: -0.12 - Math.random() * 0.25,
      r: 1 + Math.random() * 1.6,
      alpha: 0.14 + Math.random() * 0.28,
      hue: Math.random() > 0.35 ? 188 : 158, // Cyber Cyan / Emerald Pulse
    });
  }

  const draw = () => {
    if (document.hidden) {
      rafId = requestAnimationFrame(draw);
      return;
    }

    ctx.clearRect(0, 0, width, height);

    for (const p of particles) {
      p.x += p.vx;
      p.y += p.vy;
      if (p.y < -10) {
        p.y = height + 10;
        p.x = Math.random() * width;
      }
      if (p.x < -10) p.x = width + 10;
      if (p.x > width + 10) p.x = -10;

      ctx.beginPath();
      ctx.arc(p.x, p.y, p.r, 0, Math.PI * 2);
      ctx.fillStyle = `hsla(${p.hue}, 100%, 62%, ${p.alpha})`;
      ctx.fill();
    }

    // Тонкие линии связи между ближайшими частицами (эффект телеметрии)
    ctx.lineWidth = 0.6;
    for (let i = 0; i < particles.length; i++) {
      for (let j = i + 1; j < particles.length; j++) {
        const dx = particles[i].x - particles[j].x;
        const dy = particles[i].y - particles[j].y;
        const distSq = dx * dx + dy * dy;
        if (distSq < 13000) {
          const opacity = (1 - distSq / 13000) * 0.08;
          ctx.strokeStyle = `rgba(0, 229, 255, ${opacity.toFixed(3)})`;
          ctx.beginPath();
          ctx.moveTo(particles[i].x, particles[i].y);
          ctx.lineTo(particles[j].x, particles[j].y);
          ctx.stroke();
        }
      }
    }

    rafId = requestAnimationFrame(draw);
  };

  rafId = requestAnimationFrame(draw);
  window.addEventListener('beforeunload', () => cancelAnimationFrame(rafId));
}

/** Стартовая хореография появления элементов интерфейса (GSAP Timeline) */
export function playEntranceChoreography(): void {
  if (prefersReducedMotion()) return;

  const tl = gsap.timeline({ defaults: { ease: 'power3.out' } });
  tl.from('.hud-nav', { y: -18, opacity: 0, duration: 0.42 })
    .from('.bento-animate', { y: 18, opacity: 0, scale: 0.98, duration: 0.48, stagger: 0.045 }, '-=0.2')
    .from('.preset-btn', { y: 16, opacity: 0, duration: 0.4, stagger: 0.055 }, '-=0.25')
    .from('.action-bar', { y: 14, opacity: 0, duration: 0.35 }, '-=0.2');
}

/** Плавный переход при смене вкладок (ТЮНЕР / ДИАГНОСТ / ДО-ПОСЛЕ) */
export function animateTabEntrance(viewEl: HTMLElement): void {
  if (prefersReducedMotion()) return;
  gsap.fromTo(
    viewEl,
    { opacity: 0, y: 12 },
    { opacity: 1, y: 0, duration: 0.32, ease: 'power3.out', clearProps: 'transform' }
  );
}

/** Перемещает неоновую Liquid-Glass подложку под активную вкладку навигации */
export function moveNavIndicator(indicator: HTMLElement | null, activeBtn: HTMLElement | null): void {
  if (!indicator || !activeBtn) return;
  const x = activeBtn.offsetLeft;
  const width = activeBtn.offsetWidth;
  if (prefersReducedMotion()) {
    indicator.style.transform = `translateX(${x}px)`;
    indicator.style.width = `${width}px`;
    return;
  }
  gsap.to(indicator, {
    x,
    width,
    duration: 0.42,
    ease: 'elastic.out(1, 0.78)',
  });
}

/** Анимация автомобильной SVG-дуги VRAM-тахометра и числового счётчика */
const vramCounterState = { usage: 0, pct: 0 };

export function animateVramGauge(
  arcEl: SVGCircleElement | null,
  pctEl: HTMLElement | null,
  numbersEl: HTMLElement | null,
  targetUsage: number,
  budget: number,
  targetPct: number
): void {
  const clampedPct = Math.max(0, Math.min(100, targetPct));
  const circumference = 2 * Math.PI * 52; // r = 52
  const targetOffset = circumference * (1 - clampedPct / 100);

  if (prefersReducedMotion()) {
    if (arcEl) arcEl.style.strokeDashoffset = `${targetOffset}`;
    if (pctEl) pctEl.textContent = `${clampedPct}%`;
    if (numbersEl) numbersEl.textContent = `${targetUsage} / ${budget} MB`;
    vramCounterState.usage = targetUsage;
    vramCounterState.pct = clampedPct;
    return;
  }

  if (arcEl) {
    gsap.to(arcEl, {
      strokeDashoffset: targetOffset,
      duration: 0.65,
      ease: 'power3.out',
    });
  }

  gsap.to(vramCounterState, {
    usage: targetUsage,
    pct: clampedPct,
    duration: 0.55,
    ease: 'power3.out',
    onUpdate: () => {
      if (pctEl) pctEl.textContent = `${Math.round(vramCounterState.pct)}%`;
      if (numbersEl) {
        numbersEl.textContent = `${Math.round(vramCounterState.usage)} / ${budget} MB`;
      }
    },
  });
}

/** Подключает Liquid Glass блик за курсором и лёгкий 3D-наклон к карточкам */
export function bindLiquidGlassCards(selector: string, enableTilt = true): void {
  const cards = Array.from(document.querySelectorAll<HTMLElement>(selector));
  const reduced = prefersReducedMotion();

  for (const card of cards) {
    const rotX = !reduced && enableTilt
      ? gsap.quickTo(card, 'rotationX', { duration: 0.35, ease: 'power2.out' })
      : null;
    const rotY = !reduced && enableTilt
      ? gsap.quickTo(card, 'rotationY', { duration: 0.35, ease: 'power2.out' })
      : null;

    card.addEventListener('pointermove', (e) => {
      const rect = card.getBoundingClientRect();
      const px = (e.clientX - rect.left) / rect.width;
      const py = (e.clientY - rect.top) / rect.height;
      card.style.setProperty('--mx', `${(px * 100).toFixed(1)}%`);
      card.style.setProperty('--my', `${(py * 100).toFixed(1)}%`);

      if (rotX && rotY) {
        rotY((px - 0.5) * 5.5);
        rotX((0.5 - py) * 5.5);
      }
    });

    card.addEventListener('pointerleave', () => {
      if (rotX && rotY) {
        rotX(0);
        rotY(0);
      }
    });
  }
}

/** Импульсная вспышка подтверждения при применении пресета */
export function playApplyPulse(ringWrap: HTMLElement | null, applyBtn: HTMLElement | null): void {
  if (prefersReducedMotion()) return;
  if (ringWrap) {
    gsap.fromTo(
      ringWrap,
      { scale: 1 },
      { scale: 1.06, duration: 0.18, yoyo: true, repeat: 1, ease: 'power2.out' }
    );
  }
  if (applyBtn) {
    gsap.fromTo(
      applyBtn,
      { scale: 0.97 },
      { scale: 1, duration: 0.35, ease: 'elastic.out(1, 0.55)' }
    );
  }
}

/** Плавное открытие/закрытие модального окна на GSAP */
export function animateModalOpen(backdrop: HTMLElement): void {
  backdrop.classList.remove('hidden');
  if (prefersReducedMotion()) return;
  const card = backdrop.querySelector('.modal-card');
  gsap.fromTo(backdrop, { opacity: 0 }, { opacity: 1, duration: 0.2, ease: 'power2.out' });
  if (card) {
    gsap.fromTo(
      card,
      { opacity: 0, scale: 0.93, y: 12 },
      { opacity: 1, scale: 1, y: 0, duration: 0.3, ease: 'back.out(1.4)' }
    );
  }
}

export function animateModalClose(backdrop: HTMLElement): void {
  if (prefersReducedMotion()) {
    backdrop.classList.add('hidden');
    return;
  }
  gsap.to(backdrop, {
    opacity: 0,
    duration: 0.16,
    ease: 'power2.in',
    onComplete: () => {
      backdrop.classList.add('hidden');
      backdrop.style.opacity = '';
    },
  });
}
