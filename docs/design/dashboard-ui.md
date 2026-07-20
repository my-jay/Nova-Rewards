# Dashboard UI Design Spec — Nova Rewards

> Issue: UX-04  
> Tokens: `docs/design/design-tokens.css`  
> Last updated: 2026-07-20

---

## 1. Layout Overview

```
┌─────────────────────────────────────────────────────────────────┐
│  [SIDEBAR]          [TOP BAR]                                   │
│  ┌──────────┐  ┌────────────────────────────────────────────┐   │
│  │ Logo     │  │  Page title         [Search] [Bell] [User] │   │
│  │          │  └────────────────────────────────────────────┘   │
│  │ Nav      │  ┌────────────────────────────────────────────┐   │
│  │ ─────    │  │                                            │   │
│  │ Dashboard│  │           MAIN CONTENT AREA                │   │
│  │ Rewards  │  │                                            │   │
│  │ Campaigns│  │                                            │   │
│  │ Staking  │  │                                            │   │
│  │ Referrals│  │                                            │   │
│  │ History  │  │                                            │   │
│  │ Settings │  └────────────────────────────────────────────┘   │
│  └──────────┘                                                   │
└─────────────────────────────────────────────────────────────────┘
```

- Sidebar width: 240 px (expanded), 64 px (collapsed icon-only)
- Top bar height: 64 px
- Main content: fluid, max-width 1280 px, padding `--space-8` (32 px)
- Sidebar collapsible on tablet; hidden (drawer) on mobile

---

## 2. Sidebar Navigation

```
┌──────────────────────┐
│  [NOVA LOGO]   [←]   │  ← collapse toggle
│                      │
│  ● Dashboard         │  ← active state
│    Rewards           │
│    Campaigns         │
│    Staking           │
│    Referrals         │
│    History           │
│  ─────────────────   │
│    Settings          │
│    Help              │
│                      │
│  ┌────────────────┐  │
│  │ [Avatar]       │  │
│  │ wallet: G3xK…  │  │
│  │ 1,240 NOVA     │  │
│  └────────────────┘  │
└──────────────────────┘
```

**Nav item spec:**
- Height: 44 px, padding: 0 12 px
- Icon: 20 px, `--color-neutral-500` default, `--color-primary-600` active
- Label: 14 px / 500, `--color-neutral-700` default, `--color-neutral-900` active
- Active: `--color-primary-50` background, left border 3 px `--color-primary-600`
- Hover: `--color-neutral-100` background, 150 ms ease

---

## 3. Top Bar

```
┌───────────────────────────────────────────────────────────────┐
│  Home / Dashboard                [🔍 Search]  [🔔]  [Avatar] │
└───────────────────────────────────────────────────────────────┘
```

- Breadcrumb: 14 px, `--color-neutral-500`
- Search: input, 280 px wide, expands on focus
- Notification bell: badge with unread count
- Avatar: 32 × 32 px, dropdown with Profile / Settings / Sign out

---

## 4. Dashboard Home — Stat Cards Row

```
┌────────────────┐  ┌────────────────┐  ┌────────────────┐  ┌────────────────┐
│  NOVA Balance  │  │  Total Earned  │  │  Redeemed      │  │  Referrals     │
│                │  │                │  │                │  │                │
│  1,240 NOVA    │  │  3,580 NOVA    │  │  2,100 NOVA    │  │  12            │
│  ▲ +5.2% 24h  │  │  All time      │  │  All time      │  │  Active        │
└────────────────┘  └────────────────┘  └────────────────┘  └────────────────┘
```

**Stat card spec:**
- Width: 1/4 grid (desktop), 1/2 (tablet), full (mobile)
- Height: 100 px
- Value: H3 (24 px bold), `--color-neutral-900`
- Label: 12 px / 500, `--color-neutral-500`
- Trend: 12 px, green up / red down with arrow icon
- Border: `--color-border-default`, radius `--radius-xl`
- Shadow: `--shadow-sm`

---

## 5. Data Visualization Components

### 5a. Balance Over Time — Line Chart

```
┌───────────────────────────────────────────────────────────────┐
│  NOVA Balance Over Time              [7D] [30D] [90D] [ALL]  │
│                                                               │
│  1,400 ┤                                              ╭──    │
│  1,200 ┤                                         ╭───╯       │
│  1,000 ┤                              ╭──────────╯           │
│    800 ┤                 ╭────────────╯                       │
│    600 ┤    ╭────────────╯                                    │
│    400 ┤────╯                                                 │
│        └──────────────────────────────────────────────────── │
│        Jul 1   Jul 7   Jul 14   Jul 21   Jul 28              │
└───────────────────────────────────────────────────────────────┘
```

- Library: Recharts `LineChart`
- Line colour: `--color-primary-500`
- Area fill: `--color-primary-100` gradient (0.3 → 0 opacity)
- Axis: `--color-neutral-300`, 12 px labels
- Tooltip: dark background, shows date + value
- Range toggle: pill buttons (7D / 30D / 90D / ALL)

### 5b. Earn vs. Redeem — Bar Chart

