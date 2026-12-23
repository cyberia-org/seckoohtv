# COCOMO II.2000 & COCOMO 81 Engineering Report — `seckoohtv` (`@seckoohtv`)

- **Repository:** https://github.com/cyberia-org/seckoohtv
- **Web Report (GitHub Pages):** https://cyberia-org.github.io/seckoohtv/cocomo.html
- **Reference:** [YouTube `@seckoohtv`](https://youtube.com/@seckoohtv)
- **Model:** COCOMO II.2000 Post-Architecture (Nominal, Classical Calibrated, AI-Tools Calibrated) & Basic COCOMO 81
- **Exchange Rate:** `85 INR = 1 USD` (loaded annual rate `$11,257.20/PM`, `152 hrs/PM`)
- **Excluded From SLOC:** `.git/`, `target/`, `pkg/`, `Cargo.lock`, `docs/COCOMO-2000-REPORT.md`, `web/cocomo.html`, binary assets (`web/assets/avatar.jpg`)

---

## 1. Source Lines of Code (SLOC) Breakdown

| Component / Language | Files | Total Lines | Blank | Comments | SLOC |
| :--- | ---: | ---: | ---: | ---: | ---: |
| Web Frontend (`web/`) | 3 | 710 | 87 | 1 | **622** |
| Rust (`crates/*`) | 4 | 321 | 29 | 7 | **285** |
| Manifests, CI & Scripts | 3 | 66 | 6 | 0 | **60** |
| Markdown Docs (`README.md`) | 1 | 24 | 6 | 0 | **18** |
| Other Config (`.gitignore`, `LICENSE`) | 2 | 23 | 4 | 0 | **19** |
| **Code, Configs & Build Subtotal** | **10** | — | — | — | **967** |
| **All Tracked Text Total** | **13** | — | — | — | **1,004** |

---

## 2. COCOMO II.2000 & COCOMO 81 Estimates (USD & INR)

### A. Code, Configs & Build Only ($K = 0.967$)

| Model | $K$ | Effort $E$ (PM) | Hours (@152h) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) | Est. Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 0.967 | 2.32 | 352.2 | 3.44 | 0.67 | **$26,082** | **22,16,963** |
| Basic COCOMO 81 — Semi-Detached | 0.967 | 2.89 | 439.2 | 3.62 | 0.80 | **$32,526** | **27,64,701** |
| COCOMO II.2000 — Nominal | 0.967 | 2.83 | 430.7 | 5.11 | 0.55 | **$31,897** | **27,11,254** |
| COCOMO II.2000 — Classical Calibrated | 0.967 | 1.32 | 200.4 | 3.99 | 0.33 | **$14,840** | **12,61,412** |
| COCOMO II.2000 — AI-Tools Calibrated | 0.967 | 0.59 | 88.9 | 3.14 | 0.19 | **$6,587** | **5,59,856** |

### B. All Tracked Text ($K = 1.004$)

| Model | $K$ | Effort $E$ (PM) | Hours (@152h) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) | Est. Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 1.004 | 2.41 | 366.3 | 3.49 | 0.69 | **$27,131** | **23,06,115** |
| Basic COCOMO 81 — Semi-Detached | 1.004 | 3.01 | 458.0 | 3.68 | 0.82 | **$33,923** | **28,83,449** |
| COCOMO II.2000 — Nominal | 1.004 | 2.95 | 448.8 | 5.18 | 0.57 | **$33,242** | **28,25,551** |
| COCOMO II.2000 — Classical Calibrated | 1.004 | 1.37 | 208.2 | 4.04 | 0.34 | **$15,423** | **13,10,936** |
| COCOMO II.2000 — AI-Tools Calibrated | 1.004 | 0.61 | 92.2 | 3.17 | 0.19 | **$6,829** | **5,80,454** |

---

## 3. Executive Summary

| Key Metric | Code & Configs Only | All Tracked Text |
| :--- | ---: | ---: |
| **Codebase Size** | **967 SLOC** (`10` files) | **1,004 SLOC** (`13` files) |
| **COCOMO II.2000 — Nominal** | **2.83 PM** · 5.11 mo · **$31,897** (`27,11,254 INR`) | 2.95 PM · 5.18 mo · **$33,242** (`28,25,551 INR`) |
| **COCOMO II.2000 — Classical Calibrated** | **1.32 PM** · 3.99 mo · **$14,840** (`12,61,412 INR`) | 1.37 PM · 4.04 mo · **$15,423** (`13,10,936 INR`) |
| **COCOMO II.2000 — AI-Tools Calibrated** | **0.59 PM** · 3.14 mo · **$6,587** (`5,59,856 INR`) | 0.61 PM · 3.17 mo · **$6,829** (`5,80,454 INR`) |

