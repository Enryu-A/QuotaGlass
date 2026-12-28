<h1 align="center">QuotaGlass</h1>

<p align="center"><strong>AI coding quota monitor · Plan your usage, keep your flow.</strong></p>

<p align="center">Codex · Claude Code · Antigravity · Gemini (Windows)</p>

<p align="center">
  <a href="https://github.com/Jay1023CN/QuotaGlass/releases/download/v0.6.17/QuotaGlass-Windows-x64.exe"><img src="docs/readme/download-windows.png" width="160" alt="Download Windows x64"></a>
  &nbsp;
  <a href="https://github.com/Jay1023CN/QuotaGlass/releases/download/v0.6.16/QuotaGlass-macOS-arm64.zip"><img src="docs/readme/download-macos.png" width="160" alt="Download macOS arm64"></a>
</p>

<p align="center"><a href="README.md">简体中文</a> · English · <a href="https://github.com/Jay1023CN/QuotaGlass/releases">All releases</a> · <a href="LICENSE">MIT</a></p>

![Real QuotaGlass dark-blue desktop card on macOS, with illustrative quota readings and expanded details](docs/readme/cover.png)

<p align="center"><sub>Actual macOS interface · Sample quotas</sub></p>

**Stop switching between apps to check your limits.** QuotaGlass is a quiet desktop widget for remaining allowance, reset countdowns and estimated daily usage planning, rather than a token or cost dashboard. The in-app interface is Chinese.

- **At a glance:** one ring for a weekly-only plan, two for independent weekly and five-hour windows.
- **Plan ahead:** estimate weekly balance at reset from actual cycle-average daily consumption; open a dial for the daily rate, allowance, and short-window forecast. An estimate is not a provider guarantee.
- **At home on your desktop:** move, resize, customize and auto-update on macOS and Windows. Windows is a standalone EXE, with no Node.js or .NET runtime needed.

