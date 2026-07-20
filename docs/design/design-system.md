# Design System Foundations — Nova Rewards

> Issue: UX-02  
> Token file: `docs/design/design-tokens.css`  
> Last updated: 2026-07-20

---

## 1. Color System

### Palette

| Role | Token | Hex | Usage |
|------|-------|-----|-------|
| Primary 500 | `--color-primary-500` | `#3b82f6` | Buttons, links, focus rings |
| Primary 700 | `--color-primary-700` | `#1d4ed8` | Hover states, dark buttons |
| Secondary 500 | `--color-secondary-500` | `#a855f7` | Badges, tags, highlights |
| Accent 500 | `--color-accent-500` | `#f59e0b` | NOVA token colour, rewards |
| Neutral 900 | `--color-neutral-900` | `#0f172a` | Body text |
| Neutral 500 | `--color-neutral-500` | `#64748b` | Muted / secondary text |
| Neutral 200 | `--color-neutral-200` | `#e2e8f0` | Borders, dividers |
| Success 500 | `--color-success-500` | `#22c55e` | Success states |
| Warning 500 | `--color-warning-500` | `#f59e0b` | Warnings |
| Error 500 | `--color-error-500` | `#ef4444` | Errors, destructive actions |

### Contrast Ratios (WCAG 2.1 AA)

| Foreground | Background | Ratio | Pass AA | Pass AAA |
|------------|------------|-------|---------|---------|
| `--color-text-default` (900) | `--color-bg-default` (50) | 16.8:1 | ✓ | ✓ |
| `--color-text-muted` (500) | `--color-bg-default` (50) | 4.6:1 | ✓ | ✗ |
| `--color-text-inverse` (0) | `--color-primary-600` | 5.1:1 | ✓ | ✗ |
| `--color-text-inverse` (0) | `--color-primary-500` | 3.1:1 | ✗ — use 600+ for white text | — |
| `--color-text-default` (900) | `--color-accent-400` | 4.7:1 | ✓ | ✗ |

> **Rule:** Never use white text on `--color-primary-500` or lighter. Use `--color-primary-600` or darker.

---

## 2. Typography

### Font Stack
- **Primary (UI):** Inter — clean, legible, optimized for screens
- **Monospace (code):** JetBrains Mono — token amounts, addresses, code blocks
- **Display (hero):** Inter ExtraBold — large marketing headings

### Type Scale

| Token | Size | Weight | Line Height | Usage |
|-------|------|--------|-------------|-------|
| Display | 48 px | 800 | 1.25 | Hero headlines (landing page only) |
| H1 | 36 px | 700 | 1.25 | Page titles |
| H2 | 30 px | 700 | 1.375 | Section headings |
| H3 | 24 px | 600 | 1.375 | Card headings, sidebar titles |
| H4 | 20 px | 600 | 1.5 | Sub-section headings |
| Body LG | 18 px | 400 | 1.625 | Hero sub-headlines, lead paragraphs |
| Body | 16 px | 400 | 1.5 | Default body copy |
| Body SM | 14 px | 400 | 1.5 | Secondary copy, card body |
| Caption | 12 px | 500 | 1.5 | Labels, metadata, timestamps |
| Label | 14 px | 500 | 1 | Form labels, button text |
| Code | 14 px | 400 | 1.5 | Token addresses, amounts |

### Mobile Type Scale

On mobile (< 640 px), reduce the top two tiers:

| Token | Desktop | Mobile |
|-------|---------|--------|
| Display | 48 px | 32 px |
| H1 | 36 px | 28 px |
| H2 | 30 px | 24 px |

---

## 3. Spacing System

**Base unit: 4 px.** All spacing values are multiples of 4 px.

| Token | Value | Common Use |
|-------|-------|-----------|
| `--space-1` | 4 px | Icon gaps, micro spacing |
| `--space-2` | 8 px | Input padding (vertical), tight gaps |
| `--space-3` | 12 px | Badge padding, small gaps |
| `--space-4` | 16 px | Default card padding, form gap |
| `--space-6` | 24 px | Section inner padding |
| `--space-8` | 32 px | Card padding (large) |
| `--space-12` | 48 px | Section vertical padding (mobile) |
| `--space-16` | 64 px | Section vertical padding (tablet) |
| `--space-24` | 96 px | Section vertical padding (desktop) |

### Grid System

| Context | Columns | Gutter | Max width |
|---------|---------|--------|-----------|
| Mobile | 4 | 16 px | 100% |
| Tablet | 8 | 24 px | 768 px |
| Desktop | 12 | 32 px | 1280 px |
| Wide | 12 | 32 px | 1536 px |

---

## 4. Icon System

### Library
Use [Heroicons](https://heroicons.com/) (MIT license) as the primary icon set.
- **Style:** Outline for UI actions, Solid for status indicators and filled states
- **Sizes:** Follow `--icon-size-*` tokens

### Size Usage

| Size | Token | Pixel | Usage |
|------|-------|-------|-------|
| XS | `--icon-size-xs` | 12 px | Inline with caption text |
| SM | `--icon-size-sm` | 16 px | Inline with body SM text |
| MD | `--icon-size-md` | 20 px | Default — buttons, inputs, nav |
| LG | `--icon-size-lg` | 24 px | Card icons, headings |
| XL | `--icon-size-xl` | 32 px | Feature cards |
| 2XL | `--icon-size-2xl` | 40 px | Section illustrations |
| 3XL | `--icon-size-3xl` | 48 px | Empty states |

### Usage Guidelines

- Always pair an icon with a visible text label or `aria-label` — never icon-only without accessible label
- Use `aria-hidden="true"` on decorative icons
- Maintain a minimum 44 × 44 px touch target for interactive icons (pad with CSS if needed)
- Do not scale icons outside the defined token sizes — use the nearest token

### Nova-specific Icons

| Context | Icon | Style |
|---------|------|-------|
| Wallet connect | `wallet` | Outline |
| NOVA token | Custom NOVA SVG | Solid |
| Earn / reward | `gift` | Outline |
| Staking | `lock-closed` | Outline |
| Referral | `user-plus` | Outline |
| Transaction | `arrow-right-circle` | Outline |
| Success | `check-circle` | Solid, success-500 |
| Error | `x-circle` | Solid, error-500 |
| Warning | `exclamation-triangle` | Solid, warning-500 |
| Info | `information-circle` | Solid, info-500 |

---

## 5. Implementation Checklist

- [ ] Import Inter font via `next/font/google` in `_app.js`
- [ ] Link `design-tokens.css` globally in `styles/globals.css`
- [ ] Configure Tailwind to reference CSS custom properties (`tailwind.config.ts`)
- [ ] Create Storybook "Design Tokens" story showing all swatches
- [ ] Run automated contrast check in CI (axe-core or Lighthouse)
- [ ] Verify dark mode overrides in browser devtools
- [ ] Document any deviations from this spec in ADR
