# Animation System Spec — Nova Rewards

> Issue: UX-06  
> Token file: `docs/design/animation-tokens.css`  
> Last updated: 2026-07-20

---

## 1. Guiding Principles

1. **Purpose-first** — every animation must communicate state, guide attention, or provide feedback. No decoration for decoration's sake.
2. **Fast** — UI feedback animations ≤ 150 ms; entrance animations ≤ 300 ms; complex sequences ≤ 600 ms.
3. **Accessible** — all animations respect `prefers-reduced-motion`. Static alternatives required for every animated state.
4. **Performance** — animate only `transform` and `opacity`. Never animate `width`, `height`, `top`, `left`, or `background-color` on large elements.
5. **Consistent** — always use tokens from `animation-tokens.css`. Do not hardcode durations.

---

## 2. Token Reference

| Token | Value | Use |
|-------|-------|-----|
| `--animation-button-press-duration` | 80 ms | Button active/press |
| `--animation-button-hover-duration` | 150 ms | Button hover bg |
| `--animation-button-focus-duration` | 100 ms | Focus ring appearance |
| `--animation-loading-skeleton-duration` | 1.5 s | Skeleton shimmer |
| `--animation-loading-spinner-duration` | 400 ms | Spinner rotation |
| `--animation-progress-fill-duration` | 240 ms | Progress bar fill |
| `--animation-confetti-duration` | 1.2 s | Confetti burst |
| `--animation-counter-increment-duration` | 700 ms | Points counter pop |

Extended tokens (added for UX-06):

| Token | Value | Use |
|-------|-------|-----|
| `--animation-page-fade-out` | 200 ms | Route change fade out |
| `--animation-page-slide-in` | 300 ms | Route change slide in |
| `--animation-modal-backdrop` | 200 ms | Modal backdrop fade |
| `--animation-modal-enter` | 250 ms | Modal slide up |
| `--animation-toast-enter` | 300 ms | Toast slide in |
| `--animation-toast-exit` | 200 ms | Toast fade out |
| `--animation-tooltip-enter` | 150 ms | Tooltip appear |
| `--animation-card-hover` | 200 ms | Card lift on hover |
| `--animation-icon-hover` | 150 ms | Icon scale on hover |
| `--animation-form-label-float` | 200 ms | Label float on focus |
| `--animation-shake-duration` | 400 ms | Error shake |
| `--animation-checkmark-draw` | 400 ms | Success checkmark |
| `--animation-stagger-delay` | 50 ms | Per-item stagger offset |

---

## 3. Page Transitions

### Route changes (Next.js)

Use `framer-motion` `AnimatePresence` or CSS classes toggled by router events.

**Exit (current page):**
- `opacity: 1 → 0`
- Duration: `--animation-page-fade-out` (200 ms)
- Easing: `ease-out`

**Enter (new page):**
- `transform: translateX(20px) → translateX(0)` + `opacity: 0 → 1`
- Duration: `--animation-page-slide-in` (300 ms)
- Easing: `cubic-bezier(0.4, 0, 0.2, 1)`

**Stagger on dashboard grid:**
- Each stat card / widget animates in with a `50 ms` stagger delay
- Formula: `animation-delay: calc(var(--animation-stagger-delay) * var(--item-index))`

### Modal transitions

**Open:**
- Backdrop: `opacity: 0 → 0.6`, `--animation-modal-backdrop` (200 ms), `ease`
- Dialog: `transform: translateY(20px) → translateY(0)` + `opacity: 0 → 1`, `--animation-modal-enter` (250 ms), `cubic-bezier(0.34, 1.56, 0.64, 1)` (slight overshoot)

**Close:**
- Backdrop: `opacity: 0.6 → 0`, 150 ms, `ease-in`
- Dialog: `transform: translateY(0) → translateY(10px)` + `opacity: 1 → 0`, 200 ms, `ease-in`

---

## 4. Micro-interactions

### Button

| Event | Animation | Token |
|-------|-----------|-------|
| Hover | `background-color` transition | `--animation-button-hover-duration` |
| Active / press | `scale(0.97)` | `--animation-button-press-duration` |
| Focus | Focus ring fade in | `--animation-button-focus-duration` |

### Form field focus

- Border colour change: `--color-border-default → --color-border-focus`, 150 ms ease
- Label float: `translateY(-1.25rem) scale(0.85)`, 200 ms `cubic-bezier(0.4, 0, 0.2, 1)`
- Returns to original on blur (if empty)

### Card hover (interactive cards)

- `transform: translateY(-2px)`
- `box-shadow: --shadow-sm → --shadow-card-hover`
- Duration: `--animation-card-hover` (200 ms), `ease`

### Icon hover

- `transform: scale(1.1)`
- Duration: `--animation-icon-hover` (150 ms), `ease-out`
- Colour transition: 200 ms, `ease`

### Notification toast

- Enter: `transform: translateX(100%) → translateX(0)`, `--animation-toast-enter` (300 ms), `cubic-bezier(0.4, 0, 0.2, 1)`
- Auto-dismiss: after 4 s → `opacity: 1 → 0`, `--animation-toast-exit` (200 ms)

### Tooltip

