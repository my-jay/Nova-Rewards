# Onboarding Flow Design Spec — Nova Rewards

> Issue: UX-05  
> Last updated: 2026-07-20

---

## 1. Flow Overview

```
Landing Page
    │
    ▼
[Step 1] Sign Up ──────────────────────────────────────┐
    │                                                  │
    ▼                                             Email verify
[Step 2] Email Verification                            │
    │                                                  │
    ▼                                                  │
[Step 3] Wallet Connect ◄──────────────────────────────┘
    │
    ▼
[Step 4] Profile Setup
    │
    ▼
[Step 5] First Reward Discovery
    │
    ▼
Dashboard (home)
```

Progress indicator: 5-step breadcrumb at top of each screen (see UX-11).

---

## 2. Step 1 — Sign Up

```
┌─────────────────────────────────────────────────────────┐
│  [NOVA LOGO]                              Step 1 of 5   │
│                                                         │
│              Create your account                        │
│        Start earning NOVA rewards today.                │
│                                                         │
│  ┌───────────────────────────────────────────────────┐  │
│  │  Full name                                        │  │
│  │  [                                              ] │  │
│  │                                                   │  │
│  │  Email address                                    │  │
│  │  [                                              ] │  │
│  │                                                   │  │
│  │  Password                          [Show/Hide]    │  │
│  │  [                                              ] │  │
│  │  ● 8+ characters  ● 1 number  ● 1 special char    │  │
│  │                                                   │  │
│  │  [ Create Account ]                               │  │
│  │                                                   │  │
│  │  ── or sign up with ──                            │  │
│  │  [ Google ]   [ GitHub ]                          │  │
│  └───────────────────────────────────────────────────┘  │
│                                                         │
│  Already have an account?  Sign in →                    │
└─────────────────────────────────────────────────────────┘
```

**Fields:**
- Full name: text, required, min 2 chars
- Email: email type, required, real-time format validation
- Password: password type, required, strength meter below field
  - Strength indicator: 4 segments (weak / fair / good / strong) coloured red → green

**Password strength rules:**
| Level | Criteria | Colour |
|-------|----------|--------|
| Weak | < 8 chars | `--color-error-500` |
| Fair | 8+ chars | `--color-warning-500` |
| Good | 8+ chars + number or symbol | `--color-accent-500` |
| Strong | 8+ chars + number + symbol | `--color-success-500` |

**Validation:**
- Inline errors on blur, not on every keystroke
- Submit validates all fields; first error scrolled into view
- Email uniqueness check: debounced API call after valid format

---

## 3. Step 2 — Email Verification

```
┌─────────────────────────────────────────────────────────┐
│  [NOVA LOGO]                              Step 2 of 5   │
│                                                         │
│              Check your email                           │
│                                                         │
│  We sent a 6-digit code to                              │
│  alex@example.com                                       │
│                                                         │
│  ┌─────────────────────────────────────────────────┐    │
│  │  [ _ ]  [ _ ]  [ _ ]  [ _ ]  [ _ ]  [ _ ]      │    │
│  └─────────────────────────────────────────────────┘    │
│                                                         │
│  [ Verify Email ]                                       │
│                                                         │
│  Didn't receive it?  Resend code (59s)                  │
│  Wrong email?  Go back                                  │
└─────────────────────────────────────────────────────────┘
```

**OTP input spec:**
- 6 separate single-character inputs, auto-advance on entry
- Paste support: pastes all 6 digits at once
- `inputmode="numeric"`, pattern `[0-9]`
- Error state: all 6 turn red + shake animation on wrong code
- Resend: disabled with countdown timer (60 s), re-enabled after

---

## 4. Step 3 — Wallet Connect

```
┌─────────────────────────────────────────────────────────┐
│  [NOVA LOGO]                              Step 3 of 5   │
│                                                         │
│              Connect your wallet                        │
│   A Stellar wallet lets you receive and hold NOVA.      │
│                                                         │
│  ┌───────────────────────────────────────────────────┐  │
│  │  ┌─────────────────┐   ┌─────────────────────┐    │  │
│  │  │  [Freighter]    │   │  [Albedo]           │    │  │
│  │  │  Recommended    │   │                     │    │  │
│  │  └─────────────────┘   └─────────────────────┘    │  │
│  │                                                   │  │
│  │  [ Connect Freighter ]                            │  │
│  └───────────────────────────────────────────────────┘  │
│                                                         │
│  Don't have a wallet?                                   │
│  [ Get Freighter — Free ]  [What is a wallet?]          │
│                                                         │
│  Skip for now →  (you can connect later in Settings)   │
└─────────────────────────────────────────────────────────┘
```

