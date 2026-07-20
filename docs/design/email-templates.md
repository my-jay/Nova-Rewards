# Email Template Design Spec — Nova Rewards

> Issue: UX-09  
> Email directory: `novaRewards/emails/`  
> Last updated: 2026-07-20

---

## 1. Email Types

| Template | File | Trigger |
|----------|------|---------|
| Welcome | `welcome.html` | User registration |
| Email verification | `email-verification.html` | Sign-up + resend |
| Password reset | `password-reset.html` | Forgot password request |
| Transaction confirmation | `transaction-confirmation.html` | Any NOVA transfer |
| Reward earned | `reward-earned.html` | Reward credited to account |
| Campaign start | `campaign-start.html` | Active campaign notification |
| Referral reward | `referral-reward.html` | Referral bonus credited |
| Weekly summary | `weekly-summary.html` | Weekly digest (opt-in) |
| Merchant: campaign live | `merchant-campaign-live.html` | Campaign goes active |
| Security alert | `security-alert.html` | New device login / password change |

---

## 2. Base Layout

All templates extend `base.html` with the following structure:

```
┌─────────────────────────────────────────┐  ← outer wrapper, 100% width, bg: #f1f5f9
│  ┌─────────────────────────────────────┐ │  ← inner container, max-width: 600px, bg: #fff
│  │                                     │ │
│  │  [HEADER]                           │ │  ← 64px height, bg: #1d4ed8 (primary-700)
│  │  [NOVA LOGO]                        │ │
│  │                                     │ │
│  │  [CONTENT AREA]                     │ │  ← padding: 32px
│  │  (varies per template)              │ │
│  │                                     │ │
│  │  [FOOTER]                           │ │  ← bg: #f8fafc, padding: 24px
│  │  Unsubscribe · Privacy · Help       │ │
│  │  © 2026 Nova Rewards                │ │
│  └─────────────────────────────────────┘ │
└─────────────────────────────────────────┘
```

### Base spec

| Property | Value |
|----------|-------|
| Container max-width | 600 px |
| Outer background | `#f1f5f9` (neutral-100) |
| Container background | `#ffffff` |
| Font family | Arial, Helvetica, sans-serif (web-safe fallback) |
| Base font size | 16 px |
| Line height | 1.6 |
| Header bg | `#1d4ed8` (primary-700) |
| Header height | 64 px |
| CTA button bg | `#2563eb` (primary-600) |
| CTA button text | `#ffffff` |
| Footer bg | `#f8fafc` (neutral-50) |
| Footer text | `#64748b` (neutral-500), 12 px |

---

## 3. Typography (Email-safe)

| Role | Font | Size | Weight | Colour |
|------|------|------|--------|--------|
| H1 | Arial | 28 px | bold | `#0f172a` |
| H2 | Arial | 22 px | bold | `#1e293b` |
| H3 | Arial | 18 px | bold | `#1e293b` |
| Body | Arial | 16 px | normal | `#334155` |
| Caption / small | Arial | 13 px | normal | `#64748b` |
| CTA button | Arial | 15 px | bold | `#ffffff` |
| Footer | Arial | 12 px | normal | `#94a3b8` |

> Use inline styles only — no external CSS files. Email clients strip `<style>` blocks inconsistently.

---

## 4. CTA Button Spec

```html
<!-- Bulletproof button (works in Outlook) -->
<table cellspacing="0" cellpadding="0" border="0">
  <tr>
    <td style="border-radius:6px;background:#2563eb;">
      <a href="{{url}}"
         style="display:inline-block;padding:14px 28px;font-family:Arial,sans-serif;
                font-size:15px;font-weight:bold;color:#ffffff;text-decoration:none;
                border-radius:6px;">
        {{button_text}}
      </a>
    </td>
  </tr>
</table>
```

- Always use `<table>` wrapper for button — VML fallback for Outlook
- Border-radius: 6 px
- Padding: 14 px vertical, 28 px horizontal
- Minimum width: 160 px
- Always include full absolute URL (not relative path)

---

## 5. Template Specs

### 5a. Welcome Email

**Subject:** `Welcome to Nova Rewards, {{first_name}}! 🪙`

```
[HEADER — NOVA logo on blue]

Hi {{first_name}},

Welcome to Nova Rewards! 🎉

You're now part of a blockchain-powered loyalty platform
on the Stellar network. Here's what you can do:

🪙  Earn NOVA tokens on every purchase
🎁  Redeem rewards at participating merchants
📈  Stake tokens and earn yield
👥  Refer friends and earn bonus NOVA

[ Go to Dashboard ]

Any questions? Reply to this email or visit help.nova-rewards.app.

[FOOTER]
```

---

### 5b. Email Verification

**Subject:** `Verify your Nova Rewards email`

```
[HEADER]

Verify your email address

Enter this code on the verification page:

┌──────────────────────────────┐
│      4  8  3  9  2  1        │
└──────────────────────────────┘

This code expires in 10 minutes.

Or click the button below:

[ Verify Email ]

If you didn't create a Nova Rewards account, ignore this email.

[FOOTER]
```

- OTP: 6-digit code, 48 px / bold, centred, monospace font (`Courier New`)
- Expiry clearly stated