[Download & install](#download--install) · [In action](#in-action) · [Sources](#where-the-numbers-come-from) · [Privacy](#privacy) · [Development](#development)

## Download & install

Choose your platform. Windows is at v0.6.17 and macOS is at v0.6.16; the platforms update independently; the separate Gemini dial and personal themes are Windows-only.

- **macOS 14+ (Apple silicon)** · [v0.6.16 ZIP](https://github.com/Jay1023CN/QuotaGlass/releases/download/v0.6.16/QuotaGlass-macOS-arm64.zip): move `QuotaGlass.app` to Applications and open it. It is not notarized, so the first time allow it under System Settings → Privacy & Security. It needs Node.js 20 or later. To build it yourself, run `./macos/build.sh`.
- **Windows 10/11 (x64)** · [v0.6.17 EXE](https://github.com/Jay1023CN/QuotaGlass/releases/download/v0.6.17/QuotaGlass-Windows-x64.exe): run `QuotaGlass-Windows-x64.exe`. It needs neither Node.js nor .NET. To build it, run `cargo build --locked --release --bin QuotaGlass` in `windows/`.

Both look for a new release every 12 hours, download and check it in the background, and install it once the card has been idle for a minute. If the new version does not start, the old one comes back. The right-click menu switches this off or offers an immediate update. Keep the Windows executable in a writable folder so it can update itself. It is unsigned: if Windows SmartScreen appears, choose More info → Run anyway only after verifying the file came from this repository.

To uninstall on Windows, disable startup under Preferences (偏好设置) in the right-click menu, exit QuotaGlass, and remove its EXE and `%LOCALAPPDATA%\QuotaGlass` folder. If you connected the Claude Code status line, remove that QuotaGlass statusLine entry from the Claude settings (do not remove an unrelated custom configuration).

## In action

![Actual macOS recording: opening details, changing layout and shaking the card](docs/card.webp)

Recorded with sample quotas.

### Use

Each provider has one dial. The outer ring is the seven-day window, the inner one the five-hour window. The weekly dial has a fixed daily reserve needle; going below it makes the needle red and displays an over-plan warning. The first genuine weekly balance of the day is split into the remaining 24-hour shares until the effective reset, keeping the day’s reserve fixed rather than reducing the allowance as the evening approaches.

- **Click a dial** to unfold its detail below. Click again to close it. When the current provider is genuinely constrained, details may suggest another provider with sufficient fresh readings; nothing is switched automatically.
- **Drag a dial** to reorder. Drag it to the far left to make it the large one.
- **Pull the lower edge** to turn rings into gauges and back. The dots and the right-click menu do the same.
- **Drag the lower right corner** (on Windows the lower left one while the card is at the right of the screen) to resize the card, and any empty spot to move it. On Mac it aligns with system widgets and screen edges. On Windows only nearby work-area edges show alignment guides; hold Ctrl to bypass them.
- **Escape** undoes whatever you are dragging.
- **Right-click** to refresh or update. Windows groups all three arrangements under Layout (布局), color, glass, typography and widget size under Appearance (外观), plus Display and Preferences.

![Half-circle and large/small layouts](docs/layouts.webp)

![Purple and deep-blue themes](docs/backgrounds.webp)

**Personal themes (Windows)** — Right-click → 外观 → 配色方案 for seven presets. Customize each dial’s color, change the size and color of the numbers, or select 显示 → 桌面只显示圆环和数字 for a transparent background. Use 外观 → 配色方案 → 保存当前外观到 to save up to three themes. Select a saved theme to restore it without moving, resizing or rearranging the card.

![Windows card with expanded details](docs/windows.webp)

When something changes, the menu bar or tray icon says what happened and why. A weekly reset gets confetti. On some days the rings dress up, and on any day you can shake the card.

![Christmas, Spring Festival, Halloween and Valentine's Day](docs/festivals.webp)

## Where the numbers come from

- **Codex** reads up to 12 session logs from the last six hours, up to 512 KiB per file. On Mac and Windows, when a current local reading is missing, the running official ChatGPT/Codex desktop app (Microsoft Store Codex on Windows) can supply the account’s existing quota via its read-only interface, at most once per minute, without making a model request. Failures keep the original reading and age. A local `codex-status.json` can supply `observedAt`, `rateLimits` and optional `rateLimitResetCredits`. Credits are never redeemed.
- **Claude Code** uses its desktop cache and status line. Run `node src/connect-claude.mjs` on Mac or use the Windows tray menu’s Preferences (偏好设置) to connect an unused status line.
- **Antigravity** shows the newest valid desktop, CLI or cached reading for the **Gemini Models** pool on one dial. A missing or ambiguous pool is not replaced with Claude/GPT quota. The desktop app alone is enough. To connect the CLI status line, run `node src/connect-claude.mjs --antigravity` on Mac or `QuotaGlass-Windows-x64.exe --connect-antigravity` on Windows.

Codex, Claude Code and Antigravity can read an existing `~/.usage/quota_snapshot.json`. Old readings dim and expired windows disappear. The read-only Codex fallback briefly starts the app-server bundled with the official running desktop app, communicating over standard input/output; `QUOTAGLASS_DISABLE_CODEX_RPC=1` disables it. The Antigravity quota request still goes to its running desktop app on `127.0.0.1` on every refresh, including one you ask for. These programs may contact their providers for account data. About every five minutes QuotaGlass also reads three third-party reset announcement pages, [codex-resets.com](https://codex-resets.com/), [claude-reset.com](https://claude-reset.com/) and [antigravity-resets.com](https://antigravity-resets.com/), only to remind you; `QUOTAGLASS_DISABLE_RESET_FEED=1` turns that off. GitHub software updates run separately. QuotaGlass collects no telemetry.

### Gemini (Windows only)

Gemini has its own 5-hour and 7-day dial, separate from Antigravity’s Gemini models. Keep the Chinese-language Gemini desktop app running from `%LOCALAPPDATA%\Google\Gemini\`. QuotaGlass uses PowerShell and Windows UI Automation to read both cycles from 用量周期. A browser tab or CLI won’t work.

For the most reliable reading, open 设置 → 用量限额 in Gemini, then choose 刷新额度 (F5) in QuotaGlass. At startup or on manual refresh, QuotaGlass may open that page from an idle chat and try to return. It skips navigation if it detects a draft, attachment or reply in progress, or can’t find a link back. Timer and wake-up refreshes reuse unexpired readings with their original timestamps.

## Privacy

- No prompts are sent, and no telemetry is collected. Quota records remain on the device: macOS at `~/Library/Application Support/QuotaGlass`, Windows at `%LOCALAPPDATA%\QuotaGlass`. History is retained for approximately half a day.
- Third-party reset announcements are reminders, not confirmed individual account refreshes. No credit is redeemed or counted in advance.

## Resource use and known limitations

| Platform | Package | Memory | Idle CPU |
| --- | --- | --- | --- |
| macOS | Around 0.2 MB | Around 19 MB | Near 0% |
| Windows | Around 1.5 MB | 3–6 MB | 0% |

These are historical measurements: Mac mini and an older build on GitHub Windows Server 2025. Animation may use more resources. Intel Mac has no package. Pre-macOS 26 falls back to ordinary blur; its appearance on real hardware has not been verified. Windows Server 2025 was tested with sample quotas, and the signed-in Codex account read has been verified on real Windows and Mac desktops. More Windows 10/11 configurations, multi-monitor setups and signed-in Antigravity still need broader validation.

[Report a problem](https://github.com/Jay1023CN/QuotaGlass/issues). If it helps, consider starring the repository so you can find it again.

## Development

`npm test` needs Node 20+ and no dependencies. `node tests/scenarios.mjs <folder>` writes every situation as a state file, and `QuotaGlass --state <file>` shows it without touching real data. `QUOTAGLASS_DATA_DIR` keeps test data apart. The workflows build both apps and photograph them on real desktops.

[DESIGN.md](DESIGN.md) explains how it should look and move.

### References

- [Codex app-server](https://github.com/openai/codex/blob/main/codex-rs/app-server/README.md)
- [Claude Code status line](https://code.claude.com/docs/en/statusline)
- [Antigravity quota command](https://antigravity.google/docs/cli/commands/usage/)
- [usage CLI JSON contract](https://github.com/aqua5230/usage/blob/main/docs/DEVELOPMENT.md#quota-status-for-other-tools-usage-status) (separate AGPL tool)
- [usage-planner](https://github.com/ItsOdeLeo/usage-planner), [RunoutBar](https://github.com/RobinVivant/RunoutBar), [Claude Code Usage Monitor](https://github.com/Maciek-roboblog/Claude-Code-Usage-Monitor) (prior art; no source transplanted)

MIT for the original QuotaGlass code. Provider logos belong to their owners. The SVG files come from [Lobe Icons](https://github.com/lobehub/lobe-icons) (MIT). Third-party tools retain their separate licenses.
---

<p align="center"><a href="README.md">简体中文</a> · English · <a href="https://github.com/Jay1023CN/QuotaGlass/releases">All releases</a></p>
