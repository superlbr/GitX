# GitX 开发进度与 TODO

> 这份台账只留**最近两批的全文** + 可复用的结论。更早的逐批叙述一行一条，全文原样搬进了
> [`docs/process-archive/`](file:///Users/baorong/Developer/superlbr/gitx/docs/process-archive)（精简时逐字节搬的，
> 一行没改；再早的版本也在 `git log -p PROCESS.md` 里）。
> **`docs/process-archive/react-tauri.md`** 写的是 React + Tauri 那一层（2026-10-08 ~ 10-20，那层已删，
> 最后一份代码在提交 `9a3077c`）——它仍然是「哪条判据为什么存在、哪个数字是从哪里量出来的」的记录，
> 捡功能回 egui 时从那儿取源码、照抄判据；里面的 t8y2/dbx、`highlight.js`、vitest、localStorage 是当时的栈。
> **`docs/process-archive/egui-shell.md`** 是 egui 壳第一批到「文件表方框列」那一批的全文。
>
> 每批四段：**决定与依据 / 改了什么 / 判据 + 反向变异表 / 仍然没看到过的**。最后一那段不许省。

## 契约：复刻 SourceTree，「更好」= 性能与功能

> **2026-10-24 更新：这一节的「复刻」已作废。** 用户拍板换成**现代化清爽风**
> （向 GitHub Desktop / Fork 靠：大留白、柔和灰阶、清晰信息层级），力度是「皮肤 + 结构」，
> 布局一起动。视觉基线从「本机 4.2.19 参考图」改为
> [`docs/DESIGN.md`](file:///Users/baorong/Developer/superlbr/gitx/docs/DESIGN.md)；
> `docs/reference/` 那四张截图降级为历史素材（仍受 Atlassian 条款约束，再分发要去掉），
> 不再作为设计锚点。下面 2026-10-20 / 10-21 的拍板文字原样留着，用来看「当时为什么这么定」。

用户拍板（2026-10-20）：「**复刻要求界面完全一样（除了软件名），更好是指要超越 sourcetree，性能/功能**」。

- **布局照抄 + 交互语义照抄**，不是「功能对齐就行」。美观、主题、动效**不在**比较轴上。
- 「更好」收成两条可量的轴：① 性能（大仓库、28 875 行级别的 diff 不卡，每帧的活只跟窗口大小有关）；
  ② 功能（它有的我们都有，再加它做不到的：命令层可被 Agent/MCP 驱动、命令日志回查、作用域搜索）。
- 2026-10-15 的「双左栏合一（删侧栏）」**就此作废**：SourceTree 有一条贯穿全高的左侧大纲栏。
- **2026-10-21 再拍板：复刻是底线，不是天花板**（用户原话「总要比 sourcetree 更好的」）。
  于是分成三条可判的规则，别再拿「完全一致」四个字当挡箭牌：
  ① **不许重排它已有的布局**；② 它**没有**的地方可以自加，但必须在文档里标成「我们的增强」，
  不许写成「补 SourceTree 有的」；③ 它**有**而我们缺的，一律按它的文案与结构照抄。
  按这三条重排本轮的十条诉求：`#34 标题栏合并`、`#35 分支名落点`、`#31 筛选条`、`#38 推送弹窗`、
  `#37 分组项目列表` = ③；`#36 推送/拉取角标` = ②（**注意**：参考图证实「提交」那枚**官方就有**角标，
  所以角标本身不是自加，自加的只是"只留推送/拉取"这个取舍）。
- **不凭印象复刻**：界面事实只有两个来源——本机 4.2.19 应用包（`.nib` + `zh_CN.lproj/Localizable.strings`
  888 条）和 `docs/reference/` 那四张真截图（**Atlassian 专有素材**，再分发必须去掉）。
  逐块的「它有什么 / 我们缺什么」全量对照表在归档里（react-tauri.md「SourceTree 界面对照表」）。
- **读本机应用包的正确姿势**（2026-10-21 摸清，之前一直低估了它能给的）：
  `Localizable.strings` 是 **UTF-16LE**，要 `iconv -f UTF-16 -t UTF-8`；`.nib` 是**目录**
  （两份 keyed archive）。keyed archive **不是** plist：`plutil -convert xml1` 直接拒、
  `ibtool --dump` 这个选项不存在 —— 所以**当年判了「数字拿不到」**。
  2026-10-24 更正：**数值读得出来**，走 `NSNib` 实例化（见下面「逆向本机 SourceTree.app」那节）；
  当年只试了 property list 那条路就下结论，属于「工具不认路，赖目标没给」。
  但**结构与文案拿得到**：把 nib 的字节按 utf-8 / utf-16-le 各解一遍、用正则扫中文串，
  就能读出每张卡上有哪些控件、按钮写什么、单元类叫什么。本轮靠它定了四件事：
  推送弹窗的字段（`GitPushSheet`：推送到仓库：/要推送的分支/本地分支/远程分支/跟踪/全选/推送所有标签/强制推送）、
  筛选条的真身（`FileStatusView2`：仅显示·待定/冲突/未跟踪/已忽略·清除·排序方式·平面列表/单列/多列/树状视图）、
  项目列表带分组在**另一个窗口**（`RepoBrowserWindow`：新建仓库组/全部展开/折叠所有/按名称排序/按类型排序，
  类名 `BookmarkCellView`/`FolderCellView`）、以及**没有 tab**（全二进制搜不到 tab 相关类）。
  唯一翻车的地方：**「搜不到字符串」不等于「没有」**——`badge` 只在偏好设置里命中，我就判了
  「工具栏没有角标」，而参考图上「提交」图标明明白白挂着「24」的蓝角标。见 #34 那节。

### 复刻规格：SourceTree 主窗口实测几何（证据 = 真截图 `docs/reference/sourcetree-4.2.19-repo-window.png`）

1050×545 逻辑 pt @2x，聚焦窗口的选中蓝 `(41,98,217)`。下面每条都能在图上指认。

**几何**
- 侧栏右边界 x=282 → **141 pt**，从工具栏下方一直贯到底。
- 工具栏带 y≈0..110 → **55 pt**（含红绿灯与「gitx (Git)」标题）；其下内容筛选条约 40pt。
  **2026-10-21 重量：这条带是 52pt，不是 55。** 两张参考图逐行扫底色都是
  `244,249,246` 从 y=0 到 y=51、y=52 一条 `202,206,203` 分隔线、y=53 起换 `240,244,241`（筛选条带）。
  55 是把分隔线和它下面两三个像素一起算进去了。同批量出的三个数，#34 全用上了：
  **红绿灯** = 三枚 12pt 圆，x 20..32 / 40..52 / 60..72（右沿 **72**）、y 20..32；
  **仓库名左沿 = 91.5**（红绿灯右沿 +19.5）；**最右一枚按钮右沿 1099 / 窗口 1120 → 右边距 21**。
  → 这三条把「顶栏」的真实结构钉死了：**那一行就是 macOS 标题栏本身**，
  我们之前在它下面又画一条带，等于顶上白占 28~32pt，而且仓库名排在 x=9 —— 正被红绿灯压住。
- 日志列边线 x **198 / 275 / 739 / 929** → 图表 **57**、提交 **77**、作者 **190**、日期 **121**，列内缩 **5pt**。
- 数据行行距 **26pt**（中心 130→156→182→210），表头那条 **24pt**（比数据行矮 2），表头**有** 1pt 竖线。
- 第 0 道圆点中心 = 图列左缘 **+22.75**；`LANE_W = 12` **是估的**（手上所有样本只有一道有东西）。
- 日志带 / 底部带分界 y≈600 → **300 pt = 窗口高的 55%**；底部竖分界 x≈1152 → 文件列表 **435 pt**、差异 **474 pt**。
- 差异区顶栏带 **(236,236,236) 高 30pt**，色块离带左缘 **8pt**、**14×14**；改动 (238,197,91)、重命名 (163,115,122)、未跟踪 (101,73,129)。
- hunk 头右端两枚按钮 **55×15**、中间 9、离右缘 9；hunk 那条带在参考图里是 **29pt 双倍行高**。
- 文件表列（从面板左缘 141 起算）：分类行方框 **+8**、**13.5 见方**、标签离框 **7**；
  文件行方框 **+25**、状态图标 **+47**（13.5 见方）、文件名 **+68**、行末「⋯」x 519..534.5。文件行距量到 **27**（**未采纳**，`ROW_H=26` 与日志共用）。
  **2026-10-21 重量 + 拍板**：实测是 8 / **24** / 47 / **67.5**（方框 x 149、165，图标 188，名字 208.5），
  旧记录那三个数是四舍五入来的；文件表**画出来的**一直正是这三档（旧判据绿的）。
  用户「内容往左移动一点」→ 文件行那三档各减 8（**17 / 39 / 60**），分类行留在 +8。
  这条是**偏离 SourceTree 的自加调整**，见 #39 那节。
- 日志字色：普通 (38,38,38)、虚拟行 (33,33,33)；侧栏文字列左缘 **x=41**（四组标签同列）、图标格 18..38（线描 (69,81,108)）、
  分类行距 **47pt**、「工作区」30pt、子项 26pt、选中灰药丸 x 10..129.5 高 26 圆角 ~5 底色 (204,208,205)、当前分支蓝点圆心 x 29.5 直径 7 (36,93,184)。
- 勾上的蓝中心 (71,141,247)；**未勾选的方框两张参考图里一枚都没有**，`CHK_EDGE` (190,190,190) 是估的。

**结构事实（比几何更要命）**
> 这条标题原来写的是「从 nib 字符串读不出来」。2026-10-21 更正：**结构读得出来**（把 keyed archive
> 按 utf-8 / utf-16-le 各解一遍扫中文，控件与按钮文案全在），**数字读不出来**（keyed archive 不是
> plist，`plutil` 拒、`ibtool --dump` 不存在）。下面这些是当年靠眼睛看出来的，现在有了第二条路
> （**2026-10-24 再更正：数字也读得出来**，把 nib 用 `NSNib` 实例化后问 frame —— 见「逆向本机
> SourceTree.app」那一节；当时是工具不认路，不是 nib 没给）。
1. **没有「工作区 / 历史」两个 tab**：就一页，上面日志、下面文件+差异；选虚拟行「Uncommitted changes」= 工作区，
   选某个提交 = 那个提交的改动。这一度是最大结构性差异，egui 版已按它做。
2. 虚拟行常驻日志第一行，提交列与作者列都是 `*`，日期本地化（「今天 12:08」），选中整行蓝底白字。
3. 侧栏是**大纲**：`WORKSPACE`（灰字 + 显示器图标）下挂 文件状态 / 历史 / 搜索，再往下 分支 / 标签 / 远端 / 已贮藏 /
   子模块 / 子树 各自成组，**最底一条「筛选器」输入框**（不是顶部搜索）。
4. 工具栏是**图标在上、中文在下**的竖按钮，右对齐 11 枚：提交 / 拉取 / 推送 / 抓取 / 分支 / 合并 / 贮藏 /
   显示远程服务器 / 在 Finder 中显示 / 终端 / 设置；左侧只有「仓库名 (Git)」标题。
   **左侧那个标题右边还跟着当前分支**（真窗口里 SourceTree 自己就显示成「comic (Git)  main」这一串），
   所以 #35 要的"分支名挪到仓库名之后"是**它本来就有**的位置。
   **而且「提交」图标左上角挂着一枚蓝色数字角标**（参考图上读数是 24，实测蓝像素包围盒
   x 527.5..543.5 / y 10.5..27.5，正好压在图标左上）—— 角标是**官方有的**，
   别信「strings 里搜不到 badge 所以没有」那种推理（见上一节最后一条）。
5. 文件列表分组标题自带**复选框**（整组一键切换），列表上方一条「待定的文件, 已依照路径排序」下拉 + 视图模式图标 + 「⋯」。
6. 差异区顶栏 = 图标 + 文件名 + 「…」；**灰带下面第一行就是 hunk 那条带**
   （2026-10-21 逐行数出来的：灰带 (236,236,236) 止于 y=368pt，y=368..396 已是 (240,244,241)）——
   `diff --git` / `index` / `---` / `+++` 这些 git 的文件头**一行都不画**，
   `git show` 自带的 `commit` / `Author:` / `Date:` / 提交说明也不画（核心层 `--format=` 掐掉）。
   hunk 头「块 1： 行 8-14」（**只报旧侧一个区间**），
   右侧 **暂存区块 / 放弃区块**（已暂存那格换成「取消暂存区块」且没有放弃那枚），行号两列，增删整行淡红/淡绿底。
7. 书签是**另一个窗口**：本地/远端/新建 三段 + 「过滤仓库」+ 按文件夹分组的树（头像 + 仓库名 + 分支芯片）。
   → 我们的 tab 条 24pt **没有参考依据**，是自己定的。

**它有一整块我们还没碰的**：git flow 全套、submodule + subtree、内置三向合并、LFS track/初始化、
Create/Apply Patch、Custom Actions、Move/Revert to Revision、冲突 Mark Resolved / Using Mine·Theirs、
作用域搜索面板、命令历史窗口（每条 git 的 argv/stdout/耗时）、CreatePullRequest / CreateRemoteRepo / Pipelines、
内置 SSH 密钥、WelcomeWizard、RepoSettings/Preferences、ArchiveSheet。
工作区页另有**六种模板**（Tree / Flat 单列 / Flat 多列 × No staging / Split view staging / Fluid staging，
两个正交维度可选），历史页有图遍历开关（仅首个父级 / 所有父级 / 所有分支）与「隐藏远程分支」这类显示过滤。

**仍然没量过的**：`Fluid staging` 的交互、`Split view staging` 是上下还是左右、各右键菜单的项序与图标、
深色模式、搜索面板作用域条、四个下拉各自的选项、窗口宽度 ≠ 1050 时的行为、侧栏滚动后的样子。

## 技术栈与门禁（2026-10-20 起）

- 核心 `gitcraft-core`：纯 Rust，git CLI（不用 libgit2）+ SQLite（`rusqlite`），**零 UI 依赖**。
- 界面 `gitcraft-app`：egui 0.37 / eframe，直连核心、**没有 IPC 那一跳**，自带一份 CJK 字体（不入库，见 README）。
- 判据：`gitcraft-core` 83 例 + `gitcraft-app` 90 例（无头，不需要屏幕），四条门禁串在
  [`scripts/gates.sh`](file:///Users/baorong/Developer/superlbr/gitx/scripts/gates.sh)；
  第四条是 `scripts/license-audit.sh`（许可证与素材审计，本地和 CI 调同一份实现）。
- **egui 构建零警告是门禁**：任何 warning（含弃用 API）都算失败。
- 窄门禁：`cd gitcraft-app && cargo test geometry_tests::<名字> -- --exact`（**必须带模块路径**，
  只给叶子名字匹配到 0 条 = 假绿）。整批改完再统一跑一次全量。
- 一次性探针（`uiprobe/`、临时调试例）跑完就删，结论写进本台账。
- **#25 那次真窗口目视已经补做**（2026-10-21 下午，用户截图 4 张：GitCraft 弹层打开 / SourceTree 参考 /
  文件状态 / 拉窄）。逐条缺陷已经分流到上面「任务单上欠的」和 #30 那节，不再有单独的待办；
  截图本身不在库里（`~/Downloads`，跑完就没了）——**这份台账里记的是量到的结论，图没了也就没了**，
  下次要复核得重新截。

---

## 累计的 egui 0.37 / 无头脚手架事实（下次别再猜）

**渲染与样式**
- `Context::default()` 是 **Dark**；只改 `Visuals::light()` 会静默失效 → 必须 `ctx.set_theme(Theme::Light)`。
- **新建的 `Context` 第一遍不画 `Order::Foreground` 层**（纯 egui 两三行复现过，与本项目无关）。模态卡就画在那一层，
  所以凡在卡上定位文字的助手都得先空跑一遍（harness 里的 `warm` / `warm_frame` / `click_warm`）。
  面板那一遍正常 → **只测遮罩会假绿**（那一遍卡根本没画，却以为是遮罩挡住了）。
- egui 把已注册 Area 的**整层透明度乘一遍**（`containers/area.rs:706` `ui.multiply_opacity`）：
  `Color32::from_black_alpha(80)` 实际落成 alpha 19。遮罩判据只能问「全屏 + 黑 + 0<alpha<255」，别钉死数字。
- 1pt 线落在半像素上会被抗锯齿摊开 → 实拍图上找不到我们的表头竖线；那种判据只能在 `Shape::LineSegment` 层。
- `RichText::strong()` 没带 Bold face 时只改颜色不改字面（Bold 至今没有）。
- 字体：eframe 默认 feature 含 `system_fonts`，**一个字体都不注册也能出中文和 emoji**（推翻 10-16 的论据），
  但兜底按字符零敲碎打——同一个窗口里 U+FF1A 全角冒号在 Proportional 家族是豆腐块、Monospace 正常，
  所以产品必须自带全覆盖 CJK。`.ttc` 是字体集合，ab_glyph 解析不了，只收单面 TTF/OTF。
  字体解析失败 / face index 越界 → panic 落在不可 unwind 的闭包里 → **进程 abort**
  （`family.rs:51`、`font_definitions.rs:249`），注册链里只放成功的面、缺文件降级。
  `PingFang.ttc` 在 macOS 27 不在 `/System/Library/Fonts/`，按 `PrivateFrameworks/.../PingFangUI.ttc` 注册
  能加载、认 CJK 码位但**画出来是空白**（比豆腐块更糟，不触发回退）→ 别按路径吃 PingFang。
  缺字体时 `.notdef` 的 advance 正好是 **0.5×字号**，所以按宽度下的断言在没字体的机器上量的是产品里看不到的字体。
- 箭头字形：`▾`(U+25BE) **不在**这条字体链里，画出来是豆腐块——不是「不好看」，那个字直接没了。
  实测有的：`▼ ˇ ↓ ﹀ ⤵ ▲ △`（外壳用 `▼`）。缺字形由 `every_rune_the_shell_paints_has_a_glyph` 用**它自己的 FontId**
  逐字查出来（`fonts_mut(|f| f.has_glyph(..))`）——先跑一帧才能查字体（`Context::run` 之前报「No fonts available」）。
- macOS 拼音：egui 0.37 的 IME 是一等公民（`ImeEvent::Preedit/Commit`、`Visuals.ime_composition`、
  `set_ime_cursor_area`），脚本注入的合成态实测正确；**真人打拼音那一半至今没结案**（辅助功能权限没开）。

**布局与交互**
- `Ui::put` = `scope_builder(max_rect, Layout::centered_and_justified)`（`ui.rs:1691`）：**不是靠左的**，
  短文字居中、带空格的长文字两端对齐。靠左走 `UiBuilder::new().max_rect(r)` + `Layout::left_to_right`（本层的 `put_left`）。
- `scope_dyn`（`ui.rs:2338`）按**子 ui 的 min_rect** 推进父游标 → `Ui::put` 把游标倒回行中间，
  而 `show_rows` 用 `cursor.min.y / row_height` 反解可见区间，几千行下来彻底对不上。
  → 每行画完补 `fix_pitch`（公开的 `Ui::advance_cursor_after_rect`，`ui.rs:1389`）。
- `Interaction::selectable_labels` 默认 **true**（`style.rs:1599`）：可选文字的 `Label` 自己叠 `Sense::click_and_drag()`
  并把光标设成 `Text`，压在整行 `Sense::click()` 上面 → **鼠标落在文字上点不中**，落在空白才中。
  `Label::selectable` 只管拖选、≠ 选中样式；0.37 没有 `Label::selected`，选中态自己铺底；`Sense::hover()` 的 `clicked()` 恒 false。
- 滚轮的下一帧就点，整个点击会丢：松开那帧在注册表里找不到按下的 Id，`potential_click_id` 直接清空
  （`interaction.rs:117-123`）。`show_rows` 的槽位 Id 跨帧不稳（`skip_ahead_auto_ids`，`scroll_area.rs:1113`，
  **成因未读通**）→ 行的 Id 由「这一行代表哪条提交」`push_id` 发。
- `max_click_duration` 默认 0.8s，超时转成拖拽 → `style()` 放到 3.0（这个值是我定的，无参考依据）。
- `ScrollArea` 只把滚轮给**指针悬停的那一块**（`scroll_area.rs:1324`）；一次离散滚轮事件被**摊平到后面几帧**
  （`wheel_state.rs`，`SCROLL_ACTION_TIMEOUT` 150ms），`smooth_scroll_delta` 逐帧衰减 → 无头喂滚动要
  每帧带 `PointerMoved`、往前推 `RawInput.time`、跑够帧数（40 帧才落满 52pt）。
- `Frame::side_top_panel` 自带 8×2 内边距（把文件表整体右移 8pt）→ 显式 `Frame::NONE`。
  全局 `interact_size.y = ROW_H` 会**漏进**侧栏底部那个输入框 → `SIDE_FILTER_H = 4 + ROW_H`。
- `Ui::menu_button`（`ui.rs:4050`）自己 new 一枚**默认尺寸**的 `Button` → 链上的 `.small()` 静默丢了。
  要带控件样式的菜单按钮走 `egui::containers::menu::MenuButton::from_button(button).ui(ui, content)`
  （`menu.rs:394`/`417`），它返回 `(Response, Option<InnerResponse<R>>)`；那对返回值没东西要接，
  点中了哪一项自己记在闭包捕获的变量上。
- `PopupCloseBehavior` 默认就是 `CloseOnClick`（`menu.rs:268`）→ 点完自己收，不需要 `ui.close()`。
- 弹出菜单、模态卡这一类 `Popup`（含 `Popup::menu`）都挂在 **`Order::Foreground`**（`popup.rs:148`）
  → 弹层上的文字要下一帧才数得到（harness 里 `click_warm` 那一遍，`popup_pick` 也空跑一次）。
- `FullOutput.shapes` 是 `ClippedShape`，**只有 `clip_rect`、没有 `order`** → 无头想按层筛形状筛不了，
  只能按几何认领（「在按钮下方 + x 落在日志带里 + 取最靠上的」）。
- `egui::Button` 的高度由 `spacing.button_padding` 说了算（10.5 号字撑出 19pt），钉不到 15pt
  → 只能自己画：`layout_no_wrap` + `rect_filled` + `rect_stroke` + `galley` + `allocate_rect`。
- `Ui::fonts(|f| …)` 给的 `&FontsView`，里面 `layout*` 要 `&mut self`；`Painter::layout_no_wrap` 是 `&self` → 量字宽走 painter。
- `Id::new` 在 0.37 **已弃用**（零警告门禁会红）→ `Id::unique`/`IdSalt`，或 `ui.allocate_rect(rect, Sense::click())` 走 auto id。
- `Rect + Vec2` 在 0.37 没实现 → `galley.rect.translate(pos.to_vec2())`。
- `Context::viewport_rect()` **存在**（`context.rs:3420`）；`InputState` 默认 10000×10000（`input_state/mod.rs:347`），
  `begin_pass` 会从 `RawInput::screen_rect` 覆写它（`:387`）。
- `FullOutput.shapes` 是 `ClippedShape`（`epaint-0.37.0/src/lib.rs:128`），**没有 `order`/`pass` 可筛**，
  但**有 `clip_rect`**：ScrollArea 把滚出界外的行**剪掉但形状照发**。所以数文字有两个口径，
  必须分开用——`all_text_rects`（未裁，看「这一格排版排到哪」）与 `visible_texts`（交集后，看「屏幕上有没有」）。
  拿未裁的矩形去求「压住」= 把剪掉的行当成撞车的行（本批第一版就这么误判过一次，见 #30）。
- 反向也成立：`cut_texts` 判「这帧确实溢出了」时**只算被切掉一部分的**（交集非负矩形）。
  整块在界外的行交集是**负矩形**、高度能到 -800，任何宽松的阈值都会被它蒙混过关 = 假证据。
- 暂存带是 `Panel::bottom("staging").default_size(STAGING_H)`：**带高写死 245**，所以带内的排版和
  窗口高度**无关**（545 / 656 / 900 量到同一组相对矩形，只是整带往下挪）。窗口高度真正会动的只有
  「带被压到 245 以下」那一档（高 < 55+24+245=324 时 `Panel::bottom` 被夹扁）。
- 窗口**宽度**才是撞车的那一维：无头扫 500→1050，**770 起 0 处重叠，765 起顶栏胶囊压 ⊕（1.9pt），
  755 起日志作者列压进描述列（11.9pt）**。修法不是重排提交框，是给窗口一条地板 `MIN_W/MIN_H`。
- 布局系统给不了「标签左缘 = 面板 x=41」这种约束（滚动区、内边距、item 间距每层都会挪它）→
  侧栏自己排行：`allocate_exact_size` + 绝对坐标，`CollapsingHeader` 撤掉。
- 行与行**没有死带**（26pt 一格接得上）；一行右端 14pt 归竖滚动条，点不中。

**无头 harness**
- 一帧 = `Context::run_ui` + `root_ui`，不必伪造 `eframe::Frame`；`RawInput.screen_rect` 就是内容区 1050×545。
- `FullOutput` **drop 前必须 `out.textures_delta.clear()`**，否则 epaint `textures.rs:333` 的 `debug_assert!` 崩
  （「Dropped TexturesDelta with 1 unapplied deltas」）。
- 焦点在 `Context` 的 memory 里 → 点击与敲字**必须共用同一个 Context**；`raw_input` 里 `focused: true` 不承重（改 false 一条都不红）。
- 修饰键：`InputState.modifiers` **只由 `Event::ModifiersChanged` 更新**（`input_state/mod.rs:434`），
  键盘事件自带的那份不看。真窗口 winit 先发修饰键，所以人手没问题、**是无头测试在骗自己**。
- 输入法上屏那一刻控件收到的是 `Event::Text`，所以 `type_into` 先点出焦点再发 `Text`。
- 每个 `frame()` 新建 Context 要重新解析 8.3MB 字体：无头每帧 +8.6ms（真窗口一进程只解析一次）。
  `style(ctx)` 第一行就 `fonts::install(ctx)`，让窗口与无头共用同一条装配路径。
- `locate()` 按 `starts_with` 认文字、取**第一个**命中 → 往界面加文案前先想「这串字在帧里唯一吗」。
  撞过三次：「添加」被「添加仓库」抢走（确认按钮改叫「打开」）；模态卡 detail 行「目标目录填相对路径按主目录算」抢在输入框前面；
  **侧栏先于日志带落笔**，于是 `locate("所有分支")` 这类操作条助手会命中侧栏里同名的分支行。
- 操作条上的弹出按钮一律用 `popup_pick(app, 按钮前缀, 菜单项)` 点：找按钮和找菜单项都加  `center().x > SIDEBAR_W + 1.0`，菜单项只认**按钮下方 4pt 以上**、精确同文、取最靠上那块。
  弹层在 Foreground 层，所以中间空跑一帧再数——那一帧就是 `every_rune…` 之外唯一能见到菜单文字的地方。
- `scratch_repo(tag)` 的目录名是 `pid + tag`，**每条判据一个 tag**，撞车会互相 `remove_dir_all`。
- `pump` 必须等**应用状态**（`staged_in_app`、`snap.*`、`repos`），不能等 git 状态：
  索引在 worker 回快照之前就先变，等到的那帧 `Snapshot` 还是旧的，第二下点在一行已经不存在的行上。
- 高负载下的偶发红要认出来：并行跑全量时 600 帧泵不够，是 CPU 让给了别的测试，单跑必过。
- 机器上没有 PIL/numpy，量参考图走 `uiprobe/pngprobe.py`（stdlib 解 PNG：IHDR/IDAT + 五种 scanline filter）。

---

## 逆向本机 SourceTree.app：怎么读、读到的是什么

只用于**量文案和确认交互语义**，不抄资源、不抄代码（许可边界见 #18 那批）。三条踩过的坑：

- `Contents/Resources/zh_CN.lproj/Localizable.strings` 是 **UTF-16LE**（2699 行）。直接 `grep` 一个都搜不到，
  先 `iconv -f UTF-16 -t UTF-8`。文案键是现成的语义对照表（`LogBranchesAll`/`LogAncestorOrder`/`StageHunk`…）。
- `.nib` **是目录**，里面才是 `keyedobjects-101500.nib` / `keyedobjects-110000.nib`。
  `strings -a LogView.nib` 报 「can't map file (Invalid argument)」不是权限问题，是指到了目录。
- keyed archive **不是 property list**，`plutil -convert xml1` 直接拒绝。早先据此写过「nib 只能读到
  outlet 名和类名、读不到数值」——**那条已经作废**：数值实例化之后读得出来。
  工具在 `/tmp/nibwork/main.swift`（Swift + AppKit，一次性，不入库），要点三条：
  `NSNib(nibData:bundle:)` → `instantiate(withOwner: Stub(), topLevelObjects:&top)`，然后递归问对象 ——
  `NSWindow.contentRect(forFrameRect:)` 给内容区尺寸，`NSView.frame` 给每一格，
  `NSPopUpButton.menu?.items` 给菜单文案与顺序，`NSTableView.rowHeight` / `NSTableColumn.(title,width)`
  给表格（推送卡那四列 38/186/260/43 与行高 16 就是这么来的）。
  ① owner 必须传一个**对未定义键安静返回 nil** 的对象（`Stub` + `method_setImplementation` 掉
  `valueForUndefinedKey:`/`setValue:forUndefinedKey:`）：nib 里绑到缺失类的对象否则会抛异常，
  而我们只要布局、不要绑定值。
  ② NSWindow 原点在**左下**，换算成我们的「距内容区顶边」要 `顶 = 内容高 − y − 高`。
  ③ `contentRect` 给的那个数**已经**扣掉了标题栏，别再减 32——设置卡早先按 409 摆就是把 441 又减了一遍。
  没读的一格也记在这儿：`contentMinSize`（窗口最小尺寸）工具没问过，#30 那两个数仍是参考图量的。

---

## 判据方法论：上面这些「绿」是假的

每条新判据必须**反向变异**验一遍（改坏 → 只该红的那条红）。改一次跑一次，还原走 `/tmp` 快照 + `cmp`，不用 `git checkout`。

1. **常量跟自己比**：断言写 `near(r.width(), HUNK_BTN_W)`，把常量 55 改 60 两头一起挪 → 恒绿。
   判据里钉**绝对字面量**，另开一条去钉常量的出处（哪张图、哪段 y）。两层不冗余。
2. **「A 不压住 B」必须连 A 的尺寸一起钉**：旧写法把整行吃掉时后面的控件被推走，「不重叠」照样成立。
3. **整带阈值会淹掉细特征**：1pt 宽、16pt 高的浅灰竖线在 24pt 带里求平均，过不了阈值 = 「不存在」。错在探针，不在图。
4. **探针看不见空心**：`rects()` 按「底色非透明」筛，空心方框的描边改了也全绿 → 补 `stroked()`（fill 透明 + stroke 非透明 + 圆角非 0）。
5. **删掉也不红的两样东西要分清**：可能是**死代码**（`file_row` 里 `&& !toggled` 那类，0.37 的命中裁决早就把点击只给面积小的那枚）
   —— 删代码，不是补判据；也可能是**契约锁**（`is_repo` 复核、`git::push` 签名里没有 `node` 这一位、
   `clear_msg_on_load` 只挡不经 `act` 的那次 `Loaded`）—— 就地写明它是契约锁而不是判别门。
6. **数「画了几个形状」测不出虚拟化**：egui 在细分阶段按 `clip_rect` 剪掉屏外形状，关掉虚拟化照样绿；
   必须数**行闭包真的跑了几次**（`ROWS_PAINTED`，thread_local `Cell`）。图元的认领同理：按 x 窗口筛会把侧栏分隔线
   算成图元（改成按**车道颜色**认领），计数器必须是 thread_local（全局 `AtomicUsize` 被并行夹具污染）。
7. **整组文案的数法不能退回逐词 `contains`**：漏红过一次（多长出的两枚按钮只有「sort 后整体比对」那条看得见）。
8. **界面类判据优先端到端**：假快照骗不了真 git（amend 位改 `true` → 端到端四条全红，而只钉「界面上出现了什么」的一条都没红）。
9. **法律文本没有机器可判的正确性**：素材审计判的是「字串在不在」，把条款换成反义照样绿；只能靠人读。
   `grep -F` 认整行，排版换行会让断言恒红（第一次写完就是这样红的，改的是排版不是判据）。
10. **求交叠必须用裁剪后的矩形，反证「溢出」必须只算切掉一半的**：本批第一次扫尺寸矩阵拿未裁的
    `galley.rect` 求交，报「文件行压住提交框」——那些行整块被 ScrollArea 剪在带里，屏幕上一个像素都没有。
    反过来 `cut_texts` 用「交集比原矩形矮」当溢出证据时，**整块在界外的负矩形**（高可到 -800）会让任何
    阈值都成立 = 假证据；必须 `!v.is_negative()` 先排掉。两条都在变异表里红过。
11. **「窗口约束」这类判据读不到画布，只能读配置对象**：把 `ViewportBuilder` 那条链拆成 `viewport()` 函数，
    判据读它的公开字段（`min_inner_size`/`inner_size`）。否则「加了地板」这件事删掉也不会红。
12. **夹具必须让被测的几档两两有区别**：五档「推送行为」对着两条分支的夹具，上流/简单/当前三档
    算出的勾选完全相同——把 `Simple` 写成 `upstream.is_some()` 改坏后**全绿**。这不是判据写得不对，
    是**样本不够**：加两条分支（上游不同名的、上游同名但非当前的）让五档结果互不相同，变异当场红。
    第 2 条讲的是一个控件吃掉另一个，这一条讲的是**夹具太瘦，几档挤在同一结果上**。
13. **一个值有两条出口，判据得两条都问**：`PushBehavior` 显示走 `label()`→`index()`，落库走 `key()`。
    只读 `app.push_behavior` 与 `Prefs::load` 的话，把 `from_index` 里「简单/当前」两项互换
    （界面念错、存的还对）**不会红**。补一条「那一格要把选中的这一档念回来」。

---

## 还没接上的 / 已知缺口

**任务单上欠的**
- **#26** 文件行末那枚「⋯」弹层（现在用分类行头的「放弃整组」临时顶着，判据钉的是那枚的文字）。
- **「紧凑视图」要按两态接**：strings 里 `LogCompactView`=紧凑视图 / `LogExtendedView`=扩展视图，
  它**不是**「还没接的一枚按钮」，是有的第二层 → 该带箭头（现在 `only_the_three_switches_carry_an_arrow`
  钉的是「不带箭头」，#31 一起翻）。
- **「所有分支」这一档 = 不给 git 传 rev**（走 HEAD 那一条线）——**#31 已闭**：现在是三档
  （`所有分支` 传 `--all` / `当前分支` 不传 / 具体分支传位置参数），核心层用 `git::Scope`
  枚举而不是「rev + 布尔」。**没结案的还剩一条**：SourceTree 开仓默认落在哪一档。
  2026-10-24 拿 `NSNib` 实例化复核过：`FileStatusView2.nib` / `LogView.nib` 里**没有**
  带「所有分支/当前分支」那几项的菜单，那枚按钮的列表是代码按当前仓库现搭的，
  所以 nib 这条路到这儿确实取不到默认值（不是「工具读不出数值」，那一条已经作废，见上面那节）；
  我们按「不动现状」取了 `当前分支`。
- **文案与 strings 对不上的**（#31/#32）：**排序那档、路径排序那行、跳转框 hint 已在 #31 逐字抄过**
  （按日期排序 / 待定的文件, 已依照路径排序 / 转到Commit的SHA-1）。hunk 头与区块文案早就对上了
  （`块 %d ： 行 %d-%d` = strings 的 `SummaryTextHunkSameLines`，`暂存区块 / 取消暂存区块 /
  放弃区块` 见 #22 那批）。**还剩**：领先落后那两枚的**呈现位置**没对过参考图；
  侧栏还有**子模块**、**子树**两组（我们的侧栏没有）；
  「反向排序」那一档（官方 `已依照路径 (反向) 排序`）我们**只做正向**，等真接反向时再抄那条。
  **「侧栏没有折叠三角/计数」这条结论只对着那张参考截图**，不代表 SourceTree 全部——`#32` 会连这条一起复核。
- **还没量到的**：`LogFollowFirst`=仅首个父级 / `LogAllParents`=所有父级 —— 一个我们完全没有的
  图遍历维度；提交图标上的**暂存数角标**；`upstream/HEAD` 那枚药丸。

**功能面**：设置卡只接了「通用 / 关于」两页（其余六页一张空壳比没有更糟，见 `PrefPage`）、
网络远端的 push/pull 判据（本地裸仓库的端到端已有）、命令层 + 命令面板（⌘K 那半在 egui 版还没搬）、
多选、拖拽与「扫描文件夹」入口、深色模式、
（原生目录选择器**已接**：`rfd` + `Dialog::PickFolder`，见「右键归档 + 原生选目录面板」那一节）、
按**行**暂存（`line.hunk` 已经给每一行留了值）、
`COL_GRAPH` 超过 4 道目前是 **assert 报错**（没做列宽自适应）、`--depth`/bare/submodule、
克隆进度与 stderr 流式（现在只有结果一条 note）、`.gitignore` 编辑器、`--no-verify` / `-S` 签名、
上面「它有一整块」那一段里的全部。
对照表里这几条现在只是**文档**、没有判据：窄列路径省略换头部、
UI 不许出现 emoji、提交行高度只有一个来源、没有上游时绝不显示 `↑0 ↓0`、push 实参里不得出现加速节点串。

**几何/视觉待复核**：`NO_W = 30`（行号栏）**没有参考图依据**，只出现在 `diff_lines_share_one_left_edge` 的右缘计算里；
`NOTE_W = 240` 是算出来的预算不是量的；`TAB_H = 24`、`COMMIT_H = 96`、`PICK_BG` 同样无参考；
文件行距量到 27 未采纳；hunk 带 15pt 而参考图 29pt（`show_rows` 只认统一行距，等按行虚拟化一起换）；
当前文件那枚灰带没分「窗口有没有焦点」（SourceTree 失焦灰 (220,220,220)、有焦点蓝 (0,100,225)）；
虚拟行未选中时的背景仍未定（分不清 (220,220,220) 是失焦选中还是常驻灰带）；
侧栏图标「像不像」没有判据（`icon_ink` 只判那格里有墨）；「工作区」参考图里是没翻译的大写 WORKSPACE，我们译了。

**规矩 / 安全**
- `Action::Discard` **不在** `needs_confirm` 里，菜单里点「放弃」不弹卡（和已有的按钮/复选框一致，是刻意的）；
  「放弃区块」用的是两击内联确认，不是模态卡。
- 克隆/推送的地址目前**走 argv**，凭据内嵌在 URL 里会进进程表和 git 输出。应当改成走凭据 helper —— 已知缺口。
- 测试**不连真远端**、不假设本机存在某个仓库；只用临时仓库。字体不入库，CI 上没有那份 8.3MB 字体
  （workflow 只打警告不失败）——装了字体的绿和没装字体的绿不是同一种绿。

---

## 批次台账（一行一批；全文在归档）

### React + Tauri 那一层 → [`docs/process-archive/react-tauri.md`](file:///Users/baorong/Developer/superlbr/gitx/docs/process-archive/react-tauri.md)

- 布局与结构、差异视图（unified diff 分组、按扩展名高亮、词级 diff）、GitHub 加速克隆（节点探测 + 克隆后 origin 改回真地址）
- 参照 dbx 的交互优化：`ConfirmDialog` + `requestConfirm()`、`ContextMenu`（仓库/提交/文件/分支/贮藏）、稳定色点、⌘Enter 提交、`reveal_path`
- 键盘优先体系：`src/shortcuts.ts` 命令表 + 可覆盖键位（两段式 chord `g h`，800ms 超时）
- UX 重构（左右分栏 + 行首复选框）、文件溯源 FileHistory 分栏弹窗、amend 改写提交信息、快捷键总开关、Provider 插件机制、更新检查（直连 Releases）
- SourceTree 风格布局（分组导航 + 分支三 tab + 底部状态栏 + 标签页恢复）、环境一体化（拖拽/预览/扫描/SSH/git 引导/LFS/分组）
- 中文正确性包、国内网络闭环、顶栏合并进原生标题栏、WebView 性能三刀
- `window.prompt` 在真实窗口里从来不通 → 自建输入弹窗；渲染兜底 `ErrorBoundary`（崩屏不等于白屏）
- 视觉打磨第一~四批（真截图驱动）、历史页改版 + 仓库标签页、「点提交 → 整屏空白」缺陷、按路径筛选没反应、
  push 报 `missing required key setUpstream`、应用图标、P0 三刀、默认亮色 + 双左栏合一（**已被 10-20 复刻拍板作废**）
- 框架评估（egui/eframe 那条：结论「不换」，理由后来被 spike 换掉一半）+ **Spike 结果：两条判据实测**
  （`src/ui/fonts.rs:5` 的注释仍指向这一节；`uiprobe/` 已于 2026-10-21 按本台账「跑完就删」
  的惯例删除，结论都在这一节里）
- 项目更名 GitX → gitCraft：显示层 `GitCraft`、标识符小写 `gitcraft`、工作区目录 `~/Developer/superlbr/gitx` 不动；
  顺带量到两条存储事实（SQLite 按 bundle id 分家、WKWebView 的 localStorage 按**可执行文件名**分家）
- 命令层 `src/commands.ts`（76 条、`runCommand` 单一入口、破坏性确认收进这一层、覆盖率闸门）+ 命令面板 UI（⌘K，两阶段选目标）

### egui 壳第一批 → 「文件表方框列」 → [`docs/process-archive/egui-shell.md`](file:///Users/baorong/Developer/superlbr/gitx/docs/process-archive/egui-shell.md)

- **egui 壳落地**：eframe 0.37 直连核心、无 IPC、四块带按实测几何摆、日志与差异 `show_rows` 虚拟化；
  几何门禁换成不依赖屏幕的形式，当场抓出 4 个真 bug（主题只改 Light、工具栏撑到 74pt、侧栏筛选器被挤出窗口、`side_top_panel` 内边距右移 8pt）
- **CJK 字体落地**：`raw.githubusercontent` ~1KB/s 且反复截断（截断的 sfnt 会让 epaint abort 进程），换 jsDelivr 一次拿全 8 331 336 字节；
  `fonts.rs::complete()` 校表目录；字体不入库，`OFL.txt` 入库
- **「面板里有真数据」变成断言**：行距钉死、`fix_pitch`、虚拟化靠 `ROWS_PAINTED` 数、真实仓库那条端到端（等 17 帧，中间每帧都画得出东西）
- **49pt 空列填上提交图**：Rust 版 `layout_graph` 会**释放车道**（`src/graph.ts` 从不释放，历史越翻越宽）；
  拓扑排序只差 `--topo-order` 一个 flag（有条 argv 逐字节判据）；`click_text` 进 harness
- **按下提交按钮真仓库多一条提交**：5 条端到端 + 8 次变异；查实 ⌘Enter 的修饰键来源、`clear_msg_on_load` 是契约锁、ctrl 半边原本没判据
- **日志四列与差异正文改成齐左**：`Ui::put` 居中/两端对齐 → `put_left`；新增 `text_rect` 系列
  （**此前没有任何一条量过对齐**，四列全右对齐时 23 例照样全绿）；顺带发现无头帧一直在用产品里看不到的字体
- **删 Tauri 之前先补「添加仓库」**：3 条判据 + `find_repo_root`/`is_repo` 那两步规矩；撞出 tag 冲突与 `starts_with` 前缀抢命中
- **删掉 React + Tauri 那一层**：判据只有「三条门禁全绿 + 只剩一行 Tauri 字样」；诚实记下 226 例前端判据消失、其中四条彻底没人守
- **许可证 MIT OR Apache-2.0 + 第四条门禁素材审计**：四种条款要分清（原创代码 / Atlassian 截图 / OFL 字体 / 名字与图标是商标）；
  留两条许可证的理由是 Apache-2.0 与 GPLv2 不相容；刻意不写 CLA（Apache-2.0 §5 天然管授权）
- **对照参考图把外壳几何全部重量一遍**（行距 26 / 表头 24 / 四条竖线 / 内缩 5 / 第 0 道 +22.75）：推翻「表头没有竖线」；
  M2 常量自比的教训；**补上第一次真窗口目视**
- **侧栏照参考图重画**（图标 18..38 线描、47pt 分类、同列 x=41、灰药丸）：撤掉折叠三角 / 计数 / 两档缩进（参考图上不存在）；
  M8 抓到「A 不压 B」那类假判据
- **日志行去 hover + 修「有时候点不中」**：滚动后第一帧丢点击（`push_id` 稳定行 Id）、`max_click_duration` 0.8→3.0
- **更正：真正的根因是 selectable label**（用户报的「光标变成插入状态」）：日志/侧栏/文件行三处 `selectable(false)`，
  文件表那处曾让**整列一个都点不动**
- **日志滚到底接下一页**：根因是取数写死 `--max-count=500`（`comic` 有 4400 条），不是渲染；
  `log_seq` 挡旧页、`append_page` 整列重算、`Snapshot` 多存一份 `remote_refs`；500 这个数仍然是拍的
- **顶栏重排 + 仓库 tab + 提交框/差异区**：重叠是无头收控件矩形两两求交量出来的；提交框两个框、隔一个空行；
  差异头带 30pt / 色块 14×14 / 内缩 8（改掉三个拍出来的数）；抓到 hunk 文案有两份翻译、提交框被列表顶出窗口
- **hunk 级暂存/放弃**：核心层 `hunk_patch` / `stage_hunk` / `unstage_hunk` / `discard_hunk`；
  两条故意偏离（15pt 而非 29pt、两击内联确认而非模态卡）；8 次变异 + 一次「漏红」记录
- **文件表方框列、状态图标列、分类全选框**：`check_box` 自己画（egui 那枚跟着字号长，三列对不齐）；
  **判据必须问应用状态**这条在这批查实；M4 判定为死代码删掉、M8 假判据补 `stroked()`

### 最近的批次：全文在下面

- **#31** 筛选条照抄官方文案 + 分支范围三档（`--all` / 不传 / 位置参数各占 argv 里同一格）
- **#30** 窗口地板 770×324：**高度不背锅，撞车的是宽度**；顺带把「裁剪后可见」做成 harness 的一等公民
- **#34** 标题栏合并：那一行 52pt **就是** macOS 标题栏（红绿灯 / 仓库名 / 11 枚按钮同排），
  代价是地板从 770 抬到 **870**
- **#39** 差异区去噪（git 的文件头 + `git show` 的日志头一行不画，**靠拢**）+
  文件表三档各左移 8pt（**偏离**，用户拍板的密度）
- **贮藏可点开 + 名字剥包装 + 差异向右看**：侧栏那行只留用户说明，包装前缀剥掉
- **#47** 三张卡（添加仓库 / 提交 / 设置）：`Form` 一个枚举决定卡上长什么；设置卡内容区
  实测 **855×441**（早先那个 409 是把标题栏又减了一遍）
- **#48** 推送卡 + 拉取卡按 nib 逐格摆（`GitPushSheet` 650×271 / `GitPullSheet` 614×299）、
  整份差异按文件折叠；拉取先切再拉、rebase 策略两支都明写
- **#49** 差异区搜索是**过滤**不是高亮：命中行 + 文件头 + hunk 头留下，只在状态变那一下重建
- **#43/#52** 多远端：默认远端那条链**不猜 origin**、五档「推送行为」只改预选不进实参、
  一条真 bug（分岔时没明写 `--no-rebase`，git ≥2.34 直接拒跑）、**两条假绿**
  （夹具让五档两两相同、档位有 `index()`/`key()` 两条路只验到一半）
- **界面重设计** 换锚：不再复刻 SourceTree，改**现代化清爽风**。首页两条顶带并成 46pt、
  侧栏 141→188、行高 26→28、选中改 tint + 左缘主色条、状态色块 12pt 圆角；弹窗去格线、
  三档宽度、确认卡单列。**只写了文档，代码与判据锚点一行没动**（全文见下）
- **换锚 S6-1（token 层 + 卡按行长）** `bbcae60`：三张卡不再钉 nib 的 855×441 / 650×271 /
  614×299，改按内容算高；`widgets.rs` 换上新 token 与 `seg_tabs`。**这一批的台账在 commit
  message 里，正文欠着**；它的反向变异表是原作者转述的，我（2026-10-25 接手这一带的人）没重跑
- **换锚 S6-2（顶栏 46 单带）** 两条顶带真的并成一条：胶囊 tab + 分支 chip + 11 枚 28pt 纯图标
  按钮 + 1px 分隔线；注释与判据全部改挂 `DESIGN.md §N`。**抓到两条假绿**（按中心点筛带 +
  改名 `HEADER_H` 静默重绑），`MIN_W 860` 的"由判据守"一句证伪（全文见下）
- **右键归档 + 原生选目录面板** `git archive` 那条实测坑（**先创建文件、后解析 revision**，
  号错就留一个 0 字节 zip）；`rfd` 的面板是**嵌套事件循环**，所以一次点击只立一块牌子、
  由 `App::ui` 在画帧外消费 —— 「跑测试不会弹真面板」从此是结构性质而不是习惯（全文见下）
- **分离 HEAD：检出一条提交不该让历史少一截** 两层原因叠在一起（`(detached)` 当分支名 +
  「当前分支」档 = HEAD 可达链）；**实测更正**：本机 git 2.54 的 unborn 占位符是 `(initial)`
  不是 `(none)`，而「分离 + 占位符」这个组合 git 永远不会自己产生，所以那道守卫只能拿文本当夹具。
  顺带抓到 `busy` 是**一面共用旗子**（`Msg::Patch` 也落它），等 `!busy` 的判据会读到旧快照（全文见下）
- **图标 / 版本号 / 发布流水线** 打包出来的 `.app` 此前**根本没有图标**（仓库里
  `gen-icon.mjs` 一直在，但从没跑过、`assets/icon.png` 也不存在）。本批把图标补上、
  版本号收成一处、加 `bundle-macos.sh` 与 `release.yml`（全文见下）

---

## 接通分支 / 标签 / 贮藏 / 忽略 / 远端：模态卡 + 右键菜单（任务 #27，2026-10-21 凌晨）

**这批是纯接线**：`create_branch`、`delete_branch`、`create_tag`、`stash_*`、`ignore_path`、
`fetch`、`remote_url` 在核心层早就有，缺的是界面上没有一条路能走到它们。所以判据一律走端到端：
**真点菜单 → 真填卡 → 真跑 git → 用另一条 git 命令复核**。只钉「界面上出现了什么」的话，
接错线（卡关掉但动作没发、动作发了但打错提交）都还能绿。

**决定与依据**

- 右键菜单用 egui 原生 `Response::context_menu`，模态卡自己画（`Area` + `Order::Foreground`
  + 一格铺满整屏的遮罩）。不用 `egui::Window`：它自带标题栏、阴影、拖动条，跟参考图那种
  macOS 表单对不上，而且它和面板各占一层，卡后面的行照样点得着。遮罩一物两用：
  挡住后面那一层 + 「点外面 = 关卡」，于是**不需要**给每个面板各写一份「有卡就别响应」。
- 破坏性动作的闸只放在**出口**一处（`needs_confirm` + `land`），不摊在每一张菜单里：
  以后多加一个入口也不会漏。
- 每一处（工具条、侧栏分类、日志行、文件行）都只往一个 `Intent` 里放意图，帧末统一由
  `land()` 落地，顺序定死：**先说话（note）、再挪位置（goto/reveal）、最后才动手**。
  回调不许捕获 `self`（它们跑在 `Panel::show` 的闭包里，那时 `self` 正被借走）。
- 远端 URL → 可浏览网页这件事，一开始我在 `git.rs` 里另写了 `web_url` + `split_host_path`，
  查到 `provider::parse_remote` 早就把 `git@host:o/r.git`、`https://host/o/r.git`、
  带凭据那三种都吃下了 —— **删掉自己那份**，不给同一条规则留第二份实现。
  代价只是把 `git::remote_url` 改成 `pub`（核心层唯一的改动，3 行）。
- `BrowseRemote` 走 `act` 而不是在帧里直接 `Command::new("open")`：`git remote get-url`
  也是一次子进程，在帧里等它就把整帧冻住——和其余每一条 git 调用同一个理由。
- 新增动作：`Checkout`、`Fetch`、`FetchRemote(name)`、`CreateBranch{name,start,checkout}`、
  `DeleteBranch`、`Merge`、`CreateTag{name,target}`、`DeleteTag`、`StashSave{message,
  include_untracked}`、`StashApply/Pop/Drop`、`Ignore`、`BrowseRemote`。工具条第 4/5/6/7/9 枚
  分别接上分支卡 / 合并卡 / 贮藏卡 / 浏览器打开远端 / 终端；侧栏四个分类各带自己的右键菜单
  （分支 4 项、标签 4 项、远端 3 项、已贮藏 3 项），日志行 5 项、文件行 4 项。
- `log_row` 改成返回 `egui::Response`、`file_row` 返回 `(Response, bool)`：菜单得挂在
  **同一个命中矩形**上，不然「点得中那一行」和「右键得开那一行的菜单」是两套坐标。

**脚手架事实（下次别再撞）**

1. 工具条那一行是 `right_to_left` + `item_spacing`，**枚间距实测 56**，不是按钮自己的 50。
   按 50 手算落点会点到隔壁那枚——本批第一条判据就是这么红的。结论：**别手算控件坐标，
   按文字定位**（`click_tool` 定位 `TOOLS[i].0` 那枚图标字）。
2. **一个刚 `Context::default()` 出来的上下文，第一遍不画 `Order::Foreground` 那一层。**
   拿纯 egui 复现过（跟本项目无关）：同一遍里面板的 `ui.label` 有形状，`Area::order(Foreground)`
   里的 label 第 0 遍 0 个、第 1 遍才 1 个。**不是**「这个 Area 第一次出现」——换一个已经跑过
   很多遍的 Context，每遍都换全新 id 的 Area 照样画得出。所以判据侧加了 `warm()` /
   `warm_frame()` / `click_warm()`：先空跑一遍再问卡。它同时制造过一条**假绿**：
   `a_card_swallows_everything_behind_it` 在卡根本没画的时候也能绿（那一行点不着是因为
   那一遍压根没有卡）。
3. `egui::Id::new` 在 0.37 已经 deprecated，零警告构建会直接红，用 `Id::unique` / `IdSalt`。
4. egui 会把**已经注册过一遍**的 `Area` 那一层整体压暗（`containers/area.rs:706` 那句
   `ui.multiply_opacity`）：实测写进去的 `from_black_alpha(80)` 出来是 `#00000013`（alpha 19）。
   所以遮罩那条判据按「满屏那一格 + 黑色半透明」问，不钉具体 alpha——钉了就是钉一个 egui
   自己会变的数。
5. 更正上一条批次的记录：`Context::viewport_rect()` **是存在的**（`context.rs:3420`，
   就是 `input(|i| i.viewport_rect()).round_ui()`），默认值 10000×10000（`input_state/mod.rs:347`），
   `begin_pass` 用 `RawInput::screen_rect` 覆盖它（`:387`）。之前写的「0.37 没有这个 API」是错的。

**9 条新判据 + 10 次反向变异逐条对红**

| 改坏什么 | 哪条红 |
| --- | --- |
| M1 `primary_action` 去掉「名字空着返回 None」 | `an_empty_name_keeps_the_card_open`（「名字还没填就把卡关了」） |
| M2 遮罩 `Sense::click` → `Sense::hover` | `a_card_swallows_everything_behind_it`（「点卡片外面应该关卡」） |
| M3 遮罩从整屏缩成 380×300 | 同一条，红在**形状**那一格（「遮罩没铺满整屏」） |
| M4 `needs_confirm` 去掉 `DeleteBranch` | `deleting_a_branch_asks_first_then_actually_deletes`（「删分支没先问一句」） |
| M5 打标签的卡改成打在 `HEAD` | `a_tag_lands_on_the_commit_the_menu_was_opened_on`（`rev-parse` 比出打错提交） |
| M6 文件行菜单「暂存这个文件」→ `StageAll` | `the_file_row_menu_stages_only_that_file`（600 帧等不到） |
| M7 「忽略这个文件」→ `Discard` | `the_file_row_menu_ignores_and_deletes`（note 里是 git 的 pathspec 报错） |
| M8 删掉 `if esc { close = true }` | `escape_closes_the_card_without_doing_the_thing`（「Esc 没关卡」） |
| M9 回车那一读改成常量 `false` | `the_branch_card_creates_a_real_branch`（600 帧等不到分支长出来） |
| M10 「丢弃这条贮藏」→ `StashApply` | `a_stash_round_trips_through_the_sidebar`（「丢弃贮藏没先问一句」） |

M2/M3 各只红一格，正是这条判据要**形状和后果都问**的原因：只问后果，「遮罩缩小了但那一行
恰好没被点到」能绿；只问形状，「遮罩画了但没接点击」也能绿。另外这条判据自带一个对照：
**没卡的时候同一坐标必须点得到**（选中项真的变），否则测的是空气。

**自己写错的那两条，红的是我的断言不是代码**（记下来是因为这类错不会自己现形）：
`an_empty_name_keeps_the_card_open` 原本断 `git status --porcelain` 为空——`scratch_repo`
故意留了一处已暂存改动，这条永远红；换成比对 `git branch --format` 前后一致。
`the_file_row_menu_ignores_and_deletes` 从隔壁那条复制过来一句
`staged_in_app(a) == ["b.txt"]`，可这个夹具里 b.txt 从没被暂存过；改成问
「c.txt 从列表里没了 + `git status` 里没了 + 文件内容回到原样」。

**仍然没看到过的**：真窗口目视照旧欠着（#25）——02:19 再试，`screencapture` 整屏仍然
是一张纯黑（2880×1800，逐像素全 (0,0,0)），显示器睡这件事还没解决，所以**卡片宽度 380、
行高 26、底部 34 这几个数只有无头证据**；合并卡只列本地分支（远程分支要先抓取）；
`Action::Discard` **不在** `needs_confirm` 里，菜单发起的「放弃」和既有按钮/方框一样不弹卡，
这是刻意的策略缺口，等「放弃」整组改成先摊改动清单再确认那一批一起收；
卡里的 Tab 焦点切换、上下键选行没做；
「检出这条提交」现在**事前**在菜单里写明会分离 HEAD、状态栏另给一枚可点的「回到 {分支}」
（见 2026-10-25「分离 HEAD」那一节）；但侧栏「检出这个标签」那一项的文案还没跟着改，
标签检出走的同样是分离 HEAD；
侧栏「远端」那一栏的点击只报一条 note，抓取全部远端还没进度；文件行末那枚「⋯」仍然没有
可见的把手（右键能用，但参考图那枚要点出来才知道有，#26）。

app 80 例、核心 80 例全绿，`scripts/gates.sh` 四条门禁全绿。

## 接通「克隆仓库」：两格模态卡 + 后台 clone（任务 #28，2026-10-21 凌晨）

**为什么先做它**：接完 #27 之后，这个壳能改、能提交、能建分支打标签贮藏，但**没有一条路把
一台机器上还不存在的仓库弄进来**——「添加仓库」只吃已有路径。对准备开源的 git 客户端来说
这是最大的一个功能洞。

**决定与依据**

- 入口挂在既有那枚「添加仓库」展开出来的那一条里（`[路径输入][打开][克隆…]`），不往工具条加：
  工具条那 11 枚是按参考图量的，自己加一枚就是破坏复刻契约。展开时才出现 = 收起来零宽度成本，
  所以那条「顶部两条带不许交叠」的判据不受影响（它跑的是收起那一帧）。
- 卡有两格文本框。`Modal` 的约定是「一张卡一格文本框」（`text`），第二格由表单自己带：
  `Form::Clone { dest }`。不给 `Modal` 加一个通用第二字段——五种卡里只有一种要它。
- `git::clone_repo(clone_url, remote_url, dest)` 那个双地址是给「用加速节点抓、origin 指真地址」
  留的口子。这个壳没有节点概念，于是**两个传同一个**，不自己编一个中间态。
- 克隆是**唯一一条手上还没有仓库也要能跑**的动作：`act` 那道 `let Some(repo) = ... else { return }`
  守卫在它之前放行不了，所以单开一条 `start_clone` → `Msg::Cloned`；成了以后交给 `add_repo`
  （它自己会再发一次 `Msg::Loaded`），失败只落 `note`。`match &action` 里给 `Clone` 写的那一条
  返回 `Err("克隆不该走到这条路上")`——只为穷尽，真被走到说明有人挪了守卫，当场响。
- 目标目录留空 = 主按钮按不下去（不替你猜一个 `~/xxx`）。

**本批自己踩到的那条假绿（不是变异抓到的，记下来因为这类错不会自己现形）**：
`locate` 按**前缀**匹配帧里**第一块**文字。卡里那行说明原本写「目标目录填相对路径按主目录算」，
于是 `type_into(app, "目标目录", …)` 定位到的是那行**不能输入的说明**——点在它上面不会拿到焦点，
`Event::Text` 落空，但 `type_into` 照样返回 `true`。文案改成「填相对路径时按主目录算」，
别让说明拿会被前缀抢走的字开头。判据侧的通用教训：**凡是按文字定位的助手，都要问一句
"这串字在帧里唯一吗"**。

**两条新判据 + 两次反向变异**

| 改坏什么 | 哪条红 |
| --- | --- |
| N1 `primary_action` 的 Clone 去掉「两格都非空」守卫 | `a_clone_needs_both_fields`（「目标目录还空着就把卡关了」） |
| N2 `Msg::Cloned(Ok)` 不再 `add_repo` | `the_clone_card_makes_a_working_copy`（600 帧等不到书签） |

端到端那条**源用本机路径当远端**（`git clone /tmp/… /tmp/…`）：门禁不许连真远端，
也不许假设这台机器上有某个仓库，而 `git clone` 走的是同一条代码通路，换 https 只是换个字符串。
断的是四样：书签里那条路径就是目标目录、`app.repo` 切过去了、`rev-parse HEAD` 与源相同、
`remote get-url origin` 指回源。第二条判据额外断 `!dst.exists()`——`git clone` 一旦开跑就先把
目录建出来，所以「没留下半个目录」才是「主按钮压根没点下去」的证据。

**仍然没看到过的**：真窗口目视照旧欠着（#25，02:19 再试整屏仍纯黑）；克隆**没有进度**，
`git clone` 的 stderr 一行行回流这件事没做，用户只能等那枚 busy；目标目录**没有目录选择器**
（原生 open dialog 那一跳还没接），只能手打；`--depth` / bare / 子模块这些克隆选项没有；
带凭据的 https 地址会原样进 `git clone` 的命令行（同机器上的别的进程 `ps` 看得见），
「交给凭据助手 / keychain」那条路还没走——这是**已知缺口**，不是没想起来。

app 82 例、核心 80 例全绿，`scripts/gates.sh` 四条门禁全绿。


## 筛选条改成带箭头的弹出按钮：分支范围 / 远程药丸 / 排序（任务 #29，原 #19，2026-10-21 中午）

**为什么先做它**：#27/#28 接完，日志区能翻、能提交、能建分支，但**筛选条那四枚按钮里只有排序真的能用**，
而且它是一枚「按一下换一次」的开关——参考图上那一排是**带箭头的下拉**，第二层里才有选项。
更要紧的是「按分支看日志」这条最常用的筛选从来没有过：列表只能看 HEAD 那一条线。

**决定与依据**

- 三枚弹出按钮**落点各不相同**，这是本批唯一「看着同类、其实不同类」的地方，所以分开接、分开钉：
  换排序 = 换 `git log` 的参数，得重取；换分支范围 = 多传一个位置参数（rev），也得重取；
  「显示远程分支」= **只决定药丸画不画**，`git log` 一个字没动，**绝不重取**。
- 「所有分支」这一档今天 = **不给 git 传 rev**（`git log` 走 HEAD）。参考图上这一档大概率是 `--all`，
  但两种语义在只有本地分支的临时仓库里**看不出区别**，没有参考图依据前先按 HEAD 走，缺口登记在下面。
  核心侧补一句 `commits()` 默认 == `commits_on(HEAD)`，钉的是「别把默认悄悄换成 `--all`」。
- 控件走 `egui::containers::menu::MenuButton::from_button(Button::new(..).small())`，不用 `Ui::menu_button`：
  后者自己 new 一枚默认尺寸的按钮，链上的 `.small()` 静默丢，操作条那条带会被撑高（事实全在上面的清单里）。
- 箭头用 `▼`：`▾`(U+25BE) 不在字体链里，`every_rune_the_shell_paints_has_a_glyph` 当场把它抓成豆腐块。
- 「紧凑视图」**不给箭头**，点了还是那句「egui 版还没接」。没有第二层就不该画箭头——
  造一个空菜单假装像下拉，比承认没接更糟；`only_the_three_switches_carry_an_arrow` 钉的就是这个分别。
- `snapshot_of` 里那三条取数路收敛成一条 `commits_page(repo, 0, ..)`：核心层在 `skip = 0` 时**不发**
  `--skip`（`the_page_offset_only_adds_skip` 钉过），所以发给 git 的 argv 逐字节相同——A9 把 skip 改成 1，
  十条判据同时红，就是这条收敛没改行为的证据。

**本批自己踩到的三条假绿**（都不是变异抓的，但它们比变异值钱）

1. **常量自比**：排序/箭头两条判据起初写 `filter_text(..) == Some(format!("{label} {ARROW}"))`。
   把 `ARROW` 改成空串，标签和那个空格还在，照样绿；改成 `▲` 也照样绿——两头的错都抓不住。
   换成「数标签之后还有几枚非空白字」（`only_the_three…`）+ 「按钮上两档不许同时出现」（`the_order_menu…`）。
2. **探针点错了地方**：`popup_pick` 前两版红在判据自己身上——先只按「在按钮下方」筛菜单项，
   点到**侧栏**里同名的分支行；换成 `locate("所有分支")` 又被侧栏那行**前缀**抢走（侧栏先于日志带落笔）。
   最后加 `center().x > SIDEBAR_W + 1.0` + 取最靠上那块。想按绘制层筛（`order == Foreground`）走不通：
   `ClippedShape` 没有 `order` 字段，只能按几何认领。
3. **`pump` 超时不算判据**：A4（每次点远程那枚都 `open()`）报的红是「600 帧还没等到」——
   它只说明取数路被搅了，说不断哪条契约断了。把变异收窄成 A4b 才落到那句写明的
   「这一枚只决定画不画，不该把列表重取一遍」上。同一个理由改了 `the_scope_menu…`：
   两处 `pump` 的谓词从「列表里出现了支线的提交」改成**应用状态**（`snap.is_some() && log_rev == ..`），
   于是 A6（`open()` 丢掉 rev）和 A6b（`set_rev` 落了 rev 不重取）都红在
   「按支线筛完，列表里没有支线独有的提交：["只在主线", "起点"]」这一句上，用时 0.4s 而不是 8.3s 超时。

**六条新判据 + 十四次反向变异**

| 改坏什么 | 哪条红，报的哪句 |
| --- | --- |
| A1 `ARROW` 改成空串 | `only_the_three_switches_carry_an_arrow`：「所有分支」那枚的第二层标记不是一枚 |
| A2 `visible_badges` 无视开关、原样返回 | `hiding_remote_branches…`：关掉之后远程药丸还画在行上 |
| A3 过滤条件写宽成 `kind != Branch` | 同一条：本地分支药丸跟着没了：过滤写宽了 |
| A4 远程那枚每次都 `open()` | 同一条，但红在 pump 超时——**判据没写这件事**，见上面第 3 条 |
| A4b 只在关掉那一次多 `open()` | 同一条：这一枚只决定画不画，不该把列表重取一遍 |
| A5 菜单点中不落 `log_rev` | `the_scope_menu…`：菜单里点了分支没落到范围上 |
| A6 `open()` 里把 rev 丢掉 | 同一条：按支线筛完，列表里没有支线独有的提交（旧版这里是 600 帧超时） |
| A6b `set_rev` 落 rev 但不重取 | 同一条、同一句（0.4s） |
| A7 `popup_pick` 找按钮去掉 x 过滤 | 同一条：「side」的菜单里没有「所有分支」这一项——红在探针，正是它该红的地方 |
| A8 排序按钮文案写死不跟状态 | `the_order_menu…`：换了排序，按钮上还是旧那一项 |
| A9 `snapshot_of` 第一页 `skip` 传 1 | **十条**一起红（分页、提交、克隆、药丸那批端到端全断），`85 → 75 passed` |
| C1 rev 追加在 `--` 之后 | 核心两条：`rev 落在 -- 后面就被当成路径了` + `支线列表串了：[]`（空列表，正是那种「看着像正常」） |
| C2 `commits_on` 吃掉 rev | 核心 `scoping_to_a_rev…`：支线列表串了：["只在主线", "init"] |
| C3 空白 rev 不再丢弃 | 核心 `the_rev_argument_only_adds…`：多出来的不止那一个参数 |

还原全部走 `/tmp/g29_app_green.rs` + `/tmp/g29_core_green.rs` 的 `cp`/`cmp`，没有用过 `git checkout`。

**仍然没看到过的**：真窗口目视照旧欠着（#25，这批又欠一次——弹出菜单**展开的样子**从没在屏幕上见过，
无头只数得到它摊开那一帧的文字）；三枚按钮的**宽度、间距、箭头字号**没有参考图依据，只判了「有没有第二层」；
菜单摊开时它盖住了什么、点外面收不收，没有判据（`PopupCloseBehavior` 默认 `CloseOnClick` 是读源码读来的，不是测的）；
「所有分支」到底是 HEAD 还是 `--all` 仍未结案；远程药丸的开关只作用于日志行，工作区/侧栏那些远程分支
该不该一起藏，没查；`紧凑视图` 那档参考图上具体折叠什么，没量。

app 85 例、核心 82 例全绿，`scripts/gates.sh` 四条门禁全绿。

## 窗口地板：撞车的是宽度不是高度（任务 #30，2026-10-21 傍晚）

**开头那句任务标题是错的。** 立的是「窗口高度 ≠ 545 时文件列表压到提交框」，来源是 2026-10-21 那批
真窗口目视里「拉窄」那张截图。动手前先量旧代码，量完发现前提不成立：

- **高度不背锅**：暂存带是 `Panel::bottom("staging").default_size(245)`，带高写死，所以带内排版和窗口
  高度无关——545 / 656 / 720 / 900 量到**同一组相对矩形**（「待定的文件」永远在带顶下 9.5pt，摘要框永远
  在它下面固定的地方），只是整带往下挪。只有窗口矮到 324（= 55+24+245）以下带才被夹扁，那是另一回事。
- **第一次量出来「文件行压住提交框」是探针的锅**：`ScrollArea` 把滚出界外的行**剪掉但形状照发**，
  `ClippedShape.shape` 里那块文字的 `galley.rect` 还在原位置。拿没裁的矩形求交，就把「一行都看不见的行」
  判成撞车（`notes.md` 794..808 vs 摘要 803：屏幕上是 794..802，压根没碰）。
- **真正会撞的是宽度**：无头扫 500→1050（步长 10，裁剪后求交）——**770 起 0 处重叠**；765 起顶栏那枚
  `main ↑2 ↓0` 胶囊压住 ⊕（1.9×11pt）；755 起日志作者列的文字压进描述列（8.6×13.9pt）；再窄连
  「没有仓库 (Git)」都盖到工具栏图标上。原因和 #22 那次顶栏重叠同一路数：右侧靠右排 + 列宽写死，谁都不让。

**决定与依据**：不重排提交框（它没坏），给窗口加地板 `MIN_W = 770` / `MIN_H = 324`。
`MIN_W` 是上面那把梯子量出来的，`MIN_H` 是「两条顶带 + 暂存带」都不被夹扁的最小值。SourceTree 自己的
最小窗口尺寸**没量到**，所以这两个数是按**我们的
布局什么时候开始撞**定的，不是照抄参考——这点如实记在这儿。

**改了什么**
- `MIN_W` / `MIN_H` 两个常量 + `viewport()` 函数（原来 `ViewportBuilder` 那条链直接写在 `main` 里，判据读不到）。
- harness：`frame_at(app, w, h)` / `raw_input_at`（`screen_rect` 参数化，之前钉死 1050×545）、
  `visible_texts`（**裁剪后**的文字矩形）、`cut_texts`（被切掉一半的文字数，用来证明「这帧真溢出了」）。
- 三处 push 循环合并成 `many_unstaged(n)`；`the_commit_box_stays_inside_a_short_band` 改用它（同一段代码抄了三份）。

**判据 + 反向变异**（app 87 例，核心 82 例不变）
1. `no_visible_text_overlaps_at_the_smallest_allowed_window`：地板尺寸起，扫 5 档尺寸，
   要求每帧 >40 块可见文字（防空帧）、`cut_texts > 0`（防「拿屏幕外的矩形比一比」）、
   无出界、无 1×3pt 以上的两两交叠。
2. `the_window_itself_is_floored_at_the_measured_size`：读 `viewport()` 的 `min_inner_size` / `inner_size`。

| 变异 | 结果 |
| --- | --- |
| `MIN_W` 770→755 | **红**：`755×324："main  ↑2 ↓0" 压住 "⊕"（11.9×11.0pt）` |
| `MIN_W` 770→765 | **红**：同一对，只有 1.9pt 宽 → 证明 1×3 的阈值不是摆设 |
| 删 `.with_min_inner_size(..)` | **红**（第 2 条）：`窗口的地板没交给窗口系统：None` |
| 删 `.with_inner_size(..)` | **红**（第 2 条）：第二条断言 |
| `visible_texts` 去掉 `.intersect(c.clip_rect)` | **红**（第 1 条）：`"+加上的一行" 压住 "今天 11:41"` 这类**剪掉的行**被当成撞车 |
| `COL_AUTHOR` 190→230（真回归） | **红**：`"包融 <br@example.com>" 压住 "主题0…"` |
| `cut_texts` 阈值 1pt→500pt | 第一版**存活**——因为整块在界外的负矩形高度能到 -800，任何阈值都过；补 `!v.is_negative()` 后同一变异**红** |
| 删掉 `cut_texts(&tight) > 0` 这行前置断言 | **存活**（判据照绿）。它是**防探针空转的守卫**，不是判别门——按方法论第 5 条就地写明，别当成覆盖率 |

那条「补 `!v.is_negative()` 之前存活」是这批自己的假绿，记下来：一个用来证明「探针没在空转」的前置断言，
自己先空转了。

**仍然没看到过的**
- 真窗口把宽度拖到 770 边上看一眼（无头量的是 `screen_rect`，winit 那条约束在 macOS 上到底生效没有，
  只能目视——每批欠的那次目视还欠着）。
- `MIN_H = 324` 这一档以下带被夹扁时，文件表只剩 40pt 地板、行被切半（1050×300 量到 0 处重叠，但切半的
  好不好看没看过）。
- SourceTree 的最小窗口尺寸、以及它窄到那个尺寸时**顶栏怎么处理**（缩图标？藏标签？），strings/nib 都给不出。

app 87 例、核心 82 例全绿，`scripts/gates.sh` 四条门禁全绿。

---
## 标题栏合并：那一行 52pt 就是 macOS 标题栏（任务 #34，2026-10-21 傍晚）

**起因是用户一句纠正**：「去掉顶栏表述有误，是去掉**标题栏**（macOS 跑马灯），明白了吗」。
我上一轮把这条读成"去掉窗口内那条工具栏"，于是判它「偏离 SourceTree」。读反的后果是
差点去做一件把 11 枚按钮挪进角落的事。重读参考图 + 读 nib 之后结论**倒过来**：
合并标题栏是**向 SourceTree 靠拢**，我们之前是**多画了一条**。

**决定与依据**

1. **那一行就是标题栏**（不是"标题栏 + 工具栏"两条带）。证据两条：
   - `GitRepoWindow.nib` 里那 11 枚按钮挂在窗口的 `NSToolbar` 上（`NSToolbarItem*` 一整套键都在），
     也就是操作系统的统一标题栏区域；
   - 参考图逐行扫底色：`244,249,246` 从 y=0 到 y=51，y=52 一条 `202,206,203` 分隔线，y=53 起才是
     筛选条带（`240,244,241`）。红绿灯（x 20..72、y 20..32）和仓库名（左沿 **91.5**）和按钮
     （右边距 **21**）**全在这 52pt 里**。
   我们当时是：系统标题栏（28~32pt）+ 自己一条 55pt 带，仓库名排在 x=9 —— 名字正被红绿灯压住。
2. **带高从 55 改成 52**。55 是上一轮"看着像"记的，把分隔线和它下面两三个像素一起算了进去。
   这次是逐 pt 扫底色扫出来的，两张参考图（1050 宽和 1120 宽）给的是同一个 52。
3. **左边让 92pt、右边让 21pt**。egui 0.37 的 `Margin` 四个边是 **i8 整点**，量来的 91.5 只能取 92；
   所以判据钉的是**量来的 91.5**（`TITLE_LEFT`，只给测试看），产品里用 `TITLE_INSET = 92`。
   这俩分开是故意的：判据如果写成 `== TITLE_INSET`，那是**常量自比**，改常量它跟着改、永远绿。
4. **代价：窗口地板从 770 抬到 870**，这条是量出来的、不是妥协出来的。抬完 #30 那条扫宽判据当场红：
   `没有仓库 (Git)` 压 `⊕`、`main ↑2 ↓0` 压 `↓`。重扫 600→1050（步长 10）：860 还剩 1 处撞，
   **870 起 0 处**，两个高度（321 / 545）同一条线。
   SourceTree 不会撞，因为 `NSToolbar` 装不下会把条目收进 » 溢出菜单、标题用「…」截断。
   我们没那套，所以先抬地板，**截断让位排进 #35**（那批本来就要重排这一行的左组）。
   少掉的 100pt 可缩范围是这批**唯一一处明确的退步**，记在这。

**改了什么**：`TOOLBAR_H` 55→52；新增 `TITLE_INSET`/`TOOLBAR_RIGHT`（产品）与
`TRAFFIC_RIGHT`/`TITLE_LEFT`（判据用，`#[cfg(test)]`）；工具栏那条 `Frame` 的内边距从
`symmetric(9,5)` 换成 `Margin{left:92,right:21,top:5,bottom:5}`；`viewport()` 加三条
`.with_titlebar_shown(false)`、`.with_fullsize_content_view(true)`、`.with_title_shown(false)`
（eframe 把它们映射给 winit 的 macOS 扩展：`with_titlebar_transparent` / `with_fullsize_content_view`
/ `with_title_hidden`，见 egui-winit 0.37 的 `macos` 分支）。`MIN_W` 770→870。

**判据 + 反向变异**（app 89 例，核心 82 例不变）

| # | 变异 | 期望 | 实际 |
|---|---|---|---|
| M1 | `TITLE_INSET` 92→9（名字挪回红绿灯底下） | `nothing_is_drawn_under_the_traffic_lights` 红 | 红：`红绿灯底下有文字：["没有仓库 (Git)"]` |
| M2 | `with_titlebar_shown(false)`→`true` | `the_toolbar_band_is_the_window_titlebar` 红 | 红：`标题栏还单独占一条` |
| M3 | `TOOLBAR_H` 52→55 | 带高判据红 | **第一次跑是绿的** —— 见下 |
| M4 | `MIN_W` 870→770 | #30 的扫宽判据红 | 红：`"没有仓库 (Git)" 压住 "⊕"（13.0×12.5pt）` |
| M5 | `with_title_shown(false)`→`true` | 配置判据红 | 红：`系统标题还在画` |

**M3 是这批抓到的一条假绿**：`nothing_is_drawn_under_the_traffic_lights` 里所有断言都拿
`TOOLBAR_H` 当尺子（`r.min.y < TOOLBAR_H`），尺子自己变长它一点感觉没有 —— 52 这个数改回错的 55
全绿。补一句 `assert_eq!(TOOLBAR_H, 52.0, "参考图标题栏那一条实测 52pt")` 之后 M3 才红。
这正好是台账里第 10 类坑的**新变体**：以前防的是"判据用错口径"，这次是"**判据的尺子就是被测对象**"。

**仍然没看到过的**

- ~~**合并之后那一行的按钮还能不能点，没验到**~~ → **2026-10-21 用户目视确认：能点**。
  这条当时机器上验不了（`osascript … click at {1178,121}` 返回 `missing value` 且没弹卡，
  System Events 的坐标点击对 egui 窗口本来就不一定生效，机器上也没有 `cliclick`），
  是**人眼在真窗口里点了一下**定的。`fullSizeContentView` 没有把该区域的鼠标事件吞给窗口拖动。
- ~~**窗口还能不能拖**，同理没验~~ → **能拖**（同一句确认）。
  所以 `with_movable_by_background` 继续保持**不开**：它不是拖动生效的前提，
  而它的文档自己写着会影响滑块这类可拖控件，我们差异区有横向滚动、文件表有整行点击。
  顶栏那 52pt 现在同时是「可点的工具栏」和「可拖的标题栏」，靠的是 AppKit 默认裁决：
  控件收事件、空白处拖窗。**这条默认裁决本身没有判据**（无头帧里根本没有窗口管理器）。
- 870 这个地板**没在真窗口里试到**（拖到最小看有没有截断/撞车）。
- 目视这次只做了"看一眼顶栏"：确认了红绿灯 + 「comic (Git) main」+ 11 枚按钮同在一行、
  名字不再被压。**顺带看到两处别的**：① 未暂存列表最后一行被提交框那格**切了半行**；
  ② 我们自加的「全部暂存 / 全部取消暂存 / 放弃整组」三枚还在（#32 已登记要换成行末「⋯」）。
  半行那件事 #30 记过"地板以下才有"，但这是在默认 1050×545 上看到的 —— 说明那条结论也不完整，
  归到 #35 一起查。

---
## 差异区去噪 + 文件表左移（任务 #39，2026-10-21 晚）

**起因**：用户三句。「顶栏按钮可以点击，窗口可以拖动」（把 #34 那两条未知关掉）+
「变动文件列表，内容往左移动一点」+「文件改动详情，去掉 commit、Author、Date、改动描述、diff 信息」。

**决定与依据**

1. **那四样是 git 塞的，不是我们排的**。选一条提交之后差异区走的是
   `git show --no-color -M <oid>`，它的输出**开头就是一段日志头**：
   `commit <oid>` / `Author: …` / `Date: …` / 空行 / 缩进的提交说明。
   所以修在核心层：`commit_patch` 加 `--format=`，本机实测第一行立刻变成 `diff --git`。
   不在帧里拿正则删——那等于让每条通路（工作区 / 提交 / 单文件 / 整份补丁）各自再判一遍。
2. **「diff 信息」= `diff --git` / `index …` / `--- a/…` / `+++ b/…` 那几行文件头，也不画**。
   这条**是靠拢 SourceTree**，证据在参考图上：文件名那条灰带 (236,236,236) 止于 **y=368pt**，
   y=368..396 直接就是 hunk 那条带 (240,244,241)，**中间一行都没有**
   （逐行数背景众数 + 前景像素数，脚本 `/tmp/mf_rows.py`、`/tmp/mf_cols.py`）。
   我们之前把这几行灰字画在 hunk 带上面，是自己加的。
3. **文件表"太靠右"不是画错了，是要比 SourceTree 更靠左**。先把参考图重量一遍：
   分类行方框 x **149**、文件行方框 x **165**、状态图标 x **188**、文件名 x **208.5**
   （面板左缘 141 起算 = 8 / 24 / 47 / 67.5），而我们**画出来的正是 166 / 188 / 209** ——
   旧判据 `the_file_row_columns_are_at_the_measured_offsets` 一直是绿的。
   所以这一条按契约第②条记：**自加的密度调整，明确偏离 SourceTree**，不许写成"量来的"。
   偏移取 **8pt**，三档一起挪、列间距 22/43 一个不动；分类行那档（+8）留在参考图原位，
   否则它离面板左缘只剩 0pt。

**改了什么**：`gitcraft-core`：`commit_patch` 的 argv 多一条 `--format=`。
`gitcraft-app`：`layout()` 遇到 `META` 里的前缀**直接跳过**（原来是"画成灰字"），
`Kind::Meta` 整个删掉（留着就是死枚举，零警告构建立刻不绿），`META` 那份名单留着当"筛谁"的理由；
`CHK_ROW_X` 25→17、`ICON_X` 47→39、`NAME_X` 68→60。

**判据 + 反向变异**（核心 83 例、app 90 例，`scripts/gates.sh` 四条全绿）

新增三条：核心 `commit_patch_carries_no_log_header`（真临时仓库、真 git）、
app `the_diff_pane_starts_at_the_first_hunk`、app `the_file_row_columns_are_the_chosen_offsets`；
`the_file_row_columns_are_at_the_measured_offsets` 改名
`the_file_row_columns_are_8pt_left_of_the_reference`（断的还是**画出来的位置**，字面量写死）。

| # | 变异 | 期望 | 实际 |
|---|---|---|---|
| M1 | 核心去掉 `--format=` | 核心那条红 | 红：`补丁第一行是 "commit 813964…"` |
| M2 | `layout` 里删掉 `if META… { continue }` | 差异区第一行红 | 红：`差异区第一行是 "0"` —— `--- a/…` 被当成一行删除，行号算出 0 |
| M3 | `META` 名单清空（`[&str; 0]`） | 同上红 | 红。**这条故意不吃那份名单**：它断的是落点，名单只是筛的理由 |
| M4 | `CHK_ROW_X` 17→25（退回参考图） | 两条文件表判据红 | 红 ×2 |
| M5 | `ICON_X` 39→47 | 两条红 | 红 ×2 |
| M6 | `NAME_X` 60→68 | 两条红 | 红 ×2 |
| M7 | `CHK_HEAD_X` 8→17（分类行挤进文件行那档） | 三条红 | 红 ×3（多出 `the_section_box_sits_in_its_own_column`） |

M2 顺带抓到一条**探针口径**：`visible_texts` 里 hunk 那一行的两格**行号是空串**，
和 hunk 文字同一条 y，不排掉空文本就会顶到"第一行"上（第一次跑就报 `差异区第一行是 ""`）。
排空的理由写在判据注释里：会漏进来的文件头每一行都带字，排掉空的放水放不进去。

**仍然没看到过的**

- **这批欠一次真窗口目视**：18:20 屏幕锁在登录界面，`screencapture` 拿回来的是锁屏图，
  System Events 数到 0 个窗口 —— 机器上做不了。新构建已经起来了（`target/debug/gitcraft-app`），
  解锁就能看。要看三件事：① 文件表左移 8pt 之后够不够、有没有和分类行黏上（两档只差 9pt）；
  ② 差异区第一行是不是直接就是 hunk 那条带；③ 选一条提交，顶上再不该出现 commit/Author/Date。
- **8pt 这个数是拍的**。用户只说"往左移动一点"，没说多少；参考图实测 24/47/67.5，
  我们取 17/39/60。再多要多少、要不要连分类行一起挪，都没依据。
- **二进制文件现在显示「没有差异」**。它的补丁只有 `Binary files … differ` 一行，
  而这行在 `META` 里 —— 筛掉之后整个列表空了，走到 `lines.is_empty()` 那句。
  以前它会画成一行灰字。这条是这批**唯一一处已知的小退步**。
- **多文件那格（「全部变更」）现在看不出文件边界**：`diff --git` 是唯一的分隔，被筛掉了。
  单文件那格不受影响（也是用户点的那条）。要不要换成我们自己画一条文件名分隔，
  是 SourceTree 没有的东西 —— 想做必须先按契约第②条登记。
- 分类行 +8 与文件行 +17 之间**只剩 9pt**，视觉上分不分得开只有眼睛说了算，而这批眼睛用不了。

## 文件溯源浮层：历史 / 逐行归属 / 全文 / 恢复旧版（任务 #40，2026-10-21 深夜）

**决定与依据**

- 核心层的 `file_log` / `blame` / `rev_file_text` / `restore_file` **早已有单测、界面零调用**。
  这一批只接界面，不改 git 语义。
- SourceTree 4.2.19 的文件历史是**独立窗口**，两张参考截图都没拍到，`.nib` 里也没读到它的控件结构。
  所以这一块按契约第②条登记为**我们的增强**：用同层浮层、页签式布局，不声称「照抄 SourceTree」。
  尺寸 `HIST_W/H`、`HIST_LIST_W` 都是估的，没有量值。
- 三个请求各走一条线程，回复带 `seq` + `path`（全文/补丁再带 `index`）：
  换文件、换仓库、换选中项之后，迟到的旧回复对不上号就丢掉。帧里不跑 git。
- `blame` 走**工作区那份**（`oid = None`）：「现在这些行是谁写的」；历史页签选中项则走那条提交的补丁。
- 「恢复到这一版」是覆盖工作区和索引的破坏性动作，必须走 `land` → 确认卡，不能 `act` 直落。
- 「全文」与「补丁」分开取：看全文的人通常是在找「这行原来长什么样」，和逐行差异不是同一件事。

**改了什么**

- `src/ui/state.rs`：`HistTab` / `HistView` / `FileHistory`（含 `full_for` 防换行错配）、
  四条消息 `FileLog` / `HistoryPatch` / `HistoryText` / `HistoryBlame`、`Action::RestoreFile`。
- `src/ui/data.rs`：`spawn_file_log` / `spawn_history_patch` / `spawn_history_text` / `spawn_history_blame`、
  `change_label`、文件行菜单新增「查看文件历史」、提交改动列表的 `commit_file_menu`。
- `src/ui/widgets.rs`：`history_row` / `blame_row` / `history_diff_row` / `history_text_row` / `history_note`；
  `section` 多一个 `hist` 出参。
- `src/ui/app.rs`：`open_history`、`history_layer`（遮罩 + 页签 + 双栏 + Esc/点外关闭）、poll 四个分支、
  切换仓库时清面板、`Failed` 时熄灭所有「读取中」。
- `src/ui/theme.rs`：`HIST_*` 九个无参考图常量。
- `src/geometry.rs`：6 条新判据 + `history_repo` / `open_history_for_test` / `history_click` 三个助手。
  `history_click` 按**字号 11.5** 认面板行：日志行是 12.5，按文字找会先撞上遮罩后面的日志行。

**判据 + 反向变异表**

| 判据 | 钉的是 |
|---|---|
| `the_file_history_lists_the_commits_that_touched_the_file` | 右键菜单 → `git log --follow` → 面板列表；默认选最新；右侧是那条提交对该文件的补丁 |
| `picking_an_older_entry_swaps_the_patch` | 选中项变化 → 新请求 → 同 `seq`/`path`/`index` 才落地；旧补丁不残留 |
| `the_blame_tab_attributes_each_line_to_a_commit` | 真 `git blame`：四行、第二行内容/作者/提交号；blame 行与作者真的画出来 |
| `the_full_text_view_shows_the_file_at_that_version` | 「全文」拉的是该版本原文件；换选中项后 `full_for` 跟着换 |
| `restoring_an_old_version_asks_before_it_overwrites_the_worktree` | 恢复按钮**只开确认卡**；确认前工作区一个字节不许变；点「确定」后才覆盖；面板不关 |
| `the_file_history_layer_closes_on_escape_and_outside_click` | Esc 关；点卡片外遮罩关（按/松必须同一个 Context） |

| # | 变异 | 期望 | 实际 |
|---|---|---|---|
| M1 | 选中项变化时删掉 `spawn_history_patch` | `picking…` 红 | 红：600 帧还没等到（`patch_loading` 永远亮着） |
| M2 | 恢复改成 `self.act(...)`，绕过 `land` | `restoring…` 红 | 红：`没问一句就动手了` |
| M3 | 文件列表不调 `open_history` | `the_file_history_lists…` 红 | 红：600 帧还没等到（面板从没打开） |

**仍然没看到过的**

- **这一批同样欠一次真窗口目视**：浮层的宽度、列表 320pt、46pt 行高、双栏分隔位置全是估的；
  没有 SourceTree 的对应截图可量。要看三件事：① 860×500 在 870 宽窗口里会不会缩得太窄；
  ② 历史行两行文字在 46pt 里是否挤；③ 页签右侧三个按钮（改动/全文/恢复到这一版）在窄窗口会不会撞。
- **`blame` 只认工作区**：选中历史里某条提交时，逐行归属仍显示当前文件。SourceTree 是否跟随选中项，
  没有依据；要做成两态得先登记（契约第②条）。
- **历史只取 200 条**（`FILE_LOG_MAX`）。再多没有分页，也没有「加载更多」。
- **恢复的副作用写进了确认文案**：`git checkout <oid> -- <path>` 会连索引一起改，
  所以恢复完这个文件处于**已暂存修改**。这是 git 语义，不是我们的选择，但没有真窗口复看过。
- **选中「删除该文件的提交」时全文是一句错误提示**（`rev_file_text` 读不到），
  不是空白页；这条只在核心层有单测，面板里的呈现没目视过。
- **超长 / 二进制文件**：全文走核心层字节上限，超限时同样是一句错误提示；没有流式或截断提示。

---

## 冲突解决 + 继续/中止（任务 #41，2026-10-21 深夜）

**决定与依据**

- 核心层的 `resolve_ours` / `resolve_theirs` / `conflict_content` / `resolve_manual` /
  `continue_op` / `abort_op` 早已存在、界面零调用；`repo_state` 也在 `status()` 里算好了，
  只是没人读。这一批只接界面，外加两个核心缺口：`mark_resolved` / `mark_unresolved`。
- **修了一个核心 bug**：`repo_state` 原来跑 `git rev-parse --git-dir`（输出是 `.git`），
  再拿这个相对路径去 `exists()`——查的是壳进程 cwd，不是被打开的仓库。所以任何仓库都报
  `repo_state = "none"`，冲突横幅永远画不出来。改成 `--absolute-git-dir`，三条核心判据守住。
- `parse_status` 把 `u` 行标成 `staged: true`（porcelain 里它确实占着索引）。界面不能照搬：
  冲突文件若混进「已暂存文件」，用户会以为已经解决。`file_list` 先按 `Unmerged` 挑出来单独成组，
  **不改核心的状态模型**。
- 文案全部取自本机 SourceTree 4.2.19 `zh_CN.lproj/Localizable.strings`：
  「冲突的文件」「未解决的合并：」「未解决的变基:」「继续」「终止」「放弃变基」
  「确认使用「我的版本」解决冲突」等。遴选按官方菜单叫「遴选」。
- 冲突行**不带方框**（`check: None`）：冲突不是「暂存/未暂存」两态，勾上不等于解决。
  点行看的是工作区那份（带冲突标记）的差异，不是 `--cached`。
- 继续/终止、ours/theirs、标记未解决都会丢东西或落提交，全部进 `needs_confirm`；
  文件表出口从 `self.act(...)` 改成 `land(Intent{..})`，让右键菜单里的「放弃」也走同一条确认路径。
- 横幅只在 `repo_state != "none"` 时占位（30pt）；正常仓库的几何一个像素都不动。

**改了什么**

- `src/git.rs`：`mark_resolved`（`git add -- path`）、`mark_unresolved`（`git checkout -m -- path`）；
  `repo_state` 改绝对 git-dir；三条核心判据 + `merge_conflict()` 夹具（真分支、真冲突）。
- `src/ui/state.rs`：`Action::{ResolveOurs, ResolveTheirs, MarkResolved, MarkUnresolved, ContinueOp, AbortOp}`。
- `src/ui/data.rs`：`conflict_menu`、`is_conflict`。
- `src/ui/widgets.rs`：`conflict_section`（无组框、无整组操作）、`op_banner`（标题 + 冲突数 + 继续/终止）、
  `op_noun/op_title/continue_label/abort_label`、确认文案；`needs_confirm` 新增六条。
- `src/ui/app.rs`：`act()` 映射；`file_list` 冲突分组 + 横幅 + 出口改走 `land`；
  提交描述框的 Inter 行高溢出 1.6pt 记录在 `COMMIT_H` 注释里。
- `src/ui/theme.rs`：`WARN_BG` / `CONFLICT_BANNER_H` 两个无参考图常量。
- `src/geometry.rs`：3 条新判据 + `conflict_repo` 夹具；`band()` 容差 1.5 → 2.0（Inter 行盒）。

**判据 + 反向变异表**

| 判据 | 钉的是 |
|---|---|
| `resolving_with_theirs_stages_that_side_and_continue_finishes_the_merge` | 真冲突 → theirs 改工作区并暂存 → `continue_op` 落合并提交、状态回到 none（核心层） |
| `mark_resolved_stages_the_hand_edited_file_and_mark_unresolved_puts_it_back` | 手工合并后 `add` 离开未合并态；`checkout -m` 把冲突标记放回去（核心层） |
| `abort_restores_the_pre_merge_worktree` | `merge --abort` 回到合并前内容（核心层） |
| `a_half_finished_merge_gets_its_own_banner_and_conflict_group` | 横幅「未解决的合并：冲突：1」；冲突单独成组、**不**混进已暂存 |
| `resolving_with_ours_and_continuing_finishes_the_merge` | 右键 ours → 确认卡 → 冲突组消失、横幅还在 → 继续 → 确认 → 真合并提交 |
| `aborting_a_merge_asks_before_it_rolls_back` | 「终止」先开卡；点「取消」仓库一动不许动；确认后回到 `mine` |

| # | 变异 | 期望 | 实际 |
|---|---|---|---|
| M1 | `is_conflict` 恒 false | 分组/横幅那两条红 | 红：横幅只剩「未解决的合并：」，没有冲突数，`已暂存文件（1）` 里混着 `a.txt` |
| M2 | `needs_confirm` 删掉 `ResolveOurs` | `resolving…` 红 | 红：`覆盖工作区之前没先问一句` |
| M3 | `needs_confirm` 删掉 `AbortOp` | `aborting…` 红 | 红：终止直接执行，确认卡是 None |
| M4 | `repo_state` 退回 `--git-dir` | 三条核心冲突判据红 | 红：`repo_state` 恒为 `none`，合并提交/中止断言全挂 |

**仍然没看到过的**

- **真窗口目视**：横幅只在冲突时出现，30pt 高、左侧标题右侧两枚小按钮；窄到 870 时
  「未解决的合并：冲突：1」会不会撞按钮，没有目视。`WARN_BG` 的浅红也是估的。
- **rebase / cherry-pick 只验证了 `repo_state` 的分支逻辑**（核心层读 sentinel 文件），
  没有造真 rebase / cherry-pick 冲突仓库跑端到端；界面文案按官方 strings 写，但三种操作的
  continue/abort 语义（尤其 rebase 的 `--continue` 与 `--abort`）没有真仓库判据。
- **手动编辑冲突文件**没有内置编辑器：用户得在外部改完再点「标记为已解决」。
  `conflict_content` / `resolve_manual` 仍是零调用（那需要文本编辑器，不在这一批）。
- ~~**继续合并不会帮用户填提交信息**~~ **已在 CI 报错后修掉（2026-10-22）**：`--continue`
  三兄弟默认开 $EDITOR，CI 的 dumb 终端和从 Finder 启动的 GUI（连 TERM 都没有）都会吃到
  "Terminal is dumb, but EDITOR unset"。`continue_op` 改为 `-c core.editor=true` 跑三条
  `--continue`，直接采纳 git 备在 MERGE_MSG 里的默认信息；`resolving_with_theirs_stages_…`
  那条判据就是回归闸（它在本机过是碰巧有 EDITOR，CI 挂了才暴露）。

---
## 重命名分支（任务 #42，2026-10-22 上午）

**这批也是接线**：核心层 `git::rename_branch` 早就存在（`git branch -m old new`），界面层
零调用。判据同样走端到端：真建一条分支 → 右键菜单 → 填卡 → Enter → 回仓库用 `git branch` 复核。

**决定与依据**

- 卡上**不预填旧名字**：预填后用户会在末尾接着打，得到 `main-new` 这种串。旧名字写在
  说明行（「旧名字 改名为」），输入框空着等新名字；空名字时主按钮不产出动作。
- 主按钮文案「重命名」与卡标题「重命名分支」同前缀，判据里按文字定位会先撞上标题。
  所以判据走 **Enter**——它和点主按钮是同一条 `primary_action` 出口，不另开一条路径。
- 菜单顺序按危险程度排：合并 → 重命名 → 删除。改名不动提交、不动工作区，落在删除之前。

**改了什么**

- `src/git.rs`：核心判据 `renaming_the_current_branch_keeps_its_commits_and_head`
  （旧名字从 refs 消失、新名字是当前分支、HEAD 不变）。
- `src/ui/state.rs`：`Action::RenameBranch { from, to }`、`Form::RenameBranch { from }`、
  `Modal::rename_branch`、hint「新分支名」、primary「重命名」。
- `src/ui/widgets.rs`：`primary_action` 里 `raw` 非空才产出 `RenameBranch`。
- `src/ui/app.rs`：`act()` 映射到 `git::rename_branch`；分支右键菜单加「重命名分支…」。
- `src/geometry.rs`：`renaming_a_branch_lands_a_real_rename`。

**判据 + 反向变异表**

| 判据 | 钉的是 |
|---|---|
| `renaming_the_current_branch_keeps_its_commits_and_head` | 改名后旧 ref 消失、新 ref 是 HEAD、提交号原样（核心层） |
| `renaming_a_branch_lands_a_real_rename` | 右键 → 卡 → 键入 → Enter 之后，仓库里 `git branch` 只剩新名字、旧名字没了 |

| # | 变异 | 期望 | 实际 |
|---|---|---|---|
| M1 | `act()` 不调 `rename_branch`，直接 `Ok(())` | 判据红 | 红：快照里等不到「新名字」 |
| M2 | `primary_action` 对 `RenameBranch` 返回 `None` | 判据红 | 红：卡不关、仓库不动 |
| M3 | 菜单里删掉「重命名分支…」这一项 | 判据红 | 红：`menu_pick` 在菜单里找不到这一项 |

**顺带收拾的两处判据（状态栏 / toast 接线后的红）**

- 状态栏左边也写着「main ↑2」，按绘制顺序排在侧栏**之前**，`side_text` 不卡 y 会先撞上它；
  上界收到 `WIN_H - STATUS_H`。状态栏原来把「main ↑2」拼成一条 galley，`↑2` 无法单独定位，
  改成逐段画（间隔 4pt），判据才能比「↑2 跟没跟在分支名后面」。
- 表头竖线判据扫全宽横线时会把状态栏顶那条 1pt 分隔线算进来，加 y 带过滤。
  提交图判据的 7 条提交被状态栏吃掉一行，那条判据改用 `WIN_H + STATUS_H` 的窗口跑
  （它判的是图元越不越列，不是一屏塞得下几条）。
- toast 在 `Order::Foreground`：全新 `Context` 的第一遍不画那一层，而且 `Area` 要几帧才把
  位置收敛（第一遍只量尺寸）。两条 toast 判据改成同一个 `Context` 多跑几遍再量；
  卡片底色带 Area 的淡入透明度，所以只认位置/宽度，不认「纯白」。
  `Frame` 的底色+阴影是塞在 `Shape::Vec` 里发的，`rects()/rounded()` 已能拆组（否则 toast 隐形）。

**仍然没看到过的**

- **真窗口目视**：改完名后侧栏点、日志里的分支药丸、状态栏同时换名字，没有在真窗口里看过。
- **远端分支改名**：菜单只出现在本地分支上；`origin/xxx` 这一类没有入口，核心层也没做
  `push origin :old old:new` 的远端联动——本地改完后远端仍是旧名字，这一条没判据。
- **当前分支正在被别的 worktree 占用**时 `git branch -m` 会失败，错误会原样落到 toast，
  但没造那个夹具，文案也没目视。



---
## 底部状态栏与 toast（2026-10-22）

**这批是借 deckcraft 的两件家具**：状态栏（`Panel::bottom` + painter 直绘）和 toast
（`Area` 锚在状态栏上方）。动机：操作反馈原来挤在 tab 条右端的 240pt 定宽小格里，
长提示被截断、还常驻占一行；状态栏则是 SourceTree 有、我们一直空着的窗底。

**决定与依据**

- 状态栏 **26pt 没有参考依据**：四张参考图全把窗口底裁掉了。高度按行节奏取 `ROW_H`，
  内容只挑没有争议的三样（分支名、↑↓ 计数、进行中操作）+ 右侧仓库路径，等拿到一张
  带状态栏的参考图或真窗口对照再修（theme.rs `STATUS_H` 注释已登记）。
- **↑↓ 各自只在有数的时候出现**：`↑0 ↓0` 是噪音，没上游时更是谎言——比「不显示全零」
  更严，连个位数都不许冒出来。进行中操作（合并/遴选/变基）只认 `repo_state` 非 `none`。
- toast 生命周期：8 秒自己消失（`request_repaint_after(500ms)` 唤醒下一帧结算）、
  点 × 立刻关。`note_at`（首次出现时刻）放在 state 里而不是 toast 自己攒：无头判据要能
  在 `RawInput::time` 里直接造「已经过了 8 秒」。
- **面板叠序踩坑**：egui 的规矩是**后声明的避让先声明的**（跟直觉相反）。状态栏要贴窗底，
  就得在 `shell()` 里排在侧栏/暂存带**之前**声明，否则状态栏只画到侧栏左缘为止
  （`bands_match_the_measured_reference` 量出了那条斜茬）。
- 状态栏左边逐段画（分支、↑、↓、操作各一块 galley）：拼成一条字符串的话，
  「↑2 跟没跟在分支名后面」这类判据按前缀定位不到。

**无头判据的三条新账**

- `Order::Foreground` 的 Area：全新 `Context` 第一遍不画、第二遍起才有形状，且 **Area 有
  淡入动画**——第二遍时白底是 `#3C3C3C3C`（255×0.235）、阴影 α28→7，全是
  `gamma_multiply(进度)` 的中间色。判据要多跑几帧等动画收敛，颜色断言也别卡「纯白」。
- `Frame` 带阴影时底色**塞在 `Shape::Vec` 组里发**（egui 0.37 `frame.rs` 的
  `Shape::Vec([shadow, frame])`）：`rects()/rounded()` 不拆组的话整张卡对判据隐形。
  新增 `collect_rects` 递归拆组。
- 状态栏让出的 26pt 波及一批旧判据（带的下缘、侧栏文字 y 带、表头横线搜索区、
  日志虚拟化行数），全部跟着 `WIN_H - STATUS_H` 重排。

**判据**

| 判据 | 钉的是 |
|---|---|
| `the_status_bar_bands_the_bottom_edge` | 窗底 26pt 灰条横贯整窗，暂存带底边上移；`STATUS_H=26` 钉常量 |
| `the_status_bar_names_the_branch_and_counts` | 分支名贴左、↑2 跟在后面、绝不出现 ↑0/↓0 |
| `the_note_shows_as_a_toast_above_the_status_bar` | 卡片悬在状态栏上 8pt、水平居中、不超宽，文字在卡内 |
| `the_toast_closes_on_click_and_fades_after_eight_seconds` | 真 PointerButton 点 × 立刻关；拨钟 8.5s 后自己消失 |

**仍然没看到过的**

- **真窗口目视**：状态栏与 toast 的字色、间距、阴影浓淡都没在真窗口里看过。
- toast 的出入场动画（淡入有了，淡出是瞬间消失）与多行提示的换行观感没有对照。

---

## 修正上一条提交（amend HEAD，2026-10-22）

**这批也是接线**：核心层 `git::commit` 早就有 `amend` 参数，界面层十一处调用全传 `false`。
加的是一枚勾 + 一条出口。

**决定与依据**

- **单独 `Action::Amend(String)`，不给 `Commit` 加布尔字段**：它要过确认卡、落地后还要把勾
  去掉，和普通提交不是同一条路。合在一个变体里的话，`needs_confirm` 与 `clear_msg_on_load`
  都得在运行时读布尔，判据也只能间接钉。
- **勾上时不再要求暂存区非空**：`git commit --amend` 只改信息本来就合法。原来的
  `staged_count > 0` 闸门在 amend 时会把「只改提交信息」这条正当用法一起拦掉。
- **必须过确认卡**：amend 换的是已经落地的 HEAD，推送过的分支这一下会让本地与远端分叉。
  拦在 `needs_confirm`（出口）而不是勾选框上——以后再加入口也不会漏。
- **落地后把勾清掉**：不 `self.amend = false` 的话，下一次普通提交会静默变成 amend，
  那正是最该防的误操作。清空动作挂在 `Msg::Loaded` 的 `clear_msg_on_load` 块里，
  与提交信息一起走（失败时两者都留着）。
- 按钮文案跟着勾换（「提交到 main (2)」↔「修正上一条提交」），否则勾在左边、按钮还说
  「提交」，用户分不清落地的是哪一条。

**改了什么**

- `src/git.rs`：核心判据 `amend_replaces_head_instead_of_adding_a_commit`
  （提交条数仍是 1、信息换成新的、已暂存内容并进同一条）。
- `src/ui/state.rs`：`Action::Amend(String)`、`Gitx.amend: bool`。
- `src/ui/app.rs`：`act()` 映射到 `git::commit(..., amend: true, ...)`；提交框加勾选框与
  两套按钮文案；`Msg::Loaded` 里落地后复位勾。
- `src/ui/widgets.rs`：`needs_confirm` 收 `Amend`；`confirm_of` 给标题「修正上一条提交」
  与「推送过的分支要强推」的说明。
- `src/geometry.rs`：`ticking_amend_rewrites_head_instead_of_adding_a_commit`。

**判据 + 反向变异表**

| 判据 | 钉的是 |
|---|---|
| `amend_replaces_head_instead_of_adding_a_commit` | `--amend` 不多出提交，HEAD 的信息与树都被替换（核心层） |
| `ticking_amend_rewrites_head_instead_of_adding_a_commit` | 勾上 → 按钮换文案 → 确认卡 → 确定之后：条数不变、勾复位、暂存内容并进 HEAD |

| # | 变异 | 期望 | 实际 |
|---|---|---|---|
| M1 | `needs_confirm` 去掉 `Action::Amend` | 判据红 | 红：`amend 没先问一句` |
| M2 | `act()` 把 `Amend` 当普通提交（`amend=false`） | 判据红 | 红：提交条数 2 ≠ 1 |
| M3 | 删掉落地后的 `self.amend = false` | 判据红 | 红：`amend 落地后勾还留着` |

**无头判据踩到的两处**

- 勾选框刚被点过，焦点在它身上，`⌘Enter` 会被当成它的激活键（把勾又按掉），于是发出的是
  普通 `Commit`、不过确认卡。判据改用点按钮，与回车走同一个 `Action::Amend` 出口。
- 确认卡也在 `Order::Foreground`，`click_text` 用全新 `Context` 第一遍画不出那一层；
  改用既有的 `click_warm(&mut app, "确定")`（同 `Context` 多跑几帧）。

**仍然没看到过的**

- **真窗口目视**：勾选框压在提交框左下角、与按钮同行的间距，没在真窗口里看过。
- **amend 之后的推送**：本地改写了 HEAD、远端仍是旧的，界面没有「需要强推」的提示，
  只靠确认卡那句说明；`git push` 会失败并把错误落到 toast，没造那个夹具。
- **冲突中 amend**：合并/变基进行到一半时勾上会怎样（git 自己会拒），文案没目视，
  也没判据。

---

## 筛选条照抄官方文案 + 分支范围三档（任务 #31，2026-10-23 上午）

**为什么先做它**：#29 把筛选条改成带箭头的弹出按钮时，自己登记了两笔债——① 「所有分支」那一档
**标签和语义正好说反**（不传 rev 走的是 HEAD，那是「当前分支」）；② 排序档、路径排序那行、
跳转框 hint 三个文案是我们自己写的，官方另有其字。这两笔都属于契约第③条（**它有的、我们写错了，
一律按它的文案与结构照抄**），比「补一个它没有的面板」优先。

**决定与依据**

1. **文案只从本机 app 取**：`/Applications/Sourcetree.app/Contents/Resources/zh_CN.lproj/Localizable.strings`
   是 UTF-16LE，先 `iconv -f UTF-16 -t UTF-8` 再搜键名。抄到的四条连键名一起注在常量后面
   （`LogDateOrder` / `LogBranchesCurrent` / `JumpToRevisionLabelGit` / `PendingFiles`+`SortedByPath`），
   下次核对按键搜，不用再猜这字是从哪来的。
2. **核心层用 `git::Scope` 枚举，不用「rev + 布尔」两个字段**：`{rev: Some("side"), all: true}`
   这种组合菜单产不出来（`git log --all side` 问的根本不是用户选的那一档），而把它**从类型上建不出来**
   比拿一条守卫去防便宜。三档各占 argv 里 `--` 之前那**同一格**：`--all` / 什么都不发 / 那条分支名。
3. **默认那一档拆成 `default_scope()` 函数**。原因是台账方法论第 11 条那一招的复用：无头夹具
   （`geometry.rs::shell`）自己填 `Gitx` 的字段，产品构造函数里那一位**在任何一帧里都读不到**，
   改坏它一条判据都不会红——这是方法论第 5 条说的「删掉也不红」，但它不是死代码，是**没处读的默认值**。
   拆出来以后 `the_log_opens_on_the_current_branch` 直接读函数，和核心层
   `commits()` == `commits_on(HEAD)` 配成一对（一条钉壳的默认、一条钉核心的默认）。
4. **「待定的文件」那行去掉自加的「共 N 个」**：官方那一整行就是 `待定的文件, 已依照路径排序`，
   文件数是我们自己塞的。数量在状态栏和分类行头（`已暂存文件（1）`）都还看得到，不算丢信息。
5. **「紧凑视图」这批**仍然**不接**，但证据更新了。之前只记着「没量过它折叠什么」，这次把 app 包搜了一遍：
   `compactViewEnabled` 只在 **`RepoBrowserWindow.nib`**（仓库浏览器那个独立窗口）里命中，
   主二进制里另有 `showCompactView` / `setCompactViewEnabled:`，且带 `TB,N,V_` 前缀
   （那是 `NSToolbar` item 的 user-default 键）——**「工具栏上有这么一枚开关」有证据，
   「它在日志里折叠掉什么」依旧零证据**（`LogView.nib` 里搜不到 compact）。
   所以保持 #29 立的规矩：不给箭头、不接第二层，点了说实话。造一个空菜单假装像下拉，比承认没接更糟。

**改了什么**

- `src/git.rs`：新增 `pub enum Scope { All, Current, Rev(String) }`；`log_args` / `log_commits` /
  `commits_page` 那一位从 `rev: Option<&str>` 换成 `scope: &Scope`；`commits` / `commits_topo`
  传 `Current`，`commits_on` 传 `Rev`。
- `src/ui/state.rs`：`log_rev: Option<String>` → `scope: git::Scope`（一个字段，不是两个）。
- `src/ui/app.rs`：`set_rev` → `set_scope`（先比后写，同档重点不重取）；`ask_for_more` / `act`
  里参数一次抓齐；新增 `default_scope()`；筛选条那枚按钮的菜单项从「所有分支 + 本地分支」
  变成「所有分支 + **当前分支** + 本地分支」；跳转框 hint、文件表那行文案。
- `src/ui/widgets.rs`：`DATE_ORDER` 改字面、新增 `CURRENT_BRANCH` / `PENDING_SORTED_BY_PATH` /
  `JUMP_TO_SHA` 三条官方文案常量与 `scope_label()`（档位→标签**只这一处**，和 #22 那次
  「两份翻译」的教训同一个防线）。
- `src/ui/data.rs`：`snapshot_of` / `spawn_snapshot` 跟着换签名。

**判据 + 反向变异表**（核心 90 例、app 111 例，`scripts/gates.sh` 四条全绿）

新增四条：核心 `the_all_scope_adds_only_dash_all_in_the_rev_slot`（argv 逐字节 + 位置）、
核心 `the_all_scope_reaches_commits_only_a_side_branch_has`（真 git，结尾拿 `rev-list --all --count` 复核条数）、
app `the_log_opens_on_the_current_branch`、app `the_filter_bar_and_summary_carry_the_official_strings`。
改写两条：`the_scope_menu_walks_only_the_picked_branch` → `the_scope_menu_switches_between_all_branches_and_the_current_one`
（三档各走一遍，每档都比**提交主题**再比一次长度）；`only_the_three_switches_carry_an_arrow` 认的默认标签
从「所有分支」换成「当前分支」。

| # | 变异 | 期望 | 实际 |
|---|---|---|---|
| M1 | `Scope::All` 那一支不 push `--all`（枚举留着、argv 里吃掉） | 核心两条 + app 三档那条红 | 红 ×3，app 那句是 `「所有分支」那一档没有「只在支线」：["只在主线", "起点"]` |
| M2 | `--all` 改到 pathspec **之后** | 核心 argv 那条红 | argv 那条红：`--all 落在 -- 后面就被当成路径了`。**端到端那条反而绿**——夹具没开路径筛选，`--` 压根不存在，git 把末尾的 `--all` 照样当 rev 解析。所以「参数位置」这类契约**只有 argv 层看得见**，这是方法论第 8 条（界面类优先端到端）的反向补充 |
| M3 | `default_scope()` 改成 `All` | 只该红配置那条 | 红：`开仓默认没走当前分支`（其余全绿，正是它该孤立的形态） |
| M4 | `scope_label` 两态标签说反 | 三条标签判据红 | 红 ×3 |
| M5 | `DATE_ORDER` 退回自创的「日期顺序」 | 整串那条红 | 红**只有它**。另外三条引用这个常量的判据（第二层标记、排序菜单、三档范围）**全绿** = 方法论第 1 条「常量自比」的又一实证，也是这批新判据必须写**字面量**的理由 |
| M6 | `JUMP_TO_SHA` 退回「跳转到:」 | 整串那条红 | 红：`没有整串「转到Commit的SHA-1」`，失败信息把整帧文字倒出来，旧文案在哪一格一眼可见 |
| M7 | `PENDING_SORTED_BY_PATH` 换成官方**反向**那条（只多 `(反向)`） | 整串那条红 | 红：`没有整串「待定的文件, 已依照路径排序」`。正向/反向只差四个字，按 `contains` 比放得住 |
| M8 | `set_scope` 删掉那次 `open()`（落了范围不重取） | app 三档那条红 | 红：`换了范围没重取列表：日志会停在旧范围上` |

还原：M1/M2/M4/M5/M6/M7 走 `/tmp/g31_{git,widgets}.rs` 的 `cp` + `cmp`；
**M3/M8 那两条不能 `cp`**——快照是在拆 `default_scope()` 之前拍的，`cp` 会把新函数一起抹掉，
所以改成 Edit 就地翻回来（这也是「快照还原」这个习惯本身要留神的地方：快照越旧，还原越危险）。

**仍然没看到过的**

- **真窗口目视照旧欠着**（#25 起就没还上）：10:05 再试，System Events 数到 **0 个窗口** =
  屏幕还锁在登录界面，`screencapture` 拍不到东西。新构建已经起来（`target/debug/gitx`，进程活着，
  CJK 字体走 `assets/fonts/NotoSansSC-Regular.otf`），解锁就能看。要核三件事：
  ① 按钮上「当前分支 ▼」替掉「所有分支 ▼」之后短了一个字，那排按钮的宽度有没有挪；
  ② 展开那一列「所有分支 / 当前分支 / 本地分支」的**顺序**——官方只有两态，第三条是我们加的，
  把它排在两态之后是拍的，没有依据；③ hint「转到Commit的SHA-1」比「跳转到:」长得多，
  260pt 上限够不够、会不会被截断（这条只有眼睛说了算，无头只数得到字在不在）。
- **SourceTree 开仓默认落在哪一档没依据**：这一档的**默认值**是运行时写的（`NSUserDefaults`），
  nib 里那枚按钮归档的是**上次会话**的选中项，不能当默认值用，所以 `Current` 是按「不动现状」取的，
  不是抄来的。（2026-10-24 更正：这一句原来写的是「值在 keyed archive 里读不出来」——
  读得出来，只是读到的不是「默认」。偏好卡「Push 分支：」那枚归档的选中项是 `匹配`，
  这一条已经用在新代码里，见 `PushBehavior::Matching` 那段注释。）
- **`--all` 和「显示远程分支」那枚互不干涉**：`--all` 会把远程跟踪分支独有的提交也带进列表，
  而药丸仍可被藏掉——藏掉之后列表里出现「看不出来源」的提交。这个组合对不对，没人判过。
- **`--all` 会不会把 `refs/stash` 也算进去**：实测不会（git 的 `--all` 走 `refs/` 默认命名空间），
  但**没有判据**钉这件事，换 git 版本要复看。
- **反向排序没实现**，所以官方那条 `已依照路径 (反向) 排序` 现在画不出来，也不该画。

## 贮藏可点开 + 名字剥包装 + 差异区向右看（2026-10-23 下午）

用户三条：「左侧已贮藏，不能点开看内容」「stash 名字去掉前缀 `stash@{0}: On`」
「右侧，文件改动详情不能往右查看内容（目前只有三个点省略）」。
真窗口目视又抓到第四条：**开仓库那一屏右边写着「没有差异」**，而日志第一行
「Uncommitted changes」明明是选中态——选中行和差异区各说各话。

**决定与依据**

- **名字那层包装在核心层剥**（`git::stash_message`）：`%gs` 给的是 `On <分支>: <说明>` /
  `WIP on <分支>: <短号> <主题>`，两截都是 git 的包装，不是用户写的话。剥完
  `Stash.message` 就只剩用户那句；那句空着（`git stash push -m ""`）时侧栏退回
  `stash <短号>`，否则那一行是空的、看不出是哪条。界面层不再自己截字符串。
- **按 oid 取内容，不按 `stash@{n}`**：`Stash` 多带一个 `oid` 字段。列表随时会因为新存/弹出
  而重排，下标只在这份快照里有效；点行到内容落地中间隔着一次后台取数，用下标会拿到别人的贮藏。
- **贮藏的未跟踪文件在第三父提交里**：`git stash show -p -u <oid> -- <path>` git 自己就拒
  （`Too many revisions specified`，实测），所以单文件补丁拆成
  `git diff --no-color -M <oid>^1 <oid> -- <path>` + `git show --format= --no-color <oid>^3 -- <path>`，
  后者在**没有未跟踪文件**的贮藏上必失败（`bad revision`），失败要吞掉而不是报错——
  这一条有专门的判据（M7）。文件清单仍走 `stash show --raw/--numstat -M -u`。
- **向右看这件事拆成两个互不重叠的职责**（这是这批唯一的设计决定，理由见变异表 M1/M2/M4）：
  ① **底色条**铺多宽 = `diff_cols`（`diffmodel::columns`：ASCII 1 格、制表符 4 格、其余 2 格），
  在 `Msg::Patch` 落地时**整份补丁扫一次**存下来，帧里不重扫；② **文字**只按**看得见**的那格
  （`ui.clip_rect().right()`）申请宽度，模式用 `.extend()` 不用 `.truncate()`——申请窄了也不许
  把尾巴收成三个点，省略号等于谎报「没有了」。
  为什么不让 egui 自己量出来的宽度当唯一来源：`show_rows` 每帧只排**可见行**，
  底色条要铺满的是**全补丁最长那行**，两者不是一回事。
  为什么文字格不按内容宽申请（第一版就是这么写的）：那样 `.truncate()` 照样不截，
  两个机制互相顶包，M1 那类改回去的变异全绿。
- **hunk 那两枚按钮钉视口右缘，不钉内容右缘**：行滚得动之后，钉内容右缘等于把按钮送出屏幕，
  「只动这一块」再也点不到。
- **开仓即取工作区差异**（`open()` 末尾一句 `request`）：SourceTree 开仓选中的就是
  `Uncommitted changes` 并显示它的 diff——规则③（它有、我们没有 → 照它），不算我们的增强。

**改了什么**

- `src/models.rs`：`Stash` 加 `oid`。
- `src/git.rs`：`stash_list` 改 `%H|%gd|%gs|%aI` 四字段 + `stash_message()`；新增
  `stash_diff`、`stash_patch`（上面那套父提交拼法）。
- `src/ui/state.rs`：`Sel::Stash(usize)`（顺带 `Debug`）、`Target::Stash { oid, path }`、
  `Msg::StashFiles`、`Gitx::diff_cols`。
- `src/ui/data.rs`：`patch_of` / `patch_label` / `target_path` 三处 match 各加贮藏那一支
  （标签是 `<短号> · 贮藏的全部改动`）。
- `src/ui/app.rs`：`select()` 认提交**也**认贮藏（oid 分别从日志/侧栏那份列表取，后台并发起
  `stash_diff` 与 `commit_diff`）；`poll()` 的 `Msg::Loaded` 保留还数得上的 `Sel::Stash`、
  `Msg::StashFiles` 照 `CommitFiles` 那一支、`Msg::Patch` 顺手算 `diff_cols`；
  `act()` 里弹出/丢弃之前把选中收回工作区；侧栏「已贮藏」那一栏改用说明当行名并**左键可点开**
  （原来只有右键有操作）；`file_list()` 的表头分「这条贮藏改了 N 个文件」/「这个提交改了 N 个文件」；
  `diff_pane()` 换 `ScrollArea::both()` + `content_w` + `.extend()` + 按钮钉视口；
  `open()` 末尾补一次工作区差异。
- `src/ui/diffmodel.rs`：新增 `columns()`。
- `src/geometry.rs`：夹具 `shell` 补 `diff_cols`；新增 `stash_one` / `stash_two` / `laid_out` /
  `scroll_diff_x` 四个帮手与五条判据。

**判据 + 反向变异表**（核心 93 例、app 118 例，`scripts/gates.sh` 四条全绿）

新增：核心 `a_stash_without_a_message_falls_back_to_gits_own_wip_line`、
`a_stash_keeps_the_untracked_files_it_was_stored_with`、
`a_stash_without_untracked_files_still_has_a_patch`；
app `a_stash_row_is_named_by_its_own_message`、`clicking_a_stash_row_opens_its_changes`、
`dropping_a_stash_does_not_leave_the_next_one_selected`、
`dropping_the_selected_stash_does_not_shift_another_one_under_it`、
`opening_a_dirty_repo_shows_its_working_diff_without_a_click`、
`the_column_ruler_counts_double_wide_glyphs`、`a_long_diff_line_can_be_scrolled_to_its_end`。
改写：`a_stash_round_trips_through_the_sidebar` 改锚在**说明**那一行上（它原来找 `stash@{0}`，
名字一改就找不到——那是判据跟着产品改，不是产品坏了）；
`a_real_repo_arrives_through_the_worker_without_blocking_a_frame` 改成等**第二件事**也落地
（`open()` 现在多派了一份差异，快照落地那一刻 busy 可以是 true）。

| # | 变异 | 期望 | 实际 |
|---|---|---|---|
| M1 | 差异行 `.extend()` → `.truncate()` | 长行那条红 | **第一次跑全绿**。两处假绿：① 判据拿 `galley.text()` 比全文，而 epaint 那个函数返回的是**原始整句**，切掉的尾巴照样在字符串里；② 文字格当时按内容宽申请，压根没截。→ 探针换成 `galley.elided` + 数 `rows[].glyphs`，文字格改按视口宽申请。改完再跑：红 `那一行被切掉了尾巴（36/307 个字落笔）` |
| M2 | `Msg::Patch` 里 `diff_cols` 记 0 | 长行那条红 | 红：`底色条只铺到 1050，那一行的尾巴在 4167.9`——**滚那条反而还绿**，因为 `.extend()` 的 galley 自己会把内容撑开。这就是「两个机制互相顶包」的实证，也是把判据拆成 ①落笔字数 ②底色条 ③滚得动 ④按钮还在视口的原因 |
| M3 | 底色条 + 文字模式**一起**退回改前（`content_w = width` + `.truncate()`） | 长行那条红 | 红，报在第 ③ 条：`横向滚 200pt，那一行从 … 只走到 …` |
| M4 | 按钮锚点 `ui.clip_rect().right()` → `rect.max.x` | 长行那条红 | **第一次跑 118 全绿**（既有那两条按钮判据用的是短补丁，内容根本没超过视口）。补第 ④ 条断言后红：`区块按钮滚完落在 4580.7，看得见的格子是 576..1050` |
| M5 | 侧栏行名退回 `stash@{0}: <说明>` | 名字那条红 | 红 ×4（名字、点开、两条丢弃）——四条都靠行名定位，一起红是对的 |
| M6 | `stash_message()` 原样返回 | 核心两条红 | 红 ×2：`WIP 贮藏还带着 git 的包装："WIP on main: b1a0ff1 init"` |
| M7 | `stash_patch` 里 `^3` 取不到就报错 | 无未跟踪文件那条红 | 红：`fatal: ambiguous argument '<oid>^3'` |
| M8 | `select()` 里贮藏那一支拿掉（一律 `commit_diff`） | 点开那条红 | 红：`600 帧还没等到`（`stash@{0}` 是合并提交，`commit_diff` 给不出那三个文件） |
| M9 | `columns()` 把非 ASCII 记 1 格 | 尺子那条 + 长行那条红 | 红 ×2：尺子那条比的是字面量，长行那条报 `底色条只铺到 2783.5` |
| M10 | `act()` 里「丢完回工作区」那道闸短路 | 两条丢弃判据红 | 一条**绿**：只有一条贮藏时列表清空，`Msg::Loaded` 的越界回退抢先把选中改了，真正的挪位（两条、丢顶上那条）没测到。→ 加 `stash_two` 与新判据，再跑红：`丢完还停在旧下标：头一条 挪到了 stash@{0} 顶上，看着像同一条、其实换了人` |
| M11 | `open()` 末尾那句 `request` 拿掉 | 开仓那条红 | 红 ×2（开仓那条等不到差异；异步那条等不到 `patch_label`）——第二处说明它不是重复判据 |

还原全部走 `/tmp/gitx-batch11/` 的 `cp` + `cmp`。**这批踩了一次自己的坑**：跑完 M4 之后
`cp` 快照，把快照**之后**新写的 `scroll_diff_x` 与第 ④ 条断言一起抹掉了（变异确实红了，改动丢了，
得重写）。规矩补进记忆：每跑绿一次就重刷那批文件的快照。

**仍然没看到过的**

- **真窗口里「点贮藏那一行」那一屏没看过**：这台机器上 `osascript` 的 `click at` 被挡
  （`-25211 osascript 不允许辅助访问`），合成点击做不了；`AXRaise` / 设 frontmost 是通的。
  所以目视只覆盖**开仓那一屏**（16:23 那张）：侧栏两行写的是「第二条」「头一条」，没有
  `stash@{0}: On main:`；差异区 `-第一版` / `+宽宽…` 那两行铺到窗口右缘，长行**没有**三个点，
  是被窗口边裁掉的。点开贮藏的内容、横向滚过之后的样子，都只有无头证据。
- **横向滚动条本身长什么样没拍到**：egui 的滚动条会淡出，截图时已经没了；它出现时多高、
  和底部状态栏会不会叠，没人看过。
- 目视这一屏是**种子出来的**：临时 `HOME` 下光写 `gitx_last_repo` 那条 setting 不够——它要同时
  在 `repos` 表里有行才恢复，否则停在「没有仓库」。配方记这儿：
  `HOME=/tmp/gitx-visual/home` + `sqlite3` 塞 `repos`、`settings` 两行，再
  `HOME=… target/debug/gitx`（窗口在 195,86 起，`screencapture -x -R195,86,1050,545 -o`）。
- **超长行只在「已跟踪文件的未暂存差异」上测过**：某条提交的单文件差异、未跟踪文件
  （`^3` 那支）的差异区向右滚，都没测。
- `columns()` 的制表符记 4 格是**估**的（egui 不认制表位），没拿真带 tab 的补丁比过像素；
  估宽偏宽（条子超出内容右缘）没有判据，也不该有。
- `Action::StashApply`（应用到工作区）之后选中态没动、也没判据：apply 不删条目、下标不变，
  所以没加那道闸。真撞上「apply 完列表重排」要复看。
- **开仓即取差异**这一改的代价没量：仓库有几千处未暂存改动时，补丁在后台线程排、主线程只多收
  一次 `Msg::Patch`，但 `columns()` 那一次全量扫描是**每个补丁一次**，没测过 28 875 行那种
  文件落地时要多久。
- `Sel::Stash` 和 tab 条、#37（首个 tab = 分组项目列表 + 贮藏展开）的关系没动：贮藏展开成
  子树那种画法这批改的是**行名**，不是结构。

## 三张卡：添加仓库 / 提交 / 设置（任务 #47，2026-10-23 傍晚）

用户一句：「添加仓库、提交太简陋了，要弹窗，设置都没有」。三件事一起，因为它们共用同一层。

**决定与依据**

- **一张卡只有一个画法**：`widgets::card_rect` 定框，`app::modal_layer` 定内容，卡上长什么
  由 `state::Form` 那一个枚举决定。再加第四张卡不该再画第三个框——所以三张卡共用
  `MODAL_W / MODAL_TITLE_H / MODAL_ROW_H / MODAL_FOOT_H` 那四个常量，设置卡是唯一按整窗尺寸
  量的例外（见下）。
- **设置卡的 855×441 是从 `.nib` 里量出来的**，不是估的，但**当年那个数是错的**（409）：
  `strings` 扫到的那条 `{{436.5, 574}, {855, 409}}` 是**归档里某个视图**，不是窗口内容框。
  2026-10-24 用 `NSNib` 把这份 nib 实例化重问一遍：`title=通用` 那扇窗
  `frame={{293, 311}, {855, 507}}`、`contentRect` = **855×441**（441−32 恰好是 409，
  说明当年是把标题栏又减了一遍）。`PREF_H` 已改 441，判据
  `the_settings_card_is_the_measured_size` 钉的是那一帧的高，不是这个常量。
  顺带量到另外两扇：`自定义操作` 内容区 855×244、第三扇 453×272（我们没这两张卡，先记出处）。
  规则③——它有、我们没有 → 照它，连尺寸一起照。
- **添加仓库那三档（打开已有 / 克隆到本地 / 新建仓库）是我们的入口，不是复刻**（规则②）：
  SourceTree 的 File ▸ Open 走的是系统文件选择器，这台机器上没法拿它的像素当基准
  （`docs/reference/` 那两张只有主窗口和书签列表）。所以卡上的字是我们自己的话，
  结构照它「一个路径 + 一个主按钮」的最小形。
- **提交卡是第二条入口，内联那块留着**（规则②）：SourceTree 的提交框在主窗口左下角，
  **没有**弹窗提交。用户要弹窗，那就加一张卡，但**不许**把已经照它抄过的那块内联框挪走或
  删掉；两处发的是同一个 `Action::Commit`，卡上的文案（提交摘要 / 扩展描述 / 修正上一条提交 /
  提交之后立刻推送）逐字取自内联那块，也就是取自它的 `.nib`。
- **关卡的决定只有一处**：`act()` / `land()` 的返回值就是「这个动作被接住了没」。卡开着、
  字留着，只在**没接住**的时候发生（填的路径不是仓库、手上根本还没仓库）；打错一个字母不该
  从头再打一遍。确认卡走 `from_confirm` 绕过 `land`，否则它自己会再触发一遍关卡、把自己
  又问一遍（M3 就是这条）。
- **刚 `git init`、一条提交还没有的仓库：日志是一份空的日志，不是错误**（`log_commits` 里
  那一支）。不这么写，新建仓库那一档落地后整屏是红的错误条——用户刚点完「创建」，看到的
  却是失败。反向的一起钉：真错误（路径压根不是仓库）必须还是错误，否则这一支等于把
  `log_commits` 所有 `Err` 咽下去。
- **卡上的开关「改一格算一格」**：偏好卡的三枚开关当场生效、当场 `p.save(conn)`，
  所以那张卡**没有**「取消」——说「取消」会谎报还没算的那部分能回退。

**改了什么**

- `src/ui/state.rs`：`Form` 加 `AddRepo { tab, dest }` / `Commit { .. }` / `Settings { .. }`
  三支与 `AddTab`；`Modal::add_repo()` / `commit(branch, staged)` / `settings(prefs, repos, db)`
  三个构造子；`primary()` / `detail()` / `rows()` 按档给文案。
- `src/ui/widgets.rs`：`card_rect`（设置卡走 `PREF_W`/`PREF_H` + 40pt 屏边距，其余走 `MODAL_W`）、
  `primary_action`（把卡上的字变成一个动作，名字空着返回 `None`）、`hunk_button` 复用成卡上的
  横排按钮。
- `src/ui/app.rs`：`modal_layer` 一张卡画完（标题、档签、字段、开关、底部两枚右对齐）；
  `add_repo()` 拒收不关卡；`apply_prefs()` 回写 + 落库；`open_add_card` 等入口从工具条接上。
- `src/ui/theme.rs`：`PREF_W` / `PREF_H`（上面那两个量出来的数）。
- `src/git.rs`：`log_commits` 认 unborn 分支那一条。
- `src/geometry.rs`：帮手 `card_back` / `settled_frame` / `raw_timed` / `card_now` /
  `locate_card` / `click_card` / `click_card_button` / `type_into_card` / `card_has` /
  `open_add_card` / `temp_db`，与下面那批判据。

**判据 + 反向变异表**（核心 94 例、app 134 例，`scripts/gates.sh` 四条全绿）

新增：核心 `a_repo_without_any_commits_has_an_empty_log`；
app `the_commit_button_in_the_toolbar_opens_a_commit_card`、
`a_commit_typed_in_the_card_lands_in_the_repo`、`an_empty_message_keeps_the_commit_card_open`、
`the_commit_card_amend_goes_through_the_confirm_card`、`ticking_push_after_commit_lands_on_the_remote`、
`the_add_repo_card_tabs_change_what_the_field_asks_for`、
`a_path_that_is_not_a_repo_is_refused_without_touching_the_list`、
`an_added_repo_is_written_to_the_database`、
`the_new_repo_tab_initializes_a_directory_and_opens_it`、`a_clone_needs_both_fields`、
`an_empty_bookmark_list_still_offers_a_way_in`、`the_settings_card_is_the_measured_size`、
`the_settings_card_fits_the_window_floor`、`the_settings_card_lists_the_wired_switches`、
`the_about_page_states_two_facts`、`the_pill_switch_takes_the_pills_off_and_persists`、
`the_topo_switch_resorts_and_persists`、`the_restore_last_switch_is_read_back_at_startup`、
`the_settings_card_closes_without_firing_anything`、`the_modal_card_fades_in_and_settles_at_full_opacity`。

**踩了一次自己的坑（这次是判据，不是产品）**：`the_settings_card_is_the_measured_size` 头一次跑
红在 `left: (426.0, 45.59)`——量到的是卡里那块扩展描述，不是卡底。挖下去是 egui 的 `Area`
**淡入**（`area.rs:152 fade_in: true`，`Style::animation_time = 0.2`）把整层颜色乘了一遍，
而无头帧的 `RawInput::time` 一直是 `None`，墙钟在两帧之间几乎不走，于是**淡入永远停在中间**：
白卡底在测试里是 60/255，标题从白色文字里穿出来。两条路：关掉淡入（改产品，为了测试）或
量**淡完那一格**。选后者——`settled_frame` 让时钟走 0.4s，判据量的是那一帧。并且配一条
双向判据 `the_modal_card_fades_in_and_settles_at_full_opacity`：头一帧不许是全白（淡入没在跑），
淡完那格必须是全白（淡入走不完，比如 Area 的 `Id` 不稳）。只加一头，另一头的坏法就漏了。

| # | 变异（把产品改坏） | 红了什么 |
|---|---|---|
| M1 | `add_repo` 拒绝分支 `return false` → `true` | `a_path_that_is_not_a_repo_is_refused_without_touching_the_list`：「拒了一条就把卡关了，打错的那串路径跟着没了」 |
| M2 | 提交关卡 `!raw.is_empty()` → `!msg.is_empty()` | `an_empty_message_keeps_the_commit_card_open`：「只填了描述也把卡关了」——摘要才是必填那格 |
| M3 | 确认卡也走 `land`（`from_confirm` → `false`） | `the_commit_card_amend_goes_through_the_confirm_card` + 既有两条（`ticking_amend_rewrites_head…`、`aborting_a_merge_asks…`）：卡关掉又立刻重开，死循环 |
| M4 | `PREF_H` 409 → 380 | `the_settings_card_is_the_measured_size` 给 `left: (855.0, 380.0)`——**尺子是那一帧，不是那个常量**，常量自己改红了才算这条判据有效 |
| M5 | 拿掉 `log_commits` 认 unborn 那一支 | 核心 `a_repo_without_any_commits_has_an_empty_log` + `the_new_repo_tab_initializes_a_directory_and_opens_it`（note 里露出 git 128） |
| M6 | `p.save(self.conn.as_ref())` → `p.save(None)` | 三条「落库」判据红；**纯行为那几条仍绿**——开关当场有效和下次启动还有效是两件事，只测前者就是假绿 |
| M7 | Clone 档去掉 `!dest.is_empty()` | `a_clone_needs_both_fields` |
| M8 | `if *push_after` → `if false` | `ticking_push_after_commit_lands_on_the_remote` |
| M9 | 模态 Area 加 `.fade_in(false)` | `the_modal_card_fades_in_and_settles_at_full_opacity`（头一帧就全白） |
| M10 | `Modal::add_repo()` 初始档 Open → Clone | `the_add_repo_card_tabs_change_what_the_field_asks_for` + `an_empty_bookmark_list_still_offers_a_way_in` |
| M11 | 拿掉 `db::add_repo(c, &root, &name)` | `an_added_repo_is_written_to_the_database`——列表当场多了那条，重启就没了 |

还原 11 处变异全走 `/tmp/gitx-mut-47/` 的 `cp` + `cmp`（每跑绿一次重刷快照，上一批那条规矩在这儿
救了一次），`git diff --stat` 对过没有残留。

**仍然没看到过的**

- **真窗口这三张卡都拍到了**（欠的目视还上了），而且是量的不是看的：截图 @2x，
  设置卡白底连读 854×408 pt 落在 (98, 70.5)、添加卡 379×115 @(335.5, 215)、
  提交卡 379×245 @(335.5, 150)。窗口 1050×545，居中算下来分别是 (97.5, 68) / (335, 215) /
  (335, 150)——每一头差的那 1px 是抗锯齿边。**卡溢出窗口、字号、CJK 都在这三张里对过。**
- **但卡是探针叫出来的，不是点出来的**：临时在 `main.rs` 里读 `GITX_SHOT=add|commit|settings`
  启动即挂卡，跑完已 `cp /tmp/gitx-mut-47/main.rs src/main.rs` + `cmp` 还原，`grep GITX_SHOT`
  空。所以**从工具条点 ⊕ / ⊙ 真的把卡叫出来**那一条路径在真窗口里仍然没走过——合成点击被
  `-25211 osascript 不允许辅助访问` 挡着，这条目视这台机器上做不了。
- **卡上的交互一次都没在真窗口做过**：打字、切档、点开关、按 Enter、按 Esc、点遮罩、
  提交卡真提交一条下去。全部只有无头证据。淡入这件事**肉眼没看过**——无头帧里它是停格的，
  真窗口里 0.2s 一闪，没人确认它好看、也没人确认它不闪。
- **克隆 / 新建两档没拍过**（截图停在默认的「打开已有」），「关于」那一档也没拍过（停在「通用」）。
- 提交卡那个摘要+描述框在真窗口里**看着比预期高**：框从标题下面一直留到复选框上面，
  中间一大片空白（卡 245pt，框占了 80pt 而里面只有两行字）。SourceTree 那块内联框的
  摘要/描述比例没量过，所以没动它——**这是一处已知没定的几何**，别当它是对的。
- 探针实例被 `AXRaise` 之后崩过一次：`NSRangeException: Cannot remove an observer
  <_NSTouchBarFinderObservation …> for the key path "nextResponder" from <WinitView …>`。
  没诊断、没判据，也不知道是探针特有（启动即挂卡）还是产品特有——第二个实例同样 raise 过、
  没崩。真窗口用户手点标题栏/切焦点会不会撞上，**没看过**。
- **添加仓库卡没有基准可比**：SourceTree 那一屏是系统文件选择器，我们这三档是自己设计的，
  「像不像它」这个问题在这张卡上没有答案，只有「我们有没有把它做顺手」。
- 提交卡与内联提交框是**两份状态**（卡上那份是 `Form::Commit { desc, amend, push_after }`，
  内联那格是 `State::commit_msg`）：卡上打的字不会出现在内联那格里，反向也是。
  这是设计上的选择还是漏的，没定——判据只测了「卡上打字 → 落到仓库」那一条。

## 推送 / 拉取卡 + 整份差异按文件折叠（任务 #48，2026-10-23 深夜）

用户一句：「继续，完善ui功能」。这一批把工具栏里剩的两枚（拉取、推送）接上真 git，
并把路线图里「大补丁在 `diff --git` 边界折叠」做完。

**决定与依据**

- **两张卡照 `.nib` 量，不套 `MODAL_ROW_H` 那套流水布局**：`GitPushSheet` 内容区 650×271、
  `GitPullSheet` 614×299，每一格坐标都在 `theme.rs` 的 `PUSH_*` / `PULL_*` 里，
  `Modal::rows()` 对这两支返回 0。规则③：它有、我们没有 → 连尺寸一起照。
- **推送按行发 refspec**：卡上「远程分支」那一格说的算，所以走
  `git push <远端> <本地>:<远端名>` 而不是裸分支名（裸名字走 `push.default`，那是另一件事）。
  远端名为空当场拒——`main:` 这种半截 refspec 的报错说的是左边、坏的是右边。多行依次推、
  失败即停、不回滚（和 git 自己推多条一致）。
- **拉取先切再拉**：`git pull <远端> <分支>` 只拉得进当前分支，目标不是当前那条时先
  `checkout`，切失败就不拉——在错的分支上拉一次，冲突落到工作区里比报一句错难收拾。
  `--rebase` 与 `--no-rebase` 都明写，不让策略落回仓库配置。
- **「刷新」是正文右上那枚，不是卡脚主按钮**：nib 里 `PULL_REFRESH` 在 (513, 72) 87×32。
  它跑 `git fetch <远端>`，卡留着不关；新快照落地后「远程分支」那一列自己换。
  判据因此走 `click_card`（整张卡里按文字找），`click_card_button` 只看脚部，找不到它。
- **折叠只在 `diff --git` 边界折**：文件头带本身不折，点一下在折/展之间翻；可见下标
  `diff_rows` 在**点击时**重建（O(n) 只发生在点击那一刻），不是每帧过滤。
  换补丁/换仓库/换选中都清空折叠状态——这一份的第 3 个文件不是上一份的第 3 个。
- **文件头只在整份差异里画**（`path.is_none()`）：单文件差异顶上那条标题已经写着路径，
  再画一遍只是把同一句话说两次。

**改了什么**

- `src/ui/diffmodel.rs`：`Kind::File`、`DiffLine.file/hunk`、`layout(patch, show_files)`、
  `diff_path` / `unquote`（引号路径按最后一个 `" "` 从右切）。
- `src/ui/state.rs`：`diff_rows` / `collapsed`；`PushRef` / `PushRow`、`PushBehavior`
  （五档只决定初勾，不进 git 实参）、`Form::Push` / `Form::Pull`、`Modal::push` /
  `Modal::pull`、`pull_modal()`。
- `src/ui/widgets.rs`：`push_card` / `pull_card` / `cell` / `cell_left` / `cell_popup`、
  `primary_action` 的 Push/Pull 两支、`primary_closes`。
- `src/ui/app.rs`：`request` 按 target 决定画不画文件头；`diff_pane` 文件头带 + 折叠；
  `Action::PushRefs` / `Action::PullFrom`；`fetch_remote` 那条（刷新不关卡）。
- `src/ui/theme.rs`：`PUSH_*` / `PULL_*` 两组实测常量。
- `src/git.rs`：`push_ref`、`push_all_tags`、`remote_branches`、`pull(..., PullOpts)`
  （明写 rebase 策略）。
- `src/geometry.rs`：`pull_cell` / `pull_menu_shows` / `pull_pick` / `push_row_box` /
  `push_remote_cell` / `menu_shows` / `retype_at_card`，与下面那批判据。

**判据 + 反向变异表**（核心 99 例、app 148 例，`scripts/gates.sh` 四条全绿）

新增核心：`a_push_row_lands_under_the_name_on_the_card`、
`a_push_row_with_a_blank_target_never_reaches_git`、
`remote_branches_are_listed_per_remote_without_the_prefix`、
`push_all_tags_sends_the_tags_and_only_the_tags`、`pull_options_change_what_lands_in_the_history`。

新增 app：`a_multi_file_diff_folds_one_file_at_a_time`、
`opening_a_dirty_repo_shows_its_working_diff_without_a_click`、
`the_push_card_is_the_measured_size`、
`the_push_card_shows_every_local_branch_and_where_it_would_land`、
`the_push_behavior_pref_picks_which_rows_start_checked`、
`the_push_card_only_fires_when_something_is_picked`、`the_pull_card_is_the_measured_size`、
`the_pull_card_shows_the_three_rows_and_the_options`、
`the_pull_card_lists_only_the_selected_remote`、
`the_push_preferences_change_what_the_push_card_starts_with`、
`the_push_card_sends_only_the_checked_rows_under_the_names_it_shows`、
`pulling_lands_on_the_local_branch_the_card_names`、
`pulling_a_diverged_remote_merges_or_rebases_as_the_switch_says`、
`the_refresh_button_brings_the_remote_branch_column_up_to_date`。

| # | 变异（把产品改坏） | 红了什么 |
|---|---|---|
| M1 | `request` 里 `show_files` 恒 `false` | 折叠判据 600 帧等不到两条文件头 |
| M2 | 重建可见行时 `filter(... || true)` | 「折叠之后可见行没变少」 |
| M3 | 文件头 `Sense::click()` → `Sense::hover()` | 「点了 a.txt 的文件头但它没被折叠」 |
| M4 | 推送表去掉 `.filter(|r| r.picked)` | 「只推勾上的那几行」——没勾的也进了实参 |
| M5 | 拉取目标分支那一支 `checkout` → `Ok(())` | 「没切到要拉进的那条上」 |
| M6 | 刷新后不跑 `FetchRemote` | 刷新判据超时，`from-afar` 一直不出现 |
| M7 | `PUSH_W` 650 → 640 | 推送卡实测尺寸判据（尺子是那一帧） |
| M8 | `PULL_W` 614 → 600 | 拉取卡实测尺寸判据 |
| M9 | `PushBehavior::Matching` 的 `picks` 由 `true` → `false` | 「推送偏好决定哪些行预先勾上」 |
| M10 | `pull` 里 `opts.rebase && false` | 「分岔时按开关合并或变基」——历史形状不对 |
| M11 | `open()` 里删掉第一格差异请求 | 「开仓就有工作区差异」600 帧等不到 |
| M12 | 拉取卡分支列去掉 `starts_with(prefix)` | 「只列选中远端的分支」——别的远端混进来 |
| M13 | 主按钮的「一条都没勾」闸拿掉 | 「没勾任何行时按不动」 |
| M14 | 推送表只遍历当前分支 | 「列出每一条本地分支」 |
| M15 | 拉取卡第二行标签改成「远程分支：」 | 「三行标签与选项」 |
| M16 | `Form::Push` 的 `tags` 恒 `false` | 「偏好改变推送卡初值」 |

16 处变异全部先红后 `cp` + `cmp` 还原（快照 `/tmp/gitx-mut-48/`），`git status` 对过没有残留。

**仍然没看到过的**

- **真窗口里这两张卡没拍过**：没有 `GITX_SHOT` 探针这张截图，坐标只有 nib 数值与无头判据；
  卡在 1050×545 窗口里居中后底边还剩多少、CJK 字号对不对，肉眼看的是「没截」。
- **推送 / 拉取只连过本地裸仓库**：没有网络远端、没有凭据 / SSH / 加速节点那条路；
  推送失败时前半截已经落地、`note` 怎么措辞，只有核心层判据，没有真远端。
- **折叠只在无头帧里点过**：真窗口里大补丁折开的手感、折叠后横向滚动宽度、
  折到视口外的文件再滚回去位置对不对，都没看过。
- **改名 / 二进制 / 引号路径的文件头**：`diff_path` 只被 `layout` 层的判据读过一眼，
  折叠判据用的是 `a.txt` / `b.txt` 这种最普通的路径；`diff --git a/x b/x` 里带空格的那条没走。
- **推送卡表格**：行高 16pt、表头 28pt 是 nib 的数，但 egui 的行内控件不按 16pt 自动收，
  真窗口里可能挤；无头判据只量了卡框和文字在不在，没量行距。

## 差异区搜索（任务 #49，2026-10-23 深夜）

**决定与依据**

- **搜索是过滤，不是高亮**：补丁动辄上千行，高亮还得一路滚着找；过滤直接把不相关的行拿掉。
- **命中行留下，文件头与 hunk 头也留下**：几段命中混排时没有文件头就不知道属于哪个文件；
  没有 hunk 头就丢了行号范围（`块 2： 行 12-18`）。这是「上下文」不是「碰巧没被筛掉」。
- **只在状态变的那一下重建**：空串走便宜分支（只按折叠筛），有词才扫整份补丁；
  敲字看 `changed()`，帧里不重扫。2.8 万行的补丁每帧过一遍会直接掉帧。
- **换补丁 / 换仓库清空搜索**：上一份补丁的词对着这一份多半一个字都不命中，
  留着就是打开新差异先看到「没有匹配的行」。
- **命中全无时说一句「没有匹配的行」**：整块留白会让人以为差异没取回来。
- **输入框显式 `id_salt("diff-search")`**：灰带里只有这一格，焦点不该跟着筛剩多少行漂。
- 参考图里这条搜索**没有量到宽高**（灰带边界在图上不清楚），所以 `DIFF_SEARCH_W/H`
  是估的——按参考契约，估出来的值要和「没看到过的」一起登记。

**改了什么**

- `src/ui/state.rs`：`diff_search` 字段。
- `src/ui/app.rs`：灰带右端的输入框、`rebuild_diff_rows()`（折叠也改走它）、
  `Msg::Patch` 清空搜索并重建、`open()` 清空、空结果文案。
- `src/ui/theme.rs`：`DIFF_SEARCH_W/H` 两个估值常量。
- `src/geometry.rs`：新判据；`shell` 夹具补 `diff_search`。

**判据 + 反向变异表**（核心 99 例、app 149 例，`scripts/gates.sh` 四条全绿）

- `the_diff_search_keeps_only_matching_lines_with_their_context`：敲「第三行」→
  命中行、a.txt 的文件头、hunk 头留下，b.txt 整份消失；按 End 再三下退格清空，
  两份文件都回来（`locate` 点中的是灰带上先画的那格框，不是差异里同名的行）。
- M1：`rebuild_diff_rows` 里 `let q = String::new()`（搜索失效）→ 「没命中的行还画着」。
  先红后 `cp` + `cmp` 还原（快照 `/tmp/gitx-mut-48/`）。

**仍然没看到过的**

- **搜索框的宽高是估的**：170×20 没在真窗口里拍过，中文提示语会不会被截、
  深色模式下边框看不看得清，都没看。
- **只测过一条子串**：大小写混合（代码里 `to_lowercase`）、多词、正则、命中跳转都没测；
  egui 版也没有「上一个 / 下一个」。
- **真实大补丁的重建开销**：只在无头小补丁上跑过，2.8 万行的补丁敲字时会不会卡，
  没有量过；重建是 O(n)，只在敲字那帧发生。
- **搜索与折叠叠在一起**：判据没覆盖「先折一个文件、再搜另一个文件里的词」的组合。

## 多远端：默认远端 + 推送行为五档，与两条假绿的更正（任务 #43/#49/#50/#51/#52，2026-10-24）

上面 #48 那批把两张卡的**形**照 nib 摆好了；这批补的是**多远端**这条没人走过的路——一本仓库有两个
远端时默认走哪条、五档「推送行为」到底改什么、以及最要紧的：**回头查上面那些绿是不是真的**。
查出来两条假绿，都记在下面。

**决定与依据**

- **五档的文案与顺序逐字取自 nib，今天实测复核过**：`PreferencesWindow.nib` 里那枚弹出按钮打出来是
  `MENU items: 无 | 匹配 | 上流 | 简单 | 当前`，归档的选中项是 `匹配` → SourceTree 的默认那档就是
  `matching`（`PushBehavior::Matching` 的注释就钉这条）。
- **但它只改预选，不进 git 的实参**：卡上的推送一律带明确 refspec，而带 refspec 的 `git push`
  **完全无视** `push.default`。把这一档当成 `-c push.default=…` 传下去等于传了个不起作用的参数，
  还要谎称「选了就有区别」。所以五档唯一的可见后果就是表格里预先勾哪几条。
- **默认远端那条链不猜 `origin`**：`当前分支的上游 > 偏好的默认远端 > 空`。落到「空」时那一格留空、
  主按钮按不动——一本仓库可以先推 fork 再推 upstream，替他选一条就是替他做错的那条。
- **`allow_force` 是闸，不是装饰**：关着的时候「强制推送」那枚勾**摆都不摆**。摆一枚点了没用的勾
  等于没有闸。
- **不勾变基就明写 `--no-rebase`**（这批的**真 bug**，是被判据跑出来的，不是读代码读出来的）：
  git ≥ 2.34 遇到分岔又没给合并策略时直接拒跑（「need to specify how to reconcile divergent branches」），
  此时策略落到了**仓库配置**头上，而卡上那枚勾才是用户此刻的选择。只在传 `--rebase` 的那一支写 flag，
  另一支什么都不传，等于「不勾」这件事没有说出口。

**判据加固：两条假绿被抓出来**

1. **夹具不够 → 「A 不压 B 但 B 让位」**（方法论第 2 条）：`with_remotes()` 原本只有 `main`（上游同名）
   和 `feature/x`（没上游），上流/简单/当前三档算出来的勾选**一模一样**。把 `Simple` 写成
   `upstream.is_some()` 改坏后**全绿**。补两条分支——`tricky`（上游 `origin/other`，不同名）与
   `docs`（上游同名但**不是**当前那条）——五档的勾选结果两两不同，那条变异当场红：
   `left: [true,false,true,true] right: [true,false,false,true]`。
2. **尺子就是被测对象**（方法论第 1 条的变体）：那一档有**两条独立的路**——`label()` 走 `index()`，
   落库走 `key()`。判据原来只读 `app.push_behavior` 和 `Prefs::load`，所以把 `from_index` 的
   `3`/`_` 两项互换（界面显示成「简单」、存的还是「current」）**不会红**。补两条：那一格要把选中的
   那一档**念回来**（`card_has("当前 ▼")`），以及重开的推送卡上勾的必须是 `feature/x` 那一行。
3. 另外两条是顺手补的洞：表格首列原来只比第 0/1 行，把方框绑到 `row.track` 才红出「点一行带走后面几行」
   → 判据补 `rows[2..]` 全勾；「跟踪？」那一列的初值（= 这条还没有上游）此前没人问。
4. **遮罩会让人以为产品坏了**：模态卡的遮罩铺满全屏，点在任何控件**命中矩形之外**都算「点外面」→ 关卡。
   `MenuButton` 的命中矩形只有文字那么宽，按单元格**正中**恰好落在遮罩上，判据于是报「卡没了」。
   `pull_cell` 因此贴左走 28pt，注释写明「x 只敢往左偏」。这不是产品的错，是判据的坐标不老实。

**改了什么**

- `src/git.rs`：`pull` 的另一支补 `--no-rebase`（见上面那条真 bug）。
- `src/ui/state.rs`：`Prefs` 多出默认远端 / 五档 / 两枚勾（一共七条，`KEY_*` 各一格）；
  `PushBehavior` 的 `label`/`index`/`from_index` 与 `key`/`from_key` **两套**反向函数分开写；
  `picks()` 那一段排版在变异还原时撞坏过一行，顺手修回。
- `src/ui/app.rs`：`push_modal` 的远端初值走那条三段链；`Action::PullFrom` 先切再拉；
  「刷新」落 `Action::FetchRemote`（卡不关）。
- `src/ui/widgets.rs`：推送表四列的初值（远端侧预填同名、「跟踪？」= 没有上游）、主按钮的两道闸。
- `src/geometry.rs`：`with_remotes()` 从两条分支扩到四条、`pull_cell`/`pull_pick`/`pull_menu_shows`、
  上面那几条加固断言。

**判据 + 反向变异表**（核心 99 例、app 149 例，`scripts/gates.sh` 四条全绿）

本批的账一次列全。和 #48 那张表有重叠，重叠处如实标出：M2 是那边 M9 的另一半（那边改 `false`、
这边改成 `is_current`），M10=那边 M13、M11=那边 M4、M13=那边 M5、M16=那边 M6、M17=那边 M12、
M20=那边 M15；那边的 M7/M8 改的是两张卡的**宽**，这边 M18/M19 改的是**高**——同一条判据的两个方向。

| # | 变异（把产品改坏） | 红了什么 |
|---|---|---|
| M1 | `picks()` 的 `Nothing => true` | 五档预选那条，`[true,true,…]` 对不上 `[false,false,…]` |
| M2 | `Matching => branch.is_current` | 同一条，Matching 那行 |
| M3 | `Upstream => upstream.is_none()` | 同一条，Upstream 那行 |
| M4 | `Simple => true` | 同一条，Simple 那行 |
| M5 | `Current => true` | 同一条 + 「偏好选了『当前』，重开的卡却勾了别的几条」 |
| M6 | `Simple => upstream.is_some()` | **第一次全绿**；夹具补 `tricky`/`docs` 之后才红（假绿 1） |
| M7 | `from_index` 的 `3`/`_` 互换 | **第一次全绿**；补「当前 ▼」念回来之后才红（假绿 2） |
| M8 | `key()` 的 `Current => "matching"` | 「五条没一起落库」 |
| M9 | `push_modal` 的远端初值硬编码 `origin` | 「默认远端没成为卡上那一格的初值」 |
| M10 | 主按钮的「远端空着 / 一条都没勾」那道闸拿掉 | `the_push_card_only_fires_when_something_is_picked` |
| M11 | `primary_action` 去掉 `.filter(\|r\| r.picked)` | 「只推勾上的那几行」——没勾的也进了实参 |
| M12 | refspec 右侧改用本地名（无视那一格填的） | 端到端那条：改了远端名的分支推成了旧名 |
| M13 | `PullFrom` 跳过 `checkout` | 「没切到要拉进的那条上」 |
| M14 | `pull` 里无视 `opts.rebase` | 分岔那条：勾了变基却走了合并（父提交 2 ≠ 1） |
| M15 | `--no-rebase` 去掉 | 分岔那条的另一半：git 直接拒跑，note 报错 |
| M16 | 「刷新」后不跑 `FetchRemote` | 刷新那条 600 帧等不到 `from-afar` |
| M17 | 远程分支列去掉 `starts_with(prefix)` | 「只列选中远端的分支」 |
| M18 | `PUSH_H` 271 → 270 | `the_push_card_is_the_measured_size` |
| M19 | `PULL_H` 299 → 298 | `the_pull_card_is_the_measured_size` |
| M20 | 删掉「拉取到本地分支：」那行标签 | `the_pull_card_shows_the_three_rows_and_the_options` |
| M21 | 表格首列绑 `row.track` 而不是 `row.picked` | 「点一行却把后面的行一起带走了」+ 端到端推错了分支 |
| M22 | 忽略 `allow_force`（那枚勾恒摆） | 「闸关了，卡上那枚勾还摆着」两条 |

M18–M22 这五条一起改坏、跑一次全量，按红灯归属归因（7 红 = 5 条变异，M21/M22 各多杀一条）；
还原全部走 Edit 就地翻回——本仓库有过 `perl -pi` 误伤同一字符串第二处的记录，这批不再用批量替换。

**同一批把「nib 读不到数值」这条旧结论推翻了**（三处更正已写回文档）：`NSNib` 实例化后 frame、
菜单项、`rowHeight`、列宽全都读得出来。连带查出设置卡那个 409 是把 441 又减了一遍标题栏。
今天顺手把上面 #48 引用的那几个数**重新读了一遍**，全部对上：`GitPushSheet` 内容区 650×271
（窗口 frame 650×303）、`GitPullSheet` 614×299（frame 614×331）、三行标签
「从仓库拉取：/要拉取的远程分支：/拉取到本地分支：」、`刷新` 那枚 `{{513,195},{87,32}}`
（换算成距顶 = (513, 72)，正是代码里 `PULL_REFRESH` 那个矩形）、「选项」框里四行开关文案逐字一致。
另外量到两扇我们还没有的窗：偏好「自定义操作」页内容区 855×244、`GitRepoWindow` 内容区 1050×497
（后者比我们目前用的 1050×545 矮 48pt，是不是把工具栏那 52pt 也算进了内容区，#40 目视时一并核）。

**仍然没看到过的**

- **真窗口目视照旧欠着**：合成点击进真窗口这条路被 `-25211（osascript 不允许辅助访问）` 挡着，
  推送/拉取两张卡**一次都没在真窗口打开过**。卡上四列表格（行高 16pt）在 egui 里会不会挤、
  弹出按钮在 650pt 宽的卡上文字会不会截，只有 nib 的数和无头判据说话。
- **只连过本地裸仓库**：没有网络远端、没有凭据/SSH 那条路；推多条时前半截已落地、后半截失败的
  `note` 怎么措辞，只有核心层判据。
- **五档与 refspec 的组合**：判据钉的是「预选哪几条」，没钉「预选错了会不会推漏」——
  用户手工把某一行勾掉之后卡发出去的实参只由表格决定，这条路径靠的是 M11/M12 那两次红，
  不是靠一条独立判据。
- **上游指向一条已经被 `git remote remove` 掉的远端**：一个分支在 git 里只有**一个**上游
  （`branch.<name>.remote` 就一格），所以那种远端不是「候选之一」，而是**已经不存在的名字**。
  按代码读下来的行为是那一格照样念它、URL 那格随之为空（`remotes` 里找不到），
  但这条组合没有判据，真窗口里长什么样也没看过。

---

## 界面重设计：首页与弹窗风格定稿（2026-10-24）

这批**只写文档，一行代码没动**。用户 2026-10-24 拍板换锚：不再复刻 SourceTree，改成
**现代化清爽风**（向 GitHub Desktop / Fork 靠），力度是「皮肤 + 结构」——布局一起动。
于是 `docs/DESIGN.md` 成为 UI 的唯一事实来源；`geometry.rs` 里 68 处「参考图实测」的锚
以后一律改挂到它的章节号上（**还没改**，见下面「仍然没看到过的」）。

**决定与依据**

- **换锚不是「美化一下」**：参考图常量（`TOOLBAR_H 52`、`SIDEBAR_W 141`、`SIDE_CAT_H 47`……）
  是「照抄」时代的产物。继续拿它们当判据锚，等于把旧皮肤钉死在测试里，新设计永远落不了地。
- **首页两条顶带并成一条 46pt**（`TOOLBAR_H 52 + TAB_H 24` → `HEADER_H 46`）：仓库 tab 从
  独占一行降级成胶囊开关，和仓库名、动作组同排；窗口少一条带，日志区多 30pt。
- **选中态从实心蓝底白字改成浅蓝 tint + 左缘 2pt 主色条**：实心蓝在暗色下对比过强，
  也压掉了图序列的车道色；tint 让「选中」和「ref 药丸」同族，两个列表（日志/侧栏）一致。
- **文件状态色块 14pt 直角 → 12pt 圆角 3**：14pt 是参考图量的，但直角方块在 13px 行高里
  比文字还重；12pt / 圆角 3 与勾选框同族。
- **弹窗去掉两条格线**：现实现标题带下沿 + footer 上沿各一条 `RULE`，卡被切成三块，
  像带格线的表。改成语义间距（16 / 12）分组 + 真阴影，卡才像浮起来的卡。
- **确认卡单独一档**（380 宽、红圆标、红色主按钮）：此前确认卡和表单卡同尺寸同色，
  「不可逆」只能从文案里读出来。
- **toast 只换皮肤**：位置（状态栏上方 8pt）与 8 秒生命周期**不动**——它们有判据钉着，
  换皮不动行为。
- **空态补成规范**：没有仓库时 LOG 区居中欢迎页 + 两枚入口。此前空态没有设计，
  各面板各写一句「还没有仓库」。

**改了什么**

- 新增 `docs/DESIGN.md`：设计原则、首页布局表、Token（亮/暗两套色板、字级、间距、圆角、
  图序列车道色、状态色块）、组件规范（按钮 / 输入 / 开关 / 分段 / 药丸 / 选中态）、
  弹窗体系（遮罩、三档宽度、表单卡、确认卡、右键菜单、toast）、§6「旧常量 → 新 token」迁移对照表。
- 新增 `docs/design-preview.html`：单文件静态预览，首页主窗口 + 空态 + 弹窗四件套 + Token 表，
  右上角切亮/暗；不依赖网络与构建，双击即看。
- 本台账 §契约 补一条 2026-10-24 换锚声明（参考图降级为历史素材，不再作设计锚）；
  台账加一行，本节记全文。

**判据 + 反向变异表**

这批**没有判据、没有变异**——因为代码一个字没改。下一批必须补上的：

- `geometry.rs` 68 处「参考图」「参考图实测」改挂 `DESIGN.md §N`；新 spec 里**没在真窗口量过**
  的值（暗色整套、阴影、字重）必须在注释里明写「取自 DESIGN.md，未实测」，不许冒充量出来的数。
- 按旧值拍阈值的判据要重拍，否则改完照样绿（**假绿**）：
  `bands_match_the_measured_reference`（52+24 → 46）、侧栏 141 → 188、`ROW_H 26` → 28、
  `STATUS_H 26` → 24、`MIN_W 870` → 860。
  **进度（2026-10-25）**：第一条已在 S6-2 改名重拍为 `bands_match_the_design_spec`；
  `MIN_W` 870 → 860 只是常量换了、**"由判据守"那句证伪了**（见 S6-2 全文与 `DESIGN.md` §7）。
  侧栏 188 / `ROW_H 28` / `STATUS_H 24` 还没动，分别归 S6-3 / S6-4 / S6-5。
- 选中态判据若写的是「整行铺 `SELECTED`」，要改判 tint 底 + 左缘 2pt 条，否则新皮肤下
  那条判据永远杀不死实现。
- `COMMIT_H 96` 这个预算是按 Inter 行盒算的；字级从 12.5/11.5 换成 13/12/11 之后要重新核。

**仍然没看到过的**

- **新皮肤一次都没有在真窗口里目视过**：`design-preview.html` 只是 HTML 示意，
  egui 的圆角、阴影、字体渲染和浏览器不是一回事；卡片阴影尤其——egui 没有 CSS 那种阴影，
  只有多层描边近似（现实现那三圈就是这么来的）。
- **暗色根本没实现**：§3.1 给了暗色值，但 `theme.rs` 现在只有一套亮色常量，也没接过
  `Theme::Dark`。暗色那半张表目前纯属设计稿。
- **`MIN_W 860` 是算出来的，不是量出来的**：870 是旧布局无头扫出来的；合并顶带后可用宽度变了，
  这个数要重扫一遍才算数。
- **溢出菜单 `»` 只是提案**：顶栏收窄时动作按钮怎么收、仓库 tab 怎么截断，文档写了设计意图，
  没有任何实现，也没有判据。


---

## 换锚 S6-2：两条顶带并成一条 46pt（2026-10-25）

`DESIGN.md` §2 + §4.1 的第一次**代码落地**：`TOOLBAR_H 52` + `TAB_H 24` 两条带真的并成
`HEADER_H 46` 一条，`tab_bar()` 整个函数删掉。锚点同时换干净——这一带新增/改写的常量、
注释、判据一律挂 `DESIGN.md §N`，不再出现「参考图量出来」的出处。

**决定与依据**

- **一栏一排**：红绿灯 inset 92 不变 → 左组是仓库**胶囊 tab**（选中 = `ACCENT_SOFT` 底 +
  `ACCENT_INK` 字 + 真字重 600）+ 一枚幽灵「＋ 添加仓库」；右组是分支 chip（名字 12px 次要档，
  `↑n ↓m` 只在真有涨跌时才出现）+ 11 枚 28×28 纯图标按钮，整组贴右沿让 12，彼此让 2。
  旧那行「xxx (Git)」标题按 §2 删掉——tab 自己就是仓库名。
- **分隔线画在父 ui 上**：`Frame` 的 show 闭包里 `ui.max_rect()` 已经被 `inner_margin`
  收到 92..1038 / 9..37 那一格，在里面画只能画出"让了边距的一小截"。§2 要的是横贯整窗、
  贴带外沿的那一条，所以先 `let outer = ui.max_rect()`，`.show()` 完之后用
  `ui.painter_at(...)` 画。
- **中文标签从顶栏消失**：`TOOLS` 第二个字段只留给 tooltip 和（还没实现的）`»` 溢出菜单。
  真线描 SVG 排在 S6-7（S6-6 已被弹窗体系占用），在那之前用字体链里确实存在的字形顶着——上一版有七个是豆腐块。

**判据（162 条，比这批开始前多 6 条）**

新增/重拍的顶栏判据：`bands_match_the_design_spec`（原 `bands_match_the_measured_reference`）、
`the_header_numbers_are_the_design_md_values`、`the_active_repo_tab_is_an_accent_capsule`、
`the_action_group_is_icon_only_and_flush_right`、`the_branch_chip_reads_name_then_counts`、
`the_add_repo_entry_is_a_ghost_pill`、`the_header_divides_itself_with_a_1px_line`、
`nothing_is_drawn_under_the_traffic_lights`、`the_header_has_no_overlapping_widgets`
（原 `the_top_bands_have_no_overlapping_widgets`）、`the_window_itself_is_floored_at_the_spec_size`
（原 `..._at_the_measured_size`）；`the_toolbar_band_is_the_window_titlebar` **名字留着**
（改名叫 `the_header_band_...` 会让 PROCESS 里 #34 那条"52pt 就是标题栏"的取证链断掉），
只把注释改挂 §2。每条都把值写成**字面值**（`0xE8F1FD` / `26.0` / `1024.0` / `45.5`），
不是常量比常量。

**反向变异表**

| 变异（都在 `src/ui/`，验完还原） | 红的那条 | 报的话 |
|---|---|---|
| `repo_tab` 底色 `ACCENT_SOFT` → 白 | `the_active_repo_tab_is_an_accent_capsule` | 选中胶囊的底色不是 §3.1 的 ACCENT_SOFT |
| `ghost_tab` 描边 → `Stroke::NONE` | `the_add_repo_entry_is_a_ghost_pill` | 顶栏该只有一枚描边胶囊：`[]` |
| 分支名 `TEXT_SECONDARY` → `TEXT_MUTED` | `the_branch_chip_reads_name_then_counts` | 分支名不是 §3.1 的次要档 |
| `ICON_PX` 14 → 13 | `the_action_group_is_icon_only_and_flush_right` | 图标的字号不是 §4.1 的 14px |
| `TAB_PILL_PAD` 11 → 6 | `nothing_is_drawn_under_the_traffic_lights` | tab 文字左沿不是 92+11=103 |
| `HEADER_H` 46 → 40 | numbers 那条 + 分隔线那条 | 而 `bands_match_the_design_spec` **仍绿**——它问"带是不是白的"，数归 numbers 那条管（分工，不是漏） |
| `ICON_BTN` 28 → 40 | `the_action_group_...` | 中心距那条，1639 |
| `HEADER_RIGHT` 12 → 21（只改消费点） | `the_action_group_...` | 同一条，同一个位置——证明这个常量真被吃到，不是只在字面值判据里自说自话 |
| toolbar / status 的 `Frame` 底色 → `BG_INSET` | `bands_match_the_design_spec` | 带底色不是 §2 BG_WINDOW（`#F0F1F3`） |
| 把旧的中文标签画回 `icon_button` | `the_action_group_...` | **第一版没红**，见下面假绿一 |
| 删掉 toolbar 末尾那句 `line_segment` | 只有 `the_header_divides_itself_with_a_1px_line` | 全量跑过：161 绿 1 红，和注释里那句"只有这一条会红"对上 |

**抓到两条假绿（都记进方法论）**

1. **按中心点筛带会放过"越线的字"**。`all_text_rects(band)` 用文字矩形的**中心**判断在不在
   `0..=46`，而 28 的按钮框正好占满内容高（`46 − 9 − 9`），标签画在框底下时中心是 **47**——
   屏幕上看得见，判据却当它不在顶栏。这条变异第一次跑是绿的。改成按 `min.y < HEADER_H` 筛
   （`visible_texts`，裁剪后仍可见），并先钉「筛子收满了东西」`in_header.len() >= 12`，
   再跑才红。**这是「过程判据的夹具自己没生效」那一族的近亲：筛子的边界和内容的边界不是一回事。**
2. **改名撞上同名常量 = 静默重绑**。把日志表头那条从 `HEADER_H(24)` 改名成 `LOG_HEAD_H`，
   同时新写了 `HEADER_H = 46` 给顶栏；`geometry.rs` 里三处旧消费点（`head_band`、
   `assert_eq!(HEADER_H, 24.0)`、列竖线跨度）没报错，而是**安静地改读 46**，于是"表头高 24"
   这几条判据其实一直在比顶栏。暴露它的是那句 `== 24.0` 的字面值钉法：列竖线那条报"带在
   66..112、线落在 77.5/100.5"，未提交虚拟行那条报"灰带在 y 101..127、预期 112"——两个都是
   顶栏减表头算出来的坐标，一眼就不是日志区。教训：改名之后要 grep 旧名字，别信编译器——
   它只认得"还在"。

**结掉/新增的欠账**

- 把 2026-10-24 那节「仍然没看到过的」里 **`MIN_W 860` 是算出来的**那条结掉了：扫过一遍，
  撞车判据在 800 仍绿、760 才红，所以 860 **不是**内容压力线，只由字面值判据钉。
  上一版注释里"往下调一个像素就红"是没验过的夸大，已改。
- 新增欠账（都写进了 `DESIGN.md` §7）：虚线描边（egui 0.37 的 `Stroke` 没有 dash）、
  圆角 999（只有 u8 半径，取半高 13）、SVG 图标（S6-7）、`»` 溢出菜单（没实现）、
  `STATUS_H` 还 26（S6-5）、日志表头还 24（S6-4）。

**仍然没看到过的**

- **这一带一次都没有在真窗口里看过**：全部结论来自无头帧（`ctx.run_ui` 出来的 shapes）。
  46pt 单带的实际观感、胶囊 tab 与红绿灯的间距、11 枚图标会不会太挤，**都没有目视证据**。
  暗色整套同样没实现，`theme.rs` 仍只有一套亮色常量。
- 幽灵那枚「＋ 添加仓库」和 11 枚图标在 **860 宽**那一档没有单独目视：判据只在 1050 与
  `MIN_W × MIN_H` 两种尺寸上跑过重叠检查。
- `»` 溢出菜单长什么样、tab 多到放不下怎么截断，**设计意图之外一无所有**：没有实现，也没有判据。

## 换锚 S6-3a：侧栏那 188pt（2026-10-25）

§2 的侧栏第一次真落地：宽 **188**、底 `BG_SIDEBAR #F7F8FA`、分组头**无图标无三角** +
右对齐计数、子项行高 **26**、选中 = **浅蓝药丸**（`ACCENT_SOFT`、圆角 6、x 4..184）、
当前分支 = **主色蓝点 + 中黑字**、底置筛选框 **26**。这一带的出处全部改挂 `DESIGN.md §N`，
`src/ui/widgets.rs` 里那五枚照参考图画的线描图标（`icon_monitor` / `icon_branch` / `icon_tag` /
`icon_cloud` / `icon_stash` / `icon_dot`）整个删掉，不留别名。

**决定与依据**

- **两列网格 8/16/24**：面板横内边距 8（§3.5），分组头起在 16、子项起在 24（§2.1 那句
  「仓库行缩进 8」同一档，分支/标签不分第二档）。旧的「所有标签起在 x=41」是参考图量的，作废。
- **行高单独一枚常量**：`SIDE_ROW_H 26` **不复用 `ROW_H`**——`ROW_H` 是日志行，§2 要在 S6-4
  升到 28；共用会让那一刀顺手改坏侧栏。
- **选中 ≠ 当前**：旧实现把两件事合成一档（选中就铺灰药丸、当前分支再画颗蓝点，两者同色）。
  现在药丸只跟 `selected` 走，蓝点+中黑字只跟 `current` 走，两条判据各自有反向变异（M19/M3）。
- **底置筛选框 26 和 §4.2 的 30 撞车**：就近取 §2 的侧栏档，冲突登记在 `DESIGN.md §7`。
  `SIDE_FILTER_GAP 8` 单拎出来是因为 `sidebar()` 真会画一次 `add_space`，扣掉的预算和画出来的
  高度必须同源。

**判据（163 条，比 S6-2 结束时多 1 条）**

侧栏这一带重写：`the_sidebar_numbers_are_the_design_md_values`（十四枚字面值）、
`the_sidebar_texts_sit_on_the_8_16_grid`、`the_sidebar_font_ranks_are_the_spec_two_steps`、
`the_sidebar_group_headers_carry_a_right_aligned_count`、
`the_sidebar_group_headers_are_iconless_and_triangleless`、`the_sidebar_rows_step_by_26pt`、
`the_selected_sidebar_row_wears_the_accent_pill`、
`the_current_branch_wears_the_accent_dot_and_medium_ink`、
`the_sidebar_filter_box_is_26_tall_and_sits_at_the_bottom`、
`the_sidebar_has_no_parenthesised_counts_or_character_glyph_markers`。
删掉的旧判据：`the_sidebar_constants_are_the_measured_reference_numbers`、
`every_sidebar_category_has_an_icon`、`the_sidebar_labels_all_start_at_the_measured_column`、
`the_sidebar_category_rows_step_by_47pt`、`the_selected_sidebar_row_is_the_measured_pill`、
`the_current_branch_is_marked_with_the_measured_blue_dot`、
`the_sidebar_has_no_counts_or_disclosure_triangles`。
新落的两批 token 也各补了字面值判据：`the_grey_and_status_tokens_are_the_design_md_values`
（§3.1 十四枚）与 `the_status_badges_are_the_design_md_six_colors`（§3.2 六枚 + 12pt + 圆角 3）。

**我这次自己造成的破坏（必须留在台账里）**

删 `side_text` 那枚已经没人的辅助函数时，我用了一段 **python heredoc 按字符串切片**，
结束标记 `/// 侧栏那一栏里的一块文字（含它的落笔颜色` 在**一百六十行之后的新注释**里又出现一次，
于是 `src/geometry.rs` 从 737 行被切到 900 行——连带切掉**四条判据**：
`the_sidebar_numbers_are_the_design_md_values`、`the_grey_and_status_tokens_are_the_design_md_values`、
`the_diff_header_constants_are_the_measured_reference_numbers`、
`log_text_is_the_measured_near_black_not_grey`。
清点方式：`cargo test --bin gitx -- --list` 的条数和台账对不上（158 vs 应有的 164），再拿
`git show HEAD:src/geometry.rs` 的函数名 `comm` 一遍。**编译器一条都不会报**——
切掉的都是没人调用的 `#[test]`。
补救：前三条按 §2/§3.1/§3.2 重写回来（`the_diff_header_constants_...` 拆成
`the_status_badges_are_the_design_md_six_colors` + `the_diff_head_band_is_still_on_its_pre_spec_numbers`，
因为前者那三位还挂在旧实测值上、归 S6-5）；第四条**不重写**——
`the_log_list_tiers_its_text_by_weight_and_grey` 已经用新 token 覆盖了它全部断言，
补回来只会多条死判据。
教训：这条正是我自己存过的「改代码/做变异只准用 Edit 精确定位，perl -pi 曾误伤同一字符串的第二处」，
这次换了 python 切片，犯的是同一件事——**marker 唯一性没验就拿来当边界**。清点靠条数，不靠编译器。

**反向变异表（20 条，全绿之后逐条打红）**

| # | 变异（都在绘制点，除非写明） | 该红的判据 | 结果 |
|---|---|---|---|
| 1 | 药丸底色 `ACCENT_SOFT` → `BG_HOVER` | `the_selected_sidebar_row_wears_the_accent_pill` | 红 |
| 2a | 蓝点色 `ACCENT` → `ACCENT_HOVER` | `the_current_branch_wears_the_accent_dot_and_medium_ink` | 红 |
| 2b | 蓝点 x +8 | 同上 | 红 |
| 3 | `if current` 拆掉，**每行**都上 `medium` | 同上 → **第一次绿** | **抓到假绿**，见下 |
| 4a | 计数写死 `"1"` | `the_sidebar_group_headers_carry_a_right_aligned_count` | 红 |
| 5 | 计数 x −8 | 同上 | 红 |
| 6a | 分组头字色 → `TEXT_PRIMARY` | `the_sidebar_font_ranks_are_the_spec_two_steps` | 红 |
| 6b | 计数字号 +2 | `the_sidebar_group_headers_carry_a_right_aligned_count` | 红（`font_ranks` 保持绿 = 两条各管各的） |
| 7 | 分组头左边重新画一枚圆点 | `the_sidebar_group_headers_are_iconless_and_triangleless` | 红 |
| 8 | `SIDE_ROW_H` 26 → 30（常量） | `the_sidebar_rows_step_by_26pt` + `the_sidebar_numbers_...` | 两条红；**药丸那条绿**（它拿常量比常量） |
| 9 | `SIDEBAR_W` 188 → 200（常量） | 全量跑：`the_sidebar_numbers_...` + `the_header_has_the_measured_column_rules` + `every_log_column_starts_at_its_own_header` | **三条**红（日志列边线 245/250 是字面值，替侧栏宽度兜了底） |
| 10 | `BG_SIDEBAR` 换灰 | `bands_match_the_design_spec`（钉的是字面 `#F7F8FA`）+ numbers | 两条红 |
| 11 | `BADGE_UNK` 末位 `81` → `80` | `the_status_badges_are_the_design_md_six_colors` | 红（差一个 nibble 也杀得掉） |
| 12 | 药丸圆角绘制点硬写 `4.0`（不跟常量） | `the_selected_sidebar_row_wears_the_accent_pill` | 红 |
| 13 | 筛选框高度忘扣 gap（`app.rs`） | `the_sidebar_filter_box_is_26_tall_and_sits_at_the_bottom` | 红（只有这条红） |
| 14 | `SIDE_FILTER_H` 里那个 26 → 24（常量） | numbers + filter box | **两条都红**（框那条钉的是字面 26） |
| 15 | 分组头画在子项列（`SIDE_TEXT_X`） | `the_sidebar_texts_sit_on_the_8_16_grid` | 红 |
| 16 | 分组头字号硬写 13.0 | `the_sidebar_font_ranks_are_the_spec_two_steps` | 红 |
| 17 | 分组头左边画 `▼` **文字** | `the_sidebar_has_no_parenthesised_counts_or_character_glyph_markers` | 红；**`gutter_ink` 那条绿**（它只认圆/线段/描边方框，看不见文字）——两条判据合起来才覆盖「无图标」和「无三角」 |
| 18 | 分组头标题后贴 `（3）` | 同 17 | 红 |
| 19 | 药丸 `if selected` → `if true` | `the_selected_sidebar_row_wears_the_accent_pill` | 红 |
| 20 | 药丸左缘 +6（绘制点） | 同上 | 红 |

**抓到的一条假绿（第十五类：一个值两条出口只验一半）**

M3 把 `side_row` 里那句 `if current` 拆掉、给侧栏**每一行**都上了 `inter-medium`，
`the_current_branch_wears_the_accent_dot_and_medium_ink` 照样绿——它只断了「main 是 medium」,
没断「别人不是」。那颗蓝点当时已经有「搜索」那一行的负对照，字重这一半漏了。
补上 `assert_ne!(搜索那行的字族, "inter-medium")` 后 M3 重跑才红。
这条和 §「判据必过反向变异」里那十五类同族，只是这次漏在**同一条判据的两个属性**上：
一颗点的颜色/位置验了两半，一个字重只验了一半。

**结掉/新增的欠账**

- 结掉：`SIDE_PILL_*`、`SIDE_DOT_*`、`SIDE_GROUP_*`、`SIDE_ROW_H`、`SIDE_FILTER_H`、
  `BG_SIDEBAR`、`SIDEBAR_W` 现在有**双钉**（字面值 + 绘制点）；§3.1 灰/蓝十四枚、§3.2 六枚
  补上了字面值钉。
- 新增欠账（进 `DESIGN.md §7`，五行）：分组头行高 spec 没给（自拍 26）、计数离右缘距离
  （自拍 16）、药丸左右留白（自拍 4）、蓝点用哪枚蓝/多大（取 `ACCENT`、直径 7 沿用旧档）、
  §2 的筛选框 26 和 §4.2 的输入框 30 **撞车**。
- 新增欠账（判据侧）：**§3.2 六枚色块里只有 `M` 有绘制点判据**（差异带头那枚），
  `A/D/R/?/!` 五种状态现在只由字面值钉着——夹具里造不出这五种状态。归 S6-5：
  那一刀要把文件表按六态各造一行，顺便把「12pt 见方、圆角 3、白字 11px」在绘制点上钉住。
- 未定位的抖动：这批门禁里有一次跑出 2 条失败、下一次 0 条，后面连跑四遍全绿，
  **失败名字没抓到**（当时只 `tail -3`）。嫌疑是那几条真发 `git` 子进程的判据
  （`the_refresh_button_...` / `ticking_push_after_commit_...` / `the_scope_menu_...`）。
  登记，别当已解决。

**仍然没看到过的**

- 侧栏这一带**没有在真窗口里看过**：188 宽 + 8/16/24 网格 + 药丸 + 蓝点的实际观感、
  11px 分组头会不会显得太小、计数右对齐那 16pt 会不会贴边，全部来自无头帧。
- **分组头点击折叠**、**「最近 | 分组」分段**、**仓库行的副行**（§2.1）都没做，归 S6-3b。
  S6-3b 还有个 spec 洞要先回答：§2.1 说仓库行**高 26**、又要正文 13px **加**副行 11px，
  26pt 塞两行是紧的——要么副行只在悬停时出现，要么这一档给到 34。
- 暗色整套仍未实现，`theme.rs` 仍只有亮色一套常量。

---
## 右键归档 + 原生选目录面板（2026-10-25）

用户两条：「git历史记录增加一个右键归档」（问清 = 导出**这条提交**的快照，`git archive`）、
「导入仓库支持打开文件对话框」（问清 = 引 `rfd`）。

**核心层那一条真坑**：`git archive --output=X <rev>` **先创建文件、后解析 revision**，
号写错就留下一个 0 字节的 zip 挂在磁盘上。所以 `git::archive` 先 `git cat-file -e '<oid>^{commit}'`
探一次，探不过就直接报错、不碰输出路径。

**面板是嵌套事件循环**，一句都不能落在 egui 画帧里。形式：一次点击只把
`state::pending_dialog` 立起来，由 `eframe::App::ui` 在 `shell()` **之前**消费。
无头判据一律直接调 `shell()`，于是「跑测试不会弹真面板」成了一条**结构**性质而不是习惯——
`a_headless_frame_never_consumes_the_pending_dialog` 钉的就是「立起来但不在绘制帧里被消费」。

`run_dialogs` 自己一辈子测不到（它一跑就弹窗），所以拆成薄适配层 + 两条纯接缝
（`archive_to` / `fill_folder`），判据全打在接缝和牌子上。

**7 条判据**（`the_history_menu_arms_an_archive_...`、`a_headless_frame_never_consumes_...`、
`every_add_repo_tab_has_a_browse_button`、`the_browse_button_arms_the_picker_...`、
`a_picked_folder_lands_in_the_field_...`、`archiving_a_row_hands_core_that_rows_oid_not_head`、
`the_archive_reply_clears_busy_and_names_the_file`）。

**反向变异（那一批跑了 14 次）**——这里只誊**我能在这一节里逐条对上号**的五条，
其余九条是上一段会话跑的，记录只有「全红、全部还原、四条门禁全绿」这一句，
**具体靶子与红点没转述过来**（同 S6-1 那一行同一个处理方式：转述的表就当转述的看）。
要用的话重跑一遍再说。

| # | 变异 | 该红的判据 | 结果 |
|---|---|---|---|
| M1 | 归档那一步把 `busy` 提前立起来 | `the_history_menu_arms_an_archive_...` | 红（`busy` 那一格） |
| M3 | 牌子上的 `repo`/`oid` 接线挪位（先 `move` 再用，编译不过） | 同上 | 改成 `repo.clone()` 这种 careless refactor 真会写的形状之后，红在 `busy` 那一格 |
| M4 | `needs_confirm` 里加上 `Archive`（归档也拦一道确认卡） | 同上 | **红在更早的断言**，见下「被遮蔽的两条」 |
| M6 | 把面板消费点挪进 `shell()` | `a_headless_frame_never_consumes_...` | **没真跑**：那会在测试进程里弹出一个真的 macOS 打开面板（挂住 + 上屏）。换了等价代理——在 `shell()` 顶部 `pending_dialog = None`——红了 |
| M14 | 右键那一帧顺带把行选中 | `..._arms_an_archive_...` | **红在更早的断言**，同 M4 |

**被遮蔽的两条断言**（诚实记录，别当已覆盖）：M4 和 M14 都让
`the_history_menu_arms_an_archive_for_the_row_it_was_opened_on` 在**前一个**断言就红了，
所以 `modal.is_none()`、`sel == Sel::Uncommitted` 这两句**没有独立杀伤路径**。
要补的话得给它们各配一条只断这一件事的判据。

**两条事故**

1. 我把 `run_dialogs` 插进了 `act()` 的 doc 注释块**里面**——doc comment 把整段吞成一个注释，
   编译器一条都不报，是读 diff 时看见的。修法是把它挪到 `start_init` 与 `act` 之间并自带 doc。
2. `state.rs` 的注释里我引用了一条**不存在的**判据名（`a_history_archive_arms_one_save_panel`）。
   注释写判据名等于写指针，指针指向空处比不写更坏，已改回真名。

**许可与审计**：`rfd 0.17.2` 实测 **MIT 单许可**（crates.io API 查的，不是抄 README），
`ATTRIBUTION.md` 加一行并写明「只在 `src/ui/` 里用 + 嵌套事件循环所以走 `Dialog`」；
`scripts/license-audit.sh` 加两条棘轮（新增原生面板依赖必须在 ATTRIBUTION 点名；
`grep -rl "rfd::" src/` 出现 `src/ui/` 以外的文件就红——核心层不许碰原生面板）。两条都验过可反。

**E0004 那条穷尽臂**：`Action::Archive(_)` 加进 worker 的 match 时并进「到不了这儿」那一支，
用 `Err` 而不是 `unreachable!`——线程里 panic 会把 `tx` 一起带走，`busy` 就永远没人落回。

---
## 分离 HEAD：检出一条提交不该让历史少一截（2026-10-25）

用户报了两次：「检出这个提交有问题，后面的历史都看不到了」。两个原因叠在一起：

1. `parse_status` 把 git 的字面量 `(detached)` 当**分支名**交了出去——状态栏印出
   `(detached)`、侧栏拿它和每条分支比全都比不中（一枚蓝点都点不中）。
2. 「当前分支」那一档 = `git log` 不带位置参数 = **HEAD 的可达链**。分离到 `HEAD~1` 之后，
   更新的那几条不可达，就真的不在列表里了。那是 git 的可达性，不是取数取错，
   但用户右键点的明明是「检出这条提交」，一转头历史没了，看着就是软件吞了他的提交。

做法：core 归一化（新增 `RepoStatus.detached_at`，`branch` 留空）；`eff_scope` 把分离 +
Current 换成 `--all`；`Gitx.last_branch` 记住最后一次在分支上时那条名字；状态栏改成
「分离 HEAD · 短8」+ 一枚可点的「回到 {分支}」（点了发 `Action::Checkout`）；
菜单文案改成「检出这条提交（分离 HEAD）」——**事前**只有一处能说清代价，状态栏那句是事后的。

**实测更正（我先前写错的那道守卫）**：本机 git 2.54 在还没提交的空仓库写的是
`# branch.oid (initial)`，**不是** `(none)`；我按 `(none)` 键的那一半是错的 token。
往 `.git/HEAD` 里塞一个解析不出来的号，`git status` 直接 `fatal: bad object HEAD`，连表头都不印——
所以「分离 + 占位符」这个组合 **git 自己永远不会产生**，那道守卫在真仓库夹具里杀不掉。
处理：改成只认**形状**（≥40 位且全是十六进制），并把这条判据换成拿文本当夹具的
`parse_status_reads_only_a_real_oid_as_detached`（三个占位符 + 长非十六进制 + 七位缩写 +
一条真号，四红一绿）。形状检查的两个 conjunct 各有独立杀伤路径，见下表 4、5。

**9 条判据**（核心 4 + 界面 5）：核心层 `detached_head_is_not_reported_as_a_branch`、
`a_fresh_empty_repo_is_not_called_detached`、`parse_status_reads_only_a_real_oid_as_detached`、
`checking_out_a_branch_clears_the_detached_state`；界面层
`a_detached_repo_widens_the_log_scope_and_a_wider_one_never_narrows`（四条出口全钉：
Current+分离→All、Current+在分支→Current、All+分离→All、**Rev+分离→Rev 不许被覆盖**）、
`a_detached_checkout_still_shows_the_commits_above`、
`the_detached_status_bar_names_the_commit_and_offers_a_way_back`、
`going_back_from_a_detached_head_reattaches_to_the_branch`、
`the_history_menu_says_what_checking_out_a_commit_costs`。

**反向变异表（16 次，这一批是我自己一条条打的；全部还原后四条门禁重跑全绿）**

| # | 变异 | 该红的判据 | 结果 |
|---|---|---|---|
| 1 | `(detached)` 不再清成空串 | 核心 1、4 + `parse_status_reads_only_...` | 三条红（4 红在**夹具自证**那句） |
| 2 | `detached_at` 少掉 `branch.is_empty()` 这一 conjunct | 核心 4 | 红在「回到分支后不许还报着那条号」（只有它红） |
| 3 | 形状检查换成 `!head_oid.is_empty()` | 核心 3 | 红在 `(initial)` 那一档 |
| 4 | 形状检查只留长度 | 核心 3 | 红在「非十六进制的号不认」 |
| 5 | 形状检查只留十六进制 | 核心 3 | 红在 `""` 那一档（`all()` 对空串是**真**，长度那一挡才是拒绝它的东西） |
| 5b | 长度门槛从 40 降到 7 | 核心 3 | 红在「七位缩写不是完整号」（5 那条红在 `""`，两句各有自己的出口） |
| 6 | 首屏取数不过 `eff_scope`（`scope.clone()`） | `a_detached_checkout_still_...` | 红：`left 1 / right 2`，正是用户报的那件事 |
| 7 | `eff_scope` 只看 `detached`、不辨档位 | `a_detached_repo_widens_...` | 红在「用户点了只看 side 的历史」那一档 |
| 8 | `eff_scope` 只看档位、不辨分离 | 同上 | 红在「在分支上不许顺手把整个仓库倒进来」 |
| 9 | 状态栏换掉「分离 HEAD」写法 | `the_detached_status_bar_...` | 红（`going_back_...` 保持绿：它不念这句文案，负断言不冒充正断言） |
| 10 | 「回到」那一位少掉 `last_branch` 非空这道守卫 | `the_detached_status_bar_...` | 红在第二条出口（空名字时画出一条点了没反应的回链） |
| 11 | 在分支上也给「回到」 | 同上 | 红在第三条出口 |
| 12 | 点「回到」只写一条 note、不发动作 | `going_back_...` | 红（600 帧超时，panic 里带着那句 note——这就是它该长的样子） |
| 13 | `Msg::Loaded` 记 `last_branch` 那道的条件反过来 | `going_back_...` | 红在「状态栏里点不到『回到 main』」 |
| 14 | 菜单文案退回「检出这个提交」 | `the_history_menu_says_...` | 红在 `menu_pick` 那句 panic |
| 15 | 菜单那一项接到 `Action::Merge` | 同上 | 红在「落下来的却不是那一条提交」 |

**新抓到的一个缺陷（登记，未修）**：`busy` 是**一面共用的旗子**——`Msg::Loaded` 落它，
`Msg::Patch` 也落它（`app.rs:1039`）。于是「检出还在路上、差异先回来」时进度牌提前落下，
无头判据等 `!busy` 会读到**检出之前那份快照**。我这两条端到端判据最初就是这么红的
（`detached_at` 是 None，但快照里两条提交都在，看起来像 `eff_scope` 没生效）。
等待条件改成「`snap.taken_at` 变新」之后才对准。真窗口里这一样会让转圈的牌子在两三百毫秒内
自己停掉，值得单开一刀：要么 `busy` 拆成「列表在途 / 差异在途」两面，要么给每条请求配号。

**两条没覆盖到的（别当已做完）**

- `ask_for_more` 里那处 `eff_scope` 调用**没有杀伤路径**：要 500+ 提交的夹具才能翻到下一页，
  现在只有 `eff_scope` 这条纯函数判据钉着规则本身，「那里直接传 `self.scope`」这种改坏杀不掉。
- `the_detached_status_bar_...` 里「这一帧不许出现 `(detached)`」那句在界面层没有独立杀伤路径
  （core 归一化之后界面拿不到这个串），它的杀伤在核心层第 1 条变异那儿。

**未决的文案不一致**：分离时取数偷偷走了 `--all`，筛选条那枚 chip 还写着「当前分支」。
字和实参不一致，已记进 `DESIGN.md §7`，归下一刀（要么给 chip 一档「分离 HEAD（全部引用）」，
要么在 chip 上写明实际口径）。


## 换锚 S6-4：日志那一带（2026-10-26）

### 决定与依据

§2 给 LOG 的数：**表头 28 + 行 28**，四列 = 图 48 | 提交信息（弹性）| 作者 96 | 日期 78。
§3.3 给图元自己的尺寸（圆点半径 4、线宽 2、四枚车道色），§4.5 给药丸，§4.6 给选中态
（`ACCENT_SOFT` 铺底 + 左缘 2px `ACCENT` 条、**文字不反白**）。这一带的旧值全是四张 SourceTree
参考图量的（行距 26、表头 24、图列 57、内缩 5、提交号另占 77），§6 迁移表逐条把它们换成 spec 的数。

三处是 spec 没给、我们拍的，全数登记进 `DESIGN.md §7`：

1. **车道几何 `LANE0_X 12` / `LANE_W 10`**。图列从 57 收到 48 之后旧档装不下四条道
   （第 0 道中心 22.75 + 3×12 = 58.75 早越列）。拍成 12/22/32/42 四道，半径 4 的圆点最右到 46。
2. **`COL_INSET 12`**（文字离自己列左缘）。§2 只给了列宽，内缩取自预览稿 `.lr{padding:0 12px}`。
3. **药丸 `PILL_H 15` / `PILL_R 7`**。§4.5 只给「11/600、圆角 999」；u8 半径没有 999，半高即胶囊。

另一条是**被 bug 逼出来的拆分**：文件行从前跟着 `ROW_H` 走，日志行距 26→28 把三条文件行连两个
分类标题一起顶高 24pt，最后一条（`notes.md`）被挤出 `ScrollArea` 的裁剪框——`put_left` 里的子 `Ui`
整块不可见时 egui **根本不落字**，于是状态色块（painter 直接画）还在、文件名没了。
§2 明写文件表「行高 24」、§6 迁移表明写「文件行 24 另设 `FILE_ROW_H`」，于是新增那枚常量。

### 改了什么

- `theme.rs`：`ROW_H` 26→**28**、`LOG_HEAD_H` 24→**28**、`COL_GRAPH` 57→**48**（`COL_SHA` 整列删）、
  `COL_INSET` 5→**12**、`LANE_W`/`LANE0_X` 重拍、新增 `FILE_ROW_H 24`、`SELECT_BAR_W 2`（旧 `SELECTED`
  实心蓝作废）、药丸四套颜色全部换成 §3.1 现成 token、`LANE_COLORS [LANE_1..4]` + `lane_color` 按 `% 4` 回绕。
- `widgets.rs::log_row`：作者/日期从 `p.text` 换成 `put_left` + `Label::truncate`（`Painter::text` 不截断，
  `包融 <br@example.com>` 实测 142.5pt 会从 84pt 那一格一路压到日期格上）；三格文字 band 的高取**整行**
  而不是字号（13px 的中文行高实测 16，按字号摆会让文字中心比行中心低 1.5pt，按 y 认领图元的判据就认空）；
  选中态改 `ACCENT_SOFT` + 2pt 左条；hover 走新的 `row_hot`。
- `widgets.rs::row_hot`（新）：`hovered() || container_contains_pointer()`。行里的文字是子 `Label`，
  它自带 `Sense` 会把 hover 抢走——**实测鼠标停在提交信息上时整行 `hovered()` 是 false、灰底不画**。
  `container_contains_pointer` 只比到**层**为止（egui-0.37.0/src/context.rs:3656 末尾那句
  `layer_id_at(pointer_pos) != Some(layer_id)`），子控件和父行同层，所以它认得这一行。
  同一条改动顺手盖了 `history_row`、`blame_row`（结构一模一样）。
- `app.rs` 侧栏筛选框：开一个 `ui.scope` 把 `spacing.interact_size.y` 单独压回 26。
  egui 0.37 的 `TextEdit` 底框高取主题的 `atom_layout.min_size.y`，而那就是全局 `spacing.interact_size`
  （default_style.rs:161「Same as a button」）；日志行距换成 28 之后这格框**偷偷跟着日志行高长**（实测 28）。
  `TextEdit::min_size` 救不了：builder 那份只能**抬高**地板（builder.rs:544）。全局更不能动，一动顶栏
  那 28×28 的图标按钮跟着塌。
- `geometry.rs`：`graph_marks` 与两处内联 fold 加 `clip_rect.min.x >= SIDEBAR_W - 0.5` 这一道筛
  （§3.3 第 0 道 = `#0969DA` = §3.1 `ACCENT`，**同一个蓝**，侧栏那颗当前分支点会被按颜色误认成提交点：
  实测 3 条提交数出 4 个点、半径表多出一格 3.5）；`col_edges` 助手（内缩只有一个来源）；表头横线容差 ±1.5；
  新判据 `four_lanes_stay_inside_the_forty_eight_point_column`、`the_filter_still_finds_a_commit_by_its_short_id`、
  `lane_color` 回绕断言；hover 判据改**双落点**；删掉 4 条临时无头调试判据（`zz_dump*`，`#[test]` 数 174→170 核对过）。

### 判据 + 反向变异表

179 条无头判据全绿，`./scripts/gates.sh` 四条门禁全绿。变异逐条手打、每条跑该红的那一条窄门禁，
全部还原后重跑：

| # | 变异 | 红在 | 备注 |
|---|---|---|---|
| 1 | `ROW_H` 28→26 | `every_log_column_starts_at_its_own_header` | 只有这一条红：其余全是「间距 == ROW_H」的相对判据，常量挪它们跟着挪 |
| 2 | `LOG_HEAD_H` 28→24 | 同上 | 同理，所以 §2 的两个 28 各钉一条字面值 |
| 3 | `COL_GRAPH` 48→57 | `every_log_column_...` + `the_header_carries_the_design_spec_column_rules` | |
| 4 | `COL_AUTHOR` 96→105 | 同上两条 | |
| 5 | `COL_DATE` 78→70 | 同上两条 | |
| 6 | `COL_INSET` 12→5 | `every_log_column_...` | 248/888/984 那三条绝对起笔 + 新加的 (48,96,78) 元组字面值 |
| 7 | `LANE0_X` 12→16.75 | `every_log_column_...` + `graph_marks_are_the_design_spec_geometry` | 后者按字面量 `SIDEBAR_W + 12.0` 认第 0 道 |
| 8 | `LANE_W` 10→12 | **一开始只红 1 条**（字面值那条），177 条全绿 | 假绿抓现行：旧夹具最多三条道，第 3 道圆心 236 正好压在列右边界上、圆点右沿 240 已越出 4pt，而 `the_graph_never_escapes_its_column` 比的是**圆心**、且拿 `COL_GRAPH` 比自己。补了 #8b |
| 8b | 同上（新判据就位后重打） | `four_lanes_stay_inside_the_forty_eight_point_column`，红在 `x=236.0、右沿 232..240 越出 188..236` | 八爪合并（一提交四父亲）真占满四条道；边界写死 48 与半径 4。夹具自己先断言 `max lane == 3`，防「四条道没被真画出来」的空判 |
| 9 | `FILE_ROW_H` 24→26 | `the_current_file_row_gets_the_grey_band` + `a_click_on_an_unpicked_file_row_switches_to_it` + `every_log_column_...` | 第一条判据本轮从 `ROW_H` 重锚到字面量 24（§2 的数） |
| 10 | `SELECT_BAR_W` 2→3 | `a_selected_log_row_is_a_tinted_band_with_an_accent_bar` | |
| 11 | `row_hot` 退成只认 `hovered()` | `a_hovered_log_row_gets_the_grey_band` | 红在 x=388 那个落点（正落在提交信息那块 `Label` 上） |
| 12 | 提交信息 13px→12px | `the_log_list_tiers_its_text_by_weight_and_grey` | §3.4「正文 / 次要」的分界就是这一档 |
| 13 | 作者那格退回 `p.text` 不截断 | `no_visible_text_overlaps_at_the_smallest_allowed_window` | 860pt 窄窗下量的正是这一条 |
| 14 | `graph_marks` 里那道 `clip_rect` 筛去掉 | 五条同时红（`a_linear_history_...`、`a_filtered_log_...`、`graph_marks_...`、`the_graph_never_escapes_...`、`four_lanes_...`） | 侧栏那颗蓝点混进提交点 |
| 15 | `lane_color` 的回绕 `% 4` 换成 `min(3)` 夹住 | `graph_marks_are_the_design_spec_geometry`（新加的回绕断言） | 写成 `LANE_COLORS[lane]` 是越界 panic、夹住是永远拿最后一枚，两种改法在四道以内的夹具里全绿 |
| 16 | 删掉筛选谓词里 `c.short_id.starts_with(&q)` 那一挡 | `the_filter_still_finds_a_commit_by_its_short_id`（红在 `[]`） | 提交号列删了，信息不能跟着列一起丢 |
| 17 | 同一谓词写成恒真 | 同上（红在捞出三条） | |

### 仍然没看到过的

- **`row_hot` 里 `hovered()` 那一半没有独立杀伤路径**：只留 `container_contains_pointer` 时 179 条全绿。
  它独自为真的场景是「按住往别处拖」或「同一坐标被浮层压住」，无头帧没造过这类输入。
  留这一半是为了按下时不丢高亮；真窗口没目视过。
- **`the_filter_still_finds_a_commit_by_its_short_id` 的第二条断言（bogus 前缀捞不到）没有独立杀伤路径**，
  16、17 两轮变异都先红在第一条上。它只是把「筛过真的变少」写进同一格。
- **八爪合并（一提交四父亲）没在真仓库里画过**：夹具是手搓的 `Commit` 列表。git 真会不会给出
  四条并发车道、弯线在第四条道上的形状，无头不知道。
- **文件行 24 挤掉最后一行那件事只在无头里抓到过**（`notes.md` 的名字不落字）。真窗口的滚动的
  裁剪行为、以及 `ScrollArea` 尾行半截 visible 时 egui 落不落字，都没目视。
- **`four_lanes_...` 用 `WIN_H + STATUS_H` 加高窗口才塞得下六行**，正常 545pt 的窗口里八爪合并
  那屏是滚动的——滚动时的车道重排没判据。
- 顶栏 11 枚图标 + 分支 chip 在 760pt 以下真撞车，`»` 溢出菜单仍未实现（§7 那条旧账没结）。

## 换锚 S6-5：暂存带与状态栏（2026-10-26）

### 决定与依据

§2 给 STAGING 的数：带 **240**（默认，可拖 `120 … 窗口余量`）、文件表 **330**、**行高 24**、
状态色块 **12pt 圆角 3**、圆角勾选框 **13pt**、底置提交框（摘要 + 三行描述 + 修正勾 + 主按钮）。
§2 给 STATUS 的数：**24pt**、**白底 + 上 1px 分隔线**、内容「左：分支 · ↑↓ · 进行中操作；右：仓库路径；
**11px 灰字**」。11px 那一档不是猜的：§3.4 用途列写「分组头、**状态栏**、药丸、占位、行号」，
§3.1 `TEXT_MUTED` 用途列写「占位、辅助、**状态栏**」，两处各自点名。
差异区的底色 spec 也只给了 token：§3.1 `BG_INSET` 的用途列明写「输入底、**hunk 头**、虚拟行」。

旧值全是四张参考图量的：带 245、文件表 435（1050pt 那张 141→576）、状态栏 26、勾选框 13.5、
差异带头 `(236,236,236)`、状态栏分支名 12px `TEXT_PRIMARY` + 路径 11.5px（同一带子里两档）。

三处 spec 没给、实现自拍，全数进 `DESIGN.md §7`：

1. **`DIFF_HEAD_H 30` / `DIFF_HEAD_PAD 8`**：§2 只说「hunk 头灰底」，高和左边距仍是参考图量的。
2. **`COMMIT_H 96` 预算**：参考图那张提交框只露出摘要一行，量不到三行描述该多高；实测内容 97.6，
   多出的 1.6pt 是换 Inter 之后行盒变高带来的，由父面板 clip 切掉，**不抬预算**——抬了会把文件表
   最后一行顶到视口边缘、点不中。
3. **`CHK_S` 13 vs 量到的 13.5**：按 S6 的规矩以 spec 为准，那半像素连同派生的落点
   （无方框那一栏文字 `8+13+7=28`，旧 28.5）一起挪。

### 改了什么

- `theme.rs`：`STAGING_H` 245→**240**、`FILES_W` 435→**330**、`STATUS_H` 26→**24**、
  `CHK_S` 13.5→**13**（连带 `NO_BOX_NAME_X` 28.5→28）、`DIFF_HEAD_BG` 从 `from_rgb(236,236,236)`
  改成 **`BG_INSET` 的别名**（用途跟着 token，高与边距留在自拍档）。`MIN_H 394` 那条注释里的公式
  `46+84+240+24` 到这一批才真的四项对上（S6-4 前两项、这一批后两项）。
- `app.rs::status_bar`：三段左文字 12px `TEXT_PRIMARY` → **11px `TEXT_MUTED`**、右边路径 11.5 → **11**、
  分离那格「回到 {分支}」12 → **11**（颜色留 `ACCENT`：§3.1 把它写成「链接、主按钮、焦点」，
  而它是这条带子里唯一可点的一段）。
- `geometry.rs`：新判据 3 条（`the_staging_band_is_two_panes_wide_at_the_spec_numbers`、
  `every_file_state_badge_is_drawn_in_its_row`、`the_status_bar_is_one_tier_of_muted_eleven_pointer_text`）、
  重锚 2 条（`the_status_bar_bands_the_bottom_edge` 的 24、`the_current_file_row_gets_the_grey_band` 的 24）、
  改名 1 条（`…_is_still_on_its_pre_spec_numbers` → `the_diff_head_band_is_on_the_spec_inset_grey`）、
  收紧 2 处筛（方框边长 ±1.5→±0.6、hunk 带认领补 `height == 15`）。182 条无头判据全绿。

### 判据 + 反向变异表

变异逐条手打（只准 Edit）、每条跑该红的那一条窄门禁，全部还原后重跑整套：

| # | 变异 | 红在 | 备注 |
|---|---|---|---|
| 1 | `FILES_W` 330→435 | `the_staging_band_is_two_panes_wide_at_the_spec_numbers`（左缘实测 623，该 518） | 判的是**画出来的带子**，不是常量 |
| 2 | `STAGING_H` 240→245 | 同上（顶边实测 279，该 281..283） | |
| 3 | `CHK_S` 13→12 | `the_section_box_sits_in_its_own_column` | **第一轮是绿的**：认方框跟着公共 `near` 的 ±1.5，12 的框照样被认成方框。单独收到 ±0.6（窗口 12.4..13.6，装得下 13、装不下 12 的色块和 15 的药丸）之后才红 |
| 4 | `DIFF_HEAD_BG` 换回 `from_rgb(236,236,236)` | 只红在 `the_diff_head_band_is_on_the_spec_inset_grey` | 两条按绘制认领的判据（`the_diff_header_is_a_grey_band_with_the_status_badge`、`the_hunk_row_…`）**跟着常量一起绿**——这正是字面值钉要补的那类假绿 |
| 5 | 标题带 `rect_filled(.., DIFF_HEAD_BG)` 换成 `BG_HOVER` | `the_diff_header_is_a_grey_band_with_the_status_badge` + `the_staging_band_…` | |
| 6 | 折叠文件头那处换成 `BG_HOVER` | `the_hunk_row_has_two_measured_buttons_at_the_right` | **顺带抓出第二条假绿**：换锚后两条带同色，那条判据按「第一块 `#F0F1F3` 的带」认领，捞到的其实是 30pt 的标题带（里面两枚圆角是搜索框）。补 `height == 15` 后重打，红在 `expect(…)`，认的才是该认的那条 |
| 7 | `Kind::Hunk => BG_INSET` 换成 `BG_HOVER` | 同 6，红在 `expect` | 补筛之后这条杀得掉才说明 #6 的杀是巧合不是判据 |
| 8 | `badge_of` 里 `Deleted`→灰、`Renamed`→琥珀、`Unmerged`→灰 | `every_file_state_badge_is_drawn_in_its_row`，各红在自己那一行（`s/del.rs`、`s/ren.rs`、`s/con.rs`） | 冲突那行还连着认到「没方框那一栏 x=8」的落点 |
| 9 | 色块里那颗字母 11px→12px | 同上，红在第一帧（`s/mod.rs`）就 panic | 循环里一 assert 就中止，**后面五帧不跑**——"六行全红"是吹的，已在判据注释里改成实测结论 |
| 10 | 状态栏分支那段换回 `TEXT_PRIMARY` | `the_status_bar_is_one_tier_of_muted_eleven_pointer_text`（红在「main」） | |
| 11 | 同一段换回 12px | 同上（也红在「main」，`↑2` 那格不再被问） | |
| 12 | 只把右边路径换成 11.5 | 同上（红在「/fixture」） | 三处是三个字面量，各自独立杀得掉，不是靠一条蒙中全部 |

### 仍然没看到过的

- **「回到 main」那格的 `ACCENT` 例外没被判据认过**：`loaded()` 不分离，带子里根本没有那一格。
  代码里它是 11px `ACCENT`，但 11 那一半和颜色那一半都没红过。
- **状态栏换 11px 之后真窗口没目视**：24pt 的带子里放 11 号的字，靠 painter 的 `LEFT_CENTER` 垂直居中，
  没截图对照过；§2 那句「11px 灰字」是不是还包括右边那格路径，spec 的断句本身有歧义（这里按整带一档处理）。
- **六态色块判据是一帧一行造的**（六帧，每帧只放一个文件）。真仓库里同屏六种状态怎么排、
  图标列会不会挤，没量过。
- **`COMMIT_H` 那 1.6pt 溢出只在无头里推过**：「父 clip 切掉、所以看不见」这句没目视，
  「抬预算会把尾行顶到点不中」也没实测。
- **带子可拖（§2「120 … 窗口余量」）全无判据**：无头跑的都是默认档，拖动过程中的裁剪、
  重排、以及拖到 120 时提交框和文件表怎么分那 96pt，都不知道。
- 差异区现在**三处共用 `BG_INSET`**（输入底、hunk 头、虚拟行、加上新并进来的文件标题带）：
  任何「按颜色认领形状」的判据都变脆，本轮已抓到两条。S6-7 换图标、暗色主题落色板时更容易踩。

## 换锚 S6-6：弹窗体系（2026-10-26）

（这一批占用了「S6-6」这个号。SVG 图标那一刀原本登记在 S6-6，现在改口叫 **S6-7**，
上面 S6-2/S6-4/S6-5 三节里那句「排在 S6-6」跟着改成 S6-7。）

### 决定与依据

§5.1 给弹窗四件事：遮罩 `rgba(31,35,40,.48)`、卡白底 + **圆角 12** + 1px `BORDER_SUBTLE` +
**真阴影**（offset 0/8、blur 24、黑 40%）、宽度**三档**（确认 380 / 标准 440 / 宽 560，
并且逐张点名：宽卡 = 提交·拉取·推送·偏好·添加仓库）、打开时 120ms 淡入 + 上移 4pt。
§5.2 给表单卡：内边距 16、标题 14/600 + 右上 ×、**「标题/正文/按钮区之间只靠间距分组，
不画分隔线（现实现里的标题带下划线与 footer 上划线废除）」**、卡脚 52 右对齐间距 8、偏好卡无「取消」。
§4.1 主按钮 28/圆角 6、§4.2 输入框 30/圆角 6、§4.4 分段选择容器 `BG_INSET` 圆角 8 高 30。

换锚前**没有一个数字来自 spec**：`MODAL_W 420` 通吃所有动作卡，推送 600、拉取 520、偏好 520 三张
各自为政；圆角 10；遮罩是无色黑 `from_black_alpha(120)`；「投影」画的是两圈 `expand(1.0)`/`expand(3.0)`
越来越淡的**空心描边**（冒充）；行距 28 装不下 30 高的输入框；卡脚 50；按钮 26/7；分段容器是一枚
没上 token 的裸色 `SEG_BG #f1f2f5` 配圆角 7、再被 `shrink(1.0)` 收成 24 高；标题带下面和卡脚上面
两条线都在。

用户这一批点的两件事已经定死（不再回问）：**图列不给拖**（拖只做作者/日期，归下一刀）、
**推送卡与偏好卡并入 560 档**。

八处 spec 没给 / 这一栈做不到，全数进 `DESIGN.md §7`：淡入的「上移 4pt」和 120ms 那档、正文行距 32、
标题带 42、重置卡的档位归属、推送表列宽改成反推、× 的命中尺寸、§4.4 选中段那枚「细阴影」、
`SEG_H 30` 与行距的关系。

### 改了什么

- `theme.rs`：`MODAL_W 420` / `PUSH_W 600` / `PULL_W 520` / `PREF_W 520` / `SEG_BG` **五条一起删**，
  换 `CARD_W_CONFIRM 380` / `CARD_W_STD 440` / `CARD_W_WIDE 560` + `CARD_BODY_RIGHT`（= 560 − 16）；
  `CARD_R` 10→**12**；`MODAL_ROW_H` 28→**32**；`MODAL_FOOT_H` 50→**52**；`FIELD_H`/`FIELD_R` 26/7→**30/6**；
  `BTN_H`/`BTN_R` 26/7→**28/6**；新增 `MODAL_SCRIM`（`from_rgba_unmultiplied_const(31,35,40,122)`——
  const 环境里不能调非常量版那个构造函数，`from_rgba_unmultiplied_const` 可以，顺手把上面那条
  「const 里带色 alpha 做不到」的旧注释改掉）、新增 `CARD_SHADOW: Shadow{offset [0,8], blur 24,
  from_black_alpha(102)}`、新增 `SEG_H 30`。推送/拉取两表的右列不再是量出来的常数：
  `PUSH_URL_W`、`PUSH_COL_REMOTE`（292→**266**，旧四列加起来 576 溢出 560）、`PULL_REMOTE_W`、
  `PULL_BRANCH_W` 全部由 `CARD_BODY_RIGHT` 反推。
- `widgets.rs`：新增 `card_w(form)`（档位**只此一处**，`card_rect` 四个分支都问它）、`CLOSE_GLYPH "×"`、
  `card_close(ui, card)`（28×28 命中格、不画底、hover 出 `BG_HOVER`、14px `TEXT_SECONDARY` 那枚 ×）；
  `seg_tabs` 容器换 `BG_INSET` + 圆角 **8** + 不 `shrink`（高由调用方给的 `SEG_H` 30）；
  `card_field` 的底色从 `inner`（28）挪到 `r`（30）——以前底色 28、描边 30，中间空一道透明环，
  「这一格多高」有两个答案；`modal_switch` 的命中格右缘、`pull_card` 两处右缘从裸数 480/`PULL_W`
  改成 `CARD_BODY_RIGHT`。
- `app.rs::modal_layer`：遮罩换 `MODAL_SCRIM`；`p.add(CARD_SHADOW.as_shape(card, CARD_R))` 落在卡底**之前**；
  两圈空心描边**删**；标题带下划线**删**、卡脚上划线**删**；标题带右端接 `card_close`；
  「添加仓库」那三档从三枚 `selectable_label` 改成同一枚 `seg_tabs`（和重置卡、偏好卡一致）。
  提交卡**没动**：它的高度本来就跟着 `Modal::rows()` 走，`MODAL_ROW_H` 28→32 之后描述框
  （`MODAL_ROW_H × DESC_ROWS`）和账一起长，比例没变——这一句以前只是嘴上说，本批给它加了判据（见 #22）。
- `geometry.rs`：新判据 **6** 条（`the_modal_cards_are_the_three_spec_widths`、
  `the_card_is_a_round_twelve_surface_with_a_real_shadow`、`the_card_groups_by_space_alone`、
  `the_card_closes_from_the_x_in_its_title`、`the_card_footer_is_52pt_with_28pt_buttons`、
  `the_segmented_control_is_the_spec_inset_box`）；重写 1 条（`a_card_swallows_everything_behind_it`
  以前要求遮罩 r=g=b=0，现在按 §5.1 问带色的那一枚，并且改用 `settled_frame`：淡入中的那一帧
  实测 `(4,4,4,29)`，颜色不是本来的颜色）；收紧 3 处筛（`rects()` / `rounded()` 补 `blur_width == 0.0`
  ——投影和卡底**同尺寸**，`card_back` 取最大以前只赢在图层顺序的运气；`locate_card` 改成
  只认「卡底那一笔之后」的文字，见那儿 rewritten 的注释）。**188 条无头判据全绿**（本批 182→188）。

产品改动落地时撞到并修好的旧判据 4 条：`a_card_swallows_everything_behind_it`（遮罩有色）、
`a_commit_typed_in_the_card_lands_in_the_repo`、`the_commit_card_amend_goes_through_the_confirm_card`、
`ticking_push_after_commit_lands_on_the_remote`——三条全红在「这会儿没有打开的卡」：卡变宽变高之后
把内联提交框那格「提交摘要」装进了卡的矩形，`locate_card` 按图层顺序先撞上背景那层，点下去落在遮罩上
= 关卡。**教训记在这儿**：「遮罩后面那层的同名词挡不了道」以前成立是**尺寸巧合**，不是机制。

### 判据 + 反向变异表

变异逐条手打（只准 Edit）、每条只跑该红的那一条窄门禁，全部 `cp` 还原 + `cmp` 逐字节确认之后重跑整套：

| # | 变异 | 红在 | 备注 |
|---|---|---|---|
| 1 | `CARD_W_WIDE` 560→600 | `the_modal_cards_are_the_three_spec_widths`（红在字面那一行） | 字面先拦下，画出来那一半没跑到 |
| 2 | 只把 `card_w` 里「偏好卡」挪出 560 档（常量不动） | 同上，红在**「偏好卡」画出来 440** | 这条才是「档位在 spec 里、接线在产品里」那一半的证明；只有 #1 的话改接线没人报 |
| 3 | 卡底 `rect_filled(card, CARD_R, …)` 改成 `8.0` | `the_card_is_a_round_twelve_surface_with_a_real_shadow`（卡片圆角） | |
| 4 | 摘掉 `p.add(CARD_SHADOW.as_shape(…))` | 同上（「整帧只该有一笔模糊矩形：[]」） | |
| 5 | `CARD_SHADOW.blur` 24→12 | 同上（投影的模糊） | |
| 6 | `CARD_SHADOW.offset` `[0,8]`→`[0,4]` | 同上（投影的落点） | 落点问的是 `sh.rect == card.translate((0,8))`，`Rect` 两边同源，等值比较安全 |
| 7 | 加回一圈 `card.expand(3.0)` 空心圆角描边（真投影同时在） | 同上（「那是假的投影」） | 这一条专门守「描边冒充投影」回潮；只看模糊矩形是杀不掉它的 |
| 8 | 标题带下面加回一条横线 | `the_card_groups_by_space_alone`（红在「偏好卡」，实测 `[245 181.5]→[805 181.5]`） | |
| 9 | 卡脚上面加回一条横线 | 同上（红在同一张卡，`353.5` 那一格） | 阈值是 `card.width() − 1`：推送表内部那条 528 的框线照样活，四张卡里只有「横跨整卡」的算分隔线 |
| 10 | `MODAL_SCRIM` 换成无色黑（α 同 122） | 已有的 `a_card_swallows_everything_behind_it`（实测 `[[0,0,0,122]]`） | 带色那一半 |
| 11 | `MODAL_SCRIM` α 122→100（颜色不动） | 同上（实测 `[[31,36,41,100]]`） | 一条判据两半各杀得掉；35→36、40→41 是 `to_srgba_unmultiplied` 的 ±1，容差因此留着 |
| 12 | 摘掉 `card_close` 那一笔 | `the_card_closes_from_the_x_in_its_title`（「× 没画出来」） | |
| 13 | `CLOSE_GLYPH` `"×"`→`"✕"`（U+2715） | **第一轮是绿的** | 判据查的是**自己抄的 `'\u{d7}'`**，被测那枚换了它不知道——「判据钉自己的字面、不钉被测那枚」那一类假绿。改成查 `CLOSE_GLYPH.chars().next()` 之后重打：红在「字体链里没有「✕」的字形 U+2715」。**顺带实测**：`╳`(U+2573) 在这份字体链里**有**，所以「换个叉」不必然红，红的是没字那枚 |
| 14 | `MODAL_FOOT_H` 52→44 | `the_card_footer_is_52pt_with_28pt_buttons`（字面那一行） | |
| 15 | 只把卡脚正中改成 `card.max.y − 22.0`（常量不动） | 同上，红在**「主按钮不住在 52pt 带子的正中」** | 同 #2 的道理：落点那一半必须单独杀一次 |
| 16 | `card_field` 底色从 `r` 缩回 `inner` | 同上（「30pt 高的输入框画不出唯一一块：[]」） | 就是本批产品改动真抓到的那件事 |
| 17 | `BTN_H`/`BTN_R` 28/6→26/7 | 同上（§4.1 字面） | |
| 18 | `FIELD_H`/`FIELD_R` 30/6→26/8 | 同上（§4.2 字面） | |
| 19 | `SEG_H` 30→24 | `the_segmented_control_is_the_spec_inset_box`（「容器不是 30 高：24」） | 问的是画出来的那一块 |
| 20 | `seg_tabs` 容器换回圆角 7 + 裸色 `#f1f2f5` | 同上（「灰槽画不出唯一一块：[]」） | 颜色筛先杀掉，圆角那一半没跑到 |
| 21 | 只把容器圆角 8→7（颜色留 `BG_INSET`） | 同上（「圆角不是 8」） | 补 #20 只验了一半的空档——一条值两条出口只验一半，本批又踩了一次 |
| 22 | 只把提交卡那本行数账多算一行（`Modal::rows` 里 `DESC_ROWS + 2`→`+ 3`） | **第一轮是绿的** | 判据用的是三条兄弟判据那一句阈值 `行距 + 缝 + 1 = 45`，而实测这道缝本来只有 **9**：凭空多一行才 41，照样过。**阈值跟着被测对象的常量走 = 阈值自己没刻度**。按实测收到 `MODAL_GAP + 1 = 13` 之后重打：红在「空了 41 pt」。**松的那三条到底松不松，量过基线**：偏好 41、拉取 22、推送 16（临时 `eprintln` + `--nocapture`，跑完已逐条 Edit 摘掉、`grep -c BASELINE` = 0），同一档 +32 分别读 73 / 54 / 48，全在 45 之外——所以那三条留原样，只有提交卡那一档的基线太干净（9）会被 45 蒙过去。偏好卡那 41 是**设计出来的**（卡按页里最多那条摆，默认页少一行），不是空白 |

### 仍然没看到过的

- **「上移 4pt」整件事没验过**：连代码都没有。判据只钉住「淡得完」；淡入时长用的是 egui 的
  200ms，不是 §5.1 的 120ms，这一点在真窗口里是不是看着对，没目视。
- **卡的真阴影只在无头里量过矩形**。blur 24 在 GPU 上糊成什么样、和遮罩叠起来会不会变成一片灰，
  没截图对照过。`Shadow::as_shape` 的模糊是 epaint 的软件实现，`blur_width` 那条 `RectShape`
  在 eframe 后端上究竟画成什么，本轮没实测。
- **点遮罩 = 取消、Enter = 主按钮**这两条是 §5.1 的既有要求，本批没碰它们（各自的旧判据还在跑），
  但「× 与遮罩与 Esc 三条出口对同一张卡都成立」这一整组没被一条判据一起问过。
- **添加仓库那三档换成 `seg_tabs` 之后没目视**：三段各 ~176pt 宽装 5 个汉字（「克隆到本地」）
  在 11.5px 下会不会挤，无头只验了点击与文字存在。
- **推送/拉取两张卡的列宽改成反推以后，nib 那两个数（292 / 328）作废**：宽卡 560 里
  「远程分支」那一列 266 够不够放一条 `feature/…` 长名，只有无头的字符串长度没量过，真窗口没看。
- **偏好卡没有「取消」之后，× 是它唯一的鼠标出口**——本批验了「按 × 关卡且不动开关」，
  但**没验**「按 × 之后有没有把已经拨过的开关落库落一半」（`apply_prefs` 是当场落的，
  所以正确行为就是落了一半；spec 那句「开关当场生效」是否允许这个中间态，没问过用户）。
- **确认卡 380 那一档是被「摆一张卡上去」量的**，不是从 amend 那条真通路开出来的卡量的；
  amend 通路的宽度依赖同一处 `card_w`，这在本批的 #2 那类变异下才成立。

---

## 图标、版本号与发布流水线（2026-10-26）

**根因不是「图标画得不好」，是本仓库从来没把图标接上过。** `gen-icon.mjs` 从 2026-10-21
就躺在根目录，README 也写着「`node gen-icon.mjs` 重新生成 `assets/icon.png`」，但那个文件
**从来没被跑过**，`assets/icon.png` 在仓库里也不存在（`.gitignore` 没挡它，是压根没生成）。
于是 `cargo build` 出来的可执行文件、以及任何手工拷出来的二进制，Dock 里都是一张白纸。

**决定与依据**

- **复用现成的 `gen-icon.mjs`，不另起一套图标设计**：这一版是紫色底板 + 双车道交叉成 X 的
  提交图，造型已经在脚本里写死（SDF 光栅化）。本批只把它从 512 升到 **1024**（`K = SIZE/512`
  等比放大线宽/节点半径），因为 macOS 的 `icon_512x512@2x` 要的正是 1024 这一档；
  512 也能被 `sips` 放大，但 Retina Dock 上会糊一圈。
- **一张素材喂两处**：窗口图标（`with_icon`）在编译期 `include_bytes!` 嵌进二进制；
  `.app` 的 `.icns` 由 `scripts/bundle-macos.sh` 拿同一张 PNG 用 `sips` + `iconutil` 现切。
  两处读的是同一个 `assets/icon.png`，不会出现「窗口里是 A、Finder 里是 B」。
- **解码只加一条 `png` 依赖**：`IconData` 要的是裸 RGBA，egui 0.37 没有「PNG → IconData」
  的入口。`image` 那套太重，而依赖树里本来就有 `png`（epaint 用它），加一条直接依赖不多下一包。
- **版本号收成一处**：`Cargo.toml` 是唯一来源，`ui::VERSION` 用 `env!("CARGO_PKG_VERSION")`
  取；窗口标题、状态栏右下角、`.app` 的 `Info.plist`、release 标签核对全读它。
  状态栏那一格**空态也在**——没开仓库时也得知道手上是哪个版本。
- **发布走标签，不走手工触发**：`release.yml` 只在 `v*` 标签上跑，第一步先比对
  `Cargo.toml` 与标签；对不上直接停，避免「名叫 v0.0.2、包里是 0.0.1」。
  两个架构各打一个 zip，ad-hoc 签名（`codesign -s -`）只为同机可双击，
  **不是** Developer ID，也没有公证——README 与 release 说明都写明了这一点。
- **`dist/` 进 `.gitignore`**：打包产物随用随生成，不进仓库。

**改了什么**

- `gen-icon.mjs`：`SIZE 512 → 1024`，像素常量按 `K` 等比放大；再加 `ART = 824/1024`，
  把整幅造型（底板 + 字 + 光晕）缩进 macOS 的图标网格，四周各留 100 的透明边——
  满幅画的图标在 Dock 里会比别人**大一圈**（用户 2026-10-26 反馈）
- `assets/icon.png`：首次生成并入库（1024×1024 RGBA，109 KB）
- `src/ui/icon.rs`：`include_bytes!` + `png` 解码，附三条判据；`main.rs` 接 `with_icon`
- `src/ui/mod.rs`：`VERSION` 常量（`CARGO_PKG_VERSION`）
- `src/ui/app.rs`：状态栏最右常驻 `v0.0.1`，仓库路径让出位置
- `scripts/bundle-macos.sh`：`.app` + `.icns` + `Info.plist` + ad-hoc 签名 + `ditto` 打 zip
- `.github/workflows/release.yml`：标签触发、版本核对、双架构矩阵、创建 Release
- `Cargo.toml`：`version = "0.0.1"`，新增 `png = "0.18"`

**判据 + 反向变异表**

- `ui::icon::tests::the_embedded_icon_decodes_to_a_square_rgba`：能解码、正方形、边长 ≥512、
  RGBA 长度对得上。变异：把 `assets/icon.png` 换成 512 之外的非正方形 → 红。
- `ui::icon::tests::the_icon_has_transparent_corners`：四角 alpha=0、中心 alpha=255。
  变异：把底板改成整幅不透明 → 四角那条红（这条防的是「Dock 里方角」）。
- `geometry_tests::the_status_bar_shows_the_package_version`：`v0.0.1` 贴右缘，**有仓库与空态各验一次**。
  变异：删掉状态栏那一段 → `text_rect` panic；把文案硬编码成别的串 → 找不到。
- `ui::icon::tests::the_icon_leaves_a_transparent_margin_for_the_dock`：沿中心横线扫不透明像素，
  左右透明边各 ≥80（1024 上实测 99）。变异：把 `ART` 改回 1（满幅）→ 0，红。
  这条是「Dock 里大一圈」的回归闸，光有「四角透明」那条挡不住它。

**仍然没看到过的**

- **`.app` 没有在别人机器上打开过**：Gatekeeper 对「下载来的、ad-hoc 签名的包」到底弹
  「无法验证开发者」还是「已损坏」，只在文档层面写了右键打开的办法，没实测。
- **`release.yml` 一次都没跑过**：本地只验了 `bundle-macos.sh`（arm64）。x86_64 那条矩阵
  依赖 `rustup target add`，交叉编出来的包没有真机跑过。
- **窗口图标只在 macOS 上看不见**：macOS 的 Dock 图标来自 `.icns`，`with_icon` 那一行在
  macOS 上等于没画；Linux/Windows 上没有窗口管理器可验，那个分支是照 API 写的。
- **`.icns` 的 Retina 档**是从 1024 缩出来的，`iconutil` 会不会对 `512@2x` 再做一次缩放没量过；
  Finder 里看过一次，Dock 里没有逐尺寸比对。

---

## 历史列表补回提交号 + 差异区右键复制（2026-10-26）

用户反馈两条：**「历史记录页面没有 hash 值」**、**「文件改动明细，选中了不能右键复制」**。

**改了什么**

- 日志列从四条回到**五条**：图 48 | **提交号 66** | 提交信息（弹性）| 作者 96 | 日期 78。
  提交号用等宽 11px `TEXT_MUTED`——它是指认坐标，不跟正文抢。虚拟行（未提交）那一格留空。
  表头加回「提交号」，列边线从三条回到四条（236 / 302 / 876 / 972）。
  S6-4 删掉这一列的理由是「筛选条能搜前缀、右键能读全号」，但用户要的是**一眼看得见**。
- 差异区加了容器级右键菜单（`container_context_menu`）：`文件路径` / `整份差异` / `提交号`
  （后两项按当前目标有没有值启用）。差异正文是 painter 画的，egui 的选中-复制那套接不上，
  所以是「整块差异都能右键复制」，不是「先选中一段再复制」。

**判据**

- `every_log_column_starts_at_its_own_header` 扩成五列，钉死 248 / 314 / 888 / 984 与
  列宽字面值 `(48, 66, 96, 78)`——只比「加减后的和」会把改列宽同时改内缩的变异放过去。
- `the_status_bar_...` 之外新加 `the_diff_pane_copies_the_whole_patch_from_its_context_menu`：
  真右键、真点菜单项，从 `platform_output.commands` 里读 `CopyText`，断言含增删两行。
  变异：把菜单挂到滚动区外面 → 右键点正文时 `container_contains_pointer` 为假，找不到菜单项。

**没看到的**：差异区**选中一段文字**再复制仍不支持（painter 绘制的文本没有选区），
要做得把差异行换成 `Label` 并接管选区，那是另一批的量。

## 首页 tab + 侧栏收口（2026-10-26）

用户三条：**首页稍微带点 B**（详细 B 留给 provider，针对 GitHub 项目）、**去掉左侧栏「搜索」**、
**侧栏 origin 默认展开分支、默认不超过 3 个**。

**决定与依据**

- 首页走 A+B 结合：主体是仓库列表（A，打开/克隆 + 书签卡），补一小块 provider（B）。
  详细 B（PR / CI）当前做不了——代码里没有 HTTP 依赖，provider 只到「拼 `ApiRequest`」。
  所以这一批只摆**认得出的平台 + `owner/repo` + 在浏览器打开**，一个按下去没反应的空壳都不放。
- 首页是**整页**，不是侧栏里的一列：侧栏 / 日志 / 暂存带讲的都是「当前仓库」，
  而首页面前还没选仓库。顶栏与状态栏保留。
- 「首页」tab 固定在顶栏最左，排在所有仓库 tab 之前；点仓库 tab 或 `open()` 即离开首页。
  `Gitx::new` 的落点是首页，恢复上次仓库时由 `open()` 翻走。
- 侧栏「搜索」那一行与日志条右端的「搜索」小按钮指向同一档，用户嫌重复 → 删侧栏那行，
  入口只留日志条右端。
- `origin` 默认展开；每个远端默认只露 3 条分支，第 4 条起折进「还有 N 个分支」，
  点一下整组摊开。初值走 `default_remote_open()`，和 `default_scope()` 同一招——
  无头夹具读不到构造函数，默认值必须有一个两边同源的函数可读。
- 顺手修用户上一轮报的「差异区选中文字、右击后选区没了」：`container_context_menu` 的
  容器响应原先注册在滚动区**之后**，后注册的那一格抢走整块差异的 hover；
  `LabelSelectionState` 在右键按下时用「指针下面有没有标签悬停」判断「是不是点到别处」，
  抢走 hover 等于把选区清掉。把容器响应前移到滚动区之前即可（容器判据只看 rect）。

**改了什么**

- `Gitx.home`：首页态；`home_page()` 画标题 / 打开与克隆 / 仓库卡 / 代码托管；
  `home_repo_card()` 是整卡可点、54pt、圆角 8、当前仓库铺 `ACCENT_SOFT` 的白底卡；
  `provider_badge()` 是平台药丸。正文 720pt 居中、顶部 32pt。
- 首页的居中不用 `horizontal + add_space`：`ScrollArea` 会继承父布局，塞进横向布局后
  整页内容横着排、全部叠在同一列 y 上（第一版实测每块文字 y≈70）。改成 `CentralPanel`
  自己的左右内边距。
- 顶栏第一格改成 `HOME_TAB`；仓库 tab 的选中态在首页时全部为假。
- 侧栏删「搜索」行；日志条右端保留「搜索」按钮。
- `remote_open` 初值走 `default_remote_open()`；新增 `remote_all` 状态、`Intent::toggle_remote_all`，
  并在 `land()` 里把此前从未被消费的 `toggle_remote` 一并接上（点远端行现在真的开合）。
- 差异区容器响应前移（上面那条）。

**判据**

- `the_home_tab_opens_the_repo_list_and_a_card_goes_back`：真点「首页」→ 首页出现
  「打开仓库…」与仓库路径、侧栏「文件状态」消失；真点卡上的 `/other` → `home=false`、仓库换过去。
- `the_home_page_names_the_github_project_of_the_open_repo`：GitHub 远端 → 「代码托管 / GitHub /
  acme/app / 在浏览器打开」四块都在；换成 gitlab.example.com → 整块不画。
- `the_origin_is_open_before_anyone_clicks_it`：`remote_open = default_remote_open()` 后，
  不点任何东西，`origin/topic-1..3` 的尾巴就在帧里。
- `a_remote_shows_three_branches_until_the_rest_is_asked_for`：5 条时只看得到前 3 条 +
  「还有 2 个分支」；真点收口 → `remote_all = ["origin"]`、5 条全出、收口消失。
- 顶栏两处旧锚点（「红绿灯下面第一枚 tab 在 103」「幽灵 tab 从 92 起」）改成
  「首页在仓库 tab 左边」与「胶囊包住自己那枚文字」——首页插在最左之后，92 那个数不再属于仓库 tab。

**没看到的**

- 差异区「右键不清选区」这一条**没有补跨帧判据**：要在同一个 `Context` 里拖选、右键，
  再读 `LabelSelectionState::has_selection()`；这一批先修路径，判据记在这里。
- 首页代码托管只认**当前仓库快照**的远端：书签里没打开的仓库不显示平台（那要为每个仓库跑
  `git remote`，不能在帧里做）。PR / CI 的真实数据要等 provider 面板接 HTTP。
- 首页在窗口地板 394 高时只露出标题与按钮，仓库卡要滚——没有专门的「矮窗首页」判据。

## 看板读半场：第一条真 HTTP 通路 + 左栏整栏替换（2026-10-27）

用户两条：继续推进 DESIGN 落地（含英语），以及看 Pingboard 那张看板给 provider 的启发——
**provider 可以替换左侧视图**、可以不克隆直接远程操作、每个 PR 一行、一句话说明它卡在哪、
上次看过之后有变化的亮蓝点。追问之后拍定：**切到看板时整个左栏换成 PR 列表**，批次顺序与
写操作范围「看情况处理」。

**决定与依据**

- 顺序：**先读半场，i18n 放最后**。看板要新增十来条状态文案，先做 i18n 等于同一批文案翻两遍。
  写半场（Run CI / 更新分支并重跑 / 重跑失败任务 / 合并）在读半场站稳后再接——四个全是写操作，
  合并还得先定确认档位。
- provider 层**只到拼 `ApiRequest`** 这个边界不动，发送单独开一层 `net::execute`。
  好处：请求拼装与响应解析继续由 provider 的 fixture 判据守着（不连网），`net` 那层只测薄封装
  （非法请求头在开 socket 之前拒绝、错误体截成 300 字给 toast）。
- `ureq = "2"`：阻塞、rustls、不用起 tokio。只在后台线程调用，一帧里绝不碰。
- 状态一句话从 `mergeable_state` 翻（GitHub 列表自带）；**Gitee 列表没这一格 → 留空串**，
  退成「状态还没算出来」，不猜。CI 那一档需要第二个端点，本批不做。
- 看板**整栏替换**而不是在大纲里插一段：插一行只撞得出「这一行点得动吗」，替换整栏撞得出
  「栏里那些组确实不画了」。侧栏旧判据量的是**相对行距**（标签→远端→已贮藏），所以新画的东西
  必须由**新判据**钉住——「旧套件没红」不算证据。
- 「看过」按 `pr_seen_<provider id>_<owner>_<repo>` 存库、进看板时读回，判据是
  `seen[号] != pr.updated`。不这么做的话每次切回看板都满屏蓝点，那枚点就没意思了。
  读不懂的记录当**没看过**（同 `flag()` 那条规矩）。
- 点开 PR 走 `OutputCommand::OpenUrl`，不走 `std::process::Command("open")`：命令队列无头量得到，
  跑测试也不弹浏览器（和 `CopyText` 那一招同源）。
- 没令牌 / 认不出托管 = **不发请求**，当场把原因写在栏上；「没有行」分四句（在飞 / 失败 /
  真的没有 / 还没取），第四句是「有行但被筛选框滤掉了」——底置那格筛选框在看板档必须真筛，
  不然它是个看得见的假控件。

**改了什么**

- 新增 `src/net.rs`（`pub mod net;` 进 lib）+ `Cargo.toml` 的 `ureq`。
- `models::PullRequest` 加 `mergeable_state`；`provider::pr_status()` 把 state/draft/
  mergeable_state 翻成一句话（9 档具名 + 兜底），GitHub/Gitee 各自解析这一格。
- `state.rs`：`Prefs.tokens` + `KEY_TOKEN_PREFIX` + load/save；`PrefPage::Hosting`；
  `Board { host, repo_ref, prs, loaded, fetching, error, seen }` + `seen_key()` / `is_new()`；
  `Gitx` 加 `provider_tokens / board_open / board / board_seq / board_open_url`；`Msg::PullRequests { seq, prs }`。
- `app.rs`：`show_board()`（认 provider + 读回看过 + 取数）、`fetch_board()`（早退不建线程；
  否则起线程 `net::execute` → `parse_pull_requests`）、`open_pull_request()`、
  `board_status_color()`；`land()` 接 `toggle_board / refresh_board / open_pr`；`poll()` 落
  `Msg::PullRequests`（认 `seq`）并把 `board_open_url` 刷给 egui；`Msg::Loaded` 里换仓库时重挂看板；
  `sidebar()` 的看板分支（`‹ 仓库` / 栏头 + 刷新 / PR 行 / 四句空态），行上带**原始下标**
  以配合筛选。
- `widgets.rs`：`board_pr_row()`；`card_field(..., secret: bool)`（令牌那格打码）。
- 底置那格筛选框在看板档**接上真用途**（筛标题 / `#号` / 状态那句），行上带**原始下标**，
  不然筛过一次之后点开的会是别的 PR；「有行但被滤掉了」另起一句，不混进「没有开放的 PR」。
- 设置卡「代码托管」那一页（上一批做的界面）这一批补上判据：只给声明了 PR 能力的两家摆格、
  填完三处都认账（屏上「已绑定」/ `app.provider_tokens` / 库），且**重开卡**还得念回那一份。
- `theme.rs`：`BOARD_ROW_H 40` / `BOARD_LINE_H 20` / `BOARD_TITLE_FONT 12` / `BOARD_STATUS_FONT 11`；
  顺手把 §3.1 里一直没落地的 `WARN_FG` / `WARN_BG` / `CONF_FG` / `CONF_BG` / `DANGER` 补上，
  并让「进行中的操作」横幅按 `conflicts > 0` 分冲突/警告两档。

**判据 + 反向变异表**（新 14 条：`cargo test --bin gitx` 216 绿、`--lib` 143 绿）

| 判据 | 改坏什么 | 红在哪 |
| --- | --- | --- |
| `clicking_the_board_replaces_the_whole_sidebar` | `land` 里 `toggle_board` 两个分支写反 | 「点了「看板」但栏没换过去」 |
| 同上 | 看板那一档整体不走（= 只在大纲上插一行「看板」） | 「换成看板之后，大纲那一行「工作区」还留在栏里」 |
| `a_repo_no_host_can_work_out_says_so_instead_of_an_empty_list` | 认不出托管退成「没有开放的 PR」 | 「认不出托管却没写出原因」 |
| `an_empty_board_says_which_kind_of_empty_it_is` | 四句合成一句 | 红在**在飞**那一格（「没写正在取」），不是最直观的那格 |
| `every_pr_row_carries_its_own_one_line_status` | `board_pr_row` 里状态那格不画 | 「没有状态那句」 |
| 同上 | 两格的矩形对调（状态画到标题上面） | 「状态写在标题上面了」 |
| `the_status_line_is_coloured_by_what_blocks_it` | `"dirty" => TEXT_MUTED` | `left #8B949E / right #CF222E` |
| `the_board_dot_marks_only_the_pr_that_moved_since_you_last_saw_it` | 每行都画点（`if is_new` → `if true`） | 「没新动静的 #12 也亮了蓝点」 |
| 同上 | `Board::is_new` 恒 false | 「#13 那一行左缘没有落在 x=12 的蓝点：[]」 |
| `clicking_a_board_row_remembers_it_and_asks_egui_to_open_the_pr` | `poll` 里不推 `OpenUrl` | 「交给 egui 的不是那一条的地址」 |
| `the_board_reads_the_already_seen_marks_back_out_of_the_database` | `show_board` 不读库 | 「切走再回来，看过的那条又亮了蓝点」 |
| 同上 | `open_pull_request` 不写库 | `expect` 那句「库里根本没有那个键」 |
| `a_mangled_seen_record_falls_back_to_nothing_seen` | 坏记录那格退成「全都看过」 | 「读不懂的「看过」记录把蓝点钉死了」 |
| `the_refresh_button_reissues_the_fetch` | 「刷新」只翻旗子、不重发 | 「栏上还挂着上一轮的旧错：这一轮根本没跑过」 |
| `the_sidebar_filter_narrows_the_board_and_rows_keep_their_own_pr` | 筛选恒真 | 「滤掉的 #12 还挂在栏上」 |
| 同上 | `enumerate()` 挪到 `filter()` 之后（行上带的是筛完的位置） | 「筛过之后点 #13 开的却是别的 PR」 |
| `a_stale_board_reply_is_dropped_and_a_matching_one_lands` | 去掉 `seq != board_seq` 那道闸 | 「对不上号的旧回复被采纳了」 |
| 同上 | 丢掉的回复也把 `fetching` 解了 | 「丢掉旧回复却把「在途」解了」 |
| `a_failed_board_reply_clears_the_rows_and_shows_the_reason` | `Err` 分支不清 `prs`（旧列表留着装作没事） | 「取数失败却还画着上一轮的列表」 |
| `the_hosting_page_gives_a_token_box_only_to_providers_that_can_pr` | 去掉能力过滤 | 「令牌格不是两格：[GitHub, Gitee, 阿里云 Codeup]」 |
| 同上 | `prefs()` 里 `tokens: Vec::new()` | 「重开设置卡却写着「未绑定」」 |
| 同上 | `save()` 往库里写空串 | 「没落库：下次启动又是「未绑定」」 |

**这一批抓出的两条假绿**（都记下来，因为它们不会自己现形）：
①「看板插在侧栏顶部」那件事**没撞红任何旧判据**——侧栏旧判据量的是相对行距
（标签→远端→已贮藏），所以新画的东西必须由新判据钉住，「旧套件没红」不是证据。
② `the_hosting_page...` 第一版断的是「卡上没有 `Codeup` 那一格」，可它的 `label()` 写的是
「阿里云 Codeup」，`starts_with` 永远撞不上——把能力过滤删掉照样绿。改成**数总共有几格**
（`== 2`）之后，同一次变异立刻红。名字前缀判据在自家 token 名字上翻车，这是第十五类假绿的
一个新变体：**断「某样东西不在」时，先确认那个名字真的会对上**。


**写判据时自己踩的两处**（这类错不会自己现形）：夹具 `shell()` 少填新字段是 E0063，编译期就红；
`table` 里把 `""` / `"quarantined"` 这些**故意共用兜底句**的取值和 9 条具名状态混在一张表里断
「两两不同」，是我的断言写错、不是代码错——拆成具名档 + 兜底循环两截才对。

**四条门禁（整批跑一次）**

`scripts/gates.sh` 全绿：核心层 143 例、无头壳 216 例（这批从 202 起 +14）、零警告构建、
许可证与素材审计。

第四条这一批**收紧了一次**，原因就在 `ureq` 身上：它拖进来的不是一条 MIT 依赖，而是一棵
条款混杂的 TLS 子树——`rustls-webpki`、`untrusted` 是 ISC，`ring` 是 Apache-2.0 AND ISC，
`subtle` 是 BSD-3-Clause，`rustls` 是 Apache-2.0 OR ISC OR MIT；`webpki-roots`（内置那份 CA
根清单，我们不走系统钥匙串，所以它是唯一的信任根）是 **CDLA-Permissive-2.0**——那是**内容**
开放条款，跟软件许可证不是一个体系。`ATTRIBUTION.md` 补了三行点名它们，脚本里原来那条只盯
`rfd` 的检查随之换成**逐条扫 `Cargo.toml` 的直接依赖**：`[dependencies]` 块里的每一条、加上
`[dependencies.epaint]` 那种拆开写的表头都认，`[dev-dependencies]` 不认；漏一条就红，
报的话是「引进依赖=引进条款，就在这里补一行」。规则一跑就把本来就漏在表外的 `png` 0.18 揪了出来。
反向变异：删掉 `ureq` 那一行 → `✗ 直接依赖 ureq 没在 ATTRIBUTION.md 里点名`，其余三条不动。

**仍然没看到过的**

- 真 HTTP **一条都没发过**：`net::execute` 只测了「非法请求头在开 socket 前拒绝」和错误体截断，
  真取回一次 PR 列表、真看见 GitHub 那九档状态长什么样，**还没发生过**。
  所以「看板在真账号真数据下能不能用」是空白，#25 那张黑屏截图也还没救回来。
- 写半场四枚按钮没接；CI 那一档没接（要 `check-runs`）；Gitee 的 `mergeable_state` 只能退兜底句。
- 「不克隆、纯远程」没做：看板仍挂在已打开的仓库上，账号 → 仓库列表那层入口不存在。
- 看板**没有自动轮询**，也没有「多少秒前」的相对时间；栏头那个「几条 / 哪一本」只写了平台名，
  没写 PR 计数。
- 筛选框在看板档筛标题/#号/状态三样，**不筛作者**（Pingboard 那张表按作者分组是它的主用法）。
- 英语（i18n）还没动：这一批新增的十来个词全走中文硬编码，接 `Lang` 时要一起进文案表，
  判据也得改读常量——这是下一批的正题。


## 英语落地 + 顶栏溢出收纳 + 分离 HEAD 那句实话（2026-10-29）

上一批结尾那句「英语（i18n）还没动——这是下一批的正题」是这一批的正题。四件事一起落：
**整份界面接上 `Lang`**、**§2 那条「窗口收窄时溢出收进 `»` 菜单」从「没实现」变成实现**、
**分离 HEAD 那笔「chip 的字和实参不一致」的债结清**、**语言开关本身走一遍端到端**。
最后一件红出来的那条死路（见第四节）是这一批唯一一处「功能写了、没接上」。

### 一、i18n：一档偏好 + 377 处 `tr!`，档位是**线程局部**

`src/lang.rs`（新，195 行）只有六个出口：`Lang{Zh,En}`、`set`、`tr!(中文, 英文)`、`spawn`、
`scoped`、`has_han`。为什么是线程局部而不是进程级 `static`，`lang.rs` 顶上那段写了理由，
抄一句到台账里，因为它决定了判据能怎么写：

> 无头判据在一个进程里**并发**跑好几个外壳，一个把档位刷成英文，另一个的中文判据就莫名其妙红了。

- `tr!` 只求**取用的那一支**，所以中文支里的 `format!` 在英文档根本不跑（不白烧分配）。
- 主线程每帧开头 `shell()` 刷一次档位；后台线程**只能**从 `lang::spawn` 起——它把调用那一刻
  的档位复制进新线程。忘了用 `spawn` 的线程退成中文，不会串成第三种语言。
- 档位两处可见：外壳画字，和核心层替 git 编那句给人看的解释（`git.rs` 里 29 处）。
- 默认中文，**没有「跟随系统」**：从 Finder 起来的 GUI 进程读不到可靠的 macOS 语言档。
  这条落成 DESIGN 新增的 §3.6（不重编号，代码里几百处「DESIGN.md §N」锚点会集体失效）。

判据三条，各管一种坏法：

| 判据 | 问的是什么 |
|---|---|
| `the_english_shell_paints_no_chinese` | 把外壳**每一种状态**画一帧（`en_states` 30+ 帧、认出 800+ 段文字），扫每一段的每个码位。不对照文案表——400 多处 `tr!` 长在调用点旁边，表和调用点迟早对不上，而漏翻恰恰是「某一处没人记得改」 |
| `the_english_copy_functions_say_no_chinese` | 帧扫不到的那批：**按下去、菜单打开、卡刚建好那一刻**才拼出来的句子，直接调现字的函数逐句问 |
| `both_languages_paint_the_same_number_of_labels` | 两档画出的**文字段数**必须一样多。这条管的是「整格没画」——前两档只问「有没有中文」，英文版少摆一格照样全绿 |

`EN_ALLOWED_HAN = ["中文"]`：语言选择器里那枚选项写的是它的母语名，翻成 "English" 反而让
不会英文的人找不到切回去的那一格。**用整段相等而不是包含**——漏翻那句只要夹着别的字就照样红。
夹具那一屏自己带中文数据（`PATCH` 的提交信息），所以扫描用的帧集是 `en_states()`（ASCII 数据），
和中文判据共用的 `filled()` 分开：**「中文当数据」和「中文当漏翻」必须是两套夹具**，
合成一套就是每条扫描判据永远自证为空。

### 二、§2 顶栏溢出收进 `»`

这条**本来就是这一批的入口**：`the_header_still_fits_in_english` 一直是红的（英文分支名长，
11 枚按钮 + 6 枚 tab 在 860 地板上重叠），而 spec 早就写了收纳那一档、代码里没实现。
上一批台账里那句「靠缩到 760 才撞顶着」说的就是它。

收纳的规矩（拍板过的三条，DESIGN §2 那一格已补写）：

1. **只收仓库 tab 那一串**——它是顶栏唯一无上限的一段（仓库想加多少有多少）。右侧那 11 枚
   动作按钮有上限，实测在 860 装得下，所以不平铺收纳；「首页」和「＋ 添加仓库」是入口，
   收进菜单等于把人关在外面。
2. **收尾部连续一段**（前缀保序）。书签顺序是人的空间记忆，抽成 1、3、5 比少看几本更糟。
3. **`»` 自己占一格预算**：`fit_header_tabs(widths, budget, more_w)` 先按预算贪心取前缀，
   取不满就**再从 `budget − more_w − gap` 重取一遍**。写成「收纳不花钱」的话，`»` 会压住
   右侧第一枚按钮——那正是这条判据要消灭的那个 bug。

账在画之前算（纯函数），形状在帧里量（`band_texts` + `MIN_W` 下 10 枚长名字的夹具）。
两条都要：纯函数钉不变量，帧钉「真的少画了、菜单里真的在那一本」。

### 三、分离 HEAD 那枚 chip 说实话

`scope_label_for(scope, detached)`：分离 + 「当前分支」这一档 → chip 写「分离 HEAD · 全部引用」
（英文档「Detached HEAD · all refs」），**实参一个字节没动**（仍是 `--all`）。DESIGN §7 那行
「代价没结清」随之改成结清。判据两头都钉：文案是那句、且筛选条那枚**真的走这个函数**
（只测纯函数杀不掉「画的是另一份」）。

### 四、语言开关端到端——第一次跑就抓出一条死路

`the_language_segment_switches_the_whole_shell_and_persists`：真仓库 + 临时库，点设置卡里那格
「English」，问五件事：档位变了 / 整屏换字（侧栏组标题、卡标题、那一格自己的标签）/
**后台烤好的那句 hunk 头也跟着换成英文** / 库里落 `"en"` 且 `Prefs::load` 读回同一份 /
点「中文」换得回去。

它跑红在**第二件事**上，而红出来的是一条真 bug：`apply_prefs` 里那段「正开着的卡按新档重拼」
读的是 `self.modal`，可卡在这一帧正被 `modal_layer` 开头的 `take()` 握在手里——那里永远是
`None`，那段重拼**从没执行过**。症状正是用户最常撞的一屏：外壳全英文，只有那张设置卡的标题
还写着「设置」两个汉字。修法是把重拼搬回**握着卡的那一层**（`apply_prefs` 返回「换过语言没有」，
调用方按 `self.prefs()` 重拼一张、页签停在原页、然后 `return`，不再把旧 `m` 盖回去）。

这件事记一句方法论：**「文案表有英文」和「开关拧得动」是两条判据**。前三条 i18n 判据全绿的同时，
用户能用的那个入口是坏的；而它不是 i18n 那批的 bug（`tr!` 那批之前它就在那儿），是**没有一条判据
从用户那条路走进去**。

### 反向变异表（每条都真跑过，报的是它自己那一句）

| 判据 | 变异 | 报的那句红 |
|---|---|---|
| `the_overflow_budget_is_spent_before_tabs_are_painted` | `fit_header_tabs` 恒 `(len, false)`（不收纳） | `left: (4, false)`；同时 `the_more_button_holds_the_repos_that_did_not_fit` 红在「地板宽 + 十枚长名字的仓库，顶栏却没画 `»`」 |
| `nothing_overflows_while_everything_fits` | 恒 `(0, true)`（全都塞进菜单） | 三枚短名字的常态屏上出现了 `»` |
| 纯函数那条 | 第二遍预算不扣 `»` 自己（收纳不花钱） | `left: (3, true) / right: (2, true)` |
| `the_more_button_holds_the_repos_that_did_not_fit` | 菜单条目是死按钮（`hit = None`） | 「从 `»` 菜单点「repository-9-with-a-long-name」没把仓库换过去」 |
| `the_more_button_is_not_a_tofu_box` | `MORE_GLYPH` → `✕`（U+2715，这份字体链里没有） | 「「✕」不在字体链里：顶栏那枚溢出按钮会画成豆腐块」 |
| `the_scope_chip_says_what_a_detached_log_actually_queries` | `scope_label_for` 那个条件恒假 | `left: "当前分支"`——「分离时那一档查的是全部引用，chip 不许再写「当前分支」」 |
| 同上 | 筛选条绕过 helper，直接 `scope_label(&self.scope)` | 「分离那一帧的筛选条没换成实话」（纯函数那半照绿，证明这两半是两条腿） |
| `the_language_segment_switches_the_whole_shell_and_persists` | `modal_layer` 不重拼，把手里旧文案的 `m` 盖回去 | 「卡标题没跟着重拼」，那一帧末尾挂着 `"设置"` |
| 同上 | 重拼了但**不提前 return**（被后面 `self.modal = Some(m)` 盖回） | 同一句红。这条值得单列：这条腿有**两处**会把旧文案盖回来，只测一处是半条判据 |
| 同上 | `Prefs::save` 少写 `KEY_LANG` 那行 | 「档位没落库」 |
| 同上 | `Prefs::load` 忽略 `KEY_LANG`（恒 `Zh`） | 「读回来的和屏上的不是同一份」`left: Prefs { … lang: Zh … }` |
| 同上 | 单向：`apply_prefs` 收到 `Zh` 时不写回档位 | 「点了中文档位没回来」`left: En` |
| 同上 | 换档**整段不重取**（`open()` + `request(target)` 一起摘掉） | 「差异区那句 hunk 头还是中文」，那一帧里 `"块 1： 行 1-1（新 1-2）"`、`"全部已暂存变更"`、`"今天 02:07"` 混在一屏英文里——这就是「半截翻译」本尊 |
| `the_english_shell_paints_no_chinese` | 一处 `tr!` 的英文半支写回中文（侧栏组标题） | 报「English 档还画着中文（42 句）」并点名是哪几帧——一处漏翻会同时出现在多帧，这是**期望行为**，不是判据太钝 |

**跑过但没杀掉的**（比杀掉更要紧，因为它划出这条判据的边界）：只摘掉 `open()`、留着
`request(target)` —— 判据照绿。也就是说 hunk 头那一腿真正钉住的是**差异重取**，而「重取整份
快照」那一腿（后台按语言写死的药丸「超前 N 个版本」）**没有判据钉**：临时仓库没有远端，
那枚药丸在这套夹具里根本不出现。要钉它得给夹具加一条 origin + 两枚超前的提交，记在下面。

### 四条门禁（整批跑一次）

`scripts/gates.sh` 全绿：核心层 149 例、无头壳 226 例、零警告构建、许可证与素材审计。
核心层这批新加的是 `src/lang.rs` 里那五条（`only_the_two_written_keys_are_english`、
`the_other_thread_keeps_its_own_language`、`scoped_gives_the_slot_back_even_when_the_body_panics`、
`han_means_chinese_copy_not_just_anything`、`tr_picks_the_branch_for_the_current_language`）——
它们钉的是**机制**（档位是线程的、`scoped` 连 panic 也归还、`has_han` 认的是汉字不是「非 ASCII」），
屏上那些字由无头壳那几条钉。屏外的文案条数：`tr!` 在非判据代码里 **377 处**（判据里还有 8 处），
`lang.rs` 顶上写「400 多处」是连同判据、注释里的例子一起数的整数说法。

**并行跑时见过一次红**：`a_discard_needs_two_clicks` 在一次全量并行里红，单独跑绿，之后连跑
三次全量全绿。没查出原因就继续跑等于把它当噪声放过——记在这儿，下次再红就按 flake 立案查
（怀疑是多个测试同时写同一台机器上的临时 git 目录，但**没有证据**）。

### 仍然没看到过的

- **重取整份快照那一腿没判据**（见上面那条「跑过但没杀掉」）。补法：夹具里给一条真 origin
  加两枚超前提交，让「超前 2 个版本」那枚药丸在中文档出现、换档后必须变成英文。
- 「跟随系统」没做（理由在 §3.6）。真做的话要回答「Finder 起来读不到语言档时退成哪一档」。
- 英文档从没在**真 HTTP 取回来的数据**上扫过：`en_states()` 用的是 ASCII 夹具。看板那十档
  状态的英文句（`PrStatus::label(lang)`）只由核心层那条 `status.label(En)` 判据钉着，
  没在真 PR 列表上看过一眼——这和下面那条「真 HTTP 一条没发过」是同一个空白。
- 真 HTTP 仍然**一条都没发过**（上一批就记着，这批没动 `net`/`provider`）。
- 看板写半场（CI 那一档 + 四枚动作）没接；不克隆、纯远程的账号入口没做。
- `»` 的菜单只列**仓库名**，不带路径：两本同名仓库放一起时，名单里那两行长得一样。
  真撞了再补，现在猜要显示什么路径是没依据的。

## 右键重置当前分支 + 侧栏远端点开第三级 + 关窗崩溃（2026-10-30）

用户两条诉求（原文）：「git历史记录，增加右键reset到当前分支；左侧远端可以点开，查看里面的分支，
点击就切换到当前分支最新的提交」，之后又报「关掉gitx有crash」并附完整 macOS 崩溃报告。

### 决定与依据

**重置走一张三档卡，卡本身就是那道闸。** AskUserQuestion 两轮没答，按公告过的默认档做：
`git reset` 的三档差别只有一件事——「你的改动还在不在」，一句话的确认框装不下这一句，
而它恰恰是用户按下去之前唯一想知道的。于是 `Action::Reset { oid, mode }` 不进 `needs_confirm`
（`src/ui/widgets.rs:1351`），卡上那排 `seg_tabs` 就是选择器，主按钮「重置分支」直接发。
默认档取**混合**而不是 SourceTree 的硬：git 自己的默认也是 `--mixed`，而这一档什么都不丢。

**核心层改成吃枚举而不是字符串。** 旧的 `reset(repo, oid, mode: &str)` 里那个 `_ => "--mixed"`
的兜底是静默数据丢失的形状：调用点写错一个词，界面上标的是「丢弃改动」、git 跑的是「取消暂存」。
换成 `git::ResetMode { Soft, Mixed, Hard }` + 一处穷尽 `match`（`src/git.rs:1185`），
页签文案和 argv 同源于 `ResetMode::ALL`，「一个值两条出口只验一半」那族假绿在这里杀得掉了。

**远端那一行点开 = 看它的分支；点分支 = 切到同名本地分支。** 不走 git 的 DWIM：本机 git 2.54 实测
`git checkout side` 在两个远端都有 `side` 时直接 `fatal: 'side' matched multiple (2) remote tracking
branches`（退出码 128）——用户点的是**那一条具体的 ref**，不该因为别处有个重名就失败。
`checkout_remote_branch`（`src/git.rs:1239`）先 `show-ref --verify refs/heads/<tail>` 问本地有没有，
有就只切过去（不动它的位置），没有就 `checkout -b <tail> --track <remote_ref>`。
`<tail>` 按**第一个** `/` 切：分支名可以带斜杠，`fork/feat/login` 从最后一个切会剩下 `login`，
界面说的和检出的就不是同一条。

**关窗崩溃是上游的，不是我们的代码。** 报告上的签名 `_NSTouchBarFinderObservation invalidate` →
`removeObserver:forKeyPath:` on `WinitView`，走在 `NSDisplayCycleFlush` 里，机型 MacBookPro17,1
（M1，带 Touch Bar）。上游记在 winit #4728（master）/ #4764（0.30 维护分支，eframe 还住在那儿），
两条都还 open（用 `curl https://api.github.com/repos/rust-windowing/winit/issues/4728|4764` 直接核过，
不是搜来的）。绕法：`impl eframe::App for Gitx` 里 macOS 档 `on_exit` 直接结束进程
（`src/ui/app.rs:3759`）。依据是读过的 eframe 收尾顺序 `egui_ctx.on_exit()` → `save()` →
`app.on_exit()` → 收拾 painter → **才** drop 窗口，所以走到这一位时该存的都存完了，而崩的那一步
（drop 窗口 + 下一轮 flush）整个不走。数据没有可丢的：偏好、书签、上次那本仓库全是一改就当场落库。

### 改了什么

- `src/git.rs:1185` `ResetMode` + `flag()` + `reset()`；`src/git.rs:1218` `remote_ref_tail`；
  `src/git.rs:1224` `local_branch_exists`；`src/git.rs:1239` `checkout_remote_branch`。
- `src/ui/state.rs:181` `Action::Reset { oid, mode }`、`:118` `Action::CheckoutRemote(全名 ref)`、
  `:263` `Form::Reset { oid, mode }`、`:617` `Modal::reset`、`rows()` 给重置记 3 行正文、
  `primary()` = 「重置分支」。
- `src/ui/widgets.rs:1546` `reset_words(mode)` 一处 `match` 出 `(页签, 那句「这一档怎么办」)`、
  `:1567` `reset_shares()` 三档共同那句、`:1574` `commit_menu` 挂 `menu_card`、
  `:1195` `side_sub_row`（第三级，`SIDE_TEXT_X + SIDE_SUB_X`）、`Intent` 收
  `toggle_remote` / `toggle_remote_all`。
- `src/ui/theme.rs:166` `SIDE_SUB_X 12`。
- `src/ui/app.rs`：后台线程那条 `match` 加 `Action::Reset`；`modal_layer` 加 `Form::Reset` 那一支
  （页签 + 两句说明）；`sidebar()` 的远端那组给 `on_children` 画分支行（默认前 3 条，
  第 4 条起折成「还有 N 个分支」）、左键改成交开/收起、地址那格挪到右键；`land()` 接住两枚
  toggle（此前那两格从加进来就没人接，点一下什么都不发生）；`impl eframe::App` 加 macOS 档 `on_exit`。
- `docs/DESIGN.md` §7 补五行：第三级缩进 12（含「不再落在 8/16 网格」的代价）、第三级的名字
  按第一个斜杠剥前缀、点开一条分支干什么、筛选只筛远端名这一档限制、重置那几档与默认档。

### 判据 + 反向变异表

新增 **10 条无头判据**（`cargo test --bin gitx` 226→236）+ 核心层 7 条（`cargo test --lib` 142→149）。每条都真跑过变异。

| 判据 | 变异 | 报的那句红 |
|---|---|---|
| `resetting_from_a_log_row_opens_a_card_and_touches_nothing` | 把 `commit_menu` 那行 `menu_card` 换成 `menu_item`（点下去直接发 `Action::Reset`） | 「右键重置没端出卡」；同时 `a_hard_reset_from_the_card…` 红在 `card_now` 那句「这会儿没有打开的卡」 |
| 同上 | 那一行整条删掉 | `menu_pick` 自己 panic：「「起点」的右键菜单里没有「把当前分支重置到这条提交…」这一项」 |
| `the_reset_card_shows_the_target_and_three_modes_with_one_explanation` | `Modal::reset` 的默认档 `Mixed` → `Soft` | 「默认那档（混合）的说明没画出来」，**并且** `a_mixed_reset_from_the_card…` 也红（索引里还有东西）——一条默认值的改动同时打中两处，正是想要的耦合 |
| 同上 | 卡脚主按钮文案改掉 | 「主按钮不是「重置分支」」 |
| `switching_the_reset_mode_swaps_only_that_one_sentence` | `modal_layer` 里 `reset_words(*mode).1` 写死成 `ResetMode::Mixed`（说明行跟着页签走那半截没了） | 「换成硬，硬那句警告没跟上」。**另外三条重置判据照绿**——只有这一条认得出「页签和下面那行说的是两件事」 |
| 同上 | 换档不落回 `Form::Reset { mode }` | 「点了「硬」页签，卡里那一档还是别的」 |
| `the_reset_card_is_tall_enough_for_the_four_lines_it_paints` | `rows()` 给重置记的 `n += 3` 改成 `n += 2` | 「重置卡高不是「标题 42 + 四行 128 + 卡脚 52」那一档」。**这条是被抓出来的**：先跑这条变异时上面六条重置判据全绿（短掉的 32pt 正好被卡脚那 52 吃进去，`card_has` 那句「文字在不在卡矩形里」照样找得着），于是补了这条钉卡高字面数 + 最后一行不许压进卡脚带子 |
| `a_mixed_reset_from_the_card_keeps_the_work_tree_dirty` | `ResetMode::Mixed.flag()` → `--hard` | 「混合档把工作区改动弄没了」；核心层 `a_mixed_reset_unstages_but_leaves_the_work_tree_dirty` 同红 |
| `a_hard_reset_from_the_card_throws_away_the_work_tree` | `ResetMode::Hard.flag()` → `--mixed` | 「硬档没把覆盖做完」；核心层 `a_hard_reset_throws_away…` 同红。**两条各杀各的**——这正是「一个值两条出口只验一半」那族的解法 |
| `the_reset_card_…` 与两条端到端 | `needs_confirm` 加上 `Action::Reset { .. }`（多叠一张确认卡） | 「按了主按钮还压着一张卡（重置该由卡自己确认，不再叠确认卡）」 |
| `the_branch_rows_under_an_expanded_remote_indent_one_level_right` | `SIDE_SUB_X` 12 → 0（第三级和第二级齐平） | `left: 24.0 / right: 36.0`，「展开后的分支行是第三级，该比第二级再缩 12」 |
| `clicking_a_remote_row_collapses_its_branches_without_running_anything` | 远端那行的左键闭包清空（点一下什么都不发） | 「点一下远端没收起」 |
| 同上 | 把「远端」那组的 `items` 换成远端 + 远程分支**摊平**的一份 | 「展开时把分支也数进「远端」那一组的计数里」。**只有计数那一句红**，可见行那三句照绿——摊平这种实现偏偏在「看不看得见」上完全正确 |
| `clicking_a_remote_branch_row_checks_out_a_local_branch_that_tracks_it` | 摘掉 `--track` | `git ["config", "branch.side.remote"]：` 那条命令退出码 1（键不存在）。**第一次跑这条变异时判据照绿**：本机 `branch.autoSetupMerge` 的默认值替 `--track` 把事做了，于是夹具里显式把它设成 `false`，旗子才从「机器默认」变成「代码里那句」 |
| 同上 | `checkout -b …` 换成 `branch …`（建而不切） | 「HEAD 没站到新分支上」；核心层那条同红：「点的是 origin/side，落到的却是 main」 |
| `checking_out_a_remote_ref_reuses_the_local_branch_of_that_name`（核心层） | 复用那一路加一句 `branch --set-upstream-to=<点的那条>`（顺手把上游也"修好"） | 「复用已有本地分支时把它原本的上游改写掉了（点一下切分支不该动追踪关系）」——夹具把本地 `side` 挂在第二个远端 `up` 上，并先断言 `side@{upstream} == up/side` 才认这条路 |
| `quitting_exits_before_the_window_is_dropped` | `on_exit` 里摘掉 `std::process::exit(0)`（交回 eframe 收尾） | 「关窗没有提前结束进程，而是交回 eframe 去 drop 窗口——带 Touch Bar 的 Mac 上那一下会 SIGABRT」 |

### 四条门禁（整批跑完统一跑一次）

`./scripts/gates.sh` 全绿：核心层 **149** 例、无头壳 **236** 例、零警告构建、许可证与素材审计。

### 仍然没看到过的

- **崩溃的修法只能目视。** 那条判据钉的是「`on_exit` 那一格写着提前结束进程」这个结构，
  不是「关窗不崩」——后者要真窗口 + 真显示周期 + 一台带 Touch Bar 的 Mac。请重新构建后
  直接关窗口确认一次（debug 或 `scripts/bundle-macos.sh` 那版都算）。
- **硬档之后 reflog 找得回来**那句是话，不是判据：没有任何一条测过「硬重置之后仍能恢复」。
  卡上那句话是 git 语义的陈述（对象不会立刻消失），要钉它得在端到端里跟一步 `reset --hard`
  之后再 `reset --hard <oid>` 回来。
- 重置那两条端到端只覆盖**从日志行进来**那一路。状态栏「回到 main」那类补救入口和重置之间
  没有判据连着。
- 「远端展开后按筛选」只钉了限制被登记（DESIGN §7），没钉将来怎么解。筛到只命中分支名时
  那一组整个消失，用户会以为分支没了。
- `checkout -b <tail> --track <remote_ref>` 在**已存在的本地同名分支上游写的是另一个远端**时
  只切过去、不修正上游（DESIGN §7 写的是「同名本地分支存在时切过去、不重置」）。这一档
  行为有没有判据？核心层 `checking_out_a_remote_ref_reuses_the_local_branch_of_that_name` 只钉了
  「不挪位置」，没钉「上游保持原样」。
- winit #4728 / #4764 合了之后这段 `on_exit` 该删。删的判据得等上游，先记在这儿。

## 看板那两格补取 + 状态两轴 + 蓝点换成签名（2026-11-01）

用户给的参考是 `~/Downloads/Pingboard.html`（纯远程看板），要的是一句话的诉求：
「每天打开看板只需要扫一眼状态列——哪些卡在 CI、哪些可以合、哪些等我 Review，
自我上次看过之后有变化的还亮一枚蓝点」。参考同时给了启发（provider 换掉整栏、
不克隆也能操作）和四枚**动作**按钮（Run CI / 更新分支并重跑 / 重跑失败任务 / 合并）。
这一批只做读的那一半，动作仍不摆。

### 决定与依据

**列表端点不够，得逐行再问两次。** 2026-10-31 拿真 token 手跑 curl 记下的事实：
GitHub `GET /pulls` 里**没有** `mergeable_state`，也没有评审结论；`GET /pulls/{号}` 才给
（当时那一条是 `unstable`）；`GET /commits/{sha}/check-runs` 里同一个 job 名会出现好几次
（`notify` 三回），`id` 单调，而被跳过的 run 的 `completed_at` **比 `started_at` 还早**。
三条事实分别定下三处写法：状态由「列表 + 每行两格」拼；`parse_checks` 同名只留 `id` 最大的
那条、**绝不按时间戳排序**（`src/provider/github.rs:147`）；不碰 legacy `statuses`，两本账会
double-count。认不出的 conclusion 一律算「还在跑」而不是「过了」——把没把握的报成绿比报成黄坏得多。

**状态那句由两轴拼，不由一格翻。** `provider::pr_status(pr, ctx)`（`src/provider/mod.rs:308`）
把 CI 轴和平台的合并格分开走，`StatusContext` 只带两个**不属于 PR 本身**的事实：这一行还在飞、
同一个 job 在别行也挂着。两条顺序不许换：冲突在 CI 之前（有冲突时检查全绿也合不了），
`blocked` 在 CI 之后（`speaks_for_itself` 故意不收它，`src/provider/mod.rs:299`）——检查没落地
就说「等待评审」，万一是检查挡着呢，这句把活派给了错的人。`clean` / `behind` / `unstable` /
`has_warnings` 那几格自己就把话说完了，不必等第二次请求。

**两处和参考图不一致的自拍**（没收到不同意见，按公告过的默认档做，逐条登记 DESIGN §7）：
草稿**压过**冲突（草稿挡住评审和合并，冲突只挡住合并，同属作者的回合时取更上游那一档）；
「N 个失败 · 在别的 PR 上也挂」这句只走**正向证据**——别行还没取到检查不等于它是绿的，
沉默不是绿；第一次打开这一栏**整栏不点亮**。

**补取只给画得进来的行，且并发写死。** 列表一次给 50 条，逐行补两次就是 100 个请求；
这一栏的第一承诺是「快」，不是「把速率预算一次打爆」。可见性用行矩形 ∩ `ui.clip_rect()` 判
（`src/ui/app.rs:2858`），一帧最多 `ENRICH_IN_FLIGHT 6` 笔在飞（`:39`），剩下的下一帧补；
结果按 `(号, head sha)` 进缓存（`Board::facts`），落回的那一笔**号和 sha 都要对上**才涂，
对不上就丢、且**丢掉的那一笔不许解自己那格在途**。

**蓝点的判据从 `updated` 换成签名。** 同一次实测：检查跑完不动 `updated_at`。
只看它就等于「CI 从在跑到全绿」这件用户亲眼看见的事永远不点亮。
`PullRequest::signature()` = `state | head sha | CI 档 | mergeable_state`（`src/models.rs:134`）。
口径换了 = 旧账本里每条都「对不上」= 整栏蓝点，所以键直接从 `pr_seen_` 改成 `pr_seen2_`
（`src/ui/state.rs:885`）让旧账本一次性作废；写迁移函数会把两种口径混进同一本账，比作废更糟。

**`unknown` 不当结论落地。** GitHub 那一格是后台算的，第一次打经常还是 `unknown`；
当结论落地 = 那一行挂着一句「还没算出来」直到用户手动刷新，而那恰恰是它**已经能回答**之后的样子。
于是排一次 4 秒后的重问（`DETAIL_RETRY_SECS`）并靠 `ctx.request_repaint_after` 上闹钟
（静止的窗口不会自己看表），最多试 `DETAIL_RETRY_MAX 2` 次才认下来。两个数都是拍的。

**无头门禁不许连网——这一批差点破了。** `sidebar()` 一开始调 `enrich_rows()`，
旧的看板夹具里那位假令牌 `"tok"` 就变成「每帧真起线程打 api.github.com」。三处收口：
夹具撤掉令牌（`src/geometry.rs` 的 `board_from`）、`enrich_rows` 没有令牌就**一行都不问**
（`src/ui/app.rs:586`）、要观察逐行尝试的判据改用一枚假 provider `NoUrl`（声明两格、请求一律拼不出）。
顺带定下一条：没令牌时**不许**把「拼不出请求」记成「这一行取过了」，否则用户回头绑上令牌、
按下刷新，那些行永久 blank。

### 改了什么

- `src/provider/mod.rs`：`Capability` 补 `PullRequestDetail` / `CiStatus`（`:27`），`Host` 上
  那两个方法**默认 `Err("… 没有接 …")`**（`:128`、`:136`）——没接的 capability 是隐形，不是死按钮；
  `StatusContext`（`:201`）、`PrStatus` 十四档（`:221`）、`speaks_for_itself`（`:299`）、
  `pr_status` 两轴 cascade（`:308`）、`aggregate_ci`（`:171`，在跑 / 挂了 / 全过 / 一个都没有 四件事各一句）。
- `src/provider/github.rs`：`pull_request_detail_request`（`:88`）、`parse_pull_request_detail`（`:104`）、
  `checks_request`（`:125`）、`parse_checks`（`:147`，同名留最大 `id`、`cancelled`/`stale` 算失败）；
  `capabilities()` 声明三格。Gitee / Codeup 只声明 `PullRequests` / 空（详情端点**没实测**，不猜）。
- `src/models.rs:134` `PullRequest::signature()`。
- `src/ui/state.rs`：`RowFacts`（`:823`，`detail` / `checks` / `detail_tries` / `retry_at`）、
  `Ask`（`:836`）、`Board` 补 `facts` / `asked` / `seeding`（`:867`、`:869`、`:875`）、
  `seen_key` 换代号（`:885`）、`is_new`（`:897`）、`outstanding`（`:909`，并发上限和「首访建账走完没」
  用的是同一个数，所以只写一处）、`seed_seen`（`:925`）、`row_fetching`（`:939`）、
  `failing_elsewhere`（`:951`）、`apply_facts`（`:965`）、`Msg::PrDetail` / `PrChecks`（`:1011`、`:1013`）。
- `src/ui/widgets.rs:1341` `Intent::enrich`（这一帧画在可见区里的行下标）。
- `src/ui/app.rs`：`enrich_rows`（`:567`，可见性 → 没令牌早退 → 额度 → 按 capability 拼 → 起线程）、
  `open_pull_request` / `persist_seen`（`:674`、`:695`，两处写同一本账所以那段只写一份）、
  `poll` 里 `PrDetail` / `PrChecks` 两支（`:1665`、`:1716`）、`retry_unknown_details`（`:1799`）、
  列表落地后 `apply_facts` + `seeding` 初值、`land()` 末尾接住 `intent.enrich`（`:2507`）与关栏时
  结束 `seeding`（`:2489`）、`board_status_color` 覆盖十四档（`:92`）。
- `docs/DESIGN.md` §2.2：蓝点那行改成签名口径、状态那两句按两轴 cascade 重写、状态色补「大概无关」
  那一档、补一行「每行再问两次」、把 §2.2 末尾「CI 那一档没接」改成「读的一半接了」；
  §7 补/改八行（列表不给 `mergeable_state` 的实测、Gitee 详情未实测故不声明、`check-runs` 三条解析依据、
  草稿压冲突、首访不点亮、`pr_seen2_` 代号、`net::execute` 拿不到速率头/ETag、`HttpMethod` 没有 `Put`/`Patch`）。

### 判据 + 反向变异表

新增/改写 **12 条无头判据**（`cargo test --bin gitx` 236→248）+ 核心层 **5 条**
（`cargo test --lib` 149→154）。每条都真跑过变异；下面每一行都是实际输出，不是设想。

| 判据 | 变异 | 报的那句红 |
|---|---|---|
| `only_the_rows_inside_the_viewport_enter_the_extra_fetch` | 可见性判据写恒真（干脆不做可见性，整屏一起补） | 「进补取名单的不是「窗口里那十行」：头顶的行没被补 / 窗口外的行也起了请求」 |
| 同上 | 恒假（一行都不补） | 同一句红（左边是空名单） |
| `an_enrich_reply_paints_only_the_row_and_the_version_it_answers` | 摘掉 `PrDetail` 那道的 sha 闸 | 「sha 对不上的旧回复被涂上了：新提交会挂着上一版的「可以合并」」`left: clean / right: blocked` |
| 同上 | 摘掉 `PrChecks` 的 sha 闸 | 「sha 对不上的检查汇总被涂上了：`Passed { total: 9 }`」 |
| `a_stale_enrich_reply_is_dropped_without_ending_the_wait` | 摘掉 `PrDetail` 的 `seq` 闸 | 「旧号的回复被采纳了」 |
| 同上 | 摘掉 `PrChecks` 的 `seq` 闸 | 「旧号的检查汇总被采纳了：`Passed { total: 3 }`」。**这条原来没有判据**——两支 `match` 里的闸是分开写的，只验一边等于另一边没闸 |
| 同上 | 丢掉的那一笔顺手 `asked.remove`（提前解在途） | 「丢掉的那一笔把自己的在途解了：剩 1 笔」。**这条也是补的**：原先只有 `row_fetching`，它是一行两格的 OR，单格被解根本分不出来 |
| `the_facts_cache_is_repainted_on_a_refresh_and_dropped_when_the_sha_moves` | `apply_facts` 只按号匹配（不看 sha） | 「sha 不同的那一行被同一本缓存串到了」`left: dirty / right: ""` |
| `the_first_visit_seeds_the_ledger_instead_of_lighting_every_dot` | `is_new` 去掉 `seeding` 那一挡 | 「首访、结论还在飞的时候就把每条都标成「有新动静」」2 vs 0。**这条是被抓出来的**：旧判据里列表落地那一帧正好 `outstanding()==0` → 当场建账，删掉 `seeding` 照样全绿；补上「两格还在飞」那一格才杀得掉 |
| 同上 | `Msg::PullRequests` 里不给 `seeding` 初值 | 同一句红（没人建账、也没人压旗） |
| 同上 | 关掉 `poll` 末尾那段建账 | 「首次打开没把这两行进账（下次进来会整栏都亮）」 |
| 同上 | 建账不看 `outstanding()==0`（列表一落地就签） | 「两格还在飞就建账：会把「还没结论」那一版签进账本」 |
| `clicking_a_board_row_remembers_it_and_asks_egui_to_open_the_pr` | 存 `pr.updated` 而不是签名 | `left: Some("2026-10-20T01:00:00Z") / right: Some("open\|0000012\|-\|clean")`，「点过之后没记下「看到这儿了」」 |
| `an_unknown_mergeable_state_is_asked_again_before_it_becomes_the_answer` | `unknown` 当结论落地 | 「`unknown` 被当成结论落地了：这一行再也不会被看一眼」 |
| 同上 | 去掉 `exhausted`（试够也继续排） | 「试够两次之后要把 `unknown` 认下来…」`left: None / right: Some("unknown")` |
| 同上 | `retry_unknown_details` 里 `detail_tries < DETAIL_RETRY_MAX` 那一挡去掉 | 「试够的那一笔又被记了一次」3 vs 2。**夹具是自己摆的**（`tries = MAX` 且 `retry_at = Some`），因为正常流程走不出这个组合——这一挡是防「上限日后被改动」的保险，保险也得能被杀掉 |
| 同上 | 返回值那一路的同一挡去掉 | 「试够的那一笔还排着下一次重绘」`left: Some(7.0) / right: None`（两路各一条，「一个值两条出口只验一半」在这里杀掉了） |
| 同上 | `retry_at = Some(now)`（不等就重发） | 「没排到点重问」——闹钟当场自解，等于每帧一次 |
| `the_scheduled_reask_arms_a_wakeup`（新增） | 去掉那句 `ctx.request_repaint_after` | 「重问没上闹钟（看到的重绘延迟：`[0.0, 0.0, …]`）——静止的窗口不会自己醒来」 |
| `without_a_token_not_a_single_row_is_asked` | 去掉 `enrich_rows` 的没令牌早退 | 「没令牌也把行进过补取账（绑上之后那些行永久 blank）」 |
| `a_provider_that_cannot_build_the_request_says_not_computed_instead_of_waiting` | 去掉「拼不出请求 = 这一行永远不会有结果，记成已经回过了」那一段 | 「问过的行要留痕」（`facts` 里压根没这一格：下一帧又拼一次、每帧都失败一次） |
| `the_extra_fetch_caps_how_many_rows_are_in_flight_at_once` | `ENRICH_IN_FLIGHT` → `usize::MAX` | 「额度还满着就继续补下一行：一次刷屏把并发打满」 |
| `a_failure_sharing_its_job_name_with_another_row_says_so` | `failing_elsewhere` 只问「别行也红」、不比 job 名 | 「别行挂的是另一个 job，名字都对不上就算成了旁证」。**这条是被抓出来的**：删掉名字比对，原来的三条断言全绿——「没有旁证」那一半摆的是 `Ci::NotFetched`，它杀的是「沉默算证据」而不是「同名才算」 |
| 同上 | `board_status_color(CiFailedShared)` → `WARN_FG` | 「「大概与本次改动无关」那句还在报警」`#9A6700` vs `#8B949E` |
| `the_quiet_statuses_are_all_secondary_grey` + 核心层 `every_status_has_its_own_one_line_sentence` | `speaks_for_itself` 把 `blocked` 也算「自己说得完」 | 「侧栏里没有「正在看它卡在哪」」；核心层 `left: AwaitingReview / right: Fetching` |
| 核心层 `the_detail_endpoint_is_where_mergeable_state_actually_lives` | 详情那枚 URL 去掉 `/{}` 与 `number`（等于又问一次列表） | `left: ".../repos/acme/app/pulls" / right: ".../repos/acme/app/pulls/64900"` — 拼错这一格，界面上那句「可以合并」永远回不来，而请求照样 200 |
| 核心层 `keeps_the_newest_run_per_name_and_refuses_to_guess_conclusions` | 去掉「同名按 `id` 取最新那版」的归约 | `("notify", Fail)` 顶掉了 `Pass`：旧那版（`id` 20）挂了、新那版（30）跳过算过，赢的却是旧的 |
| 同上 | 认不出的 `conclusion` 兜底成 `Pass` | `("lint", Pass)`：那条夹具的 conclusion 是 `skipped`，谁也没说过它是绿的 |
| 同上 | Fail 那一支摘掉 `"cancelled" \| "stale"` | `cleanup` / `deploy` 双双退回 `Pending`：「人取消了」被画成「还在跑」，那一行会一直等一个不会来的结论 |
| 核心层 `aggregates_checks_without_losing_the_three_distinct_cases` | 空列表 → `Ci::Unknown`（而不是 `NoChecks`） | `left: Unknown / right: NoChecks`：「一个 job 都没配」和「还没取到」是两句话 |
| 同上 | `pending` 那一支挪到 `failed` 之后 | `Failed { failed: ["a"] }` 顶掉了 `Running { … }`：跑完一个红的、别的还在跑，那行该说「正在跑」 |
| 同上 | 去掉 `failed.sort()` | `["zeta", "alpha"]`：同一版提交每帧回来的顺序可能不同，那句文案会跳字 |

### 四条门禁（整批跑完统一跑一次）

`./scripts/gates.sh` 全绿（2026-11-01）：
核心层 **154** 例、无头壳 **248** 例、零警告构建、许可证与素材审计全绿。
无头门禁全程不碰网络：看板的夹具要么没有令牌，要么用 `NoUrl` 那枚假 provider。

### 仍然没看到过的

- **真网络一次都没打。** 所有看板判据要么没有令牌、要么用 `NoUrl` 那枚假 provider。
  `/pulls/{号}` 与 `/commits/{sha}/check-runs` 的响应形状靠 2026-10-31 手跑 curl 的记录，
  判据用的夹具是我照着那次记录写的——平台改了字段名，红的是解析而不是「有人告诉我」。
- **等 4 秒真的自己醒来**没有目视确认过。判据钉的是那枚闹钟（observer 看到的延时是 4 秒），
  不是「窗口在没人碰的时候重绘了一次」。请在真窗口里对着一条 `unknown` 的 PR 等一次。
- **速率预算没量过。** `net::execute` 只回正文，拿不到 `X-RateLimit-*`，所以「一屏十行两次请求
  × 每 4 秒一次重问会不会打爆 5000/小时」是算术，不是观测。
- `updated_at` 在检查跑完时不动，那句是实测的话、不是判据：没有任何一条能量住平台不改口径。
  真改了，代价只是蓝点多亮一次。
- **Gitee / Codeup 永远停在「状态还没算出来」**，这是故意的（没实测就不声明 capability）。
  只有 GitHub 的 `capabilities()` 有判据（`declares_its_capabilities_and_web_url`）；
  哪天给 Gitee 接上详情，得先把真响应贴回这一节。
- **滚动一次的请求数没钉。** 「滚出可见区再滚回来不该重问」靠 `(号, sha)` 缓存这条路径成立，
  但没有判据在滚动这一路上数请求。
- 四枚动作按钮（Run CI / 更新分支并重跑 / 重跑失败任务 / 合并）没接，`HttpMethod` 也还没有
  `Put` / `Patch`；不克隆仓库的纯远程入口（账号 → 仓库列表）同样没做。

## 冲突合并看不见 + 线条断裂 + 两列能拖宽（2026-11-17）

用户三条原话：「当前gitx，不能处理冲突合并，历史记录列表就显示不出来；ui里的图表，线条不连贯，
需要改为连贯；图表、提交号列表，不能拖拽改变宽度」。第一条追问到更准的一句：撞冲突的场合是
「**在 gitx 里点「合并」后冲突**」，而缺的是「**看不到冲突的提交**」。第三条问要拖哪条边界，
拍的是「**图列 + 提交号列都能拖宽**」。

### 决定与依据

**冲突时少的是「那边的提交」，不是列表坏了。** 实测：`git merge` 撞出冲突之后，`git log`（只走 HEAD）里
一条被合进来的提交都没有——那几条**只从 `MERGE_HEAD` 可达**，而 `MERGE_HEAD` 是 HEAD 的兄弟、不是它的祖先。
所以缺的那一格不是渲染也不是取数时机，是 **argv 里多一条 rev**。于是 `Op` 补 `rev`（`src/models.rs:55`），
读的是哨兵文件自己的第一行（`head_rev`，`src/git.rs:579`）；`RepoStatus` 投影成 `op_rev`（`src/models.rs:311`）；
`commits_page` 多收一个 `pending`（`src/git.rs:924`）。读文件不 `git rev-parse`：后者又一次 fork，
而 `op_at` 在同一次 `status` 里已经摸过这批文件了。`status()` 里「进行中」与「卡在哪条提交」这两格
由**同一次** `op_at` 读出、两处投影（`src/git.rs:426` 那段）：分两次读 sentinel，中间那次操作正好结束，
界面就会拿到「状态栏说没在合并、历史列表还带着那条 rev」。

**`Scope::Current` 那一档必须补写 `HEAD`。** 平时它什么都不写、让 git 自己落到 HEAD；一旦外面多了第二条 rev，
那个空位就没人补了，`git log <sha>` 变成「只看这条的祖先」——**加进那边、丢掉这边**，比原来更糟。
这一挡不是想出来的，是「把 `log_args` 里 `match scope` 整块摘掉」那个变异抓出来的（见下面变异表）。

**形状那一挡不许省。** `op_rev` 下一帧就进 argv：垃圾串回来一句 `unknown revision`，界面从
「看不见冲突的提交」变成「历史列表整个空掉」。`head_rev` 只认第一行、要 ≥40 位纯十六进制
（64 位 sha256 顺带装得下），其余一律 `None` = 按「没有进行中的操作」处理。

**冲突那句解释在 stdout 上。** 实测 `git merge` 撞冲突时 `CONFLICT (content): …` / `Automatic merge failed; …`
走的是 **stdout，stderr 反而是空的** —— 只读 stderr 的话，用户点「合并」撞出冲突，弹出来的是
`git command failed: ` 后面一个字都没有，而那正是 `GIT_HINTS` 里「merge conflict」那一格该说话的时候。
收成 `git_failure(stderr, stdout, code)`（`src/git.rs:18`）：先 stderr，空了读 stdout，两条都空报退出码
（连退出码都没有时不许编一个数）。原文进了解释，所以用户拿它搜得到东西。

**断线断在「并回」那一截，不是没连上。** 同一个提交被排在几条道上（日期序把分支交错 = 菱形）时，
本行只认第一条道，其余那些道**当场释放**（`lanes[k] = None`）。释放本身是对的（旧 React 版从不释放车道，
几百次合并后列宽爆了），漏的是**那条从上面走进本行的线**：上面还有线、这一行一个字都没有、下面也没东西接住，
画出来就是「线条不连贯」。于是 `Seg` 补 `Join { from, to }`（`src/ui/graph.rs:25`），`layout_graph` 在腾道的
同时记下哪几条道并回来了（`:64`、`:82`），排在 `Through` 之后、`Tail` 之前。

**颜色跟着「还悬着的那一头」。** `Arm`（从本行圆点甩出去接别的道）按**落点**道上色，`Join`
（从别的道一路走进本行圆点）按**来路**道上色；判据是「行的边界上不许换色」——线接得上却换了色，
看着仍然是一截断的。这一条是**补出来的**：`Seg::Join` 落地后把两枚取色写反，旧判据一条都不红，
说明原来那批只钉了「有没有这条线」，没钉「这条线是谁的」。

**拖宽买的是车道和位数，不是把图放大。** `LANE0_X 12` / `LANE_W 10` 钉死：道距若跟着列宽缩放，
同一本仓库在两个窗口宽度下会画出两张不同的图，那比越界更糟。固定道距顺带把「八爪合并 >4 道画出 48pt 列」
那条老边界交给用户（拖到 96pt 装 8 道）。提交号列同理，拖宽是**多看几位哈希**，由 `revision_text`
（`src/ui/theme.rs:193`）按列宽算位数；两个常数（`SHA_CHAR_W 6.6`、`SHA_PAD 8.0`）全部从 §2 已有的那一档
「66 = 12 内缩 + 7 位 + 8 余量」反推，不新拍第三组数。规则两条：窄时**一位都不减**（短号的位数是
「认得出这条提交最少要几位」，切一位就可能撞号——那不是列变窄，那是认错提交），宽时只从**完整号**往后补
（补出一个 git 没给过的号更糟）。

**落库只挂在松手那一帧，且 `done` 不能折进 `dx`。** 一次拖拽几十帧，写几十遍同一格没有意义，而中途的值还没夹稳。
`ColDrag.done` 单独立一枚而不是判 `dx == 0`：最后一帧的增量本来就可能是 0，而 `drag_stopped()` 那一帧
`drag_delta` 已经不再可靠——所以松开那帧只报「拖完了」、宽度留给前面那些 `dragged` 帧累加。

**各列的上下限挡不住两列合谋。** 窗口地板 860 那档带宽只有 `860 − 188 = 672`，
而 `图 320 + 提交号 240 + 作者 96 + 日期 78 = 734` 早就超了 —— 弹性那一格（提交信息）会被挤没。
所以拖拽那一层还有第二道闸 `col_room`（`src/ui/theme.rs:179`）吃**带宽**，且**新拖的那一列说了算、另一列不动**：
拖不动就是它到头了，而不是「我拖了它却不理我」。这一挡只能在壳里算，widget 那一层不知道带宽是多少。

**两列宽度传一个 `ColW` 结构而不是两个 `f32`。** 这两格在每一处调用点都是成对读的（表头、数据行、拖拽回写），
散着传早晚有一处传反。默认档就是 §2 的 48 / 66，所以没拖过的人排版和以前逐像素一样 —— 这不是说法是实测：
改完之后旧的 248 例里**只有两条断言动过**（`a_rejoin_frees_the_lane_it_had_borrowed` 与
`the_graph_never_escapes_its_column`，都是「`Seg::Join` 本来就该多出一截线」），其余 246 例 ——
含 `every_log_column_starts_at_its_own_header` 里 248/314/888/984 那四枚字面量 —— **一字未改、全绿**
= 拖拽是纯 opt-in 的。

**命中条只压在表头那一行的高里。** 压在整带上就会吃掉行的点击，而选提交比拖列宽常用得多。
6pt（`COL_SPLIT_W`）居中压在 §2 那条 1pt 竖线上，是「不用瞄准」的最低档；后两条边界（提交信息 | 作者、
作者 | 日期）不归这里管 —— 那两格钉死，弹性只有提交信息那一格。

### 改了什么

- `src/git.rs`：`git_failure`（`:18`）+ `run_git` / `run_git_env` 两支接过去（`:43`、`:62`）；
  `status()` 改走 `op_at` 一次读取、投影出 `repo_state` 与 `op_rev` 两格（`:429`、`:430`，
  `state_at` 与它同源于此，哨兵读法全仓库只剩 `op_at` 一处）；`op_at` 三哨兵各带 `rev`（`:534`）、
  `op_kind`（`:571`）、`head_rev`（`:579`）；`commits_page` 多收 `pending`（`:924`）；
  `log_args` 那段 pending rev 排在 `--` 之前、并在 `Scope::Current` 时补写 `HEAD`（`:1060`）。
- `src/models.rs`：`Op.rev`（`:55`）、`RepoStatus.op_rev`（`:311`），两处文档都写明
  「这是历史列表能不能看见这场冲突的唯一依据」+「`None` 不许把垃圾串塞进位置参数」。
- `src/ui/data.rs:97`：取列表时把 `status.op_rev` 递进 `commits_page`。
- `src/ui/graph.rs`：`Seg::Join`（`:25`）、`layout_graph` 收集 `joins` 并排出（`:64`、`:82`）、
  弯线抽成共用的 `bezier`（`:116`）、`graph_cell` 那两支的取色各带一句「悬着的那头是哪一个」（`:142`、`:147`）。
- `src/ui/theme.rs`：`ColW` + `Default`（`:133`、`:139`）、四枚上下限（`:151`–`:154`）、`COL_SPLIT_W`（`:157`）、
  `ColW::clamped`（`:161`）、`MSG_W_MIN`（`:173`）、`col_room`（`:179`）、`SHA_CHAR_W` / `SHA_PAD`（`:184`、`:186`）、
  `revision_text`（`:193`）。
- `src/ui/state.rs`：`impl ColW`（`:554`）—— 两枚键 `gitx_col_graph_w` / `gitx_col_sha_w`（`:555`、`:556`）、
  `load`（`:560`，没库/没存过/存的不是数 → §2 默认档，再夹一遍防旧档越界）、`save`（`:572`，一次写两格）；
  `Gitx.log_cols`（`:1106`）。没并进 `Prefs`：那一格是「偏好卡上真接得通的开关」，列宽不在卡上。
- `src/ui/widgets.rs`：`ColEdge`（`:967`）、`ColDrag`（`:976`）、`header_row` 收 `cols` 并交回
  `Option<ColDrag>`（`:985`，边界从 `rect.min.x + cols.graph` 量，命中条那段排在所有绘制之后 ——
  `ui.painter()` 借 `&ui` 而 `allocate_rect` 要 `&mut ui`）、`log_row` 收 `cols`（`:203`），
  提交号与提交信息两格从 `cols.graph` / `cols.sha` 起笔（`:245`、`:272`）。
- `src/ui/app.rs`：起来时 `ColW::load`（`:150`、`:177`）、面板闭包里接住 `header_row` 交回的拖拽（`:3796`）、
  两处 `revision_text`（`:3845`、`:3886`）、每帧回写 + 松手落库那段（`:3940`）。
- `docs/DESIGN.md`：§2 LOG 那一行改成「图 48（可拖 48…320）| 提交号 66（可拖 48…240）… 6pt 命中条、
  松手那一帧才落库、拖图列买车道 / 拖提交号买位数」；§3.3 补车道色取模与「一截线的颜色跟着还悬着的那一头走」；
  §7 补七行（四枚档位 + `col_room`、`MSG_W_MIN 120`、`COL_SPLIT_W 6`、拖宽换来什么 ×2、
  冲突报告在 stdout、`Op.rev` 与形状那一挡）。

### 判据 + 反向变异表

新增 **10 条无头壳判据**（`cargo test --bin gitx` 248→**258**）+ 核心层 **4 条**
（`cargo test --lib` 154→**158**），另有**两条旧判据改写**（`a_rejoin_frees_the_lane_it_had_borrowed`、
`the_graph_never_escapes_its_column` —— `Seg::Join` 让并回那一行本来就多出一截线，旧断言写的是修复前的形状）。
下表 20 行 = **19 次变异**（每一次都是临时把源码改坏再还原、跑完贴回红字），
其中两行是同一次变异红到的两条判据。「报的那句红」是**实际输出**（引号里的数字和字符串从终端抄的），不是设想。

| 判据 | 变异 | 报的那句红 |
|---|---|---|
| `dragging_the_graph_boundary_widens_only_the_graph_column` | 回写里 `ColEdge::Graph` 那一支写成改 `sha`（拖错列） | 「拖了 40pt，图列宽从 48.0 只走到 48.0」，同时红三邻居：`column_widths_are_clamped…`「图列没夹在上限上 `left: 48.0 / right: 320.0`」、`dragging_a_column_boundary_persists…`「中途就没跟上手：图列 48.0」、`widening_the_graph_column…`「图列没拖到 96pt（48.0），下面判的是旧列宽」 |
| 同上 | `header_row` 那条边界从 `rect.min.x + cols.graph` 退回写死 `COL_GRAPH` | 「提交号列的左缘没跟着往右走 40：248.0 → 248.0」；同一变异还红「顶到上限后提交号的左缘不在列边界上：248.0（应 520.0）」「命中条还留在旧边界 x=[236.0 95.0]，列宽已经到 96.0」——**边界、命中条、上下限三处各红一次** |
| 同上（数据行那半） | 表头跟了、`log_row` 里那一格还钉在旧常量 | 「表头拖到 88.0 了，数据行的提交号还钉在旧列宽上（x=248）」。**这一族最容易漏的就是这种半截实现**，只有量画出来的字才抓得住 |
| `column_widths_are_clamped_to_the_two_bounds` | 摘掉回写末尾那层 `.clamped()` | 「图列可以拖到比 §2 那 48pt 还窄：车道要被挤出列去 `left: -52.0 / right: 48.0`」（负宽 = 一路拖到屏幕外，`drag_delta` 是不封顶的） |
| 同上 + `dragging_the_revision_boundary_widens_only_that_column_and_shows_more_hash` | 命中条只挂图列那一条边界（`ColEdge::Sha` 那条没挂） | 「提交号可以拖到装不下 git 默认那 7 位 `left: 66.0 / right: 48.0`」「拖了 60pt，提交号宽从 66.0 只走到 66.0」 |
| `two_columns_together_cannot_squeeze_out_the_message_column` | 图列那一档的 `col_room(…)` → `GRAPH_W_MAX`（只留各列自己的上限） | 「图列在 860 的窗里没停在「提交信息还剩 120」那一档：拖到 320.0，该停在 312」。**这条判据是补的**：另外六条拖拽判据写完、变异跑过一遍之后，才想起问「两列一起顶到顶呢」——那一问抓出一个真 bug |
| `dragging_a_column_boundary_persists_only_on_release` | `save` 从 `if d.done` 里挪出来、每帧都写 | 「「gitx_col_graph_w」在松手之前就落库了 `left: Some("72") / right: None`」 |
| `the_revision_cell_never_cuts_the_short_id_and_extends_only_from_the_full_id` | 摘掉「短号本身 ≥ 位数就原样返回」那一挡 | `left: "abc123" / right: "abc1234"`：git 给的 7 位在 66pt 那一档被切成 6 位 —— 那一列本来就是给人认号用的 |
| `widening_the_graph_column_buys_lane_capacity_for_an_octopus_merge` | 与上面「`header_row` 那条边界退回写死 `COL_GRAPH`」是**同一次变异**，这里是它红到的第三条判据 | 「命中条还留在旧边界 x=[236.0 95.0]，列宽已经到 96.0」：拖宽的**用处**（第 5 道以后不再越列）只有这一条端到端判据看得见 |
| `every_line_that_enters_a_row_leaves_it_again` + `a_rejoin_frees_the_lane_it_had_borrowed` + `the_graph_never_escapes_its_column` | 腾道时**不记** `joins`（只留 `lanes[k] = None`） | 「菱形 + 两次合并：第 4 行行底是 `[0, 1, 2]`，第 5 行行顶却接住 `[0]`」「两次合并 + 两截并回，该有四条弯线 `left: 2 / right: 4`」「并回那一行要么还占着别的道，要么把它上面那两截线丢了」 |
| 同上三条 | `joins` 收了、`Seg::Join` **不画**（`let _ = joins;`）= 用户报的那个 bug 本身 | 同一族红 —— 这一行就是「修复前长什么样」的直接复现，也是这三条判据的存在理由 |
| `a_curve_is_coloured_by_the_end_that_is_still_hanging` | `Join` 那支取色 `stroke(*from)` → `stroke(*to)` | 「弯线悬着的那头在第 1 道（[210.0 276.0]），上的却是 `#09_69_DA_FF` 的色——行的边界上会换色，看着就是断了一截 `left: #09_69_DA_FF / right: #1A_7F_37_FF`」 |
| 同上 | `Arm` 那支换成 `stroke(*from)`（两向对称，各杀一次） | 同一句红、坐标换成 [210.0 164.0]。**这条判据里还有一道 `assert!(down > 0 && up > 0)`**：上面两行「不记 joins / 不画 Join」时它先红「这一帧只出现了一种弯线（往下 2 条、往上 0 条），两种颜色的走法只验了一半」——没有这道闸门，「只验了一边」会伪装成全绿 |
| 核心层 `a_conflicted_merge_puts_the_incoming_commits_in_the_history` | `status()` 里改成 `st.op_rev = None`（不投影） | 「MERGE_HEAD 在场时 op_rev 就该有值」；同一次壳层端到端也红「冲突的历史列表里没有正被合进来的提交：["这边的提交", "起点"]」 |
| 同上 + `the_pending_rev_is_a_second_walked_rev_not_a_pathspec` | `log_args` 的 pending 那一块恒传 `None` | 「带 pending 的历史里没有「theirs」：["mine", "init"]」「当前分支那档没写明 HEAD：`["log", "--max-count=10", …, "--", "src/a.rs", …]`」——**argv 那层是唯一看得见「参数位置」的判据** |
| 同上两条 + 壳层端到端 | `log_args` 里 `match scope` 整块摘掉（`let _ = scope;`） | 「带 pending 的历史里没有「mine」：["theirs", "init"]」＋「当前分支那档没写明 HEAD」＋「HEAD 那一侧少了「这边的提交」：["那边的提交", "起点"]」。**「加进那边、丢掉这边」就是 `Scope::Current` 那一挡的代价，这条红字是它唯一的证据** |
| 壳层 `a_conflicted_merge_in_gitx_shows_the_incoming_commits_in_the_history` | `src/ui/data.rs` 取列表时不传 `op_rev`（直接 `None`） | 只有这一条红。**这一行是「两层都得有判据」的实证**：核心层 158 例全绿而界面照样看不见——那一格的价只在被接进 argv 的那一层结 |
| 核心层 `a_malformed_sentinel_is_not_a_commit` | `head_rev` 去掉形状检查、直接 `Some(line)` | 「形状不对的一行（`"   \n"`）当成了提交号：下一帧它就进 argv，回来一句 unknown revision，界面上是历史列表整个空掉——比不显示更糟」 |
| 核心层 `a_conflicted_merge_says_why_it_failed_instead_of_nothing` | `git_failure` 里 stderr 空时不读 stdout（`("", _) => ""`） | 「stdout 上那份冲突报告没进解释：git command failed: 」——后面一个字都没有，正是用户报第一条时看到的界面 |
| 同上 | 三条 `git_failure` 口径（stderr 优先 / stdout 兜底 / 退出码）里，`("", "")` 那支的 `None` 分支偷偷 `format!("git 退出码 1")` | 「连退出码都没有时不许编一个数出来」（那条判据另外还钉了 `both = git_failure(b"real error", b"noise on stdout", 1)` = **两条都有时读 stderr**，顺序不许换） |

方法论补两条：① **「颜色/归属」和「有没有」是两条判据**——`Seg::Join` 刚落地时，把 `graph_cell` 里那两枚
`stroke` 换错方向谁都不红，这就是 `a_curve_is_coloured_by_the_end_that_is_still_hanging` 补进来的理由；
② **一层绿不等于修好了**——`src/ui/data.rs` 那个变异只红壳层（核心层 158 例全绿），
这一族「核心层 + 取数层 + 绘制层」的接线，每一层都得各留一条端到端。

### 四条门禁（整批跑完统一跑一次）

`./scripts/gates.sh` 全绿（2026-11-17）：核心层 **158** 例、无头壳 **258** 例、零警告构建、
许可证与素材审计全绿。核心层那几条走的是真 `git` 二进制 + `tempfile` 里的真仓库（含真 `git merge` 撞冲突）；
无头壳全程不碰网络。

### 仍然没看到过的

- **真窗口里没人用手拖过一次。** 判据钉的是事件序列（移到边界 → 按下 → 四帧移动 → 松开）之后的列宽、
  表头竖线、落库那两格。两件事观察不到：① `CursorIcon::ResizeEast` 只在 `hovered()` 时设，
  无头 `FullOutput` 里没有光标这一说；② 拖动过程中「跟不跟手、会不会闪」只有眼睛说了算。
  一次真拖的账还欠着。
- **没在真窗口里点过一次「合并」。** 冲突那三条走的是真 `git merge`（真二进制、真 `MERGE_HEAD`），
  但界面那一步只到「取回来的历史列表里有那几条提交」，没人对着弹窗走完「点合并 → 撞冲突 → 列表里看到那边」。
  `gitx_home` 那批截图实验做完之后就没再拍过。
- **变基与遴选只走了合并那一路。** `op_at` 三写同构，`REBASE_HEAD` / `CHERRY_PICK_HEAD` 的 `rev`
  由同一枚 `head_rev` 读出，但**真仓库里停在冲突上的变基只判了 `kind`/`step`/`total`**
  （`op_reports_rebase_progress_and_leaves_merge_blank` 没问 `rev`），历史列表那一路端到端只验过合并。
- **`SHA_CHAR_W 6.6` 是反推的、不是量的。** 它来自 §2 那一档「66 = 12 + 7 位 + 8」；字体换了或等宽
  fallback 生效时位数会整体偏一格。判据钉的是 `revision_text` 的函数口径，钉不住字形宽度。
- **两档上限是算出来的容量**：`GRAPH_W_MAX 320` = 第 0 道中心 12 + 30 道，`SHA_W_MAX 240` = 33 位；
  没有任何真仓库在这两档下被打开过，`MSG_W_MIN 120`（列位，扣完内缩约 100pt 文字）更是自拍档。
- **窗口拉宽之后不会自动回补。** `col_room` 夹的是**这一帧的带宽**：860 上被挤停在 312 的那一列，
  把窗口拉到 1600 之后仍是 312，用户得再拖一次。没写「按带宽重夹一遍」是故意的——那会让列宽跟着窗口尺寸漂，
  比钉住更难预测；但这个取舍对不对，只有真用一段时间才知道。
- **形状那一挡在真仓库里大概走不到。** `status()` 第一步就是 `git status --porcelain=v2`，
  真把 `MERGE_HEAD` 写成乱码，git 自己先报错，轮不到我们把垃圾串送进 `git log`。所以 `head_rev`
  那一挡是**防御性**的（判据也只能合成一个临时 git-dir 来打它），不是「实测到会发生的形状」。
- **`ColW::load` 的越界旧档没有判据。** 代码里那句「再夹一遍，免得旧版本存下的越界值把排版钉住」
  是靠 `clamped()` 兜的，但没有一条判据拿「库里存着 999」走过一遍 load。`dragging_a_column_boundary_persists_only_on_release`
  只验了「写进去的值夹稳」。
- **`--all` 那一档撞冲突时把两边都带进来，顺序是 git 给的。** 判据只问「那几条在不在列表里」，
  没钉「那边那几条排在哪个位置」；八爪合并 >4 道现在可以拖宽解决，但 >30 道（列宽顶格）仍是没人管的边界。


## 内存这一批：先量，再砍，砍完各留一道结构闸（2026-11-17）

用户的话只有一句：「另外，内存占用也要优化」。没有指定哪一块、没有目标数，所以这一批的第一步
不是改代码，是**把「占大头的到底是谁」量出来**——量完的结论是「大头不在我们数据里」，
于是这一批只动两处真付得起的地方，其余按证据登记成「知道、这批改不动」。

### 决定与依据

**先量，且量的是三个口径，不是一个。** `ps -o rss` 把共享的 `__TEXT` 也算进来（我们的二进制自己就几十 MB），
`footprint` 报的 `phys_footprint` 才是 jetsam 拿来杀人的那一格，`vmmap --summary` 才看得到**是谁**占的
（CG Image / Malloc Tiny / Malloc Small / Malloc Large + 活动分配数）。三个口径讲的是三件事，
只报一个就会把「框架的账」当成「我们的账」去砍。静止态实测：常驻 RSS ~155 MB、`phys_footprint` 73…88.8 MB，
而我们自己的堆静止时只有 ~8 MB——那 8 MB 里绝大部分是内嵌的 Noto CJK（8.3 MB 字体字节）。
**结论先说清楚：这一批省下来的不是「155 MB 里我们的数据太多」，是两处能指名道姓的重复付费。**

**第一刀砍图标，因为它在 mac 上换来的是零。** winit 0.30.13 在 macOS 的 `set_window_icon` 是**空函数**
（`winit-0.30.13/src/platform_impl/macos/window_delegate.rs:1541`，注释写明「macOS doesn't have window icons」），
Dock 上那张另有来源（`.app` 里的 `.icns`，`scripts/bundle-macos.sh` 拿同一张 PNG 切）。
我们付的却是：解一次 1024×1024 的 PNG（4 MB RGBA）+ 把它常驻在 `ViewportBuilder` 的属性里。
实测这一项占 `CG Image` **32.0M → 8.2M**。于是 `with_icon` 挂到 `#[cfg(not(target_os = "macos"))]` 后面
（`src/main.rs:41`），`src/ui/icon.rs` 的 `PNG` / `app_icon` / `decode` / 那条 `use eframe::egui` 四处
跟着同一条件走（`:9`、`:15`、`:20`、`:25`）——macOS 的产品构建里连那 8 MB PNG 字节都不必嵌进二进制。
**这条是控制组量出来的**（见下表第三行）：只把图标挂回去、正文改造原样不动，`phys_footprint` 立刻从 55 回到 85 MB、
`CG Image` 回到 32.0M，而活动分配数几乎没动（33 146 → 33 186）= 这一档涨的不是分配数造成的，是那张图。

**第二刀砍分配次数，不是字节数。** 30 002 行的工作区差异，正文一共 1.43 MB，一行一个 `String` 听着只该付 1.4 MB；
实测那一档 `vmmap` 的活动分配数从 38 400 跳到 **68 688**、`phys_footprint` 跟着 **+15.8 MB**（73 → 88.8）。
也就是说 1.4 MB 的正文付出的是**十几 MB 量级的脏页**——最顺的解释是 mac 的 malloc 把小块按 64 字节取整、
摸过的页不再还给系统。**这句是比例推的，不是证明了的机制**，而且改造之后只收回 3.8 MB、跟它不吻合
（两个数都记在下面「仍然没看到过的」里）。真正站得住的是「账写在次数上」这一句。
所以这一刀的目标写在「次数」那一栏上：`DiffText` 把整份补丁收进**一块** `Arc<str>`，每行只记
`[start, end)` 两个 `u32`（`src/ui/diffmodel.rs:28`），`layout` 收 `impl Into<Arc<str>>`
（`:131`）让 git 回来那一整份补丁**直接移进来**、一行都不再复制。分配次数 30 001 → 2。
块头那句「块 1： 行 569-575」和文件头那条路径不是补丁原文，仍各占一小块（`:160`、`:194` 附近）——
每个块/每个文件才一次，量级差几千倍，不参与那本账。

**第三刀砍 stdout 上那次白付的复制。** `decode(&[u8])` 写的是 `from_utf8_lossy(..).into_owned()`：
合法 UTF-8 也照样**整份复制**，于是峰值里同时握住字节缓冲和复制出来的 `String`（1.4 MB 的补丁 = 两份）。
换成 `decode_owned(Vec<u8>)`（`src/git.rs:79`）：合法那一档 `String::from_utf8` **直接接管那块缓冲**
（`into_raw_parts` → `String::from_raw_parts`，指针都不换），非法那一档才转码——**内容口径一个字都不许变**，
GBK 路径名那档留着是为了「整本仓库读得动」。三个调用点 `:49`、`:68`、`:1759`。

**游标为什么不写成 `zip(lines(), offsets)`。** `str::lines()` 只把 `\n` 与 `\r\n` 当终止符，**单独的 `\r` 留在正文里**
（三条实测：`"a\rb\n"` → `["a\rb"]`、`"a\r"` → `["a\r"]`、`"\r\n"` → `[""]`）。`layout` 里那个游标按字节走
（`src/ui/diffmodel.rs:140`），所以这一条必须在产品代码里就写对、并在判据里逐行对齐：Windows 上
`core.autocrlf` 的仓库回来的是 CRLF 补丁，跨错一格就是每行尾巴多带一个 `\r`——画出来在行的末尾，
搜索时是「明明在这儿却搜不到」，复制出去是个坏文件。`layout` 里那句 `debug_assert_eq!` 是第一道闸，
`a_crlf_patch_lays_out_the_same_lines_as_an_lf_one` 是第二道（两次变异各红一次，见下表）。

**三处「量到了但这批不动」，按证据登记：**
- 内嵌字体 8.3 MB：静止态我们那 ~8 MB 堆里它就是全部。要省只能 subsetting，而**用户 diff 里的汉字没人能预告**——
  砍出豆腐块是「看不见改动内容」，比多占 8 MB 严重得多。不动。
- `blame` 每行五个 `String`：实测 `git blame --porcelain` 在 gitx 自己的 `src/ui/app.rs`（4 200 行）上是
  **53 626 行 / 1 813 108 字节**，落到 `models::BlameLine` 约 1.2 MB 常驻。要省得改核心层的公开形状（五个字段换一块 arena），
  那一档改动比这一批大，而且它不在「用户说卡」的那条路上。这批改不动。
- `Snapshot` 派生列的 `append_page` 是 O(n²) 重建：1643 条提交时约 0.25 MB——那是 **CPU** 的账不是内存的账，
  为它改翻页时机不值。
- 顺手记一笔边界：`rev_file_text` 和 `untracked_patch` 各有 2 MiB 上限，`working_patch` / `commit_patch` / `stash_patch`
  **没有上限**。这批没动它，因为截断一份 28 875 行的真实 diff 是功能损失（这批的起点恰恰是那样一份 diff），
  不是优化。

**这一批的账（同一台机器，屏幕上摆 30 002 行工作区差异）：**

| 档 | RSS | phys_footprint | `vmmap` 里的 CG Image | 活动分配数 |
|---|---|---|---|---|
| 改造前 | 155.1 MB | 88.8 MB | 32.0M | 68 688 |
| 改造后 | 124.4 MB | 55 MB | 8.2M | 33 146 |
| 控制组：只把图标挂回 macOS | — | 85 MB | 32.0M | 33 186 |

`Malloc Large` 的脏页同时 15.2 → 10.0 MB。核心层那把尺（无头、只量 `layout` 那一段，临时挂一个统计用的
`GlobalAlloc`）：常驻 3.49 → 2.06 MB、分配次数 30 001 → 2、峰值 4.99 → 3.54 MB。
**第三行才是这一批的因果链**：前两行的差是两刀合起来的，控制组把图标那一刀单独加回去，
其余不动——涨回来的只有 `CG Image` 和 footprint，分配数几乎不动 = 图标那一档与正文那一档各结各的账。
量完用的临时探针（统计分配的 `GlobalAlloc`、`src/memprobe.rs`、`stats_alloc` 那一模块）已全部删掉，
它们的结论就是上面这张表。

### 改了什么

- `src/ui/diffmodel.rs`：`DiffText`（`:28`，`arena: Arc<str>` + `start`/`end` 两个 `u32`）、
  `span`（`:36`）/ `owned`（`:41`）/ `as_str`（`:46`），判据专用的 `shares_arena`（`:54`）与
  `arena_len`（`:62`）都标 `#[cfg(test)]`——产品代码一行都不读它们，而零警告门禁不放死代码过去；
  `Deref`/`Display`/`Debug`/`PartialEq<str>`/`PartialEq<&str>`/`From<&str>` 六条 impl（`:67`–`:102`）
  让 8 处 `RichText::new(&line.text)` 的调用点只改类型不改语义；`DiffLine.text`（`:110`）换类型；`layout` 收 `impl Into<Arc<str>>`（`:131`）、按字节走游标（`:140`）、
  正文行 `DiffText::span(&patch, start, end)`（`:222`）、块头与文件头走 `owned`。
  `Kind` 补 `Debug`（`:7`）——CRLF 那条判据要逐行 `assert_eq!(x.kind, y.kind)`。
- `src/git.rs`：`decode(&[u8])` 删掉，换 `decode_owned(Vec<u8>)`（`:79`），三个调用点 `:49`、`:68`、`:1759`。
- `src/main.rs`：`viewport()` 里那条 `with_icon` 挪进 `#[cfg(not(target_os = "macos"))]`（`:41`），
  注释写明 winit 那个空函数和实测代价。
- `src/ui/icon.rs`：`PNG`（`:15`）、`app_icon`（`:20`）、`decode`（`:26`）、`use eframe::egui`（`:9`）
  四处条件——最后那条是零警告门禁逼出来的：macOS 的产品构建里整个模块不参与编译，导入留着就是一条 unused import。
- `src/ui/app.rs:479`、`src/ui/data.rs:183`：`layout(&p, …)` → `layout(p, …)`（补丁移进 arena，不再借）。
- `src/ui/app.rs:3489`、`:3492`、`:3493`、`:3494` 与 `src/ui/widgets.rs:1903`、`:1905`、`:1906`、`:1907`：
  `RichText::new(&line.text)` → `RichText::new(line.text.as_str())`（八处，`&DiffText` 不是 `&str`）。
- `docs/DESIGN.md` §7 补三行（图标只挂在读它的那一档、差异正文一块、stdout 接管不复制）。

### 判据 + 反向变异表

新增无头壳判据 **3 条**（`cargo test --bin gitx` 258→**261**）+ 核心层 **1 条**（`--lib` 158→**159**）。
三条壳判据钉的全是**结构**、没有一条钉字节数——占多少由分配器和机器说了算，改得动的只有
「正文是不是一块、图标挂在不挂、stdout 有没有被复制」。下表每一句红都是**实际输出**（终端抄的）。

| 判据 | 变异 | 报的那句红 |
|---|---|---|
| `the_diff_body_shares_one_text_block` | `layout` 正文那一行退回逐行复制：`DiffText::span(&patch, start, end)` → `DiffText::owned(line.to_owned())` | 「第 0 条正文行和下一条不在同一块文本里：差异正文又被逐行复制了」（`src/geometry.rs:10774`）。**这一次变异同时还冒一条警告**：「associated function `span` is never used」——`span` 只被正文那一行读，正文不走它就成死代码，零警告门禁那一步也会把它拦下来 |
| 同上 | 游标那一行 `pos = end + …` 改成 `pos = end`（不跨终止符） | 红在产品代码自己那句 `debug_assert_eq!`（「游标和 `lines()` 对不上了」），判据拿到的是**第二道**闸。这一行登记成事实：arena 那两条断言挡不住「游标写错」，能挡的是下面那条 CRLF 判据 |
| `a_crlf_patch_lays_out_the_same_lines_as_an_lf_one` | `\r\n` 那一档多带一个字节：`span(&patch, start, end)` → `end + if patch[end..].starts_with("\r\n") { 1 } else { 0 }` | 「第 2 行在 \r\n 那一档里多带/少带了什么 `left: "-老的一行" / right: "-老的一行\r"`」（`src/geometry.rs:10816`），**同一次变异里 `the_diff_body_shares_one_text_block` 全绿** = LF 档没受影响，红的那一句精确属于 CRLF |
| `the_window_icon_is_only_paid_for_where_the_os_reads_it` | 摘掉 `src/main.rs:41` 那条 `#[cfg]` | 「macOS 的窗口图标根本不被读，却把一张 1024² 的 RGBA 常驻在 viewport 属性里」（`src/geometry.rs:10844`）。**这条变异必须连 `src/ui/icon.rs` 那四条 `#[cfg]` 一起摘**，否则 `app_icon` 在 mac 档根本不存在、编译不过——这个「两处一起改才凑得出那一档」本身就是这条边界的形状 |
| 核心层 `git_stdout_is_taken_over_rather_than_copied` | `decode_owned` 那一行退回 `String::from_utf8_lossy(&out).into_owned()` | 「合法 UTF-8 的 stdout 又被复制了一份 `left: 4317163216 / right: 4317166800`」（`src/git.rs:5417`，量的是**指针**） |
| 同上 | 非法那一档的兜底改成 `unwrap_or_default()` | 「合法前缀没留着：""」（`src/git.rs:5421`）——坏字节把前面读对的中文一起丢了。GBK 那档存在的理由就是「整本仓库读得动」，这一红说明判据连兜底的**内容口径**都钉住了 |

方法论补一条（这一批真正学到的）：**「分配次数」和「字节数」是两本账，判据只能钉形状。**
正文那一刀在核心层那把尺上是 **1.4 MB**（常驻 3.49 → 2.06），在进程那本账上是 **3.8 MB**（88.8 → 控制组那行 85）；
图标那一刀一个字节都没动我们的堆，却在进程账上换回 **30 MB**（85 → 55）。两刀各结各的账，
所以谁都不许被写成「省了 XX MB」的单一归因。`shares_arena` + `arena_len` 钉的只有形状——
具体省多少由分配器和机器说了算，写进判据里，换一台机器就会红，而代码没错。

### 四条门禁（整批跑完统一跑一次）

`./scripts/gates.sh` 全绿（2026-11-17）：核心层 **159** 例、无头壳 **261** 例、零警告构建、
许可证与素材审计全绿。图标那三条判据走的是打包进二进制的真 PNG；内存那两条不碰网络也不碰真仓库。

### 仍然没看到过的

- **没在真窗口里看过这份 30 002 行的 diff。** 全部 A/B 数是命令行起进程、`footprint`/`vmmap` 采的，
  界面里到底画没画、滚动卡不卡，这批改完之后一次都没用眼睛确认过。图标那一刀尤其：
  mac 上「窗口本来就没有图标」是照 winit 源码和实测数字推的，**没有人对着真 Dock 看过「改之前有那张图、改之后还是那张图」**。
- **`phys_footprint` 是 jetsam 口径，不是用户感知的口径。** 55 MB 与 88.8 MB 那两格是同一台机器、同一份夹具、
  同一次启动量的，但**没做过多次取中位数**——mac 的回收时机受别的进程影响，重复五次的散布没量过。
- **12 MB 脏页那一档只有 `vmmap` 的观察，没有机制证明。** 「每块按 64 字节取整 + 摸过的页不还」是按
  活动分配数 68 688 与 footprint +15.8 MB 这两个数**推**出来的（比例吻合），
  没有拿 `malloc_history` 逐块看过。**而且这两个数没完全对上**：改造之后进程账只收回 **3.8 MB**
  （88.8 → 控制组那行 85），离那 12 MB 差着一截；同一份 `vmmap` 里唯一对得上的是 `Malloc Large`
  的脏页 15.2 → 10.0 MB（5.2 MB）。分配数确实从 68 688 回到 33 146、方向对，
  但「1.4 MB 正文付 12 MB 脏页」这句仍是**推断**，不是这一批证明了的机制。
- **非 mac 那一档的图标只过了判据，没过眼睛。** `#[cfg(not(target_os = "macos"))]` 之后 Linux/Windows
  仍要那张图，但这一台机器上编译不到那一档、也没跑过，只有 `the_window_icon_is_only_paid_for_where_the_os_reads_it`
  里那条 `icon.width >= 128` 在 macOS 测试目标上走了 `if` 的**另一支**。
- **CRLF 那条判据用的是手拼的夹具补丁，不是真 git 出来的 CRLF diff。** 真仓库要 `core.autocrlf` +
  CRLF 工作区，这台 mac 上没摆过那样一本；`"\r\n"` 的形状是照 `str::lines()` 的实测行为（三条边界情况）拼的。
- **`layout` 的 arena 只在「一次 `layout` 一份补丁」这一档成立。** 如果哪天同一屏同时摆工作区 diff 和
  某条提交的 diff，那是**两块** arena、各自内部共享——判据钉的是「一块补丁之内」，跨补丁共享本来就没打算做，
  但也没人写过「两屏同时在时活动分配数会怎么动」。
- **提交号列、日志行那几族仍是一行一个 `String`。** `Commit` 168 字节 + 约 6 条 `String`（493 B/条），
  1643 条提交约 0.8 MB——比 diff 那一档小两个量级，所以这批改了 diff 没改它。没量过「日志那一族
  在活动分配数那一栏上占多少」。
- **这批里犯过一次 `cargo fmt`，值得留名。** 这个仓库**不是** rustfmt 格式的（没有 rustfmt.toml，
  门禁与 CI 里也没有 `fmt` 那一步），一次 `cargo fmt` 重排了 26 个文件、`src/geometry.rs` 单个文件报出 23 796 行改动，
  其中 11 个文件这批根本没碰过。恢复的做法记下来复用：`git worktree add` 一份 HEAD、在那份里 `cargo fmt`，
  再逐个文件比「格式化后的 HEAD」与「工作区」——差异为零的那个文件就是纯被重排的，`git checkout --` 安全；
  有差异的文件从 Qoder 的 file-history 快照按「格式化快照 == 工作区」逐条验回手写格式。
  全批恢复后 159/261 与门禁全绿，`git diff --stat` 从 18 972 插入回到 1 549 插入。


## 差异区回滚：把已经写好、还没接上的那半截接完（2026-11-19）

接手这一批时的第一件事是 review 工作区，不是写代码。结论分两半：

- 工作区里躺着**两批已经写完、已经过门禁、但还没提交**的改动（2026-11-17 的冲突合并/列宽拖拽、
  同日的内存优化），各自的 PROCESS 段都写完了；
- 另有一批**只写了一半**的：核心层 `revert_hunk`（`src/git.rs:1886`）与 `revert_line`
  （`src/git.rs:1910`）连同 9 条真 git 仓库的判据都在，而界面层一个动作都没发出去——
  `Action::RevertHunk` / `Action::RevertLine`（`src/ui/state.rs:187`、`:191`）从没被构造过，
  `diff_menu_line`（`:1201`）从没被读过，`Msg::Note` 从没被发过。**抓到它的是第四道门禁**：
  `cargo build` 报「variants `RevertHunk` and `RevertLine` are never constructed」「variant `Note` is never
  constructed」「field `diff_menu_line` is never read」。所以这一批的全部工作就是把这条线接完，
  让那三枚死符号各就各位。

### 决定与依据

**「回滚区块」只挂提交那一格，不挂贮藏。** 工作区那两格已经有「暂存区块 / 放弃区块」管同一处改动，
再来一枚同名不同义的只会让人点错；贮藏那一格更远一层：`revert_hunk` 打的是 `commit_patch`，
而贮藏是 `stash_patch`，把一份贮藏的补丁反打回工作区等于替用户把改动丢掉，那不叫「回滚历史」。
所以 `revert_ops`（`src/ui/app.rs:3761`）只认 `Target::Commit`，三档各有各的按钮组，由
`the_buttons_follow_which_pane_the_diff_is` 逐档钉死。

**行级的文件名从「它自己那条文件头」取。** 一条提交的整份补丁里，每一行只记「第几个文件」
（`DiffLine::file`），不记路径；单文件差异的路径写在 `target` 上，整条补丁的路径只能往回扫到
**同一 `file` 号**的那条 `Kind::File` 头带（`src/ui/app.rs:3773`）。拿第一份文件头去顶是最容易写出的
错法，`the_line_menu_picks_the_file_that_line_belongs_to` 用两个文件各加一行的真提交把它挡住了。

**正文必须去掉行首那一个 `+`/`-`。** `layout` 存的是补丁原文；`git::revert_line` 要的是「这一行本来
是什么」，拿它去和工作区第 `no` 行逐字比对。带着前缀去比会在「已经不一样了」那一档被 core 拒掉，
表现是「点了没反应、文件一个字没动」——这条不是推的，是变异表第一行实测出来的。

**右键哪一行要 latch，不能在菜单里现问指针。** 菜单一开，指针就移到菜单上了；`container_context_menu`
又是整块差异一个容器（不是每行一个 `context_menu`），所以「指针底下是哪一行」在菜单开着的时候问不到。
右键那一帧把 `diff` 的下标记进 `diff_menu_line`（`src/ui/app.rs:3458` 起、`:3644` 之后），
菜单关掉（`container_context_menu` 回 `None`）那一帧清掉；换差异时在 `request()` 里清
（`src/ui/app.rs:473`）——不清的话，下一份补丁里同一个下标指的是另一行。
为什么不给每行挂 `context_menu`：那会和标签选区抢 hover，用户 2026-10-26 报的「选中内容右击就没了」
就是那么来的（容器那条注释里记着）。

**这一档不叠确认卡。** 回滚的落点只有工作区，历史与索引都不动；真正危险的「放弃区块 / 放弃文件」
各有各的闸。撞上后来改过的行时 core 会拒、文件一个字节不动，这一条由核心层
`a_hunk_that_no_longer_matches_is_refused_and_the_file_is_untouched` 与
`a_line_that_drifted_or_is_out_of_range_is_refused` 钉着。反过来说，若在这儿加一张卡，
就等于告诉用户「第一下已经落了」。

**成功也要说一句。** 回滚之后界面停在那条提交的差异上，那一格一个字都不会变；不说一句就是
「点了没反应」。所以成功那一路补发 `Msg::Note`（`src/ui/app.rs:967` 起），文案带上块号或
「这一行」，并写明「历史没动」。`Msg::Note` 落地就是 toast，8 秒后自己关。

### 改了什么

- `src/ui/app.rs:3452`：`revert` 与 `right_row` 两个局部；hunk 头那一段改成
  「工作区两枚 / 提交一枚」二选一（`:3558`–`:3623`）；右键菜单加一条「回滚这一行」并按
  `container_context_menu` 的返回值收拾 latch（`:3644`–`:3690`）。
- `src/ui/app.rs:967`：成功那一路为 `RevertHunk` / `RevertLine` 发 `Msg::Note`。
- `src/ui/app.rs:3761`：`revert_ops()`；`:3773`：`revert_line_action()`（增/删行、行号、路径、去前缀）。
- `src/ui/app.rs:473`：`request()` 里清 `diff_menu_line`。
- `docs/DESIGN.md` §2 STAGING 那一行补「hunk 头按钮跟着这一格是什么走」；§7 补三行
  （回滚的两条落点、右键 latch 的形状、成功提示）。
- 判据：改写 `the_buttons_follow_which_pane_the_diff_is`（提交那一格从「两枚都不许出现」改成
  「只许回滚区块」），新增 4 条壳判据（`src/geometry.rs:4106` 起）：回滚区块端到端、回滚一行的
  端到端、跨文件取路径、工作区不出现这一项。

### 判据 + 反向变异表

新增无头壳判据 **4 条**（`cargo test --bin gitx` 264→**268**）+ 核心层 0 条（**170**，那 9 条
核心判据在接手时就已经在）。下表 5 行是 5 次变异，每句红都是**实际输出**（终端抄的）。

| 判据 | 变异 | 报的那句红 |
|---|---|---|
| `the_line_menu_reverts_only_that_line_into_the_working_tree` | 正文不去前缀：`strip_prefix('+')` 那一挡摘掉，直接把 `line.text` 交给 core | 「600 帧还没等到。note = Some("a.txt 第 2 行已经和这条提交里那一行不一样了（后来改过），按行回滚会删错地方，文件一个字没动。")」——正是「点了没反应」那一档 |
| `the_line_menu_picks_the_file_that_line_belongs_to` | 路径不认 `l.file == file`，取整份补丁的**第一条**文件头 | 同一句 600 帧超时，note 里是 a.txt 的拒绝：回滚打到了别的文件上 |
| `the_line_menu_reverts_only_that_line_into_the_working_tree` | 每一帧都把 `diff_menu_line` 覆写成 `right_row`（菜单开着的那几帧就清掉了） | 「「+第二行」的右键菜单里没有「回滚这一行」这一项」（`src/geometry.rs:6139`）——菜单项在菜单开着的时候自己消失 |
| 同上 | 成功那一路不补 `Msg::Note`（`Action::RevertLine { .. } => {}`） | 「600 帧还没等到。note = None」——文件已经改对了，界面上一句话都没有 |
| `the_buttons_follow_which_pane_the_diff_is` | `revert_ops` 对工作区也返回 `Some`（多挂一枚「回滚区块」） | 「整份差异（没有单一文件）里冒出了区块按钮：["回滚区块"]」（`src/geometry.rs:1870`） |

方法论补一条：**「核心层已经写好」不等于「功能已经有了」。** 这一批的 9 条核心判据一条能红的地方
（真 `git apply -R`、真零上下文补丁、真 CRLF）都不在界面层，而界面层四个符号死在那儿——
接没接上只有 `cargo build` 的警告和一条端到端判据同时看得见。零警告门禁这次不是洁癖，是探针。

### 四条门禁（整批跑完统一跑一次）

`./scripts/gates.sh` 全绿（2026-11-19）：核心层 **170** 例、无头壳 **268** 例、零警告构建、
许可证与素材审计全绿。新增那 4 条走真仓库 + 真 `git show` / `git apply -R`，全程不碰网络。

### 仍然没看到过的

- **真窗口里没人点过这两枚。** 判据钉的是「画出来的那块字 → 点它 → 文件真变了 → 历史没变」，
  钉不住 hover 的手感、菜单弹出来的位置、以及 30 002 行差异里点第 100 行时 latch 对不对得上。
- **贮藏那一格没被真打开过。** `revert_ops` 只认提交，判据只问了「按钮不出现」，没在真贮藏差异上
  看过一眼——不过那一格本来就不该有这枚按钮。
- **行级回滚撞 CRLF 只验过核心层。** 界面这一层会把 `text` 原样递下去，core 自己拒；
  「拒了之后 toast 那句话在真窗口里长什么样」没有人看过。
- **右键菜单里「回滚这一行」和「复制」挨着放，没量过间距。** 菜单本身是 egui 默认样式，
  只验了「这一项在 / 不在」。
- **一次回滚之后差异区不会自己刷新到工作区。** 用户还在看那条提交的旧补丁——这是故意的
  （回滚的语义是「把这一块拿回工作区」，不是「切走」），但「回滚完再点一次文件行会发生什么」
  这条路径没有判据，也没人目视过。


## 发布 0.0.3 撞上 `macos-14` 退役（2026-11-19）

推完 `v0.0.3` 标签，发布流水线五秒内就 `cancelled` 了：`check-version` 那条 ubuntu job 绿，
两个 macOS job **一步都没走**（`steps` 是空的、`runner_name` 是空的），`release` 那条 skipped。
同一次 push 触发的门禁流水线里，ubuntu 的许可证审计绿，Rust 那条 macOS job 同样是「零步取消」。

查 job 的 annotation 拿到原话：**`The configuration 'macos-14-arm64-us-default' is not supported`**。
不是账单、不是并发组（`发布` 这条根本没有 `concurrency`），是 `runs-on: macos-14` 这个标签在
2026-11 已经不被接受——job 在分配 runner 之前就被判死。v0.0.2 那次 `发布` 也是失败的
（macOS job 只走到「打包 .app 与 zip」就红了，发布从来没成过），所以这一版之前没有任何一个 tag
真正产出过分发包。

**决定**：两个工作流（`gates.yml` 的 Rust job、`release.yml` 的 macos job）都从 `macos-14` 换成
`macos-latest`——不钉一个会退役的版本号，交给 GitHub 维护「当前那一档」。矩阵仍是
`aarch64-apple-darwin` / `x86_64-apple-darwin` 两个 target，在同一台 arm64 上交叉编译
（Xcode SDK 自带双架构）。本地先按 CI 的同一条命令跑了一遍：
`./scripts/bundle-macos.sh aarch64-apple-darwin` 全绿（release 编译 4m44s、`dist/GitX-0.0.3-aarch64.zip`
8.3 MB、`codesign` ad-hoc 过了），所以「打包这一步本身」是可复现的，CI 那条只要 runner 能起来就能走完。

标签要重指到带这条修复的提交：workflow 用的是**被打标签那个提交**里的文件，修在 main 上、
标签还指着旧提交，等于没修。所以 `git tag -f v0.0.3` 再 force push 那一条。

### 仍然没看到过的

- **`macos-latest` 到底是哪一版没查。** 它现在是 macOS 15 还是 26、`sips`/`iconutil` 还在不在，
  只有流水线真跑完才知道；本地那一遍跑的是这台机器的 macOS。
- **x86_64 那条交叉编译没在本地验过。** 本地只打了 arm64；Intel 那一半在 CI 上是第一次真跑。
- **v0.0.2 的失败原因没有日志。** 仓库是 public，但 Actions 的 job 日志要 admin 权限，没拿到原文；
  这次只按「零步取消 + annotation」定因，`macos-14` 之前那次「打包 .app 与 zip」为什么红仍是空白。

## 远端提交看不见：当前分支只走 HEAD（2026-12-18）

用户原话：「如果远程提交的分支跟本地冲突，列表里看不到；如果远程提交了，本地没拉取，列表里也看不到」。
两句是同一处缺失的两半：**「当前分支」那一档只走 `HEAD`**（`log_args` 的 `Scope::Current` 什么都不写，
让 git 自己落到 HEAD），而远端推上去的那几条只从 `refs/remotes/origin/<分支>` 可达。分叉时它们是兄弟，
落后时它们在前面——两种都走不到。`Scope::All`（`--all`）本来就含远程跟踪指针，但那一档要用户自己去
菜单上点，默认那档看不见。

**抓取是取数的前提，缺的是「打开就抓」。** 本地没拉过时连对象都没有——任何范围都画不出别人的提交。
而 `gitx` 只在工具栏那枚「抓取」里发 `git fetch`，打开仓库不发：`refs/remotes` 停在上一班。
所以这一批是两件事：`Scope::Current` 并上上游 + 打开仓库时后台静默抓一次。

### 决定与依据

**「当前分支」= `HEAD ∪ 上游`，不是偷偷换成 `--all`。** 默认换成 `--all` 会把别的分支的提交混进
用户第一眼看到的列表（`default_scope()` 那条注释钉的就是这件事）。上游全名由 `@{upstream}` 解
（`upstream_ref`：`rev-parse --abbrev-ref --symbolic-full-name`），没设上游时 git 非零退出——
那是「这一档就只看 HEAD」，不是错误；分离 HEAD 时 `eff_scope` 早就换成 `--all`，碰不到这一格。
`log_args` 的 `pending: Option<&str>` 顺势长成 `extra: &[&str]`：上游在前、进行中操作的哨兵在后，
翻页（`--skip`）与搜索走同一个 `log_commits`，rev 拼接逐字节一致，第二页才不会接出一条对不上的链子。

**中间那格空位仍要补 `HEAD`。** 一旦 argv 里出现位置参数，git 就不再自己落到 HEAD 了；
不补就成了「只看那条 rev 的祖先」——加进远端、丢掉本地，比原来更糟。这条和 2026-11-17 那批
（`MERGE_HEAD`）是同一条规矩，只是多了一位。

**打开仓库 = 先给本地快照，再抓，再给一份。** `open_fresh`（首页卡片 / 顶栏 tab / 添加 / 克隆 /
启动恢复）走 `spawn_snapshot_fetching`；换排序 / 换范围 / 动作落地后的重取仍旧走 `open`，碰不到网络。
顺序是先本地后网络：列表不等网络，抓回来再换一份（`Msg::Loaded` 那侧按仓库名挡掉过期的回复）。
抓取失败（离线、要密码）就当没发生——列表停在第一份快照上，仓库照常能用。`fetch_quiet` 用
`GIT_TERMINAL_PROMPT=0` + `GIT_ASKPASS=/usr/bin/true`：后台自己发的这一次不会把线程挂在
`Username:` 或钥匙串弹窗上；凭据管理器先参与，平时该通的还是通。

**抓取要看得见。** 后台抓取跑完和根本没跑，在屏幕上长得一模一样——用户第二句原话就是
「点 tab 的时候或者第一个 tab 出现之后，应该自动 fetch 一下」。入口本来就都走 `open_fresh`，
缺的是一格回执：状态栏左组末尾多一段 `正在抓取…`，成功后留 2 秒 `已抓取`（`FetchPhase`）。
它**单独成段**、不挤掉 `main ↑1 ↓2`：抓取每次开仓库都来，把分支名顶掉会像在抽风；
推送那一格仍占整行（那是用户自己按的）。

**抓一次就够了，别每切一次抓一次。** 用户第三句：「连续切换 tab 只需要 fetch 最后一个，
再加个间隔，上次 fetch 5 分钟之内可以先不 fetch」。两条闸门都在壳里，不在核心层：
排队只有一个槽位（后一次顶掉前一次，所以一串切换里只有最后停留那一本发请求），
同一本仓库 5 分钟内不再自动抓（`data::FETCH_DEBOUNCE` / `FETCH_GAP`，排队那格是
`Gitx::fetch_due`，抓过的时刻是 `Gitx::last_fetch`）。
手点「抓取」不受约束，并且也记一笔「刚抓过」——否则手点完紧接着点 tab 会再抓一遍。

失败因此更要说出来：5 分钟安静期里，状态栏那句 `没抓到远端`（留 4 秒，不弹 toast）
是用户唯一能得知「列表不是远端最新的」的地方。

### 判据

| 判据 | 变异（应红） |
| --- | --- |
| `the_current_scope_walks_the_upstream_too` | 抓取之后远端那条仍不在列表里（上游没并进去）；两页接起来重/漏（rev 拼接两处不一致） |
| `the_upstream_is_a_second_walked_rev` | 上游落到 `--` 后面（被当路径）；上游前面没写 `HEAD`（本地那侧整批消失）；空白上游改了 argv |
| `opening_a_repo_fetches_so_remote_only_commits_appear` | 打开仓库不抓（远端那条不在）；上游没并进去（同上）；`origin/main` 药丸没挂；`behind` 没跟着抓取变 |
| `clicking_a_repo_tab_fetches_the_remote` | tab 那一条入口没走 `open_fresh`（点完列表不变）；5 分钟之内又抓一遍（`FETCH_GAP` 没生效）；拨过 5 分钟还是不抓（那一下点击根本没接住）；状态栏没报「已抓取」（抓了但看不见） |
| `switching_tabs_quickly_fetches_only_the_last_one` | 排队改成「开一本抓一本」（改回 `open_from` 里直接 `spawn_fetch` 就红：被顶掉的那一本也抓了） |
| `a_failed_fetch_says_so_instead_of_pretending` | 失败也收成 `Done`（状态栏写「已抓取」）；失败改成弹 toast |

**窗口回到前台也抓一次，但仍旧走那两道闸门。** 用户的原话只说到 tab，但「离开一会儿再回来」
是同一个意图；实现上不能另开一条路——回前台命中后走的是 `schedule_fetch`（排队一格 + 5 分钟
安静期），而不是直接 `spawn_fetch`。识别「回来」这件事本身踩了一个坑：原来读 `i.events` 里的
`Event::WindowFocused(true)`，实测 egui 0.37 会把它从 `i.events` 里滤掉（灌一帧进去打印
`events.len()` 恒为 0）——那段代码在真窗口里从来没跑过。现在读 `ctx.input(|i| i.focused)` 的
`false → true` 跳变，判断搬进 `shell`（无头判据调的正是它）。

**`busy` 不是「这一次动作完了」的令牌。** 收尾时两条既有判据变红，根因都不是这一批引入的
（`git stash` 到引入抓取之前的 `4f2acec` 上同样红）：`busy` 会被**任意**回复清掉，判据里
`pump(|a| !a.busy)` 于是在动作还在路上时就返回了。改法是把等待换成**动作自己的事实**：
拉取那条等 `HEAD` 挪位（`rev-parse HEAD` 变了），「隐藏远程分支」那条等 `log_seq` 不变
（每发一次快照请求才加一），都不再看 `busy`。同理，`pull` 先 fetch 再合并，所以也不能等
「远端那条进了列表」或 `ahead/behind` 齐平——fetch 完那一眼就已经满足了。

| 判据 | 变异（应红） |
| --- | --- |
| `coming_back_to_the_window_fetches_but_not_more_often_than_the_gap` | 回前台直连 `spawn_fetch`（刚抓过、切回来又抓了一次）；一直不抓（拨过 5 分钟列表也不变） |

**后台抓取卡住不能把状态栏和线程一起挂死。** `git fetch` 卡在半死的主机上不会自己回来，
而这一次没人站在终端前：`正在抓取…` 会一直亮、抓后那份快照永远不来，屏幕上看就是
「打开仓库之后列表再也不更新」。所以后台那一条走 `git::FETCH_TIMEOUT`（30 秒硬时限）：
到点杀掉 git 进程、按失败回报（`没抓到远端`）。
实现上不能拿 `output()` 加闹钟——它要等进程退出才回来；`run_git_timed` 自起进程，
stdout/stderr 各交一个读线程（管道写满会互锁），主线程每 10ms 问一次 `try_wait`。
判据里「让 git 卡住」用 `ext::` 传输（`ext::sh -c 'sleep 30'`，配上
`protocol.ext.allow always`）：它只是执行一条命令、一个字节都不回应。

| 判据 | 变异（应红） |
| --- | --- |
| `a_hung_fetch_is_cut_off_at_the_deadline` | 时限那条路换成不带时限的 `run_git_env`（对端不回应还报成功、要等满 30 秒）；时限短到把通的抓取也砍掉（负半截之前那次真抓取会红） |

**抓没抓过，卡片上也要说一句。** 状态栏那 2 秒之外，抓取在屏幕上没有痕迹；而
`repos.last_fetched_at` 那一列（连同 `mark_fetched`）早就有了，只是没人调、没人读。
这一批把它接上：抓**成功**那一刻落账（后台抓取与手点「抓取」走同一格 `Msg::Fetched`），
首页卡片右下角按「刚刚 / N 分钟 / N 小时 / N 天前抓过」说；从没抓过的一句不说。
两处细节是量的时候踩出来的：①备注格的那句会被路径的裁剪框整个裁掉（框正好到它左缘），
所以它得自己拿一个裁剪；②这一格的宽度要先量出来从路径那格里让掉，否则长路径从备注底下穿过去。

| 判据 | 变异（应红） |
| --- | --- |
| `a_home_card_says_how_long_ago_that_repo_was_fetched` | 三档的分界写错（分钟档当成小时）；从没抓过的那本编一句「从没抓过」；当前那一本的备注格被年龄抢掉（那一格本该说分支） |
| `a_finished_fetch_stamps_the_age_but_a_failed_one_leaves_it` | 失败也落账（`ok` 那一分支改宽就红）；只写内存不写库（库里那格对不上）；库和界面写成两个时刻（`mark_fetched` 交回的不是写下去的那一个） |

**顶栏 tab 能关了，但关 tab 不等于从首页移出。** 用户报的原话是「顶栏tab无法关闭」：
之前关掉一本只有右键菜单那条路（「从列表移出」），菜单不写在脸上。现在每枚仓库 tab
右端有一枚 ×，**一直画着**（首页卡那枚的教训：悬停才现形等于没画）；「首页」那枚没有 ×：
它是回列表的路，关掉等于把自己脚下那块地刨了。

第一版让 × 走 `Action::RemoveRepo`（只删书签、磁盘不动），用户随即纠正：
「顶栏tab关闭，不代表首页也移除，两码事」。于是拆成两条动作——
`Action::CloseTab` 只把路径记进 `Gitx::hidden_tabs`（整份落库 `gitx_hidden_tabs`，
重启之后那枚还是收着的），首页那份书签一本不少；从首页卡再点这本，
`open_from` 入口的 `show_tab` 就把它拿回来。关的若是**当前这本**，`close_tab`
把工作区收回首页，书签仍在。「从列表移出」保持原样（连书签删），`remove_repo`
顺手把 `hidden_tabs` 里那条也摘掉。没有另造 tab 集合：顶栏画的是
`repos` 过滤掉 `hidden_tabs` 之后那几枚。

tab 因此变宽了 24（`TAB_CLOSE_ROOM` = 6 + 18 + 4），顶栏收纳那本账跟着改宽——
「量与画同源」这一条不守，英文档下多出来那一段会把右边那组按钮压住。
× 的命中格钉在胶囊右端、和字之间留 6：点名字点歪了不许把仓库关掉。
顶栏从此也有 × 了，所以「首页卡那枚 ×」的两条老判据改成只点**正文那一行**的 ×
（`click_home_cross`）——不然会点到顶栏那一枚，点到它只是关 tab。

| 判据 | 变异（应红） |
| --- | --- |
| `closing_a_tab_hides_it_but_leaves_the_home_bookmark` | × 那条动作接回 `remove_repo`（点完书签也没了，实测红）；× 压到字上（`TAB_CLOSE_ROOM` 没加进宽度，命中格会盖住名字）；首页那枚 tab 也画了一枚 ×；从首页点回来时不 `show_tab`（开着却看不见）；关当前这本不收回首页 |
| `a_closed_tab_stays_closed_after_a_restart` | 只改内存不落库（`gitx_hidden_tabs` 那格为空）；落库了但开窗不读（`hidden_tabs` 初值写死 `Vec::new()`，重启后 tab 又冒出来）；顺手把书签也删了（首页那张卡跟着没了） |

### 仍然没看到过的

- **离线 / 慢网时打开仓库的观感没人看过。** 失败是静默的，列表停在本地那份；
  状态栏只在抓取**在跑**和**刚跑完**的时候亮，抓取失败之后既没有「没抓到」也没有
  重试入口——这一格没有进度条，也没有失败提示。
- **手点「抓取」仍旧没有超时。** 后台那一条已经上了 `FETCH_TIMEOUT`（30 秒），
  工具栏那枚还走不带时限的 `run_git`：网络卡住时它会把 `正在抓取…` 一直亮着，
  而界面上没有「取消」。为什么先只给后台那一档，见 DESIGN 里那一行。
- **首页那句「多久以前抓过」只在首页看得到。** 状态栏只有 2 秒的「已抓取」，长时间开着
  某本仓库时，没有一处再提「这一份是几点的远端」——顶栏 tab 上也没地方写。