```
┌───────────────────────────────────────────────────────────────┐
│  Earn vs. Redeem (Last 6 Months)                              │
│                                                               │
│  500 ┤  ██                                                    │
│  400 ┤  ██  ░░                                                │
│  300 ┤  ██  ░░  ██                                            │
│  200 ┤  ██  ░░  ██  ░░  ██  ░░                                │
│  100 ┤  ██  ░░  ██  ░░  ██  ░░  ██  ░░                        │
│      └──────────────────────────────────────────────────────  │
│      Feb  Mar  Apr  May  Jun  Jul                             │
│      ██ Earned  ░░ Redeemed                                   │
└───────────────────────────────────────────────────────────────┘
```

- Library: Recharts `BarChart`
- Earned: `--color-primary-500`
- Redeemed: `--color-accent-500`
- Legend: bottom-left, 12 px

### 5c. Token Allocation — Donut Chart

- Library: Recharts `PieChart` with `innerRadius`
- Centre label: total NOVA amount
- Segment colours: use primary / secondary / accent / neutral palette
- Legend: right side on desktop, below on mobile

---

## 6. Recent Transactions Table

```
┌───────────────────────────────────────────────────────────────────────┐
│  Recent Transactions                            [Export CSV] [Filter] │
├─────────────┬─────────────┬──────────┬───────────┬───────────────────┤
│  Date       │  Type       │  Amount  │  Status   │  Tx Hash          │
├─────────────┼─────────────┼──────────┼───────────┼───────────────────┤
│  Jul 19     │  Earned     │ +120 NOVA│  ✓ Confirmed│  G3xK…4fPq [↗]  │
│  Jul 18     │  Redeemed   │ -50 NOVA │  ✓ Confirmed│  H7mN…2wRt [↗]  │
│  Jul 17     │  Staked     │ -200 NOVA│  ⏳ Pending │  —              │
│  Jul 16     │  Referral   │ +25 NOVA │  ✓ Confirmed│  K9pL…8xQs [↗]  │
└─────────────┴─────────────┴──────────┴───────────┴───────────────────┘
│  ← Previous   Page 1 of 4   Next →                                   │
└───────────────────────────────────────────────────────────────────────┘
```

**Table spec:**
- Row height: 52 px
- Header: 12 px / 500, `--color-neutral-500`, uppercase
- Cell: 14 px, `--color-neutral-900`
- Earned amounts: `--color-success-600`, prefix `+`
- Spent amounts: `--color-error-600`, prefix `-`
- Status badge: use Badge component (UX-03)
- Tx hash: truncated (first 4 + last 4), `--color-primary-600`, external link icon
- Hover row: `--color-neutral-50` background
- Pagination: cursor-based (Previous / Next) + page indicator
- Export: CSV download, `aria-label="Export transactions as CSV"`

---

## 7. Active Campaigns Panel

```
┌─────────────────────────────────────────────────────────┐
│  Active Campaigns                        [View All →]   │
│                                                         │
│  ┌──────────────────────────────────────────────────┐   │
│  │  [Merchant Logo]  Summer Sale                    │   │
│  │                   Earn 2× NOVA on all purchases  │   │
│  │                   Ends: Aug 1, 2026              │   │
│  │                   ██████████░░░░░░  68% funded   │   │
│  └──────────────────────────────────────────────────┘   │
│  ┌──────────────────────────────────────────────────┐   │
│  │  [Merchant Logo]  Referral Bonus                 │   │
│  │                   Earn 50 NOVA per referral      │   │
│  │                   Ends: Jul 31, 2026             │   │
│  │                   ████████████████  100% funded  │   │
│  └──────────────────────────────────────────────────┘   │
└─────────────────────────────────────────────────────────┘
```

- Progress bar: `--color-primary-500` fill, `--color-neutral-200` track, height 6 px
- Merchant logo: 40 × 40 px, `--radius-lg`
- Campaign name: 14 px / 600
- Details: 13 px, `--color-neutral-500`

---

## 8. Responsive Grid

| Region | Mobile `<640` | Tablet `640–1024` | Desktop `>1024` |
|--------|--------------|------------------|----------------|
| Sidebar | Hidden (drawer) | Collapsed (icons) | Expanded (240 px) |
| Stat cards | 1 col | 2 col | 4 col |
| Charts | Full width stacked | Full width stacked | 2 col side-by-side |
| Transactions | Full width, horizontal scroll | Full width | Full width |
| Campaigns | Full width | Full width | 1/3 width (right column) |

---

## 9. Empty States

Each data section needs an empty state:

| Section | Illustration | Headline | CTA |
|---------|-------------|----------|-----|
| Transactions | Empty ledger SVG | "No transactions yet" | "Explore campaigns" → `/campaigns` |
| Campaigns | Sparkle SVG | "No active campaigns" | "Browse all" → `/marketplace` |
| Referrals | People SVG | "No referrals yet" | "Share your link" |
| Staking | Lock SVG | "Nothing staked" | "Stake now" → `/staking` |

Empty state spec: centred, 48 px icon, H4 headline, 14 px body, CTA button (Secondary).
