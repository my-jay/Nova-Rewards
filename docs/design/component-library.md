# Component Library Design Spec — Nova Rewards

> Issue: UX-03  
> Tokens: `docs/design/design-tokens.css`  
> Last updated: 2026-07-20

---

## 1. Button

### Variants

| Variant | Background | Text | Border | Use when |
|---------|-----------|------|--------|----------|
| Primary | `--color-primary-600` | white | none | Main CTA, one per section |
| Secondary | white | `--color-primary-600` | `--color-primary-600` 1.5 px | Supporting actions |
| Tertiary | transparent | `--color-primary-600` | none | Low-emphasis actions |
| Danger | `--color-error-600` | white | none | Destructive actions |
| Ghost | transparent | `--color-neutral-700` | `--color-neutral-200` | Table row actions |

### Sizes

| Size | Height | Padding H | Font | Icon |
|------|--------|-----------|------|------|
| SM | 32 px | 12 px | 14 px / 500 | 16 px |
| MD (default) | 40 px | 16 px | 14 px / 500 | 20 px |
| LG | 48 px | 20 px | 16 px / 500 | 20 px |
| XL | 56 px | 24 px | 18 px / 600 | 24 px |

### States

```
Default  → background: base color, cursor: pointer
Hover    → background: darken 8 %, box-shadow: --shadow-md, transition: 150ms ease
Active   → scale: 0.97, transition: 80ms ease-out
Focus    → outline: none, box-shadow: 0 0 0 3px rgba(59,130,246,0.45)
Disabled → opacity: 0.4, cursor: not-allowed, pointer-events: none
Loading  → show spinner (left of label), text stays visible, disabled behaviour
```

### Button with Icon

- Icon left: `gap: 8px`, icon before label
- Icon right: `gap: 8px`, icon after label
- Icon only: square, `aria-label` required

### Accessibility

- Use `<button>` element (never `<div>`)
- Min touch target: 44 × 44 px
- All states must be keyboard reachable
- Loading state: `aria-busy="true"`, `aria-label` updated to "Loading…"
- Disabled: `disabled` attribute (not just `aria-disabled`)

---

## 2. Input

### Types

`text`, `email`, `password`, `number`, `date`, `search`, `tel`, `url`

### Anatomy

```
[Label]                          [Helper text / error]
┌────────────────────────────────────────┐
│  [Leading icon]  Placeholder text  [Trailing icon / clear] │
└────────────────────────────────────────┘
```

### States

| State | Border | Background | Label colour |
|-------|--------|-----------|-------------|
| Default | `--color-border-default` | white | `--color-neutral-700` |
| Hover | `--color-border-strong` | white | `--color-neutral-700` |
| Focus | `--color-border-focus` 2 px | white | `--color-primary-600` |
| Filled | `--color-border-default` | white | `--color-neutral-700` (float) |
| Error | `--color-error-500` 2 px | `--color-error-50` | `--color-error-600` |
| Disabled | `--color-neutral-200` | `--color-neutral-100` | `--color-neutral-400` |
| Read-only | `--color-neutral-200` | `--color-neutral-50` | `--color-neutral-600` |

### Sizes

| Size | Height | Font | Padding H |
|------|--------|------|-----------|
| SM | 32 px | 14 px | 10 px |
| MD (default) | 40 px | 14 px | 12 px |
| LG | 48 px | 16 px | 16 px |

### Select

- Same anatomy as text input + chevron-down icon on right
- Native `<select>` styled, or custom listbox with `role="listbox"` for full control
- Multi-select: use tag/chip pattern inside input

### Textarea

- Min height: 80 px (MD), 120 px (LG)
- Resizable: vertical only (`resize: vertical`)
- Character count shown when `maxLength` set

### Accessibility

- Always use `<label>` — never placeholder-only
- Associate label with `htmlFor` / `id`
- Error message: `role="alert"` or `aria-describedby` pointing to error element
- Required fields: `aria-required="true"` + visual asterisk with `aria-hidden="true"`

---

## 3. Card

### Variants

| Variant | Border | Shadow | Use |
|---------|--------|--------|-----|
| Default | `--color-border-default` 1 px | `--shadow-sm` | Content grouping |
| Elevated | none | `--shadow-md` | Featured content |
| Outlined | `--color-border-strong` 1.5 px | none | Selection, comparison |
| Interactive | `--color-border-default` 1 px | `--shadow-sm` → `--shadow-card-hover` on hover | Clickable cards |

### Spec

- Border radius: `--radius-xl` (12 px)
- Padding: `--space-card-padding-md` (24 px) default, `--space-card-padding-sm` (16 px) compact
- Hover (interactive): `translateY(-2px)` + shadow lift, `transition: 200ms ease`
- Focus (interactive): same as button focus ring

---

## 4. Badge / Tag

### Variants

