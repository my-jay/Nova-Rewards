# Mobile Design Spec — Nova Rewards

> Issue: UX-10 | Last updated: 2026-07-20

---

## 1. Mobile-First Layouts

### Breakpoints
| Name | Width | Layout |
|------|-------|--------|
| Mobile S | 320 px | 1-col, 16 px margins |
| Mobile L | 390 px | 1-col, 16 px margins |
| Tablet | 640 px | 2-col, 24 px margins |
| Desktop | 1024 px+ | Sidebar + content |

### Navigation — Bottom Tab Bar (mobile)
```
┌──────────────────────────────────────────┐
│  [🏠 Home] [🎁 Rewards] [📊 Activity] [👤 Profile] │
└──────────────────────────────────────────┘
```
- Height: 56 px + safe area inset
- Tab icon: 24 px, label: 10 px
- Active tab: `--color-primary-600`, inactive: `--color-neutral-400`
- Replace desktop sidebar entirely on mobile

### Dashboard (mobile)
```
┌─────────────────────────────┐
│ Nova Rewards        [🔔] [👤]│  ← top bar 56px
├─────────────────────────────┤
│ ┌─────────────────────────┐ │
│ │  Balance: 1,240 NOVA    │ │  ← full-width hero card
│ │  ▲ +5.2% today          │ │
│ └─────────────────────────┘ │
│ ┌──────────┐ ┌──────────┐   │
│ │ Earned   │ │ Redeemed │   │  ← 2-col stat cards
│ │ 3,580    │ │ 2,100    │   │
│ └──────────┘ └──────────┘   │
│ Recent Transactions  [All→] │
│ ─────────────────────────── │
│ Jul 19  Earned  +120 NOVA   │  ← list rows, no table
│ Jul 18  Redeemed -50 NOVA   │
│ Jul 17  Staked  -200 NOVA   │
└─────────────────────────────┘
```

---

## 2. Touch-Friendly Interactions

| Rule | Spec |
|------|------|
| Min touch target | 44 × 44 px (Apple HIG / Material) |
| Button height | 48 px minimum on mobile |
| List row height | 56 px minimum |
| Tap feedback | `opacity: 0.7` or background flash on tap, 80 ms |
| Swipe to dismiss | Toast notifications swipeable on mobile |
| Pull to refresh | Transaction list and balance widget |
| Scroll momentum | `-webkit-overflow-scrolling: touch` on scroll containers |
| No hover-only UI | Every hover state must have a tap equivalent |

---

## 3. Native App Design Patterns

| Pattern | Implementation |
|---------|---------------|
| Bottom sheet | Wallet connect, reward detail, confirm actions — slides up from bottom |
| Action sheet | Destructive confirmations (unstake, send tokens) |
| Haptic feedback | Success/error on transaction confirm (Web Vibration API: `navigator.vibrate(100)`) |
| Safe area insets | `padding-bottom: env(safe-area-inset-bottom)` on bottom bar |
| Full-screen modals | Onboarding steps on mobile use full-screen, not centred modal |
| Sticky headers | Transaction list date headers sticky on scroll |
| Skeleton on load | All data panels show skeleton before first paint |

---

## 4. Mobile-Specific Empty States

| Screen | Empty state copy |
|--------|-----------------|
| Transactions | "No transactions yet. Earn your first NOVA!" + [Explore Campaigns] |
| Campaigns | "No campaigns right now. Check back soon." |
| Referrals | "Share your link to earn bonus NOVA." + [Copy Link] |

---

## 5. PWA Requirements

- `manifest.json`: name, short_name, icons (192 px, 512 px), `display: standalone`
- Service worker: cache shell + API responses (stale-while-revalidate)
- Install prompt: shown after 2nd visit, dismissible
- Offline page: branded offline screen with retry button
- iOS home screen: `apple-touch-icon`, `apple-mobile-web-app-capable`
