# Accessibility Audit — Nova Rewards

> Issue: UX-07  
> Standard: WCAG 2.1 Level AA  
> Last updated: 2026-07-20

---

## 1. Scope

This audit covers the Nova Rewards web application including:
- Landing / marketing page
- Onboarding flow (sign-up, wallet connect, profile setup)
- User dashboard (balance, transactions, campaigns)
- Merchant dashboard
- Staking, referral, and redemption flows

---

## 2. WCAG 2.1 AA Criteria Checklist

### 2.1 Perceivable

| # | Criterion | Level | Status | Notes |
|---|-----------|-------|--------|-------|
| 1.1.1 | Non-text content has text alternatives | A | ⚠️ Partial | Token icons and charts missing `alt` / `aria-label` |
| 1.2.1 | Audio/video alternatives | A | ✓ N/A | No audio/video content |
| 1.3.1 | Info and relationships conveyed programmatically | A | ⚠️ Partial | Some tables lack `<th scope>` |
| 1.3.2 | Meaningful sequence | A | ✓ Pass | DOM order matches visual order |
| 1.3.3 | Sensory characteristics not only cue | A | ✓ Pass | No colour-only instructions |
| 1.3.4 | Orientation not restricted | AA | ✓ Pass | Works landscape and portrait |
| 1.3.5 | Identify input purpose | AA | ⚠️ Partial | `autocomplete` missing on email/password |
| 1.4.1 | Colour not sole means of conveying info | A | ⚠️ Fail | Status badges use colour only — add icon |
| 1.4.2 | Audio control | A | ✓ N/A | No auto-play audio |
| 1.4.3 | Contrast (minimum) 4.5:1 text | AA | ⚠️ Partial | Muted text (`--color-neutral-400`) on white = 3.0:1 — FAIL |
| 1.4.4 | Resize text to 200% | AA | ✓ Pass | Layout holds at 200% zoom |
| 1.4.5 | Images of text avoided | AA | ✓ Pass | No text in images |
| 1.4.10 | Reflow at 320 px | AA | ⚠️ Partial | Transaction table overflows at 320 px |
| 1.4.11 | Non-text contrast 3:1 | AA | ⚠️ Fail | Input borders = 1.7:1 against white — FAIL |
| 1.4.12 | Text spacing | AA | ✓ Pass | No loss of content with spacing overrides |
| 1.4.13 | Content on hover/focus | AA | ⚠️ Partial | Tooltips not dismissible with Escape |

### 2.2 Operable

| # | Criterion | Level | Status | Notes |
|---|-----------|-------|--------|-------|
| 2.1.1 | Keyboard accessible | A | ⚠️ Partial | Wallet picker cards not keyboard reachable |
| 2.1.2 | No keyboard trap | A | ✓ Pass | Focus not trapped outside modals |
| 2.1.4 | Character key shortcuts | A | ✓ N/A | No single-key shortcuts |
| 2.2.1 | Timing adjustable | A | ✓ Pass | Session timeout warns + extends |
| 2.2.2 | Pause/stop/hide moving content | A | ✓ Pass | Animations respect `prefers-reduced-motion` |
| 2.3.1 | No flashing > 3 times/second | A | ✓ Pass | No rapid flashing content |
| 2.4.1 | Bypass blocks (skip link) | A | ⚠️ Fail | No "skip to main content" link |
| 2.4.2 | Page titled | A | ⚠️ Partial | Some pages missing descriptive `<title>` |
| 2.4.3 | Focus order logical | A | ✓ Pass | Tab order follows visual layout |
| 2.4.4 | Link purpose (in context) | A | ⚠️ Partial | "Click here" links in emails |
| 2.4.5 | Multiple ways to find pages | AA | ✓ Pass | Nav + search available |
| 2.4.6 | Headings and labels descriptive | AA | ⚠️ Partial | Some sections lack headings |
| 2.4.7 | Focus visible | AA | ⚠️ Fail | Focus outline removed globally in CSS |
| 2.5.1 | Pointer gestures — single pointer alt | A | ✓ Pass | No multi-pointer requirements |
| 2.5.3 | Label in name | A | ⚠️ Partial | Icon-only buttons missing `aria-label` |

### 2.3 Understandable

| # | Criterion | Level | Status | Notes |
|---|-----------|-------|--------|-------|
| 3.1.1 | Language of page | A | ⚠️ Fail | `<html>` missing `lang` attribute |
| 3.1.2 | Language of parts | AA | ✓ N/A | Single language |
| 3.2.1 | On focus no context change | A | ✓ Pass | Focus does not trigger navigation |
| 3.2.2 | On input no unexpected change | A | ✓ Pass | No auto-submit on input |
| 3.2.3 | Consistent navigation | AA | ✓ Pass | Nav same across pages |
| 3.2.4 | Consistent identification | AA | ✓ Pass | Components named consistently |
| 3.3.1 | Error identified | A | ⚠️ Partial | Some API errors not surfaced to UI |
| 3.3.2 | Labels or instructions | A | ⚠️ Partial | Password requirements shown after error only |
| 3.3.3 | Error suggestion | AA | ⚠️ Partial | Generic "invalid" messages — needs specifics |
| 3.3.4 | Error prevention (legal/financial) | AA | ⚠️ Partial | No confirm step before token send |

### 2.4 Robust

| # | Criterion | Level | Status | Notes |
|---|-----------|-------|--------|-------|
| 4.1.1 | Parsing — valid HTML | A | ⚠️ Partial | W3C validator shows duplicate `id` attributes |
| 4.1.2 | Name, role, value for UI components | A | ⚠️ Fail | Custom dropdowns missing ARIA roles |
| 4.1.3 | Status messages | AA | ⚠️ Partial | Balance update not announced to screen readers |

