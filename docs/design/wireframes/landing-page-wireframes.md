# Landing Page Wireframes — Nova Rewards

> Issue: UX-01  
> Status: Ready for stakeholder review  
> Last updated: 2026-07-20

---

## Overview

Low-fidelity wireframes for the Nova Rewards marketing / introduction page. The page is structured into four sections: **Hero**, **Features Grid**, **Tokenomics**, and **Call-to-Action**. All sections must be fully responsive across mobile, tablet, and desktop breakpoints.

---

## Section 1 — Hero

```
┌─────────────────────────────────────────────────────────────────┐
│  [NOVA LOGO]                    [Docs]  [Sign In]  [Launch App] │
├─────────────────────────────────────────────────────────────────┤
│                                                                 │
│   Loyalty Rewards,                   ┌───────────────────────┐  │
│   Powered by Blockchain              │                       │  │
│                                      │   [NOVA Token Icon]   │  │
│   Earn, hold, and redeem NOVA        │   (Lottie animation)  │  │
│   tokens on the Stellar network.     │                       │  │
│   Transparent, verifiable, and       └───────────────────────┘  │
│   yours to keep.                                                │
│                                                                 │
│   [ Get Started — Free ]   [ View Docs ]                        │
│                                                                 │
│   ✓ No credit card    ✓ Stellar-native    ✓ WCAG 2.1 AA         │
│                                                                 │
└─────────────────────────────────────────────────────────────────┘
```

**Elements:**
- Nav: logo left, links right (`Docs`, `Sign In`, `Launch App`)
- Headline: `Loyalty Rewards, Powered by Blockchain` — H1, 48 px desktop / 32 px mobile
- Sub-headline: one-sentence value prop, max 20 words, 18 px / 16 px
- Trust bar: 3 short trust signals below CTAs
- Primary CTA: `Get Started — Free` → `/register`
- Secondary CTA: `View Docs` → `/docs`
- Token visual: animated NOVA coin (Lottie) — right-aligned desktop, centred mobile
- Background: subtle radial gradient using brand primary

---

## Section 2 — Features Grid

```
┌─────────────────────────────────────────────────────────────────┐
│                    Why Nova Rewards?                            │
│          Subtitle: Built on Stellar for speed and trust.        │
│                                                                 │
│  ┌─────────────────┐  ┌─────────────────┐  ┌─────────────────┐ │
│  │  🪙             │  │  🎁             │  │  📈             │ │
│  │  Earn Points    │  │  Redeem Rewards │  │  Stake Tokens   │ │
│  │                 │  │                 │  │                 │ │
│  │ Shop at any     │  │ Exchange for    │  │ Lock tokens and │ │
│  │ partner and     │  │ gift cards,     │  │ earn yield on   │ │
│  │ earn NOVA on    │  │ merch, or       │  │ your balance    │ │
│  │ every txn.      │  │ crypto cashback.│  │ over time.      │ │
│  └─────────────────┘  └─────────────────┘  └─────────────────┘ │
│                                                                 │
│                    ┌─────────────────┐                          │
│                    │  👥             │                          │
│                    │  Refer Friends  │                          │
│                    │                 │                          │
│                    │ Share your link │                          │
│                    │ and earn bonus  │                          │
│                    │ NOVA per ref.   │                          │
│                    └─────────────────┘                          │
└─────────────────────────────────────────────────────────────────┘
```

**Feature cards (4):**

| # | Icon | Title | Body copy |
|---|------|-------|-----------|
| 1 | 🪙 | Earn Points | Shop at any partner merchant and earn NOVA tokens on every transaction. |
| 2 | 🎁 | Redeem Rewards | Exchange tokens for gift cards, merchandise, or crypto cashback instantly. |
| 3 | 📈 | Stake Tokens | Lock your NOVA balance and earn yield — no minimum, no lock-in period. |
| 4 | 👥 | Refer Friends | Share your referral link and earn bonus NOVA for every friend who joins. |

**Card spec:**
- Border: 1 px `--color-neutral-200`, radius 12 px
- Hover: `box-shadow` lift + `translateY(-2 px)` (see `animation-spec.md`)
- Icon: 40 × 40 px, brand accent colour
- Title: 16 px semi-bold
- Body: 14 px regular, `--color-neutral-600`

---

## Section 3 — Tokenomics

```
┌─────────────────────────────────────────────────────────────────┐
│                       NOVA Tokenomics                           │
│             Total Supply: 1,000,000,000 NOVA                    │
│                                                                 │
│   ┌──────────────────────────┐   ┌───────────────────────────┐  │
│   │                          │   │  Supply Breakdown         │  │
│   │  [PIE CHART PLACEHOLDER] │   │  ─────────────────────    │  │
│   │                          │   │  Rewards Pool    40%      │  │
│   │  Legend:                 │   │  Ecosystem Fund  20%      │  │
│   │  ● Rewards Pool   40%    │   │  Team & Advisors 15%      │  │
│   │  ● Ecosystem Fund 20%    │   │  Public Sale     15%      │  │
│   │  ● Team           15%    │   │  Reserve         10%      │  │
│   │  ● Public Sale    15%    │   │                           │  │
│   │  ● Reserve        10%    │   │  [ Read Full Tokenomics ] │  │
│   └──────────────────────────┘   └───────────────────────────┘  │
└─────────────────────────────────────────────────────────────────┘
```

