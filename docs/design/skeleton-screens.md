# Skeleton Screens Design Spec — Nova Rewards

> Issue: UX-12 | Last updated: 2026-07-20

---

## 1. Principles

- Match the exact shape and size of real content — no generic spinners
- Show skeletons for any fetch that takes > 200 ms
- Replace with real content in a single swap (no layout shift)
- Respect `prefers-reduced-motion` — static fill, no shimmer

---

## 2. Base Skeleton Element

```css
.skeleton {
  background: var(--color-neutral-200);
  border-radius: var(--radius-md);
  position: relative;
  overflow: hidden;
}
.skeleton::after {
  content: "";
  position: absolute;
  inset: 0;
  background: linear-gradient(90deg,
    transparent 0%, rgba(255,255,255,0.5) 50%, transparent 100%);
  animation: shimmer 1.5s linear infinite;
}
@keyframes shimmer {
  from { transform: translateX(-100%); }
  to   { transform: translateX(100%); }
}
@media (prefers-reduced-motion: reduce) {
  .skeleton::after { display: none; }
}
```

**Variants:** `skeleton--text`, `skeleton--circle`, `skeleton--rect`

---

## 3. Dashboard Skeleton Layout

```
┌────────────────────────────────────────────────────────┐
│  ░░░░░░░░░░░░░░  ←  top bar (56px rect)               │
├────────────────────────────────────────────────────────┤
│  ┌──────────┐  ┌──────────┐  ┌──────────┐  ┌────────┐ │
│  │░░░░░░░░░░│  │░░░░░░░░░░│  │░░░░░░░░░░│  │░░░░░░░│ │  ← 4 stat cards
│  │░░░░░░░░  │  │░░░░░░░░  │  │░░░░░░░░  │  │░░░░░░ │ │
│  └──────────┘  └──────────┘  └──────────┘  └────────┘ │
│  ░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░  ← chart rect │
│  ░░░░░░░░  ░░░░░░░░░░░░░░░  ░░░░░  ░░░  ← table rows  │
│  ░░░░░░░░  ░░░░░░░░░░░░░░░  ░░░░░  ░░░                 │
│  ░░░░░░░░  ░░░░░░░░░░░░░░░  ░░░░░  ░░░                 │
└────────────────────────────────────────────────────────┘
```

---

## 4. Transaction Row Skeleton

```
░░  ░░░░░░░░░░  ░░░░░░░░░░░░░░░░░░░  ░░░░░  ░░░░░░░
↑   ↑ date      ↑ description         ↑ amt  ↑ badge
16px circle  120px rect              60px   50px
```

Repeat 5 rows on initial load. Replace as data arrives.

---

## 5. Card Skeleton

```
┌────────────────────────────────────┐
│  ░░  ░░░░░░░░░░░░░░  ← icon + title│
│  ░░░░░░░░░░░░░░░░░░  ← body line 1 │
│  ░░░░░░░░░░░░░░      ← body line 2 │
│  ░░░░░░░░░░          ← CTA button  │
└────────────────────────────────────┘
```

---

## 6. Profile / Avatar Skeleton

```
  ░░░░░    ← 40px circle (avatar)
  ░░░░░░░░░░░░  ← name, 120px
  ░░░░░░░░  ← subtitle, 80px
```

---

## 7. Accessibility

- Skeleton container: `aria-busy="true"` while loading, removed on data arrival
- Screen reader text: `<span class="sr-only">Loading…</span>` inside skeleton wrapper
- No `role="progressbar"` — skeletons are not determinate progress
- Do not announce every individual skeleton — announce once at page/section level

---

## 8. Performance

- Render skeletons server-side (SSR) so first paint shows structure immediately
- Avoid mounting skeleton + real component simultaneously — causes layout shift
- Use CSS-only shimmer (no JS) — no `requestAnimationFrame` needed
- Test: no Cumulative Layout Shift (CLS) > 0.1 when swapping skeleton → real content