| Variant | Background | Text | Border |
|---------|-----------|------|--------|
| Primary | `--color-primary-100` | `--color-primary-700` | none |
| Secondary | `--color-secondary-100` | `--color-secondary-700` | none |
| Success | `--color-success-100` | `--color-success-700` | none |
| Warning | `--color-warning-100` | `--color-warning-700` | none |
| Error | `--color-error-100` | `--color-error-700` | none |
| Neutral | `--color-neutral-100` | `--color-neutral-700` | none |
| Outline | transparent | `--color-neutral-700` | `--color-neutral-300` 1 px |

### Sizes

| Size | Height | Padding H | Font |
|------|--------|-----------|------|
| SM | 20 px | 6 px | 12 px / 500 |
| MD (default) | 24 px | 8 px | 12 px / 500 |
| LG | 28 px | 10 px | 14 px / 500 |

- Border radius: `--radius-full` (pill) by default, `--radius-sm` (square) optional
- Optional leading dot (status indicator), leading icon, or trailing dismiss button
- Dismiss: `×` button, `aria-label="Remove [tag name]"`, keyboard reachable

---

## 5. Tooltip

### Behaviour

- Trigger: hover (200 ms delay) or focus
- Dismiss: mouse leave, blur, Escape key
- Max width: 240 px
- Arrow: 6 × 6 px triangle pointing to trigger

### Positions

`top` (default), `top-start`, `top-end`, `bottom`, `bottom-start`, `bottom-end`, `left`, `right`

### Spec

- Background: `--color-neutral-900`
- Text: `--color-neutral-0`, 12 px / 500
- Padding: 6 px 10 px
- Border radius: `--radius-md` (6 px)
- Z-index: `--z-tooltip` (600)
- Animation: `opacity 0 → 1`, `scale(0.95) → 1`, 150 ms ease-out

### Accessibility

- Add `role="tooltip"` to tooltip element
- Trigger must have `aria-describedby` pointing to tooltip `id`
- Never put essential information only in a tooltip — it must also be accessible another way
- Interactive content (links, buttons) must NOT be inside tooltips

---

## 6. Dropdown / Menu

### Anatomy

```
[Trigger button]
  ↓ opens
┌──────────────────────┐
│  Menu item           │
│  Menu item           │
│  ──────────────────  │  ← divider
│  Danger item         │
└──────────────────────┘
```

### Spec

- Trigger: any Button variant, or icon button
- Menu: `--shadow-xl`, `--radius-xl`, white background, `--color-border-default` border 1 px
- Item height: 36 px, padding: 8 px 12 px
- Item hover: `--color-neutral-100` background, 150 ms
- Danger item text: `--color-error-600`
- Divider: `--color-neutral-200`, 1 px
- Min width: 160 px, max width: 320 px
- Z-index: `--z-dropdown` (100)

### Accessibility

- `role="menu"` on container, `role="menuitem"` on items
- Keyboard: Arrow keys to navigate, Enter/Space to select, Escape to close
- Focus trapped inside menu when open
- Trigger `aria-expanded` toggled on open/close
- `aria-haspopup="menu"` on trigger

---

## 7. Modal / Dialog

### Spec

- Backdrop: `rgba(15,23,42,0.6)`, `--z-overlay`
- Dialog: centered, `--shadow-2xl`, `--radius-2xl`, white background
- Max width: 560 px (default), 720 px (large), 90 vw on mobile
- Max height: 80 vh, scrollable body
- Header: title (H4) + close button (top-right)
- Footer: action buttons right-aligned
- Animation: backdrop fade 200 ms, dialog slide-up 250 ms (see `animation-spec.md`)

### Accessibility

- `role="dialog"`, `aria-modal="true"`, `aria-labelledby` → title id
- Focus trapped inside on open; returned to trigger on close
- Escape key closes
- Close button: `aria-label="Close dialog"`

---

## 8. Toast / Notification

### Variants

`success`, `error`, `warning`, `info`

### Spec

- Position: bottom-right (desktop), bottom-center (mobile)
- Width: 360 px desktop, `calc(100vw - 32px)` mobile
- Height: auto, min 52 px
- Icon: status icon left, text right, optional dismiss button far right
- Auto-dismiss: 4 s (success/info), 6 s (warning), persistent (error)
- Stack: up to 3 toasts, older ones pushed up
- Z-index: `--z-toast` (500)
- Animation: slide in from right 300 ms, fade out 200 ms

### Accessibility

- `role="alert"` for error/warning, `role="status"` for success/info
- `aria-live="assertive"` for errors, `aria-live="polite"` for others
- Dismiss button: `aria-label="Dismiss notification"`

---

## Implementation Notes

- All components live in `novaRewards/frontend/components/ui/`
- Storybook stories required for every component and every variant
- Snapshot tests required for every component
- All interactive components must pass axe-core automated accessibility scan