---

## 4. Methodology & Calibration Equations

Post-Architecture equations (Boehm et al., 2000): `E = 2.94 · K^E_exp · EAF`, `T = 3.67 · E^F`, `P = E / T`, `Cost_USD = E · $11,257.20`, `Cost_INR = Cost_USD × 85`.

- **Nominal:** `ΣSF = 18.97`, `E_exp = 1.0997`, `F = 0.31794`, `EAF = 1.000000`
- **Classical Calibrated:** `ΣSF = 11.56`, `E_exp = 1.0256`, `F = 0.30312`, `EAF = 0.464095`
- **AI-Tools Calibrated:** `ΣSF = 5.22`, `E_exp = 0.9622`, `F = 0.29044`, `EAF = 0.205543` (`TOOL = Very High`)

---

## 5. AI Tools (Pro LLM) & 2-Laptop Depreciation Cost Analysis (USD & INR)

| Cost Scenario | LLM Share (USD / INR) | HW Depr. (USD / INR) | Total Direct (USD) | Total Direct (INR) | vs. Classical | vs. AI-Tools | Direct Savings |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-Month Actual Sprint (7.4% pro-rata HW) | $26 / 2,216 | $2 / 164 | **$28** | **2,380** | **530x** | **235x** | 99.57% |
| COCOMO II.2000 AI-Tools (3.14 mo, full 2 laptops) | $26 / 2,216 | $82 / 6,980 | **$108** | **9,196** | **137x** | **61x** | 98.36% |
| COCOMO II.2000 Classical (3.99 mo, full 2 laptops) | $26 / 2,216 | $104 / 8,868 | **$130** | **11,084** | **114x** | **51x** | 98.02% |
| Full 100% CapEx Upper Bound (7.4% of $941 / 80,000 INR) | $26 / 2,216 | $70 / 5,909 | **$96** | **8,124** | **155x** | **69x** | 98.55% |

<!-- BEGIN_BRAIN_DATA_ADDENDUM -->

---

## Antigravity Brain Data & AI Session Telemetry (`COCOMO II.2000 AI-Tools Calibrated Addendum`)

> Measured from `/home/userland/.gemini/antigravity-cli/brain` across **2** attributed AI session(s) and enriched via `gh` for `cyberia-org/seckoohtv`.

| Metric | Value |
| :--- | ---: |
| **GitHub Repository (`gh`)** | [`cyberia-org/seckoohtv`](https://github.com/cyberia-org/seckoohtv) (Public, `194 KB` on GitHub) |
| **Primary Language (`gh`)** | `HTML` |
| **Attributed AI Sessions** | **2** |
| **Deduplicated Brain Data** | **1.08 MB** (`1,101.6 KB`) |
| **Raw Brain On-Disk Footprint** | 1.39 MB (`1,420.2 KB`) |
| **Estimated AI Tokens (`chars / 4`)** | **18,218** tokens |
| **Recorded Tool Calls** | 0 |
| **Brain Density (`KB / Code SLOC`)** | `1.12 KB/SLOC` (`18.5 tokens/SLOC`) |
| **Brain-to-GitHub Repo Size Ratio** | `5.68x` |
| **COCOMO II.2000 AI-Tools Calibrated Cost** | **$6,711** (`5,70,437 INR`, `0.60 PM`) |
| **Brain-Weighted Pro LLM Allocation (1.26% share)** | **$4** (`379 INR`) |

### Brain Data Category Breakdown (Deduplicated)

| Brain Category | Size (KB) | Size (MB) | Share |
| :--- | ---: | ---: | ---: |
| Transcripts (`transcript_full.jsonl`) | 160.0 KB | 0.16 MB | 14.5% |
| Steps, Tasks & Messages | 86.1 KB | 0.08 MB | 7.8% |
| Scratch Scripts (`scratch/`) | 126.6 KB | 0.12 MB | 11.5% |
| Artifacts & Media (`.md`, `.png`, `.jpg`) | 728.9 KB | 0.71 MB | 66.2% |

<!-- END_BRAIN_DATA_ADDENDUM -->