---

### 5c. Password Reset

**Subject:** `Reset your Nova Rewards password`

```
[HEADER]

Password reset request

We received a request to reset the password for
{{email}}. If this was you, click the button below.

[ Reset Password ]

This link expires in 30 minutes.

If you didn't request a password reset, you can
safely ignore this email. Your password will not change.

For security, never share this link with anyone.

[FOOTER]
```

- Link expiry: 30 minutes, clearly stated
- Security note prominent

---

### 5d. Transaction Confirmation

**Subject:** `Transaction confirmed — {{amount}} NOVA {{direction}}`

```
[HEADER]

Transaction confirmed ✓

┌──────────────────────────────────────────┐
│  Type:     {{type}}                      │
│  Amount:   {{amount}} NOVA               │
│  Status:   Confirmed                     │
│  Date:     {{date}}                      │
│  Tx Hash:  {{tx_hash_short}}             │
└──────────────────────────────────────────┘

[ View on Stellar →]   [ Go to Dashboard ]

Your current balance: {{balance}} NOVA

[FOOTER]
```

- Amounts in monospace font
- Tx hash: first 8 + last 8 chars
- Link to Stellar explorer

---

### 5e. Reward Earned

**Subject:** `You earned {{amount}} NOVA! 🎉`

```
[HEADER — with confetti graphic]

You earned NOVA!

+{{amount}} NOVA has been added to your account
from {{campaign_name}}.

[ Merchant Logo / Name ]

Your new balance: {{balance}} NOVA

What would you like to do next?

[ Redeem Rewards ]   [ View Balance ]

[FOOTER]
```

---

### 5f. Weekly Summary

**Subject:** `Your Nova Rewards week — {{date_range}}`

```
[HEADER]

Here's your week at a glance

┌─────────────────────────────────────────┐
│  Earned this week:    +{{earned}} NOVA  │
│  Redeemed this week:  -{{redeemed}} NOVA│
│  Total balance:        {{balance}} NOVA │
│  Referrals:           {{referrals}}     │
└─────────────────────────────────────────┘

Top campaign this week:
[Campaign card with name + earned amount]

[ View Full Dashboard ]

[FOOTER — with unsubscribe from weekly summary link]
```

---

### 5g. Security Alert

**Subject:** `Security alert — new sign-in to your account`

```
[HEADER — amber/warning colour instead of blue]

New sign-in detected

Your Nova Rewards account was accessed from a new device.

Device:   {{device}}
Location: {{location}} (approx.)
Time:     {{datetime}}

If this was you, no action is needed.

If you don't recognise this sign-in:

[ Secure My Account ]

This will log out all devices and prompt a password reset.

[FOOTER]
```

- Header bg: `#b45309` (warning-700) instead of primary blue
- Urgent language
- Clear action to secure account

---

## 6. Responsive Design

All templates use fluid table layout:

```html
<!-- Fluid container -->
<table width="100%" cellspacing="0" cellpadding="0">
  <tr>
    <td align="center">
      <table width="600" class="email-container" cellspacing="0" cellpadding="0"
             style="max-width:600px;width:100%;">
        ...
      </table>
    </td>
  </tr>
</table>
```

**Mobile (< 600 px via media query):**

```html
<style>
  @media only screen and (max-width: 600px) {
    .email-container { width: 100% !important; }
    .content-padding { padding: 24px 16px !important; }
    .stat-cell { display: block !important; width: 100% !important; }
    .cta-button { width: 100% !important; text-align: center !important; }
  }
</style>
```

- Single column on mobile
- Full-width CTA buttons on mobile
- Side-by-side stats stack vertically

---

## 7. Accessibility (Email)

| Rule | Implementation |
|------|---------------|
| `lang` attribute | `<html lang="en">` on all templates |
| Alt text | All images have `alt` — empty `alt=""` for decorative images |
| Link text | Descriptive link text — no "click here" |
| Colour contrast | Body text `#334155` on white = 7.4:1 ✓ |
| Text size | Min 16 px body, 12 px footer |
| Plain text version | Every email has a plain-text alternative |

---

## 8. Cross-client Testing Matrix

| Client | Platform | Priority |
|--------|---------|----------|
| Gmail | Web (Chrome) | High |
| Gmail | iOS / Android | High |
| Apple Mail | macOS | High |
| Apple Mail | iOS | High |
| Outlook 2019/2021 | Windows | High |
| Outlook 365 | Web | High |
| Samsung Mail | Android | Medium |
| Thunderbird | Desktop | Low |

Use [Litmus](https://litmus.com) or [Email on Acid](https://www.emailonacid.com) for cross-client screenshots before each template ships.

---

## 9. Handoff Checklist

- [ ] All templates render in Gmail, Apple Mail, Outlook 2021
- [ ] Mobile layout verified at 375 px viewport
- [ ] All `{{variable}}` placeholders documented in code comments
- [ ] Plain-text versions created for all templates
- [ ] Unsubscribe link functional and present in all marketing emails
- [ ] Accessibility checks passed (alt text, contrast, lang)
- [ ] Legal reviewed CTA copy and footer disclaimers