**Supply table:**

| Allocation | % | Tokens |
|------------|---|--------|
| Rewards Pool | 40% | 400,000,000 |
| Ecosystem Fund | 20% | 200,000,000 |
| Team & Advisors | 15% | 150,000,000 |
| Public Sale | 15% | 150,000,000 |
| Reserve | 10% | 100,000,000 |

**Implementation notes:**
- Pie chart: Recharts `PieChart` or Chart.js — replace placeholder at implementation
- Numbers must match `docs/tokenomics.md` exactly — verify before handoff
- Link `Read Full Tokenomics` → `/docs/tokenomics`

---

## Section 4 — Call-to-Action Panel

```
┌─────────────────────────────────────────────────────────────────┐
│                                                                 │
│         Ready to earn smarter?                                  │
│         Join thousands of users already on Nova Rewards.        │
│                                                                 │
│              [ Create Free Account ]                            │
│                                                                 │
│         Already have an account?  Sign in →                     │
│                                                                 │
│   ────────────────────────────────────────────────────────      │
│   ★ 4.8/5 rating  |  10 k+ users  |  Stellar-powered           │
│                                                                 │
└─────────────────────────────────────────────────────────────────┘
```

**Elements:**
- Headline: `Ready to earn smarter?` — H2
- Supporting copy: social proof stat (user count, rating)
- Primary CTA: `Create Free Account` → `/register`
- Secondary link: `Sign in →` → `/login`
- Background: gradient (`--color-primary-700` → `--color-primary-900`) or brand pattern
- Social proof bar: rating, user count, network badge

---

## Section 5 — Footer

```
┌─────────────────────────────────────────────────────────────────┐
│  [NOVA LOGO]                                                    │
│                                                                 │
│  Product        Developers     Company        Legal            │
│  Dashboard      API Docs       About          Privacy          │
│  Marketplace    GitHub         Blog           Terms            │
│  Staking        Contracts      Careers        Security         │
│                                                                 │
│  ─────────────────────────────────────────────────────────     │
│  © 2026 Nova Rewards · Built on Stellar                        │
│  [Twitter]  [Discord]  [GitHub]                                 │
└─────────────────────────────────────────────────────────────────┘
```

---

## Responsive Behaviour

| Breakpoint | Hero | Features | Tokenomics | CTA |
|------------|------|----------|------------|-----|
| Mobile `< 640 px` | Single col; token icon below headline | 1-col cards | Pie + table stacked | Single col |
| Tablet `640–1024 px` | Side-by-side; token icon smaller | 2-col cards | Side-by-side | Single col wider |
| Desktop `> 1024 px` | Side-by-side; large token visual | 4-col cards | Side-by-side | Full-width gradient |

**Mobile-specific notes:**
- Nav collapses to hamburger menu below 640 px
- Feature cards become full-width with reduced padding
- Tokenomics pie chart shrinks to 200 × 200 px; table scrolls horizontally if needed
- CTA section padding: 48 px vertical on mobile vs 96 px on desktop

---

## Figma Links

> Figma files are managed by the design team. Add links here once frames are published.

- [ ] Lo-fi wireframe frame: _pending Figma publish_
- [ ] Hi-fi mockup frame: _pending_
- [ ] Component library reference: _pending_
- [ ] Prototype with interactions: _pending_

**Export instructions:** File → Export → PDF → save as `docs/design/wireframes/landing-page-wireframes.pdf`

---

## Stakeholder Review Checklist

- [ ] Hero copy reviewed by marketing
- [ ] Features grid copy reviewed by product
- [ ] Tokenomics numbers verified against `docs/tokenomics.md`
- [ ] CTA destinations confirmed with engineering (`/register`, `/login`, `/docs`)
- [ ] Accessibility: all colour contrast ratios ≥ 4.5:1 (WCAG 2.1 AA)
- [ ] Mobile layout reviewed on physical iOS and Android device
- [ ] Animation timings validated against `docs/design/animation-spec.md`
- [ ] Footer links map to real routes

---

## Handoff Notes

- Token icon animation: Lottie JSON at `docs/design/points-counter-increment.json`
- Animation timing: entrance animations ≤ 300 ms — see `docs/design/animation-spec.md`
- Colour tokens: CSS custom properties from `docs/design/design-tokens.css` (UX-02)
- Component implementation target: `novaRewards/frontend/pages/index.js`
- All CTA buttons must use the `Button` component from the component library (UX-03)