- Enter: `opacity: 0 → 1` + `scale(0.95) → scale(1)`, `--animation-tooltip-enter` (150 ms), `ease-out`
- Exit: `opacity: 1 → 0`, 100 ms, `ease-in`

---

## 5. Loading Animations

### Skeleton shimmer
- Linear gradient sweep left → right, `--animation-loading-skeleton-duration` (1.5 s), `linear`, `infinite`
- Gradient: `transparent → rgba(255,255,255,0.45) → transparent`

### Spinner
- `rotate(0deg) → rotate(360deg)`, `--animation-loading-spinner-duration` (400 ms), `linear`, `infinite`
- SVG-based, stroke border top coloured

### Progress bar fill
- `width: 0 → N%`, `--animation-progress-fill-duration` (240 ms), `cubic-bezier(0.4, 0, 0.2, 1)`

### Pulse (secondary loading)
- `opacity: 0.5 → 1`, 1 s, `ease-in-out`, `infinite alternate`

---

## 6. Success & Error Animations

### Success checkmark (SVG draw)
- `stroke-dashoffset: 100 → 0`, `--animation-checkmark-draw` (400 ms), `ease-out`
- Followed by scale pop: `scale(0.9) → scale(1)`, 200 ms, `cubic-bezier(0.34, 1.56, 0.64, 1)`

### Error shake
- `translateX(0 → -6px → 6px → -6px → 6px → 0)`, `--animation-shake-duration` (400 ms), `ease-in-out`
- CSS keyframes:
  ```css
  @keyframes shake {
    0%, 100% { transform: translateX(0); }
    20%       { transform: translateX(-6px); }
    40%       { transform: translateX(6px); }
    60%       { transform: translateX(-6px); }
    80%       { transform: translateX(6px); }
  }
  ```

### Error border flash
- Border colour: `--color-error-500`, flash 3 times, 200 ms each

---

## 7. Complex Animations (JS-driven)

### Confetti burst (claim / reward success)
- 200 particles, random vectors, 1.2 s, `ease-out`
- JS spawns `<div class="confetti-particle">` elements, removes on end
- Random hue from brand palette: primary / secondary / accent
- `will-change: transform, opacity` set during animation, removed after

### Points counter increment (Lottie)
- Asset: `docs/design/points-counter-increment.json`
- Duration: 700 ms, `cubic-bezier(0.22, 1, 0.36, 1)`
- React: `<Lottie animationData={data} loop={false} />`
- Triggered whenever balance changes

### Balance number roll
- Numeric value animates from old → new using `requestAnimationFrame`
- Duration: 600 ms, `ease-out`
- Use `Intl.NumberFormat` for final formatted value

---

## 8. Performance Guidelines

| Rule | Detail |
|------|--------|
| Composited properties only | Animate `transform` and `opacity` exclusively for GPU-accelerated paths |
| No layout triggers | Never animate `width`, `height`, `padding`, `margin`, `top`, `left` |
| `will-change` hygiene | Set before animation starts, remove immediately after — never set permanently |
| 60 fps budget | Each frame ≤ 16 ms; profile with Chrome DevTools Performance tab |
| `requestAnimationFrame` | All JS-driven animations must use rAF, never `setInterval` |
| Heavy animations | Run in Web Worker or CSS-only where possible |
| Test on low-end | Profile on throttled CPU (4× slowdown) in DevTools before shipping |

---

## 9. CSS vs. JS Decision Matrix

| Animation | Approach | Reason |
|-----------|----------|--------|
| Button hover/active/focus | CSS | Simple property transitions |
| Skeleton shimmer | CSS | Infinite loop, no JS needed |
| Spinner | CSS | Keyframe rotation |
| Progress bar fill | CSS | Single transition |
| Card hover lift | CSS | Transform + shadow |
| Form label float | CSS | Transform on `:focus` |
| Page transitions | framer-motion | Needs router lifecycle hooks |
| Modal enter/exit | framer-motion | Conditional mount/unmount |
| Toast slide | CSS + JS trigger | Add/remove class on mount |
| Confetti burst | JS | Dynamic particle generation |
| Points counter | Lottie (JS) | Complex frame animation |
| Balance number roll | JS (rAF) | Dynamic value required |

---

## 10. Reduced Motion

Every animated element must define a static fallback:

```css
@media (prefers-reduced-motion: reduce) {
  /* Disable transitions and animations globally */
  *, *::before, *::after {
    animation-duration: 0.01ms !important;
    animation-iteration-count: 1 !important;
    transition-duration: 0.01ms !important;
  }
}
```

For Lottie and JS animations, check the media query in code:

```ts
const prefersReducedMotion = window.matchMedia(
  '(prefers-reduced-motion: reduce)'
).matches;

if (!prefersReducedMotion) {
  triggerConfetti();
}
```

---

## 11. Review Checklist

- [ ] All durations use CSS tokens from `animation-tokens.css`
- [ ] `prefers-reduced-motion` respected for every animation
- [ ] No layout-triggering properties animated
- [ ] `will-change` cleaned up after animations complete
- [ ] Confetti and counter tested on 4× CPU throttle
- [ ] All interactive animations keyboard-triggerable
- [ ] Storybook stories show all animation states
