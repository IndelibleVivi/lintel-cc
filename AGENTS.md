# Lintel (`lintel-cc`) — Repo Contract

## Authority & Scope

- **Product & target:** Lintel (`lintel-cc`) targets macOS GUI and headless Linux runner. `docs/SPEC.md` holds the complete product target (never silently narrow it); `docs/current-state.md` holds current candidate/resource/evidence status (`docs/candidate-history.md` is historical).
- **Subsystem docs:** Keep detailed operational/module contracts in `docs/` (`architecture.md`, `operator-guide.md`, `visual-language.md`, `site-hosting.md`, `network.md`, `telemetry.md`, `app-updates.md`, `cleanup.md`, `browser.md`, `specs/product-baseline.md`).
- **Role of `docs/agents.md`:** `docs/agents.md` / `docs/agents.en.md` are **user-facing CLI interface guides** for callers invoking the `lintel` binary, not repo-development instructions.

## Canonical Ownership & Generated Surfaces

| Surface | Owns |
| --- | --- |
| `crates/core`, `crates/operations` | Core plans, filesystem/work/auth/service/network mutations, receipts, durable journals, static schemas (GUI & CLI share this core) |
| `crates/remote`, `crates/egress` | Finite SSH controller (`submit` / `request.job` / Terminal launch), static remote runner upload, bounded HTTPS echo & egress probe |
| `apps/desktop`, `apps/runner`, `extensions/` | Tauri/React desktop shell, Linux systemd/setsid runner, native browser host & WebExtension source |
| `apps/site` | Illustrative static website (`index.html` Chinese canonical; `scripts/prepare-site-languages.mjs` generates secondary pages, English mirrors, 42-URL sitemap, home JSON-LD, and favicon). Never hand-edit generated routes; bump CSS entry query on stylesheet edits before regenerating; preserve `email_off` markers. |
| `assets/preview`, `contracts/` | Presentation SVG/card/film sources (`prepare-preview-*.mjs`), `task-catalog.json`, `documentation-resources.json`, `telemetry-destinations.json`, `third-party-notices` |
| Ignored generated build artifacts | `runner-bundles`, browser host/extension packages, `src-tauri/third-party-notices` (track README only), `candidate-packages/`, `qa/`, rendered film WAV/MP4 — never stage binaries or generated payloads |

## Hard Safety, Privacy & Release Boundaries

- **Synthetic test roots only:** Never modify real Claude credentials, settings, Keychain items, browser profiles, system services, or host network policy during development. Keep private notes outside Git; public docs use repo-relative paths and synthetic examples only.
- **Static discovery only:** `crates/core/src/policy.rs` identifies Claude versions via static installed metadata — **never execute Claude** to probe its version.
- **No disallowed claims or bypassing:** No generic cleaner, fingerprint spoofing, account-unban claims, default analytics, license server, TLS interception, or full-environment export. Configured, effective, observed, and enforced are distinct facts.
- **macOS packaging integrity:** `apps/desktop/scripts/build-macos-app.mjs` is the canonical `desktop:build` path and `verify-macos-bundle.mjs` gates the built bundle. Never use `--no-sign` or `--no-bundle` to bypass checks, and never strip quarantine or disable Gatekeeper.
- **Licensing (`LICENSING.md`):** Functional software uses SUL-1.0; original docs and independent technical diagrams use CC BY-NC-SA 4.0; preserve `third-party-notices` and Clawd/brand rights.
- **Git & publication boundary (`IndelibleVivi/lintel-cc`):** Task-scoped commits, pushes, PR creation, and merges to this existing public remote have standing user authorization after verification (preserving unrelated work). GitHub Releases, updater feeds, website hosting/DNS, paid services, and production/VPS actions still require explicit current authorization.

## Verification & CI

- **Canonical synthetic entrypoint & CI:** `python3 tests/verify.py` (GitHub Actions is the primary CI owner via `tests/ci_plan.py` -> `verify.py --checks --require-passed` and `aggregate`; a selected skip is not a pass).
- **Explicit-only isolated suites** (kept separate from default synthetic checks): `browser-smoke`, `browser-pairing-ui`, `keychain-native-test` (hosted disposable macOS CI only), `candidate-gate-test`, `tests/remote_linux_ssh_journey.py`, `tests/linux_vm_journey.py`, and `scripts/accept-{cli,macos}-candidate.py`.

## Documentation Triggers

- Keep `README.md` (Chinese canonical) and `README.en.md` aligned, along with `docs/index.md` / `docs/index.en.md` and the paired user/operator guides. Update `docs/current-state.md` for candidate/resource/evidence changes.