---

## 3. Critical Failures (Must Fix Before Launch)

| # | Issue | WCAG | Impact | Fix |
|---|-------|------|--------|-----|
| C-1 | Focus outline removed (`outline: none` in global CSS) | 2.4.7 | Keyboard users cannot see focus | Replace with `:focus-visible` outline — never remove `:focus` outright |
| C-2 | `<html>` missing `lang="en"` | 3.1.1 | Screen readers use wrong language | Add `lang="en"` to `<html>` in `_document.js` |
| C-3 | Custom dropdowns missing `role="listbox"` / `role="option"` | 4.1.2 | Screen readers cannot interact | Add full ARIA pattern (see UX-03 component spec) |
| C-4 | Wallet picker cards not keyboard reachable | 2.1.1 | Keyboard users cannot connect wallet | Add `tabIndex={0}`, `onKeyDown` handlers, `role="button"` |
| C-5 | Input borders: 1.7:1 contrast | 1.4.11 | Low-vision users can't see inputs | Use `--color-neutral-400` (#94a3b8) min — gives 3.1:1 |
| C-6 | Status badges colour-only | 1.4.1 | Colour-blind users can't read status | Add icon to every badge variant |

---

## 4. High-Priority Issues

| # | Issue | WCAG | Fix |
|---|-------|------|-----|
| H-1 | No "skip to main content" link | 2.4.1 | Add `<a href="#main" class="skip-link">Skip to content</a>` as first element in body |
| H-2 | Muted text `--color-neutral-400` on white = 3.0:1 | 1.4.3 | Raise muted text to `--color-neutral-500` (4.6:1) |
| H-3 | Token icons / charts no `alt` | 1.1.1 | Add `aria-label` to SVG icons; describe charts with `aria-describedby` |
| H-4 | Tooltip not dismissible with Escape | 1.4.13 | Add `keydown` listener for Escape to close tooltip |
| H-5 | `autocomplete` missing on auth fields | 1.3.5 | Add `autocomplete="email"`, `autocomplete="new-password"` etc. |
| H-6 | Transaction table overflows at 320 px | 1.4.10 | Make table horizontally scrollable with `overflow-x: auto` on wrapper |
| H-7 | Icon-only buttons missing `aria-label` | 2.5.3 | Every icon-only button needs descriptive `aria-label` |
| H-8 | Password requirements shown after error | 3.3.2 | Show requirements always-visible below field |
| H-9 | No confirmation before token operations | 3.3.4 | Add confirmation modal for send/redeem/stake |
| H-10 | Balance update not announced | 4.1.3 | Add `aria-live="polite"` region for balance |

---

## 5. Keyboard Navigation Map

| Flow | Tab sequence | Shortcuts |
|------|-------------|-----------|
| Dashboard | Skip link → Nav → Top bar → Stat cards → Charts → Table | None |
| Onboarding | Logo → Progress → Form fields → Submit → Skip link | None |
| Modal open | Last focused element → Modal header → Content → Actions → Close | Escape = close |
| Dropdown | Trigger → Menu items (Arrow up/down) → Select (Enter/Space) | Escape = close |
| Table | Sortable headers (Enter/Space) → Row cells | None |
| Toast | Toast appears → Dismiss button (Tab) | Escape = dismiss |

---

## 6. Screen Reader Testing Matrix

| Screen reader | Browser | Pages to test | Status |
|--------------|---------|---------------|--------|
| NVDA 2024 | Firefox (Windows) | Landing, Dashboard, Onboarding | ⬜ Not tested |
| JAWS 2024 | Chrome (Windows) | Landing, Dashboard, Auth | ⬜ Not tested |
| VoiceOver | Safari (macOS) | All flows | ⬜ Not tested |
| VoiceOver | Safari (iOS) | Mobile dashboard | ⬜ Not tested |
| TalkBack | Chrome (Android) | Mobile dashboard | ⬜ Not tested |

---

## 7. Automated Testing

Run in CI on every PR:

```bash
# axe-core via jest-axe
npm run test:a11y

# Lighthouse accessibility score (target: ≥ 95)
npx lighthouse http://localhost:3000 --only-categories=accessibility

# Pa11y full-site scan
npx pa11y http://localhost:3000
```

---

## 8. Remediation Plan

| Sprint | Work |
|--------|------|
| Sprint 1 | Fix all 6 Critical failures (C-1 through C-6) |
| Sprint 2 | Fix H-1 through H-5 |
| Sprint 3 | Fix H-6 through H-10 |
| Sprint 4 | Screen reader testing, fix findings |
| Sprint 5 | Full WCAG 2.1 AA re-audit, sign-off |

---

## 9. Colour Contrast Quick Reference

| Pair | Ratio | AA Pass | Notes |
|------|-------|---------|-------|
| `neutral-900` on `neutral-50` | 16.8:1 | ✓ | Body text |
| `neutral-700` on `neutral-50` | 10.4:1 | ✓ | Secondary text |
| `neutral-500` on `neutral-50` | 4.6:1 | ✓ | Muted text (use this, not 400) |
| `neutral-400` on `neutral-0` | 3.0:1 | ✗ | Do not use for text |
| White on `primary-600` | 5.1:1 | ✓ | Button text |
| White on `primary-500` | 3.1:1 | ✗ | Do not use — use primary-600+ |
| `neutral-900` on `accent-400` | 4.7:1 | ✓ | Token badge |
| `error-700` on `error-50` | 7.2:1 | ✓ | Error message text |
| `neutral-600` on `neutral-200` | 4.5:1 | ✓ borderline | Input placeholder |
