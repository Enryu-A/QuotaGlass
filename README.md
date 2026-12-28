<h1 align="center">QuotaGlass</h1>

<p align="center"><strong>AI 编程额度监控与每日用量规划</strong></p>

<p align="center">Codex · Claude Code · Antigravity · Gemini（Windows）</p>

<p align="center">
  <a href="https://github.com/Jay1023CN/QuotaGlass/releases/download/v0.6.18/QuotaGlass-Windows-x64.exe"><img src="docs/readme/download-windows.png" width="160" alt="下载 Windows x64"></a>
  &nbsp;
  <a href="https://github.com/Jay1023CN/QuotaGlass/releases/download/v0.6.16/QuotaGlass-macOS-arm64.zip"><img src="docs/readme/download-macos.png" width="160" alt="下载 macOS arm64"></a>
</p>

<p align="center">简体中文 · <a href="README.en.md">English</a> · <a href="https://github.com/Jay1023CN/QuotaGlass/releases">所有版本</a> · <a href="LICENSE">MIT</a></p>

![QuotaGlass 的真实 macOS 深蓝玻璃卡片，展示 Codex、Claude Code、Antigravity 的圆环和已展开的额度明细](docs/readme/cover.png)

<p align="center"><sub>真实 macOS 界面 · 示例额度</sub></p>

**不用来回打开各家客户端查看额度。** 留在桌面上，一眼看到剩余比例、下一次重置和今日建议用量。把注意力还给正在做的事。

- **一眼读懂：** 5 小时和 7 天额度各有刻度，只有单个周期就只显示一圈。
- **提前规划：** 周额度显示按实际周期日均消耗估计的重置前余量，展开查看日均消耗和今日计划；5 小时额度保留短期预测。预测是估算，不是供应商承诺。
- **桌面原生：** macOS 和 Windows 支持移动、缩放、换主题与自动更新；Windows 是单个 exe，不需要 Node.js 或 .NET。

