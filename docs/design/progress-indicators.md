# Progress Indicators Design Spec — Nova Rewards

> Issue: UX-11 | Last updated: 2026-07-20

---

## 1. Progress Bar

```
Track:  ░░░░░░░░░░░░░░░░░░░░  height: 6px, bg: --color-neutral-200, radius: full
Fill:   ████████░░░░░░░░░░░░  bg: --color-primary-500, transition: 240ms ease
```

| Size | Height | Use |
|------|--------|-----|
| XS | 4 px | Campaign funding bar in cards |
| SM (default) | 6 px | Dashboard widgets |
| MD | 8 px | Onboarding progress |
| LG | 12 px | Large feature sections |

**With label:**
```
Funded: 68%          400,000 / 600,000 NOVA
████████████████░░░░░░░░░░░░░░░░
```
- Label above-left: 12 px / 500, `--color-neutral-700`
- Value above-right: 12 px / 500, `--color-neutral-500`

**States:** default, success (`--color-success-500`), warning (`--color-warning-500`), error (`--color-error-500`)

**Accessibility:** `role="progressbar"`, `aria-valuenow`, `aria-valuemin="0"`, `aria-valuemax="100"`, `aria-label`

---

## 2. Circular Progress

```
    ╭──────╮
   /  68%   \     Stroke: --color-primary-500, 4px
  |    ██    |    Track: --color-neutral-200, 4px
   \        /     Size: 48px (SM), 64px (MD), 96px (LG)
    ╰──────╯
```

- SVG `<circle>` with `stroke-dasharray` / `stroke-dashoffset`
- Centre label: value + optional unit (NOVA / %)
- Animated fill on mount: `stroke-dashoffset` from full → target, 600 ms ease-out

| Size | Diameter | Stroke | Font |
|------|----------|--------|------|
| SM | 48 px | 4 px | 12 px |
| MD | 64 px | 5 px | 16 px |
| LG | 96 px | 6 px | 22 px |

**Accessibility:** `role="progressbar"`, `aria-valuenow`, `aria-label`

---

## 3. Step Indicator (Onboarding)

```
  ●━━━━━●━━━━━○━━━━━○━━━━━○
  1     2     3     4     5
Done  Done  Active  —     —
```

| State | Circle | Line | Label |
|-------|--------|------|-------|
| Complete | `--color-primary-600` filled + ✓ | `--color-primary-500` | `--color-neutral-500` |
| Active | `--color-primary-600` ring, white fill | `--color-neutral-200` | `--color-neutral-900` bold |
| Upcoming | `--color-neutral-200` filled | `--color-neutral-200` | `--color-neutral-400` |

- Circle size: 32 px
- Line height: 2 px, fills as steps complete
- Labels: 12 px below circles on desktop, hidden on mobile (show "Step 2 of 5" text instead)

**Accessibility:** `role="list"`, each step `role="listitem"`, active step `aria-current="step"`

---

## 4. Upload / Task Progress

```
Uploading campaign image…
[████████████████░░░░░░░░]  67%    2.1 MB / 3.2 MB
                                   [ Cancel ]
```

- Combined bar + percentage + size labels
- Cancel button: Tertiary, right-aligned
- On complete: bar turns success green + checkmark replaces percentage

---

## 5. Animation Tokens

| Token | Value |
|-------|-------|
| Bar fill | `--animation-progress-fill-duration: 240ms`, `cubic-bezier(0.4, 0, 0.2, 1)` |
| Circle draw | 600 ms, `ease-out` |
| Step transition | 300 ms, `ease` |

**Reduced motion:** static fills, no transitions.