**States:**
1. Default — wallet selection cards
2. Connecting — spinner, "Waiting for Freighter…"
3. Network mismatch — warning banner: "Your wallet is on Mainnet. Switch to Testnet."
4. Success — green checkmark, truncated public key displayed
5. Error — error message + retry button

**Freighter not installed state:**

```
┌──────────────────────────────────────────────────────────┐
│  Freighter is not installed                              │
│                                                          │
│  Install the Freighter browser extension to continue.    │
│                                                          │
│  [ Install Freighter → ]   [ Use Albedo instead ]        │
│                                                          │
│  Skip for now →                                          │
└──────────────────────────────────────────────────────────┘
```

---

## 5. Step 4 — Profile Setup

```
┌─────────────────────────────────────────────────────────┐
│  [NOVA LOGO]                              Step 4 of 5   │
│                                                         │
│              Set up your profile                        │
│                                                         │
│         ┌───────────────┐                               │
│         │   [Avatar]    │  [ Upload photo ]             │
│         │   initials    │  JPG or PNG, max 2 MB         │
│         └───────────────┘                               │
│                                                         │
│  Display name  (shown publicly)                         │
│  [                                                    ] │
│                                                         │
│  Referral code  (optional)                              │
│  [                                                    ] │
│                                                         │
│  Notifications                                          │
│  ☑ Email me when I earn rewards                         │
│  ☑ Email me when campaigns start                        │
│  ☐ Weekly summary email                                 │
│                                                         │
│  [ Save & Continue ]    [ Skip for now ]                │
└─────────────────────────────────────────────────────────┘
```

**Fields:**
- Avatar: optional, circular crop, 128 × 128 px display
- Display name: text, optional, max 30 chars, character counter
- Referral code: text, optional, validated against API
- Notifications: 3 checkboxes, all opt-in

---

## 6. Step 5 — First Reward Discovery

```
┌─────────────────────────────────────────────────────────┐
│  [NOVA LOGO]                              Step 5 of 5   │
│                                                         │
│   🎉  You're all set, Alex!                             │
│   Here's your first reward opportunity:                 │
│                                                         │
│  ┌───────────────────────────────────────────────────┐  │
│  │  [Campaign card — featured campaign]              │  │
│  │  Summer Sale · Earn 2× NOVA                       │  │
│  │  Shop at participating merchants to earn bonus    │  │
│  │  NOVA tokens until Aug 1, 2026.                   │  │
│  │  [ Earn Now ]                                     │  │
│  └───────────────────────────────────────────────────┘  │
│                                                         │
│  Or explore all campaigns →                             │
│                                                         │
│  [ Go to Dashboard ]                                    │
└─────────────────────────────────────────────────────────┘
```

- Confetti animation on screen load (see `animation-spec.md`)
- Featured campaign loaded from API (first active campaign)
- Fallback (no campaigns): show referral prompt instead

---

## 7. Empty States

| Context | Illustration | Copy | CTA |
|---------|-------------|------|-----|
| No campaigns available | Sparkle SVG | "No campaigns running right now. Check back soon!" | "Go to Dashboard" |
| Wallet not connected | Wallet SVG | "Connect your wallet to start earning NOVA." | "Connect Wallet" |
| Email not verified | Envelope SVG | "Verify your email to unlock full access." | "Resend Code" |

---

## 8. Responsive Notes

- All onboarding screens: single-column, max-width 480 px, centred
- On mobile: NOVA logo smaller (120 px), progress bar replaces step text
- Step indicator: numbered circles (mobile) vs "Step N of 5" text (desktop)
- OTP inputs: larger touch targets on mobile (44 × 44 px per cell)

---

## 9. Figma & Handoff

- [ ] Wireframes for all 5 steps (mobile + desktop)
- [ ] Interactive prototype: full flow clickable
- [ ] All error and empty states designed
- [ ] Figma link: _pending_
- [ ] Minimum 3 usability test sessions before implementation (see UX-08)