[下载安装](#下载安装) · [实际效果](#实际效果) · [额度来源](#额度从哪里来) · [隐私](#隐私) · [开发和测试](#自己编译)

## 下载安装

选择对应平台的安装包。当前 Windows 版本为 v0.6.18，macOS 版本为 v0.6.16，各平台独立更新，Gemini 独立表盘和个人主题仅限 Windows。

| | 文件 | 需要 |
|---|---|---|
| **Mac** | [v0.6.16 · ZIP](https://github.com/Jay1023CN/QuotaGlass/releases/download/v0.6.16/QuotaGlass-macOS-arm64.zip) | Apple 芯片，macOS 14 以上，[Node.js](https://nodejs.org/) 20 以上 |
| **Windows** | [v0.6.18 · EXE](https://github.com/Jay1023CN/QuotaGlass/releases/download/v0.6.18/QuotaGlass-Windows-x64.exe) | Windows 10 或 11，64 位 |

**Mac 第一次打开：** 解压后把 QuotaGlass 拖进“应用程序”，双击打开。应用没有经过苹果公证，系统会拦一次：到“系统设置 → 隐私与安全性”，点“仍要打开”。

**Windows 第一次打开：** 双击就能运行，不用安装。不需要 Node.js 或 .NET。应用没有签名，如果出现蓝色的 SmartScreen 提示，请先确认文件来自这个仓库，再点“更多信息 → 仍要运行”。放在一个你能写入的文件夹里，它才能自己更新。

之后不用管更新：每 12 小时看一次有没有新版，在后台下载并校验，等卡片空闲一分钟才换上。新版打不开会自动退回旧版。想马上更新，右键点“立即更新”。右键菜单也可以关掉自动更新。

**Windows 上卸载：** 右键菜单“偏好设置”里关掉“开机自动启动”，再点“退出 QuotaGlass”，然后删掉这个 exe 和 `%LOCALAPPDATA%\QuotaGlass` 文件夹。接上过 Claude Code 的话，再从 `%USERPROFILE%\.claude\settings.json` 里移除 QuotaGlass 的 `statusLine` 接入设置，不要删除其他自定义配置。

## 实际效果

![真实 macOS 录制：点开明细、切换三种排版、摇一摇卡片](docs/card.webp)

（示例额度，真实界面录制。）

### 怎么看

每家一个表盘。外圈是 7 天额度，内圈是 5 小时额度，亮着的刻度就是还剩的部分。中间的大数字是最紧的那一个，下面写着多久后重置。周额度表盘的今日计划细针表示今天应保留的额度；低于计划线会变红并提示“超计划”。 当天首个真实周额度按到有效重置剩余的 24 小时份数均分，并固定当日计划；当晚不会因剩余小时变少而凭空扣减预算。剩 10% 以下会变红。

Windows 卡片最多显示三家。四家都有有效读数时，右键选择“显示 → 四家同时连接时隐藏”可以选隐藏哪一家，默认隐藏 Claude。只剩三家或更少时，有读数的都会显示。

### 怎么用

所有操作都在卡片上：

- **点表盘**，明细在原地展开：每个额度的倒计时、按现在的速度能用多久、够不够用到重置、今天建议最多再用多少、手里的重置券。额度确实紧张时，明细可能提示另一家有新鲜且充足读数的提供者；不会自动切换。
- **左右拖表盘**换顺序，拖到最左边让它变成最大的一个。
- **拖下边缘**在整圆和半圆之间切换，也可以点底部的三个小圆点。
- **拖右下角**改大小（Windows 上卡片靠屏幕右边时，拖左下角），**拖空白处**移动卡片。Mac 上靠近日历、天气这些系统小组件，会出现落点的轮廓，松手就滑进去，间距和系统的一样；Windows 上仅在接近工作区边缘时显示对齐引导线，松手吸附；中间自由摆放。按住 Command（Windows 是 Ctrl）就不对齐。
- **按 Esc**，拖到一半的操作会退回去。
- **右键**打开菜单：刷新和更新；Windows 将三种排版收进“布局”，背景、配色、字体和尺寸收进“外观”，桌面显示和偏好各自分组。

![半圆排版和一大两小排版](docs/layouts.webp)

整张卡片的颜色在右键菜单的“背景”里选（Windows：外观 → 背景）：紫色（Mac 默认）、蓝色（Windows 默认）、橙色、深蓝。Windows 另有樱雾主题。打开“点开时换颜色”，点开哪一家就换成哪一家的颜色，收起也留着。

![紫色背景和深蓝背景](docs/backgrounds.webp)

**个人主题（仅 Windows）**：右键打开“外观 → 配色方案”，可选 7 套预设。也可以单独调整各家表盘的颜色、更改数字字号和颜色，或在“显示”中勾选“桌面只显示圆环和数字”让背景透明。在“外观 → 配色方案 → 保存当前外观到”里最多保存 3 套个人主题。点选已保存的主题即可恢复，卡片位置、大小和排列不变。

![Windows 上展开明细的卡片](docs/windows.webp)

额度突然变多时，菜单栏图标（Windows 是任务栏旁的小胶囊）会展开一句话告诉你原因。7 天额度重置，刻度会飞出来撒花。

### 彩蛋

有些日子，圆环会自己打扮一下。还有一个每天都能玩：拿住卡片，左右快速晃几下。

![圣诞、春节、万圣节和情人节的圆环](docs/festivals.webp)

## 额度从哪里来

| | 来源 |
|---|---|
| **Codex** | 最近 6 小时的本机会话日志。Mac 和 Windows 上若没有刚读取的本地额度，会通过正在运行的官方 ChatGPT/Codex 桌面版读取账户现有额度（Windows 需 Microsoft Store 版），每分钟最多查询一次，不发起模型任务；读取失败保留旧读数及时间。也可在数据目录提供含 `observedAt` 和 `rateLimits` 的 `codex-status.json`，其中的 `rateLimitResetCredits` 只用于提醒 |
| **Claude Code** | 本机桌面缓存和状态栏。Mac 上运行 `node src/connect-claude.mjs`，Windows 上在右键菜单“偏好设置”点“接上 Claude Code 状态栏”。先备份设置，保留已有的自定义状态栏 |
| **Antigravity** | 正在运行的桌面版、本机 CLI 状态栏和 `~/.usage/agy_quota_cache.json` 共用一个表盘。只显示 **Gemini Models** 额度池的最新有效读数，缺组时不使用 Claude/GPT 池替代 |
| **重置公告** | [codex-resets.com](https://codex-resets.com/)、[claude-reset.com](https://claude-reset.com/)、[antigravity-resets.com](https://antigravity-resets.com/)，都是第三方网站，只用来提醒 |

Antigravity 只用桌面版就够了。想接入 CLI 状态栏，Mac 上运行 `node src/connect-claude.mjs --antigravity`，Windows 上运行 `QuotaGlass-Windows-x64.exe --connect-antigravity`。桌面版开着时，每次刷新都会问它，包括右键“刷新额度”。

Codex、Claude Code 和 Antigravity 都能读取已有的 `~/.usage/quota_snapshot.json`。旧读数变暗，到期后隐藏。Codex 最多读取 12 个近期日志，每个最多读取末尾 512 KiB。

### Gemini（仅 Windows）

Gemini 的 5 小时和 7 天额度共用一个独立表盘，与 Antigravity 里的 Gemini 模型分开。请保持安装在 `%LOCALAPPDATA%\Google\Gemini\` 下的中文版 Gemini 桌面客户端运行。QuotaGlass 通过 PowerShell 和 Windows UI 自动化读取“用量周期”中的两项数据，浏览器和 CLI 不适用。

最稳妥的做法是先在 Gemini 打开“设置 → 用量限额”，再在 QuotaGlass 点“刷新额度”（F5）。启动或手动刷新时，QuotaGlass 也可能从空闲的聊天页打开用量页，再尝试返回。检测到草稿、附件、正在生成回复或找不到返回链接时，会跳过自动跳转。定时刷新和唤醒只沿用未过期的读数，保留原读取时间。

## 隐私

- 不发送提示词，不收集使用数据。Codex 账户额度查询只临时启动已运行的官方桌面版所带的 app-server，不发起聊天或模型任务；如不希望使用，可设置 `QUOTAGLASS_DISABLE_CODEX_RPC=1`。
- Antigravity 额度查询发送到正在运行的桌面版（`127.0.0.1`）；Codex 额度查询通过官方 app-server 的本地标准输入/输出接口。两者本身可能向供应商更新账户数据。
- 自己联网只做两件事：每 5 分钟左右看一次三个重置公告网站，和到 GitHub 看新版。设置环境变量 `QUOTAGLASS_DISABLE_RESET_FEED=1` 可以关掉公告。
- 额度记录留在本机：Mac 在 `~/Library/Application Support/QuotaGlass`，Windows 在 `%LOCALAPPDATA%\QuotaGlass`，历史只留半天。

## 资源占用

| | 安装包 | 内存 | 静止时的 CPU |
|---|---|---|---|
| **Mac** | 约 0.2 MB | 约 19 MB | 接近 0% |
| **Windows** | 约 1.5 MB | 3 到 6 MB | 0% |

Mac 的数字来自一台 Mac mini，Windows 内存和 CPU 为旧版在 GitHub 的 Windows Server 2025 上的测量值。动画播放时会高一些。

## 还没测过

- Intel 芯片的 Mac 没有安装包。
- macOS 26 以前的系统没有新的玻璃材质，会用普通毛玻璃，这个样子还没有在真机上看过。
- Windows 版在 GitHub 的 Windows Server 2025 上用示例额度测试过，并已在真实 Windows 和 Mac 桌面验证登录后的 Codex 账户额度读取。更多 Windows 10、11 配置、多块显示器及真实登录的 Antigravity 尚未完整验证。

遇到问题欢迎[提交 Issue](https://github.com/Jay1023CN/QuotaGlass/issues)。如果 QuotaGlass 对你有帮助，欢迎 Star 仓库，方便日后找到它。

## 自己编译

```bash
./macos/build.sh                                         # Mac，需要 macOS 26 SDK
cd windows && cargo build --locked --release --bin QuotaGlass   # Windows
npm test                                                 # 额度规则的测试，没有依赖
```

`node tests/scenarios.mjs <文件夹>` 会写出每一种额度情况，用 `QuotaGlass --state <文件>` 打开，不碰真实数据。外观和动效的规则在 [DESIGN.md](DESIGN.md)，每一版改了什么在 [CHANGELOG.md](CHANGELOG.md)。

## 参考与许可

- [Codex app-server](https://github.com/openai/codex/blob/main/codex-rs/app-server/README.md)、[Claude Code 状态栏](https://code.claude.com/docs/en/statusline)、[Antigravity 用量命令](https://antigravity.google/docs/cli/commands/usage/)、[usage 的 JSON 格式](https://github.com/aqua5230/usage/blob/main/docs/DEVELOPMENT.md#quota-status-for-other-tools-usage-status)（独立的 AGPL 工具）
- 参考过思路、没有使用代码：[usage-planner](https://github.com/ItsOdeLeo/usage-planner)、[RunoutBar](https://github.com/RobinVivant/RunoutBar)、[Claude Code Usage Monitor](https://github.com/Maciek-roboblog/Claude-Code-Usage-Monitor)

QuotaGlass 的代码用 MIT 许可。这是个人项目，和 OpenAI、Anthropic、Google 没有关系，各家标志归各自所有。标志的 SVG 来自 [Lobe Icons](https://github.com/lobehub/lobe-icons)（MIT）。
---

<p align="center">简体中文 · <a href="README.en.md">English</a> · <a href="https://github.com/Jay1023CN/QuotaGlass/releases">所有版本</a></p>
