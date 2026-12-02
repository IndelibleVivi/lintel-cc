# 当前状态

## 2026-12-03 保守修复分支

`cove/safe-fixes-20261202` 的开发源码恢复合成预览中的记录分页、启动记录和静态认证检查。原任务分页和执行上下文可以在本地读取工作包时独立返回。Agent 交接按所选 CLI 的接口证据显示后续检查范围，保留仍受支持的原任务查询。

远程全量回执超出 2 MiB 时，App 转入原 runner 的只读分段详情。一次性 Alpine arm64 guest 的真实 OpenSSH 分别核对短任务、旧 runner、超限预览与大回执。大回执约 4.03 MB，原 ID 的 header 和 20 步分别为 605 和 29,152 bytes，控制端记录字节一致。站点打包用同一发布记录投影中英首页、下载和发行页，手动与签名两种合成 0.2.1 投影均已读回。发布状态以以下 0.2.0 记录为准。

## 2026-11-15：0.2.0 Preview 已公开

[App／三平台 CLI v0.2.0 Preview](https://github.com/IndelibleVivi/lintel-cc/releases/tag/v0.2.0) 于 2026-11-15 13:01 UTC 公开，保持 prerelease，未设为 stable／Latest。tag 与冻结 source 为 `85e2f435fe815806071fe848f39e2cc6d08d3ef9`；[PR #11](https://github.com/IndelibleVivi/lintel-cc/pull/11) 已合并为 `a9d481574763163d2db002e0f68fcbc7033d6f76`。后续发布状态／指南维护不重建或改写该包。

| 层级 | 本次实际结果与边界 |
| --- | --- |
| 完整 source CI | [43714286004](https://github.com/IndelibleVivi/lintel-cc/actions/runs/43714286004)：exact-source `full`，14/14 jobs success，production aggregate 通过 |
| 新包与 native | [43714289626](https://github.com/IndelibleVivi/lintel-cc/actions/runs/43714289626)：fresh App／DMG、三平台 CLI 实际旧公开 0.1.0 升级、最终 full-CI／DMG gate 均通过；本机下载全部证据并独立重跑 canonical 成品 gate 通过 |
| App 与资源 | 实际最终 DMG／复制 App strict ad-hoc 通过，64 path entries、50 文件、39,950,700 bytes；本机实际 browser host／扩展资源消费者各 1 passed、0 ignored。hosted 原生中英／主题／导航状态及有限截图已观察 |
| 公开资产 | 八个附件的 API upload digest 与本地一致；DMG 用 canonical `verify-public`、其余七件从无认证公开 URL 完整读回，大小与 SHA-256 一致。CLI 原包身份 `0.2.0-candidate-85e2f435fe81` 保留 |
| 安装与更新 | 完整 bundle ad-hoc、手动下载／用户自行信任；没有 Developer ID、公证或 updater。Gatekeeper 拒绝与无 stapled ticket 如实保留；干净 Mac 首装未验证。旧 0.1.0／0.1.1 不删除，本机日常 App 未在本轮再次替换 |
| 权利与限制 | 维护者确认自制 Lintel 字标／App 图标；选择保留 Clawd，不声明 Anthropic 许可。品牌／Clawd 不在项目对外许可内。个人账号、生产浏览器、生产 VPS、完整 VoiceOver 仍未验收；Linux CLI 仍 experimental |
| 文档与官网 | README、配对指南与官网已跟随真实 0.2.0 下载；[后续 CI 43718457544](https://github.com/IndelibleVivi/lintel-cc/actions/runs/43718457544) 在 `4cbbeda` 再次 14/14 jobs success。官网经单独授权，clean `91d5980` 同包先 preview、后 production，42 页／66 个公开资源在正式域名读回通过，视频 Range 206；详情见下段 |

官网的冻结 payload source 为 `91d598087acb3efc6dd87d2b1050df49d5fba2d6`，68 文件／28,152,279 bytes（含平台消费的 `_headers` 与独立 404）。[Preview c7a5ef34](https://c7a5ef34.lintel-aue.pages.dev/)（`c7a5ef34-0b64-4101-a97d-cd47bc81d802`）与 [Production 41b0bae2](https://41b0bae2.lintel-aue.pages.dev/)（`41b0bae2-3b20-438b-86f9-a7ceeaadaabb`）使用同一包；实际 [lintel.page](https://lintel.page/) 的中英 App／CLI 下载均为 0.2.0。所有 42 页与可公开资源逐字节一致，仅指南允许平台消费既定 `email_off` 标记；CSP、无额外 beacon／解码脚本、生产无 noindex 与未知路径 404 均通过。Preview 对视频 Range 返回 200，完整 17,196,417 bytes 已核对；生产同请求为 206／1024 bytes，完整电影另行读回一致。实际浏览器已观察中英下载、播放到结尾、字幕 track loaded，以及关闭复位到 0／焦点回入口。未改变 DNS、账号权限或 updater，也未执行 Search Console 操作。

以下条目是各轮当时的候选与开发观察；其中“未发布”描述原时间点，不覆盖上方当前发行事实。

## 2026-11-15：App 操作层级与版式收尾（未发布开发版）

本轮按实际使用反馈整理 App 的刷新作用、记录空态、工作容量与认证清理信息层级；保留现有视觉身份、完整任务和同一 Core 批准路径。顶栏“检查环境”更新环境清单与概况，记录页只有一个“刷新记录”并保留搜索／筛选；原任务与启动请求查询使用查询动作。记录为空、筛选无匹配、扫描未完成和坏记录分别处理。工作容量的标签与数值一起呈现，精确选择、提示、检查时间和指南保留清楚间距。

认证面板的主层显示可选来源、当前状态与必要警示；只读上下文、未发现位置、可选项目目录和文件元数据归入一个辅助检查入口。清理登录未选来源时仍可生成只核验计划；展示由冻结计划的实际步骤判断，重建与退役保留各自操作范围。预览不可用时显示原有条件的具体原因，不增加或放松批准条件。项目来源扫描失败后保留同页可编辑目录，修正或清空后重新检查；失败清单不能生成预览。

当前新增检查已确认记录刷新不触发环境发现、筛选／搜索保留，真实空态不覆盖不完整扫描；工作保全在 1120／900 的昼夜布局和容量／说明间距通过。语言切换、环境组件、客户端控制及产品任务旅程通过。认证清理的只核验预览、零来源重建／退役的实际步骤与口令要求、明确所选五类来源的一次批准、独立复查、locked／denied 恢复和主机／语言隔离旅程通过，paired catalog／SSR／配方检查通过。以上为 bundled Chromium 与 synthetic Core 证据。

产品 source `ec225d1b49b27b0531cacff38f383cd2637994e0` 的 clean 本机 warm-cache App 构建与完整 bundle strict ad-hoc 校验通过。本轮 native WebKit 已观察记录空态、工作容量版式、认证辅助入口与键盘收起；`5fd6c3` 的零来源登录核验、重建和退役分别保留正确主标题，后两种继续显示工作保全与口令要求。最终 `ec225d1` 原生复核确认错误项目目录仍可同页编辑、清空并重新检查成功；冻结步骤判定未变。空配置变更区不再出现。原生合成检查未执行认证变更，原工作文件保持。随后保留旧 bundle、更新本机正常使用副本，重新打开后已观察正常默认环境、新入口与可用的只读页面导航；这不替代下载首开、完整无障碍或正式发行验收。

[PR #10](https://github.com/IndelibleVivi/lintel-cc/pull/10) 已合并为 `9bdd30733579f51c7e9801817ef324aed9da7031`，完整 tree 与产品 source 相同。[最终 PR CI 43707731115](https://github.com/IndelibleVivi/lintel-cc/actions/runs/43707731115) 的 `app-ui+site+docs` profile 通过：Ubuntu frontend 9/9、browser/UI 19/19、controller 自检及 production aggregate；实际汇总确认所有选中 job／check 通过，四个未选 job 类别为 planned skips。两份 canonical reports 绑定 clean merge checkout `151c1325c10e929d38b2ff9522ef51eb5a60bac5`，其完整 tree 同样一致；这不是完整跨平台发行矩阵。

本轮未改变 CLI／Core、公开 App 0.1.1／CLI 0.1.0 下载、updater 或网站线上状态；固定 `353536cc` 候选不包含本轮界面调整。使用说明与官网指南的生成投影跟随源码维护，生成文件不等于网站已经部署。

## 2026-11-14：独立发行审查与 0.2.0 Preview 候选加固

本轮从 PR #7 后 main `73f34ed06b5d630d2a36910baf88ff5713aede66` 独立复核完整执行／恢复、认证来源、产品任务与分发路径，并实施已复现修复。固定候选 source **`353536cc7dc3c8c63baa628955ee66332d95bcbb`**，tree `7c12bee277e84c85052d146738bbb395bd9b25b7`；[PR #8](https://github.com/IndelibleVivi/lintel-cc/pull/8)。PR #8 已合并为 `448d92bced6e87d34842bb5c54407e675e741653`，完整 tree 与产品 source 相同；独立 PR CI 43526971709 也 14/14 jobs success。其后另有 source-only App 文案修复与验收命令修正；这些未进入固定 353536cc 候选。本节是新一轮结论，以下历史条目仍按各自 source 阅读。

**发行决定：建议 0.2.0 Preview，按平台分别放行。** Linux x86_64/aarch64 CLI GO；macOS arm64 CLI 在真实下载隔离／信任说明收口后 CONDITIONAL GO；普通用户 macOS App NO-GO。已选用户系统例外手动信任的 strict ad-hoc 技术 Preview，暂不 Developer ID／公证；最终候选原生归档与合成认证清理已补验，实际安装替换与图形许可依据仍待收口。公开 App 仍为 0.1.1 Preview、CLI 仍为 0.1.0；没有创建正式 Release、激活 updater 或部署官网。

| 范围 | 当前源码与实际证据 |
| --- | --- |
| 认证正确性 | 保留默认／显式 `CLAUDE_CONFIG_DIR` 的不同认证 namespace；新独立 secure-storage selector 保守核对并冻结；修复实际 Linux writer alias 漏判。Claude 2.1.325 固定分发静态证据不是永久内部 API 合同 |
| 执行恢复 | 损坏或部分远端记录不再消失成空历史；保留健康记录与原 ID，无法核对安装时在 SSH 前阻止新提交。FIFO 有界拒绝；rename 已发生而 fsync 失败时正确保留不确定副作用标志 |
| TLS 及依赖 | 精确升级可达 TLS 根／验证器、Tokio、rustix，并配套 xattr 防止 size-query 兼容损失；真实 TLS 与大属性／列表红绿回归。旧公开 source 也包含受影响 TLS 版本，实际范围为 HTTPS upstream／probe，不泛化到所有 Claude TLS |
| 最终源码 CI | [push 43526964668](https://github.com/IndelibleVivi/lintel-cc/actions/runs/43526964668)：14/14 jobs success；12 份 canonical reports，120 次按平台计的选中 check 执行全部 passed；root 下载读回并独立复跑 production aggregate，problems=[]。临时原生 Security.framework 与 Linux 8 writer 场景均已执行；常规组内部 ignored 计数保留；两个最终资源消费者已在本机另行各 1 passed／0 ignored |
| 最终包／native | [candidate 43526964671](https://github.com/IndelibleVivi/lintel-cc/actions/runs/43526964671)：三平台实际 archives 的 native 0.1.0→0.2.0 原 ID／加密资料实验通过；完整 App 64 total path entries（含目录，50 个实际文件）、DMG／复制 App strict ad-hoc 校验通过；同源码 gate 已通过（完整 push CI 43526964668；candidate 43526964671 的强制 macOS gate） |
| 原生 App 交互 | 初始有限 AX 观察之外，本机最终 DMG 已完成精确三件归档、一次批准、退出重开与错误口令恢复；合成认证清理五步 done，保留四层覆盖与 partial 原始状态；旧公开 App 跨版本状态／中断原 ID 查询通过。未覆盖真实安装替换、完整 keyboard 或 VoiceOver；详见下方产品验收 |
| 安装信任 | Gatekeeper 实际拒绝（exit 3），无公证票据（exit 65）；复制样本没有下载隔离。已选用户系统例外手动信任的技术 Preview，暂不 Developer ID／公证；真实下载首开与 Applications 安装替换仍未验 |
| 网站 | 源码有 42 页、正确三平台旧公开 CLI 下载入口；最终两平台 site-ui 通过。线上仍为旧页面；原媒体已找回，clean `353536cc` 完整离线 payload 与真实电影 site-game/site-ui 通过，ZIP 69 members 逐字节一致；保留 App 0.1.1／CLI 0.1.0 下载，未部署或新增 0.2.0 下载 |

初始 `e573ce2` 的 PTY／stdin 测试采集失败、第二套 `da7ebd2` 的数字端口断言失败及 gate 拒绝均保留。最终 source 修补安全依赖并直接验证原 listener owner／真实 tunnel；未无证据改写 production shutdown。报告与双语发行草稿见[完整工程交接](release-readiness-20261114/handoff.md)、[认证](release-readiness-20261114/auth-security.md)、[恢复](release-readiness-20261114/execution-recovery.md)、[依赖](release-readiness-20261114/dependency-security.md)、[产品](release-readiness-20261114/product-acceptance.md)、[发行](release-readiness-20261114/release-engineering.md)。

## 2026-11-14：文档、官网源码与 App 版式收尾

本轮维护当前开发源码；公开 App 0.1.1／CLI 0.1.0 及已部署官网尚未更新。没有安装、Release、updater 激活或生产部署。

[PR #7](https://github.com/IndelibleVivi/lintel-cc/pull/7) 已合并。产品 source 为 `41276561743c86a535c576548f970e26115995d0`，main merge 为 `d3ba15ecd75f2e5a5275c9a926f71ea368d16fbd`；两者及本轮 CI merge checkout 的完整 tree 相同。后续证据说明提交不替换产品 source。

| 范围 | 当前源码与本机证据 |
| --- | --- |
| App 排列 | 英文策略动作留足完整标签宽度，环境详情六页签改为三列两行；成功提示进入工作区正常文流，不遮住操作 dock；记录筛选／搜索统一控件间距，单列归档保留区不再留下空分隔 |
| 清理流程 | 快捷配方默认收起，当前任务与登录来源优先；原生展开保留全部配方控件及草稿，语言切换不卸载；页面导航与弹窗关闭优先回到主标题，避免聚焦折叠内容 |
| 读者说明 | README、入口、首次使用、操作／CLI、桌面、浏览器与排错等双语表面区分当前源码和旧公开包；补齐客户端控制阅读路径及登记／归档／认证结果说明。39 页的 590 条相对文件链接与 anchors 无缺失 |
| 官网源码 | 16 篇指南均进入中英文目录与语言路由；42 个 locale 页面完整生成。文章明确开发源码范围，主页认证说明跟随当前机制；下载／状态页原始发行说明按需展开，架构、版本、信任与更新限制保持可见 |
| 检查 | 本机 i18n、coverage、recipes、built-App 语言／客户端控制／记录／工作／认证／baseline 共 9 项 canonical checks 通过。网站生成及 15 项语言／路由测试通过，23 项发行／打包测试通过，真实既有短片的独立 site-ui 通过 |
| 跨平台 CI | [CI 43461405010](https://github.com/IndelibleVivi/lintel-cc/actions/runs/43461405010) 最终 14/14 jobs success；production aggregate 实际下载 12 份 canonical evidence，确认全部选中 job／check 通过。测试 checkout 为 `ec634d4c733d0e30d6056476b39e0b5668c1698f`。首轮两项 macOS job 因 hosted runner 容量不足未执行即取消；仅恢复缺失项与汇总后通过，11 项已有通过结果保留 |
| 边界 | App 布局为 bundled Chromium + synthetic Core 证据，未将本轮样式记成原生 WebKit／个人账号验收。内盘空间不足时保留失败报告，临时目录转到独立磁盘后串行补跑失败的三项通过；没有放宽产品或测试断言。本轮最新原生 QA bundle 构建与严格 ad-hoc 签名校验通过；后台窗口无可共享显示内容，未升级为原生目视通过 |

本轮不改变 Core、CLI 接口、批准范围、原任务恢复或依赖。官网生成／本地 payload 与线上激活是独立事实：线上仍为此前 40 页部署，本轮 42 页尚未部署。验证入口与范围见[文档与 App 版式收尾](verification.md#文档与-app-版式收尾)。

## 2026-11-13：新版 App 和 CLI 使用测试收尾

本轮在 Keychain 接续源码上测试并修正三处操作语境：登记不存在目录时提供可重试的说明并保留原始诊断；只归档工作时不再展示配置检查／OS 隔离的通用提示和空配置 diff；归档完成页保留阅读入口，移除不适用的启动客户端及配置恢复空话。其他配置计划的必要提示、旧回执及原任务查询语义保留。公开 App 0.1.1／CLI 0.1.0 未更新，没有安装、Release 或部署。

[PR #6](https://github.com/IndelibleVivi/lintel-cc/pull/6) 已合并。产品 source 为 `a563cd7901af3630a610067ed2043bf5de99430e`，main merge 为 `cad1a90e74849014f7eb7e1b5a075811de7b0938`，两者 tree 相同；后续证据说明提交不替换产品 source SHA。

| 证据层 | 已观察事实与边界 |
| --- | --- |
| Core／CLI | 本机工作保全单元组 25/25 通过；归档 warning 回归先失败、修复后通过，并验证策略计划保留原提示。真实 CLI 的 help/schema/context、环境登记、认证错误／精确选择、加密包读取与原 ID 等待旅程通过；未发现确认的 CLI 产品缺陷 |
| 跨平台 CI | [CI 43429347861](https://github.com/IndelibleVivi/lintel-cc/actions/runs/43429347861) 的 core profile 完整矩阵 14/14 jobs success；最终 production aggregate 读取 12 份 canonical evidence，确认每个选中的 job／check 均通过，包含两平台 GUI／Core／CLI／大包、Linux OpenSSH 与 disposable VM |
| built App | 新 runner 下 work-ui、auth-sources-ui、i18n-test、i18n-coverage-test、journey-agent-cli 通过。baseline-ui 的导航下一帧焦点竞态经可控 frame 观察定位，修正测试的完成边界后 strict 复跑通过，保留真实键盘及日夜焦点断言；没有修改产品导航语义 |
| 原生 macOS | 独立 QA bundle、合成 HOME/state 的真实 WebKit 完成精确三文件归档、错误口令反馈、Quit 后重开与重新解锁、三份原文及会话结构／raw 文本读取；中文选择保留。修复后 bundle 观察到登记缺失对象的准确提示。文件、测试 Keychain 与注入合计五项来源同预览一次批准、独立复查，MCP／plugin／未知字段、item identity 及工作原文保留，无额外清理 job |
| 验收限制 | native QA 的 Keychain 使用合成 adapter，不代表个人 Keychain／真实账号。修复后归档专属展示以 built-App Chromium 和 Core 回归验证；后半程 QA 窗口不可见，未扩大原生目视证据。其他架构、真实 Claude／生产 SSH／首装信任与正式发行仍独立 |

本轮不新增权限、依赖或数据格式。验证方法与证据层次见[验证说明](verification.md#新版-app-和-cli-使用测试收尾)。

## 2026-11-13：未发布的本机登录清理与 Keychain 接续

本轮源码把 macOS Keychain 与认证文件接入同一份清理预览、一次批准及原任务复查；公开 App 0.1.1／CLI 0.1.0 尚不包含本轮能力。没有安装、发行或官网部署。[操作指南](cleanup.md)／[English](cleanup.en.md)及[机制证据](credential-provenance-evidence.md)维护准确使用范围。

[PR #5](https://github.com/IndelibleVivi/lintel-cc/pull/5) 已合并；产品 source head 为 `07d3322ee937b6a43307c79c55a7b90fb4bef4d0`，main merge 为 `0422cba5f9d5ef76e64d6819be20848bcb045c26`。后续证据说明提交不替换产品 source SHA。

| 范围 | 当前事实 |
| --- | --- |
| Keychain | Security.framework 对已确认有限 service/account 的原 item 做 data-only 更新，只移除 `/claudeAiOauth`，保留 MCP／plugin／未知字段及 item identity；不整删 item、不扫全库、不导出秘密备份。默认服务与 config-dir NFC hash 来源见机制证据；不是硬版本白名单 |
| 批准与恢复 | 文件和 Keychain 共用原 Engine。冻结私有 item identity 与完整 payload 加盐绑定，更新前核对、更新后完整读回；不确定保留原 ID 查询，不自动重试。没有外部 writer CAS 或跨来源原子性 |
| 易用性 | “清理本机登录”主流程默认建议已保存的文件／Keychain 登录；注入来源显式逐项或组选，位置与依据渐进展开。结果先显示移除／仍存在／待核对和复查，locked／denied 可见并可刷新恢复 |
| 本机证据 | auth Core 47/47、runner／desktop build、SSR＋i18n 23、built-App synthetic Core journey 与 NFC 纯函数检查通过；完整 workspace 有限并发复跑通过。文件＋Keychain＋所选注入同计划／一次执行；邻接数据保留、原 ID 不重放、主机隔离及秘密不进入公共结果均已检查 |
| 完整 CI | 最终 source 的 [CI 43417193490](https://github.com/IndelibleVivi/lintel-cc/actions/runs/43417193490) 14/14 jobs success；12 份 canonical reports 同属 clean merge checkout `d0dc6d634eb417d31d6f29c94a97da9f2b036336`，120 次按平台计的选中 check 执行全 passed；下载读回并独立复跑 production aggregate 通过。该 checkout 与 source／main merge 的完整 tree 相同 |
| 原生证据 | macOS native 19/19、Linux 18/18；两平台 auth 专项各 47/47。独立 `keychain-native-test` 真实通过（1 testcase），临时库验证默认／custom root、保留字段与 item identity、旧批准拒绝及原 ID 不重放；个人 Keychain 未参与。普通 synthetic 检查不访问个人 Keychain，Linux 不选择此项 |
| App／保全／远端 | browser 两平台各 19/19，frontend 分别 macOS 15/15／Linux 14/14；heavy 各 6/6、CLI candidate 各 1/1、Linux loopback SSH 1/1。VM 首次 `submission_uncertain` 后同 ID 查询 20 次、只 submit 一次，实际接收前 `job_not_found` 后取得回执，无重放；真实 reboot 核对与服务恢复通过。CLI candidate 的内部正式输入 smoke 仍未提供正式包，不能据此升级为正式发行验收 |
| 独立边界 | 真实 Claude 版本／个人账号／ACL、native WebKit、生产 SSH 及其他架构实际 runtime 未验收。官方 logout 仍因 MCP／plugin 范围不符返回 `official_logout_scope_unsafe`；本地移除不等于服务端撤销 |

首批 CI 的两个既有 UI journeys 未适配新文案／收起的文件区；最终 source 保留全部原断言、通过普通控件进入功能，两平台检查均通过。本机首次 workspace 的 remote fixture deadline 失败在串行诊断及有限并发完整复跑中通过，生产与 fixture timeout 均未改。下节 PR #4 的 CI 保留为此前认证基线，不能替代本节新证据。

## 2026-11-13：认证来源基线（PR #4）

本轮在现有 core 计划／批准／回执路径发展认证管理；公开 App 仍为 0.1.1、CLI 仍为 0.1.0。下列能力不属于旧发行包；没有因此发布 App、激活 updater、部署官网或完成个人认证验收。[中文操作](cleanup.md)／[English](cleanup.en.md)，[官方机制与产品决定](credential-provenance-evidence.md)。

| 范围 | 本轮实现契约与证据边界 |
| --- | --- |
| 来源清单 | `auth_inventory` 只读、有界，区分已识别本地来源、当前执行器变量、声明、无法读取与其他上下文；不执行 shell/helper/Claude、不读历史、不输出凭据值 |
| 精确清理 | `plan_cleanup` 增加来源选择，继续同一 core engine。有限识别的 `claudeAiOauth`／`primaryApiKey`、用户 settings 认证字段／helper、简单 shell 赋值按冻结范围编辑；未知／不支持来源保留，混合凭据和 `.claude.json` 不再整文件删除；受支持共享 shell 需明确选择 |
| 工作与秘密 | reset/retire 保持原有工作加密保全、新 root 和任务查询；认证清理不把 token 复制进恢复备份、公共计划、日志或回执，MCP／插件和未知字段保留；中断编辑留下的敏感原件／暂存由 `retained_sensitive_material` 报告并阻止完成判断 |
| 独立复查 | `auth_verify` 重新读取来源；默认不运行 Claude，显式 `observe_runtime` 才调用官方状态。所选本地结果、当前执行器、其他上下文及服务端撤销分列，不声称整机无认证 |
| 官方注销 | 当前官方文档确认 logout 可移除 MCP 登录／插件敏感值；本轮拒绝自动执行，返回 `official_logout_scope_unsafe`。不猜 Keychain 服务名；该范围仍未验证 |
| 兼容与恢复 | 旧 accepted 原 ID 保持 query-only。未执行旧计划缺新绑定须重预览；旧 raw caller 可省略新增字段，但新计划仅默认选择精确可识别的目标本地登录字段 |
| 平台边界 | 开发与测试只用 synthetic roots／inert adapters。macOS Keychain、实际 Terminal/IDE 登录、其他架构与生产 SSH 的真实行为仍需独立验收；历史 CI／native 通过不覆盖本轮 |

认证实现 source head 为 `9a7ae90eaad76c52e500f557b42da4e91aac607c`，基于原 main `77be0034df4d174d24203dedcb05e3f65f0f4688`；[PR #4](https://github.com/IndelibleVivi/lintel-cc/pull/4) 已合并到 main，merge commit 为 `57b23c41a59d81952f676b24c2695c09cf1e880a`。后续证据说明提交不替换产品 source SHA。源码、验证和发行分开：下列证据不代表已安装 App 或公开下载已更新。

| 层次 | 最终证据与边界 |
| --- | --- |
| 完整 CI | [CI 43386040362](https://github.com/IndelibleVivi/lintel-cc/actions/runs/43386040362) 的 14 个 jobs 全部 success；12 份 canonical reports 均绑定 clean merge checkout `3390d4e15a6f58a373f5a4b145a09532874a0478`，119 次选中检查执行全部 passed；接续审查已下载读回报告并复跑 production aggregate，通过 |
| Core／CLI | 两平台 native 各 18/18 checks，认证专项各 39/39 testcase；同一批 testcase 的跨平台执行不合计成不同测试。精确字段、共享文件保留、外部改写、中断暂存、原 ID 查询、状态命令重建凭据与无秘密持久化均有 synthetic 证据 |
| 前端／浏览器 | Ubuntu frontend 14/14、macOS 15/15；browser 各 19/19。built App 通过真实 Chromium 与 synthetic Core 验证来源选择、单次批准、四层结果、独立复查、主机迟到响应及接收不确定期间不重提；不等于 native WebKit／真实 Keychain 验收 |
| 工作／CLI 包／SSH | 两平台 heavy 各 6/6、CLI candidate 各 1/1，Ubuntu loopback OpenSSH 1/1。CLI candidate 内部的 `real_input_smoke` 缺正式输入而 skipped；不能扩大为完整正式发行包 gate |
| Linux VM | disposable guest 全旅程通过；认证场景只提交一次、查询同一原 ID 24 次，保留 manager／调用环境、未知凭据且不持久化私有变量；真实 reboot 后核对与服务恢复通过。本次首次提交实际返回 `submission_uncertain`，查询曾得到接收前 `job_not_found`，随后同一原 ID 取得回执；这是本次 guest 的实际恢复证据，控制测试和两平台浏览器回归也继续覆盖该分支 |
| 当前 Mac 接续 | 原 PR 基线在本机 fresh 通过 8 个 canonical checks（认证 core、CLI、SSR、i18n、SSH、desktop build／built-App UI）。接续审查发现并修复 runtime 执行器缺失→发现后跳过冻结的问题：两条新回归修复前均失败、修复后均通过；修复后 workspace、认证 core 39/39、CLI 与 built-App UI 四项 canonical checks 通过；上表完整 CI 验证同一修复提交 |
| 网站源投影 | 21 logical routes／16 paired guides／42 locale URLs，生成和语言路由检查属于源码证据；线上仍为下文 10-21 的 40 页部署 |
| 独立未验收 | native macOS WebKit、真实 Claude 版本／账号／Keychain、生产 SSH 和其他架构实际 runtime。没有新 Release、App 安装、updater 激活或官网部署 |

接续修订统一复查状态程序的登记路径、当前发现值及冻结身份，缺失状态同样属于批准绑定；原批准与带原 ID 的复查不会采用后来出现的程序，新的显式当前状态观察保持可用。所有检查只用 synthetic HOME/state、惰性客户端和 bundled Chromium。

认证开发期间的前轮失败均已在最终 source 收口：新增指南后的精确 payload 数量、认证专用 VM fixture 的临时目录／symlink 边界，以及慢 guest 超过既有 40 秒 ACK 窗口后只查询原 ID 的 harness。生产 timeout、安全检查和 no-replay 规则没有放宽。下方 `c7680f0` 构建／CI 仅属于 10-24 候选，不作为本轮认证改动的验收。

## 2026-10-24：未发布的恢复闭环与有界历史

当前源码新增下列修复；公开 App 仍为下文的 0.1.1，独立 CLI 仍为原 0.1.0 候选。本轮没有发布新 Release、激活 updater 或更新官网部署。

| 范围 | 当前源码事实 |
| --- | --- |
| CLI / DNS 等待 | CLI 使用 nonblocking bounded stdout；系统 DNS 由最多 32 个 slot 的独立 owner 管理，取消后的迟到结果不连接；不承诺能终止 OS DNS 或逃逸进程 |
| 浏览器恢复 | App 重开后从只读 pending IPC 发现原 host 安装批准并继续；未决 intent 拦住新安装。Popup 能完成原 owner 的隔离释放收尾；旧回执绑定原 instance，reset／重配对／worker 重开不借新身份发送。未知 legacy 归属保留并显式报限制，外部变更保留 |
| 残留／标识保全 | 保持 `lintel.residue/1` 原编码，共享有限预算、删除前生产 reader 校验、路径资格及逐原件隔离定位；同步不确定不记完成 |
| 任务与诊断 | App／named CLI 改用 256 KiB 有界摘要与分段详情，环境发现独立；cursor 绑定元数据快照／筛选／搜索，坏记录与超大单项明确说明。原 journal／去重记录不删，旧 full RPC 兼容；I/O reason 在 accepted 前后、落盘与重开查询一致。Bridge 错形 JSON 返回 invalid_state 并保留原字节，32 MiB 读写准入一致 |
| 首用／构建／CI | App/CLI 当前指引分开维护；显式 locked dependency/rust-docs 准备并检查前置工具；打包脚本、网站指南输入与 macOS signature fixture 接入对应 CI，frontend 执行与证据同用按平台过滤的清单；日常 push 不取消上一轮验证。Ubuntu native 临时 runner 优先官方 Canonical HTTPS mirror，保留依赖与严格 gate。Vite 开发依赖更新到 8.3.5 安全补丁。完整冷缓存 native 构建尚未独立验收 |
| 本地候选 gate | 新 `prepare-candidate.py` 固定 clean SHA、fresh source／target、三平台 CLI 与可选 App／DMG，并核对最终包字节、组件／许可与同 SHA canonical full CI。`c7680f0` 已完成 fresh clone／fresh target 的三平台 CLI 与 App／DMG 实跑；依赖下载缓存复用。准确 source SHA 与 full CI 状态见下表；本地 receipt／CI JSON 来源未独立认证 |
| 分发与许可 | tar inspector 检查传递／循环 symlink，正式签名环境约束到达最终 gate；新 App/CLI 候选携带独立项目许可。原创功能代码 SUL-1.0、原创文档／独立图示 CC BY-NC-SA 4.0，范围／排除见[授权边界](../LICENSING.md)；项目为 source-available Preview |

本轮定向证据包含：App host 三发布阶段丢弃前端对象后从公开 IPC 重开恢复；真实 framed native-host 与生产 background／popup 的 lost ACK→reset→重配对→重开组合；逃逸进程 readiness 与实际 operation lock 释放；32 个真实阻塞 resolver owner 加 100 次饱和拒绝及迟到结果无连接；完整 Engine 残留 rename／sync 故障重开；accepted 前后有限 I/O reason 与 bridge 错形保留。旧轮的 24 MiB 生产残留归档→reader→恢复、逐原件隔离定位证据继续按其 source 范围保留。公开旧版 CLI → 当前不同 binary 的原 job／plan、旧加密包精确正文、选中字段恢复及实际 kill 后原 ID 不重放已通过。它们均使用 synthetic roots／adapter，不是个人认证、正式浏览器或 clean-Mac 验收。本轮检查范围见[验证说明](verification.md#2026-10-24-恢复与有界历史接续)；旧轮证据见同页 10-23 节。

候选验收记录（同 SHA full CI 与最终本地一致性 gate 已完成）：

| 层次 | 准确范围与状态 |
| --- | --- |
| 产品源码 | `c7680f0656d27b5d043543df30cfae6fe5eda8a9`（本轮产品 source 已 push）；后续 proof-only docs revision 独立，不替换候选的 source SHA |
| 本地构建 matrix | `c7680f0` fresh source clone／fresh target：macOS arm64、Linux x86_64／arm64 musl 三份 CLI 与 macOS App／DMG 构建成功；复用依赖下载，不声称全空缓存 |
| 最终包 | 三份 CLI tar 与 macOS App／DMG 已生成；final gate 重新读取实际 tar member、只读挂载 DMG，核对组件／notices／许可字节及同 SHA full CI，`consistency_passed:true` |
| 最终 full CI | [CI 39997130322](https://github.com/IndelibleVivi/lintel-cc/actions/runs/39997130322) 的 workflow_dispatch full profile 已 success，14 个 jobs 全通过；下载的 12 份 canonical reports 均为同一 clean SHA，111 次按平台计的选中 check 执行全部 passed，production aggregate 本地复核无问题 |
| 实际 CLI 迁移 | 公开 v0.1.0 tar → `c7680f0` 实际 tar CLI probe 已通过：原 jobs／plans、完整旧加密正文、选中字段恢复保留后续无关编辑；旧 accepted worker 实际 kill 后，原 ID 查询与 execute 不重放。旧 binary 能读新 completed restore 只是有限 downgrade 观察 |
| gate 边界 | 只证明本地一致性；`origin_authenticated`、`build_origin_authenticated`、`ci_origin_authenticated`、`release_authorized` 均为 `false`，不证明签名或来源真实性 |
| 分发／运行 | 未发布新 Release、未安装新 App、未激活 updater、未部署官网；公开 App 0.1.1／CLI 0.1.0 及旧网站状态不变 |

上一轮准确源码 `4de7e54122f2e8dd350058c3944e9e9e5a5fbdeb` 的 [CI 39839654207](https://github.com/IndelibleVivi/lintel-cc/actions/runs/39839654207) 已完成 full profile，14 个 jobs（含 aggregate、两平台 native／frontend／heavy／browser UI／CLI 与 Linux VM）全部 success。下载的 12 份 canonical evidence 均为该 clean revision，所有选中 checks 为 passed；Ubuntu native 的官方依赖下载和后续 16 项检查均实际通过。本段仅是上一轮源码验证记录，不能覆盖本轮新改动，也不形成新 App／CLI 发行或官网部署。

有界历史的独立 debug 观察：10k 项首页约 225 ms，100k 项约 5.54 s，响应均约 15 KiB；100k 测试进程（含 fixture 建立）的最大 RSS 约 110 MiB。保留元数据扫描上限与显式加载状态，没有据此宣称恒定时间或无限容量。

仍需独立建设／验收：正式 RC 跨平台升级／回退、其他架构实际 runtime 及 clean-Mac 信任／首装；物理 journal 归档先满足旧版去重／downgrade 兼容政策。Browser host 仍保留 1000 操作上限，满额可查原 ID，尚无安全归档／清理入口。完整健康／恢复中心、Client Footprint 的来源解释→精确修改→中断核对→快照→恢复旅程，以及外发／权限来源解释保留为下一产品建设；受管强隔离与可恢复退场独立试点，不阻塞当前维护修复。私密安全报告渠道与可复现演示仍未交付；完整 SPEC 不因此缩减。


2026-10-20 · **[Lintel 0.1.1 开发者 Preview 已发布](https://github.com/IndelibleVivi/lintel-cc/releases/tag/v0.1.1)**，修复 0.1.0 DMG 的 App bundle 签名封装。App／文档编译 revision 与 tag target 均为 clean `ebbe237cd236a2b299281e070b4758a9e9e522b2`。DMG 13,123,475 bytes，SHA-256 `867ea626ceb5101006e15c071da9627db38a555212208a4fffd577a5f5faf6d3`。Release 于 `2026-10-20T09:39:22Z` 公开，4 个上传资产均已核对公开字节；manual 记录为 `public_bytes_verified`／`publication_verified:true`。Chrome 从公开 Release 下载的副本保留 quarantine，只读挂载后的 App 通过严格签名校验。完整 ad-hoc 签名不提供 Developer ID 或公证，也没有 updater feed；干净 Mac 首装与用户信任确认仍独立。字节一致不构成源码认证。

独立三平台 CLI 候选为 `0.1.0-candidate-fcae6cb1efb5`，macOS arm64、Linux x86_64／aarch64 三包及两份 static musl runner 仍由原 [v0.1.0 prerelease](https://github.com/IndelibleVivi/lintel-cc/releases/tag/v0.1.0) 提供；包名保留原候选身份，Linux 为 experimental。10-20 发行整理版在不改变任何 executable 字节的前提下，为各 CLI 包加入 18 份与已核验 App 相同的第三方声明及校验覆盖；此前未含声明的本地包保留作历史测试候选。两份 Linux runner 在 10-19 用 X9 上的隔离 cargo-zigbuild 0.23.4／Zig 0.16.0 重建；App 内 runner、browser host、16 个扩展文件均与 manifest 的大小／摘要一致。实际 macOS CLI 交付包已解出，在新 HOME／state 逐字节读取三份原文且没有来源 job；这不证明其他架构 runtime。

[官网](https://lintel.page/) 于 2026-10-21 上线双语 SEO 与 Search Console 验证标签，保留 0.1.1 下载与安装指南。当前 payload 来自 clean `8f8d7d2113b2e1dcb1789d9effe5e43a6c5fb155`；[production 79f556f9](https://79f556f9.lintel-aue.pages.dev/) 与 [preview f4ee45e3](https://f4ee45e3.lintel-aue.pages.dev/) 使用同一 67 项有限 ZIP，经现有 Pages project 的 Dashboard Direct Upload 发布。它只比同日 `46cf22e` SEO 包在中英首页 `<head>` 各多一行 Google 提供的公开所有权标签；全部 40 页 body 与其余 64 个公开文件逐字节保留。

正式域名 40 路均为 HTTP 200：10 页 HTML 原样一致，30 篇指南仅消费两条自有 `email_off` 注释，正文与技术标识保持原字节、无邮箱解码脚本。首页验证标签、下载／来源记录、robots／40 项 sitemap、实际脚本、CSS 与媒体均匹配冻结包；未知路径及两条 updater feed 为真正 404，视频 Range 返回 206。0.1.1 下载记录与既有公开 URL 原字节保留，本轮没有重发 Release 或重新下载 DMG；此前公开下载与 quarantine 验收仍属于 10-20 的证据，没有启用 updater。

390px 中英日夜、语言／history、首页 29 个请求无第三方 HTTP／加载失败，以及两环境影片完整播放到 20.01 秒、原生 seek、字幕加载／可见 cue、关闭暂停／归零／焦点返回的浏览器证据来自同日 `46cf22e` 首轮发布。本次追加验证标签后，本机 canonical `app-release-test` 与真实媒体 `site-ui` 再次通过，且线上 HTML／资源字节复核通过；不把前一包的手动浏览器观察冒认为新包重测。

先前 `fcae6cb` 已完成真实 native 首用、归档、退出重开、独立阅读与 CLI 交接；配置恢复和残留清理的完整 native 操作先在 `e822d74` 完成，下面保留各自的 source 范围。`878482f`、`bb9fa824` 均为较早候选，见[候选历史](candidate-history.md)。

## 官网 SEO（2026-10-21，已上线）

40 个中英静态页面的 title／description、Open Graph／Twitter 字段与分享图说明已统一维护；首页搜索标题明确 Claude Code 环境与资料管理身份，原可见标语与正文保持。首页仅投影真实 `WebSite`／本语言 `WebPage` JSON-LD，语言／history 切换同步；sitemap 的 40 项均由同一路由表生成，并保留中英及 x-default 配对。PNG favicon 逐字节复用既有 App identity export。生成检查覆盖页面、JSON-LD、favicon 与 sitemap 漂移，次级页继续走完整静态 mirrors。

本机 canonical `site-game-test`、`app-release-test` 已通过；更新搜索标题的既有断言后，`site-ui` 完整通过，使用现有真实影片，包含无 JavaScript 阅读、语言／history 元数据、原有实例与交互。完整 CI gate 通过后，按当前授权依次发布冻结包到 preview 与 production，并在正式域名复验全部 40 路 canonical／语言配对、准确标题／摘要、分享 metadata 与首页 JSON-LD；preview 保留 `noindex`，正式域名没有继承它。Search Console 接入与 Google 观察见下节；新 SEO 标题在实际搜索中的展示与排名仍未验证。生成与上线程序见[网站源码说明](../apps/site/README.md)及[搜索入口核对](site-hosting.md#搜索入口与上线核对)。

## Google Search Console（2026-10-21）

按本轮明确授权，已在既有账号添加 `https://lintel.page/` URL-prefix property，经 canonical 首页的 HTML meta tag 验证；Google 设置页确认“您是经过验证的所有者”。[sitemap.xml](https://lintel.page/sitemap.xml) 已成功提交，Google 的站点地图报告显示“成功”、已发现 40 个网页。所有权标签须随以后的 payload 保留；本次没有添加 analytics、写 DNS 或修改用户／服务权限。

| 已检查 URL | Google 已存索引报告 | Google 选择的 canonical | Google 实时测试 |
| --- | --- | --- | --- |
| `/` | 已收录 | 所检查的网址 | 抓取成功，允许抓取与索引 |
| `/en/` | 已收录 | 所检查的网址 | 抓取成功，允许抓取与索引 |
| `/guide/quickstart/` | 已收录 | 所检查的网址 | 抓取成功，允许抓取与索引 |
| `/en/guide/quickstart/` | 尚未收录；Google 当时无法识别此网址 | 尚未确定 | 抓取成功，允许抓取与索引；声明 canonical 为自身 |

以上只覆盖这四个 URL；sitemap 发现 40 页不等于全部已收录。已存索引报告与实时测试是不同数据，不能据此前三条认定新 SEO 标题已经刷新搜索结果。中文首页的手动“请求编入索引”连续两次未被接受：Google 页面提示无法连接 reCAPTCHA 服务，按提示完整刷新后仍同样返回。本次没有解决 CAPTCHA、改浏览器／网络安全设置或继续对其他 URL 重复提交；该手动入口受阻，所有权与 sitemap 的成功结果独立保留。新 property 的汇总报告仍在处理数据。

## 0.1.1 修复与下载验收

0.1.0 的下载／安装副本与原 DMG 字节一致，但只有 `adhoc,linker-signed`、未绑定 Info.plist、没有资源封装；严格校验报 `code has no resources but signature indicates they must be present`。这是包装缺陷，原 tag 与 8 个资产保留，旧 Release 顶部已指向修复版；详细旧字节与发行事实见[候选历史](candidate-history.md#preview-0-1-0-release-history)。

0.1.1 在 canonical `desktop:build`、本地 Preview 和正式 release build 的同一入口完成组装、签名与 App gate；本地无配置才补 ad-hoc，正式入口要求 Developer ID。新 DMG 自校验、只读挂载及 App 47 个文件／链接与冻结候选一致；严格校验通过，Info.plist 已绑定，资源封装 v2／44 文件。参数／签名优先权、准确 target 输出、旧 linker-only、资源／plist 篡改、有限 symlink 与发行打包回归通过。

从新 DMG 取出的真实 native App 在独立 synthetic HOME／state 打开：首页、0.1.1 版本、clean docs revision 和 updater 未配置状态均已观察。Chrome 的本机 HTTP 下载保留 quarantine，macOS 随后因未公证拒绝启动；系统设置明确显示 Apple 无法验证和 Open Anyway，未点击信任覆盖。公开 GitHub 下载另行核对了实际字节、quarantine 与内部 App 严格签名，未冒认为干净 Mac 启动通过。旧安装副本已在明确的单 App 信任例外下恢复运行，全局 Gatekeeper 仍开启；该本机例外不随发行包传播。

## 当前候选验收

| 范围／所测 source | 10-19／10-20 fresh 观察 |
| --- | --- |
| native 首用与重开（`e822d74`） | macOS 26.5.2 arm64；新 synthetic HOME／state 的真实 release WebKit 空白登记、精确三件选择（排除第四份）、无密文时预览、批准一次、原 job completed；六份原件逐字节不变，无新 root。Quit 后原进程退出，同 state 重开保留中文与环境；记录页仍有同一原 ID completed |
| 工作包与正文（`e822d74`） | 重开后从独立加密文件入口重新输入口令，恰有指令／记忆／会话三件；原文、结构化消息、真实 byte offset／content block 与本地派生交接稿已实际观察。另一独立 HOME／state 的 CLI 无来源 job，三份完整原文逐字节相同 |
| 配置修改与恢复（`e822d74`） | native 自定义空草案显示零待改且禁用预览；一项关闭的 before/after、批准、completed 与 settings 读回通过。原任务的独立恢复将该项从 0 恢复到 1，保留两处后来编辑；未运行 Claude、不证明客户端实际加载 |
| 有限本地状态与 Finder（`e822d74`） | native 元数据扫描与 Finder 实际定位合成日志通过；精确 1 文件／71 B 先加密备份、再清理 completed，独立文件入口重新解锁，单独预览并批准恢复原路径，字节一致；工作资料、占位凭据和后续配置编辑保留。身份文件不存在时明确说明 |
| 最新 native 首用与阅读（`fcae6cb`，10-20） | 新 synthetic HOME／state、含空格路径：空白登记、精确三件／521 B、批准前无密文、一次批准 archive-only completed；六原件不变。Quit／重开保留环境与中文，原 ID 仍 completed；独立文件入口读回三件原文、会话结构与 byte offset 0／198。实际交付 CLI 在另一空 state 逐字节读回三件，无来源 job |
| 新包资源与日常入口（`fcae6cb`，10-20） | DMG／全 App／executable 与资源字节核对通过；帮助中的 clean docs revision 及实际打开链接均为 fcae6cb。中英原生菜单、Day／Night／System、动态默认、风景册及跑道跳跃／暂停／重试通过；手动更新检查明确返回 updater_unconfigured，默认后台检查关闭 |
| 原生 CLI 交接（`fcae6cb`，10-20） | 实际交付 CLI 的本机临时副本字节相同；静态核对返回候选匹配、同 HOME／UID／state，审阅后复制成功且无新 job。原外置宗卷路径读取曾停在 macOS 可移动宗卷隐私授权；未更改权限，该路径未验收，不把系统等待当作 CLI 子进程超时 |
| 本机回归 | desktop Rust 通过，2 项既有 ignored 不算通过；App matrix 20 项原为 19 passed／1 failed。失败来自 client-control-ui 在 React reinspection 重挂前跳过清草案，补真实挂载／清空等待后完整检查两次通过；保留原 empty-preview 断言并增加零改动行断言。原失败报告仍保留，不标为全绿 |
| 官网与阅读路径（`d4a92dd`） | 五类路由、15 篇 paired 指南／40 locale 页；正式域名 HTML、元数据与实际 CSS／脚本读回通过，技术 @ 标识保留。中英 390px 日夜、真实官网按钮下载与新 DMG 摘要通过；同 payload 的 Preview 影片完整播放、关闭复位通过。前次网站完整交互与字幕／Range 验收仍保留其原 source 范围 |
| CLI 与资源 | 当前 native release CLI 的 canonical `cli-candidate` 打包、解包、实际执行、保留 state 升级及实际三平台输入 smoke 通过。两份新 musl runner 为 static ELF／正确架构；其他架构实际执行仍是独立验收，不能从格式检查推断 |
| 发行与实机边界 | 0.1.1 App 的 4 资产公开并读回，官网 production 已切到同一新 DMG；原 0.1.0 的 8 资产与 CLI 保留，旧 App DMG 标注替代。完整 ad-hoc 封装与 native synthetic 启动通过；Preview 的单 App 信任、干净 Mac、真实认证与生产 browser／SSH 验收分别保留 |

## 能力与验证 owner

App／CLI 共用 core、有限 SSH 与原任务查询；v5 的 27 项保护字段、客户端配置／残留／身份控制、精确工作选择、流式加密包、独立阅读、有限启动来源、systemd、browser、IPv4／IPv6 与遥测已在源码接通。六任务合同与完整目标分别由 [product baseline](specs/product-baseline.md)、[SPEC](SPEC.md) 维护，不能把源码支持扩大为所有平台实效。

GitHub Actions 是主要 CI owner；`tests/ci_plan.py` 选择有限 changed-path profiles，`tests/verify.py --checks` 执行并输出 canonical evidence，aggregate 拒绝选中但 skipped 的检查。隐式默认组保持原样；真实 browser startup、native WebKit、Linux runtime 与大包容量为各自独立证据。0.1.1 App source／tag target `ebbe237` 的 [GitHub CI 39399056140](https://github.com/IndelibleVivi/lintel-cc/actions/runs/39399056140) 已完成，14 个 jobs（含 aggregate、两平台 heavy 和 Linux VM）全部 success。SEO source `46cf22e` 的 [CI 39567599162](https://github.com/IndelibleVivi/lintel-cc/actions/runs/39567599162) 也已 14 个 jobs 全部 success。当前验证标签 payload source `8f8d7d2` 的 [CI 39583906342](https://github.com/IndelibleVivi/lintel-cc/actions/runs/39583906342) 已完成；选中的 plan、control、Ubuntu frontend／browser UI 与 aggregate 全部 success，native／heavy／runner／Linux VM 未选中而跳过，不计为通过。没有接入自动部署，以上 production 为本次明确授权的手动激活。

逐轮 source、旧候选资源、CI 和隔离 runtime 证据已移入 [候选历史](candidate-history.md#2026-10-19-归档的阶段证据)，[基线验收](specs/product-baseline-status.md) 保留 A01–A18；具体命令和证据边界见 [验证说明](verification.md)。历史通过不会把本轮未测层标成通过。

## 入口与权威

| 读者／任务 | 权威入口 |
| --- | --- |
| 首次合成试用与英文入口 | [中文／English 文档入口](index.md)、[English documentation](index.en.md)、[中文 quickstart](quickstart.md)、[English quickstart](quickstart.en.md)、[English README](../README.en.md)；公开源码构建、v0.1.1 App 与原 v0.1.0 CLI 手动下载 |
| 人类任务、保全／重建、继续工作、原任务核对 | [操作指南](operator-guide.md)、[English](operator-guide.en.md) |
| 独立 CLI、用户候选安装、stdin、schema 与 Agent | [Agent CLI](agents.md)、[English](agents.en.md) |
| 前端构图、组件入口与 Selen 后续工作 | [桌面](desktop.md)、[视觉身份](visual-language.md) |
| 关联组件、保全与完整收尾的后续实现 | [环境覆盖与使用收尾方案](specs/environment-completion-plan.md)；组件清单、容量预检、精确选择、流式包与有限启动来源已接通源码；更多资产、独立完整退场、IDE/Desktop 和发行保留依赖与验收 gates |
| App 自身更新／本地发行准备 | [App 更新](app-updates.md)；源码可用、发行配置未激活，实际首装／升级独立验收 |
| 当前 native／browser／Linux 验证边界 | [验证说明](verification.md)、[验收记录](specs/product-baseline-status.md) |
| 官网、示例与 opt-in 共享游戏 | [正式官网](https://lintel.page/)、[源码说明](../apps/site/README.md)、[托管程序](site-hosting.md)；本轮正式域名 40 路、HTTPS／headers、手动下载与手机日夜已验收；同包 Preview 影片完整播放 |
| core／SSH／systemd／browser／network | [core](core.md)、[remote](remote.md)、[services](services.md)、[browser](browser.md)、[network](network.md)、[telemetry](telemetry.md) |

统一验证 owner 是 `python3 tests/verify.py`；UI／browser startup／Linux runtime 为独立 selections。dirty 开发 App 的 docs revision 为 unknown；干净候选的 Lintel 文档资源指向自己的源码 revision，main 入口标为最新开发说明；独立 Infra Field Guide 使用自己的 main，标为独立指南最新版。不会开放任意 URL 或 shell。

仓库已公开；当前源码的原创功能代码适用 SUL-1.0，原创文档／独立原创图示适用 CC BY-NC-SA 4.0；品牌、Clawd 与未核实素材排除，第三方保留原条款。此前发行包不自动改授许可，具体范围和生效边界见 [LICENSING](../LICENSING.md)。

## 完整目标仍缺少

1. **真实认证与写入者控制：** 共享 profile、Desktop/IDE/service 的完整定位与生命周期；有限 systemd 暂停已接通，其他 supervisor 暂停、重新登录及旧会话续用。当前源码拒绝自动官方注销（`official_logout_scope_unsafe`），旧未执行认证计划必须重新预览；先前主体／状态绑定不构成当前可执行路径。有限 Keychain 字段适配已验证 synthetic 保全和临时库真实 native API，真实客户端账号／ACL 和凭据更新仍须独立验收；CLI 状态不能证明内部 token 世代。当前识别部分 Claude 进程及可访问 manager 的直接 root 绑定服务；明确要求目标写入者先停，不能归属的进程阻止清理。显式 auth status 仅有合成 CLI 证据，不能宣称真实认证或生产注销已验收。
2. **完整外发策略与强约束：** v5 的 27 个字段与逐项编辑已接入；真实客户端入口实效矩阵、macOS Network Extension 签名与权限、Linux namespace；直接 socket、UDP、DNS、NO_PROXY、子进程不能由代理覆盖证明。
3. **远程运行：** 用户级安装／版本绑定已接入候选；Ubuntu 隔离 OpenSSH 已验证安装／丢 ACK 核对／原任务查询／交互 PTY，真实 VM 已完成有限 system-manager 暂停恢复、符合既有条件的 system/user manager 严格 logout 后续跑、原任务完成与 reboot 后核对。setsid 不保证 logout 存活，托管路径也不保证 reboot 续跑；生产 VPS 安装与任务实跑、aarch64 runtime、其他 supervisor 和完整 G03 仍未验收。
4. **浏览器旅程：** 独立 Chromium 临时测试 profile 已完成真实持久安装／onStartup 两阶段清理；仍需正式 Chrome、Edge、Firefox 与 AdsPower 的安装、配对与清理验收。Firefox 独立 CacheStorage、按站点 proxy、容器后台停写、克隆识别和专用 browser 启动仍有缺口。
5. **发行与维护：** App updater 与本地 release／feed／首装资料准备已接通源码，手动开发者 Preview 已发布，签名 updater 未激活；0.1.0 bundle signing 缺陷已由 0.1.1 修复并公开；未公证 Preview 的用户信任确认、干净 Mac 首装／升级与正式签名/公证分层验收。菜单栏、定时漂移、签名规则更新、卸载与性能预算继续保留。
6. **并发与恢复：** 不合作的外部编辑器或已持有文件描述符的 writer 没有 OS 级 CAS；不确定副作用需核对。历史混合状态加密备份不支持自动恢复；新认证清理不再生成凭据恢复备份，未决敏感暂存须核对原任务。会话/记忆迁入不证明可以续聊。

这些是原始完整目标的差距，不是缩小后的新 SPEC。下一关口是正式浏览器／AdsPower 与非开发者安装、真实认证／入口矩阵、生产 VPS 任务验收。隔离 runtime 与合成数据能证明机制，不能替代真实产品场景；现有个人登录和生产服务不作开发 mutation fixture。

本机补充：macOS 26.5.2 arm64 的最终 `353536cc` DMG 已完成空 state 登记、精确三件归档、批准与原 ID 完成、退出重开、错误口令及正确口令读包；独立 packaged CLI inspect/read/list 通过且独立 jobs 为空。合成认证清理一次批准的五步全部 done，但原始结果仍为 partially_completed／partial；仅所选本地来源完成，其他覆盖不据此升级。详见[产品验收](release-readiness-20261114/product-acceptance.md)。后续 App 英文投影／Help 版本文案修复已通过 source 检查及新 QA build，修后 QA App 已补验中英 Help 原生 AX，以及英文版本提示、归档预览和原任务结果三处实际窗口画面；四条归档投影正确，所观察窗口没有文字截断或组件重叠。新合成预览未批准，原两项任务、六份原件及无新密文均已核对；固定 353536cc 包不含这些修复。新版指南离线官网包已从 clean `71f5994` 另行准备并通过真实媒体 site-game-test／site-ui 与 ZIP 逐文件读回；既有 353536cc 冻结离线包范围不变，未部署。
