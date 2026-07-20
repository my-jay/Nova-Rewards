# Usability Testing Plan — Nova Rewards

> Issue: UX-08  
> Last updated: 2026-07-20

---

## 1. Objectives

1. Validate the onboarding flow — can new users sign up, verify email, and connect a wallet without help?
2. Validate the dashboard — can users find their balance, read their transaction history, and redeem a reward?
3. Identify friction points in the wallet connect flow (Freighter install, network mismatch).
4. Measure task success rate and time-on-task for primary flows.
5. Collect qualitative feedback on language, clarity, and trust.

---

## 2. Scope

| Flow | Priority |
|------|----------|
| Sign up + email verification | High |
| Wallet connect (Freighter) | High |
| View balance + recent transactions | High |
| Redeem a reward | High |
| Browse and join a campaign | Medium |
| Refer a friend | Medium |
| Stake tokens | Low |
| Merchant dashboard (campaign creation) | Low |

---

## 3. Recruitment

### Participant profile

| Attribute | Criteria |
|-----------|----------|
| Age | 18–55 |
| Crypto experience | Mix: 40% beginner, 40% intermediate, 20% experienced |
| Wallet experience | At least 3 participants have never used a crypto wallet |
| Device | Mix: desktop (Chrome/Safari) + mobile (iOS/Android) |
| Location | Remote (video call) |

### Sample size

- **Round 1 (formative):** 5 participants — identify major issues
- **Round 2 (after fixes):** 5 participants — verify fixes, find remaining issues
- **Round 3 (pre-launch validation):** 5 participants — final sign-off

### Screener survey

Screener at `docs/research/screener-survey.md`. Key questions:
- Have you used a rewards/loyalty app before?
- Have you used a crypto wallet (MetaMask, Freighter, etc.)?
- What device do you primarily use for financial apps?
- Are you comfortable participating in a 60-minute video session?

### Incentive

- £30 / $35 Amazon voucher per session
- Disclosed in recruitment email

---

## 4. Test Environment

| Item | Detail |
|------|--------|
| Prototype | Staging environment (`https://staging.nova-rewards.app`) OR Figma prototype |
| Screen sharing | Zoom / Google Meet with screen share enabled |
| Recording | Consent required — recording for internal analysis only |
| Think-aloud | Participants asked to narrate actions and thoughts |
| Moderator | 1 moderator (conducts session) + 1 note-taker |
| Test accounts | Pre-created staging accounts with test NOVA balance |
| Wallet setup | Freighter installed on test device; testnet funded |

---

## 5. Session Structure (60 minutes)

| Time | Activity |
|------|----------|
| 0–5 min | Welcome, consent, think-aloud warm-up |
| 5–10 min | Background questions (crypto experience, loyalty apps) |
| 10–35 min | Task scenarios (see Section 6) |
| 35–50 min | Post-task questions + SUS survey |
| 50–60 min | Open debrief and follow-up questions |

---

## 6. Task Scenarios

### Task 1 — Sign up (5 min)
> "You've heard about Nova Rewards and want to try it. Please create a new account."

- Success: Account created, email verified
- Failure indicators: Can't find sign-up, confused by verification step, gives up

### Task 2 — Connect wallet (5 min)
> "Nova Rewards uses a Stellar wallet. Please connect your Freighter wallet."

- Success: Wallet connected, public key shown in UI
- Failure indicators: Can't find wallet option, confused by Freighter prompt, network mismatch not understood

### Task 3 — Find balance and recent transactions (5 min)
> "How many NOVA tokens do you have, and what was your most recent transaction?"

- Success: Locates balance widget and reads transaction correctly
- Failure indicators: Looks in wrong place, can't parse transaction type

### Task 4 — Redeem a reward (10 min)
> "You'd like to use some of your NOVA tokens to redeem a reward. Please go ahead."

- Success: Reaches redemption screen, selects reward, confirms
- Failure indicators: Can't find redemption, confused by token amount, abandons

### Task 5 — Join a campaign (5 min)
> "Find a campaign you'd like to participate in and join it."

- Success: Finds campaign listing, clicks join / earn now
- Failure indicators: Can't find campaigns, unclear what joining means

### Task 6 — Refer a friend (5 min)
> "You want to invite a friend to Nova Rewards. How would you do that?"

- Success: Finds referral link, copies it
- Failure indicators: Can't find referral section, unsure what the link does

---

## 7. Metrics

| Metric | How measured | Target |
|--------|-------------|--------|
| Task completion rate | % of participants completing each task | ≥ 80% |
| Time on task | Stopwatch per task | ≤ 3 min for core tasks |
| Error rate | Count of wrong paths / errors per task | ≤ 2 per task |
| SUS score | System Usability Scale (10 questions, 0–100) | ≥ 70 |
| Satisfaction (per task) | 5-point rating after each task | ≥ 4.0 |

### System Usability Scale (SUS) questions
1. I think that I would like to use this system frequently.
2. I found the system unnecessarily complex.
3. I thought the system was easy to use.
4. I think that I would need the support of a technical person to be able to use this system.
5. I found the various functions in this system were well integrated.
6. I thought there was too much inconsistency in this system.
7. I would imagine that most people would learn to use this system very quickly.
8. I found the system very cumbersome to use.
9. I felt very confident using the system.
10. I needed to learn a lot of things before I could get going with this system.

---

## 8. Analysis

### Session analysis
After each session:
1. Note-taker compiles observations into the findings template
2. Moderator and note-taker debrief (15 min)
3. Issues logged with severity rating

### Issue severity

| Severity | Definition | Action |
|----------|-----------|--------|
| Critical | Prevents task completion | Fix before next round |
| High | Causes significant delay or error | Fix before launch |
| Medium | Causes frustration; task completed | Fix in next sprint |
| Low | Minor confusion; no impact | Backlog |

### Synthesis (after all 5 sessions)
- Affinity mapping: group observations into themes
- Rainbow spreadsheet: participant × issue matrix
- Prioritise top 5 issues per round
- Present findings to product + design in findings readout meeting

---

## 9. Reporting

**Deliverables after each round:**

| Deliverable | Audience | Format |
|------------|----------|--------|
| Session notes | Design, product | Markdown doc |
| Findings report | All stakeholders | Slides (5–10 slides) |
| Issue log | Engineering | GitHub Issues with `ui-ux` label |
| Updated SUS score | Leadership | Included in findings report |

**Findings report template** (`docs/research/research-report-template.md`):
- Executive summary (1 page)
- Methodology
- Key findings (top 5 issues with screenshots / quotes)
- Metrics summary (task completion, SUS, satisfaction)
- Recommendations
- Next steps

---

## 10. Schedule

| Round | When | Participants | Goal |
|-------|------|-------------|------|
| Round 1 | Before Beta | 5 | Identify major usability blockers |
| Round 2 | After Sprint fixes | 5 | Verify critical fixes |
| Round 3 | 2 weeks before launch | 5 | Final validation |

---

## 11. Session Log

| # | Date | Participant ID | Device | Completion Rate | SUS Score | Key Finding |
|---|------|---------------|--------|----------------|-----------|-------------|
| 1 | — | P01 | — | — | — | — |
| 2 | — | P02 | — | — | — | — |
| 3 | — | P03 | — | — | — | — |
| 4 | — | P04 | — | — | — | — |
| 5 | — | P05 | — | — | — | — |
