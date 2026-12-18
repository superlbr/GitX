//! 门禁：全部无头断言。模块名保持 geometry_tests（scripts 与 PROCESS 里的过滤串不变）。

use eframe::egui::{self, Color32, FontId, Pos2, Rect, pos2, vec2};
use gitx::models::{
    Branch, ChangeStatus, Ci, Commit, DiffEntry, FileLogEntry, FileStatus, PullRequest, Remote,
    RemoteRef, Repo, RepoStatus, Stash, Tag,
};
use gitx::{db, git};
use std::sync::mpsc::channel;

use crate::ui::data::*;
// 「unknown」那一格的上限写在壳里，判据要按同一个数摆夹具（写死 2 的话，改上限时
// 判据会静默地跟着旧值走）。
use crate::ui::app::{DETAIL_RETRY_MAX, DETAIL_RETRY_SECS};
use crate::ui::diffmodel::*;
use crate::ui::graph::*;
use crate::ui::state::*;
use crate::ui::theme::*;
use crate::ui::widgets::*;
// 窗口约束在无头画布上量不到，判据直接读壳里那份 `viewport()`。
use crate::viewport;

/// 一个壳，数据可选填。填了就能钉排版，不填就是空态分支。
    fn shell(snap: Option<Snapshot>, diff: Vec<DiffLine>) -> Gitx {
        let (tx, rx) = channel();
        // 先问一句「有没有数据」：`snap` 下面就要被移进结构体，那之后再 `snap.as_ref()`
        // 是借一个已经搬走的值（编译不过，不是风格问题）。
        let has_data = snap.is_some();
        Gitx {
            push_state: None,
            fetch_state: None,
            fetch_due: None,
            was_focused: true,
            last_fetch: std::collections::HashMap::new(),
            conn: None,
            repos: Vec::new(),
            repo: snap.as_ref().map(|_| "/fixture".to_owned()),
            // 夹具默认停在仓库视图：绝大多数判据量的都是日志/侧栏/暂存带，
            // 首页那两页（仓库列表、代码托管）由专门的判据自己把这一位翻上来。
            home: false,
            snap,
            sel: Sel::Uncommitted,
            commit_files: Vec::new(),
            file: None,
            diff_rows: (0..diff.len()).collect(),
            diff_marks: Default::default(),
            collapsed: Default::default(),
            diff_search: String::new(),
            diff,
            diff_cols: 0,
            // 和下面 `target` 那一格同一来源：夹具默认停在「全部未暂存变更」，
            // 所以这一位**不能**写字面量——EN 判据扫的就是它（写着死中文=漏翻）。
            patch_label: patch_label(&Target::Working { staged: false, path: None, untracked: false }),
            seq: 0,
            busy: false,
            note: None,
            note_at: None,
            log_filter: String::new(),
            side_filter: String::new(),
            topo: false,
            scope: git::Scope::Current,
            show_remote: true,
            // 列宽按 §2 的默认档摆：夹具没有数据库，`ColW::load(None)` 也返回这个，
            // 要测拖宽或宽档排版的判据自己把它拧上去。
            log_cols: ColW::default(),
            // 侧栏「远端」在夹具里是**收起**的：产品默认展开 `origin`（只露前 3 条），
            // 但那样会给下面每条「侧栏第 n 行落在哪个 y」的判据各加 3 行，量到的就不是
            // 原本那些钉死的数了。默认展开由 `the_origin_is_open_before_anyone_clicks_it` 单独验。
            remote_open: Vec::new(),
            remote_all: Vec::new(),
            collapsed_groups: Vec::new(),
            hidden_tabs: Vec::new(),
            home_drag: None,
            // 夹具没有数据库（`conn: None`），这一格只影响 `open()` 之后要不要再去摸上一次那本；
            // 默认按 `Gitx::new` 里 `Prefs::load(None)` 的结果填 true，免得夹具自己造一个新默认。
            restore_last: true,
            // 下面四条同样按 `Prefs::load(None)`（没有数据库那层）的结果填：夹具要测的是
            // 「卡打开时长什么样」，初值必须由判据自己摆得上来，而不是靠构造函数偷偷读库。
            push_behavior: PushBehavior::Matching,
            default_remote: String::new(),
            push_tags: false,
            allow_force: true,
            // 档位**跟着建夹具时线程上那一格走**：`shell()` 每帧开头会把 `self.lang` 刷回
            // 线程局部（真程序里那是它唯一的语言来源），所以夹具写死 Zh 的话，双语判据
            // 在 EN 档里画的每一帧都会被它自己拧回中文——那不是判据在测外壳，是判据在测夹具。
            // 216 条中文判据跑在默认档（Zh）上，一条都不用改。
            lang: gitx::lang::get(),
            // 看板四格 + 令牌：夹具默认**关着**（左栏画大纲），要看板的判据自己翻。
            // 令牌给空 = 没绑；那一路的判据自己填，别让默认值替它说话。
            provider_tokens: Vec::new(),
            board_open: false,
            board: Board::default(),
            board_seq: 0,
            board_open_url: None,
            // 夹具里把「还有下一页」拧死：不然「滚到底要下一页」那格判据会在无头帧里真起线程，
            // 拿 `/fixture` 当仓库跑 git，回来的 `Msg::Failed` 会污染别的断言。
            log_more: false,
            log_more_busy: false,
            log_seq: 0,
            // 搜索那一档夹具里同样是关着的：判据要它开，得自己走那条真通路（点侧栏「搜索」），
            // 而不是构造函数偷偷摆一个开着的状态——不然「那一行点得动吗」这条判据就没东西可杀。
            search_open: false,
            search_q: String::new(),
            search_hits: Vec::new(),
            search_busy: false,
            search_seq: 0,
            search_focus: false,
            commit_msg: String::new(),
            commit_desc: String::new(),
            amend: false,
            clear_msg_on_load: false,
            // 夹具默认停在「全部未暂存变更」那一格：和上面 `patch_label` 对得上，
            // 也让 hunk 那两枚按钮在整份补丁上**不出现**（没有单一文件路径可打）。
            target: Some(Target::Working { staged: false, path: None, untracked: false }),
            pending_discard: None,
            diff_menu_line: None,
            history: None,
            hist_seq: 0,
            modal: None,
            modal_focus: false,
            pending_dialog: None,
            // 夹具没有真的走过 `Msg::Loaded`，这一位按「快照里那条分支就是最后一次看到的
            // 分支」填：有数据 = `main`，空态壳 = 空串（和 `repo` 同一条件）。
            last_branch: if has_data { "main".to_owned() } else { String::new() },
            tx,
            rx,
        }
    }

    /// 没打开任何仓库的壳：各面板走空态分支，但带照样分块——几何与数据无关。
    fn blank() -> Gitx {
        shell(None, Vec::new())
    }

    /// 一份够用的假数据：三条提交、已暂存/未暂存/未跟踪各一条、一段带 hunk 头的补丁。
    /// 目的不是测 git，是让日志、文件表、差异区**真的有内容可排**——空态壳钉不住排版。
    fn loaded() -> Gitx {
        filled(3, &layout(PATCH, false))
    }

    /// 某一条提交的改动列表：两行，一行改、一行新增，选中挪到第一条提交上。
    /// 专给「这一栏**没有方框**」那两条判据用——`loaded()` 那三条是工作区的，带方框。
    fn commit_list() -> Gitx {
        let mut app = loaded();
        // 直接挪字段，不走 `select()`：那会对着假路径 `/fixture` 开线程跑 git。
        app.sel = Sel::Commit(0);
        app.commit_files = vec![
            DiffEntry {
                path: "src/changed.rs".to_owned(),
                old_path: None,
                status: ChangeStatus::Modified,
                additions: 4,
                deletions: 2,
            },
            DiffEntry {
                path: "docs/added.md".to_owned(),
                old_path: None,
                status: ChangeStatus::Added,
                additions: 1,
                deletions: 0,
            },
        ];
        app
    }

    /// 自己决定喂多少行。虚拟化的判据比的是「数据翻一千倍、画出来的行数不变」，
    /// 所以数据量必须是参数，不能写死在 `loaded()` 里。
    fn filled(commits: usize, diff: &[DiffLine]) -> Gitx {
        filled_from(true, commits, diff)
    }

    /// 数据换成 ASCII 的那一份夹具，和上面一模一样、只有仓库内容换了语言。
    ///
    /// 为什么要两套：`the_english_shell_paints_no_chinese` 扫的是 EN 档画出的**每个码位**，
    /// 而提交说明、作者、差异正文是仓库内容，本来就该原样画——夹具自己带中文，它们就会
    /// 伪装成漏翻。反过来把公共夹具改成 ASCII，那 34 条按「主题0：一条中文提交信息」的
    /// 字数钉省略号、按「包融」钉作者列的判据就量不到东西了。两套都在，各按各的用。
    fn filled_en(commits: usize, diff: &[DiffLine]) -> Gitx {
        filled_from(false, commits, diff)
    }

    fn filled_from(chinese_data: bool, commits: usize, diff: &[DiffLine]) -> Gitx {
        let file = |path: &str, staged: bool, worktree: ChangeStatus| FileStatus {
            path: path.to_owned(),
            old_path: None,
            index_status: if staged { ChangeStatus::Modified } else { ChangeStatus::Unknown },
            worktree_status: worktree,
            staged,
        };
        let commit = |i: usize| Commit {
            id: format!("{i:040}"),
            short_id: format!("a{i:04}"),
            subject: if chinese_data {
                format!("主题{i}：一条中文提交信息")
            } else {
                format!("Subject {i}: a commit message long enough to be truncated")
            },
            author: if chinese_data { "包融".to_owned() } else { "Bao Rong".to_owned() },
            author_email: "br@example.com".to_owned(),
            date: "2026-10-20T11:41:07+08:00".to_owned(),
            // 列表是「新的在上」，所以提交 i 的父提交是**下面**那条 i+1，最底下那条才是根。
            // 方向反了图序列就断了：`git log` 保证父提交排在子提交下面（core 里钉着这条）。
            parents: if i + 1 == commits { Vec::new() } else { vec![format!("{:040}", i + 1)] },
        };
        let commits: Vec<Commit> = (0..commits).map(commit).collect();
        let graph = layout_graph(&commits);
        // 让引用真的挂在某一行上：本地分支 `main` 挂在**第一行**（超前 2 个版本 → 该有那枚
        // 深藏青药丸），远程跟踪指针 `origin/main` 挂在第三行（那里只有浅蓝药丸，没有藏青）。
        let oid = |i: usize| commits.get(i).map(|c| c.id.clone()).unwrap_or_default();
        let branches = vec![Branch {
            name: "main".to_owned(),
            is_current: true,
            upstream: Some("origin/main".to_owned()),
            ahead: 2,
            behind: 0,
            target: oid(0),
        }];
        let remote_refs = vec![RemoteRef { name: "origin/main".to_owned(), target: oid(2) }];
        let taken_at = chrono::DateTime::parse_from_rfc3339("2026-10-20T14:46:00+08:00")
            .map(|d| d.with_timezone(&chrono::Local))
            .unwrap();
        let badges = ref_badges(&commits, &branches, &[], &remote_refs);
        let dates = commits.iter().map(|c| date_label(&c.date, taken_at)).collect();
        let snap = Snapshot {
            status: RepoStatus {
                branch: "main".to_owned(),
                // 夹具走的是「在分支上」那一条；分离那一档由判据自己摆上来（要钉的正是
                // 状态栏换了写法之后的样子），不在公共夹具里替它做主。
                detached_at: None,
                upstream: Some("origin/main".to_owned()),
                ahead: 2,
                behind: 0,
                files: vec![
                    file("src/staged.rs", true, ChangeStatus::Unknown),
                    file("src/loose.rs", false, ChangeStatus::Modified),
                    file("notes.md", false, ChangeStatus::Untracked),
                ],
                stash_count: 0,
                repo_state: String::new(),
                // 公共夹具走「没有正在进行的操作」那一条；带 pending 的那一档由
                // 判据自己摆上来（要钉的正是冲突时历史列表多了哪些提交）。
                op_rev: None,
            },
            commits,
            branches,
            tags: Vec::new(),
            remotes: Vec::new(),
            remote_refs,
            stashes: Vec::new(),
            graph,
            badges,
            dates,
            taken_at,
        };
        shell(Some(snap), diff.to_vec())
    }

    /// 上面那三份改动之外再加 `n` 份未暂存改动——「文件多到列表必须滚」只有这一种造法，
    /// 别在每个判据里各抄一遍 push 循环。
    fn many_unstaged(n: usize) -> Gitx {
        let mut app = filled(3, &layout(PATCH, false));
        for i in 0..n {
            app.snap.as_mut().unwrap().status.files.push(FileStatus {
                path: format!("src/overflow/{i}.rs"),
                old_path: None,
                index_status: ChangeStatus::Unknown,
                worktree_status: ChangeStatus::Modified,
                staged: false,
            });
        }
        app
    }

    /// `origin` + `count` 条远程分支（`origin/topic-1…`），用来量侧栏「默认展开、最多 3 条」。
    /// 分支尾巴故意起成日志里不会出现的词：判据按文字整串找，撞上药丸就会假绿。
    fn remote_branches(count: usize) -> Gitx {
        remote_branches_from(true, count)
    }

    /// ASCII 数据那一版，同 `filled_en`：看板那条通路要真跑 provider 的两步解析，
    /// 而 EN 判据不许夹具自己的中文混进扫描里。
    fn remote_branches_en(count: usize) -> Gitx {
        remote_branches_from(false, count)
    }

    fn remote_branches_from(chinese_data: bool, count: usize) -> Gitx {
        let mut app = filled_from(
            chinese_data,
            3,
            &layout(if chinese_data { PATCH } else { PATCH_EN }, false),
        );
        let snap = app.snap.as_mut().expect("filled 造好了快照");
        let target = snap.commits[0].id.clone();
        snap.remotes = vec![Remote {
            name: "origin".to_owned(),
            url: "git@github.com:acme/app.git".to_owned(),
            push_url: None,
        }];
        snap.remote_refs = (1..=count)
            .map(|i| RemoteRef { name: format!("origin/topic-{i}"), target: target.clone() })
            .collect();
        app
    }

    /// 两次合并、三条支线先后并回（新的在上）：
    /// `M3` 并 `Y1`，`M2` 并 `X1`，`L2`/`X1`/`Y1` 都从 `L1` 长出来。
    /// 车道分配的三件事全靠这份形状才测得出来：合并开新道、并回后把道腾出来、
    /// 尾巴上的空道裁掉（旧 React 版从不释放，两次合并后就占三条）。
    fn branch_commits() -> Vec<Commit> {
        let node = |id: &str, parents: &[&str]| Commit {
            id: id.to_owned(),
            short_id: id.to_owned(),
            subject: format!("主题{id}"),
            author: "包融".to_owned(),
            author_email: "br@example.com".to_owned(),
            date: "2026-10-20T11:41:07+08:00".to_owned(),
            parents: parents.iter().map(|p| p.to_string()).collect(),
        };
        vec![
            node("M3", &["M2", "Y1"]),
            node("M2", &["L2", "X1"]),
            node("L2", &["L1"]),
            node("X1", &["L1"]),
            node("Y1", &["L1"]),
            node("L1", &["R"]),
            node("R", &[]),
        ]
    }

    fn branched() -> Gitx {
        let commits = branch_commits();
        let graph = layout_graph(&commits);
        let mut app = filled(1, &[]);
        // 只换提交和图序列，其余（状态、文件表）继续用同一份假数据。
        let snap = app.snap.as_mut().expect("filled 造好了快照");
        snap.commits = commits;
        snap.graph = graph;
        app
    }

    /// 长短不齐的一屏日志：提交号 2/3/4 个字符、作者一行一个字一行一串邮箱、日期宽度也各不相同。
    /// 对齐方式的判据必须要**长短不一**的数据——全都一样长时，左对齐与右对齐在帧里长得完全相同，
    /// 那种判据删掉也不会红。
    fn ragged() -> Gitx {
        let node = |sha: &str, author: &str, date: &str, subject: &str| Commit {
            id: format!("{sha:0<40}"),
            short_id: sha.to_owned(),
            subject: subject.to_owned(),
            author: author.to_owned(),
            author_email: "br@example.com".to_owned(),
            date: date.to_owned(),
            parents: Vec::new(),
        };
        let mut app = filled(1, &[]);
        let snap = app.snap.as_mut().expect("filled 造好了快照");
        snap.commits = vec![
            node("a1", "包融", "2026-10-20T09:05:07+08:00", "短"),
            node(
                "b22",
                "baorong <superlbr@126.com>",
                "2026-10-19T23:58:07+08:00",
                "一条长得多的中文提交信息，用来把这一列撑到要截断",
            ),
            node("c333", "R", "2020-03-04T05:06:07+08:00", "中等长度的一条"),
        ];
        // 提交换了，按提交算出来的两列就得跟着重算：`dates`/`badges` 是 worker 线程按
        // **下标**对齐到 `commits` 的，留着 `filled(1)` 那份只会让下面两行拿到空日期、
        // 第一行凭空挂上别人的分支药丸。
        let taken = snap.taken_at;
        snap.dates = snap.commits.iter().map(|c| date_label(&c.date, taken)).collect();
        // 这一份夹具量的是「四列各自的左缘」，而药丸恰恰会把描述往后推，所以这里不挂引用。
        // 药丸自己的判据用 `filled`（它有真的 main + 超前 2 个版本）。
        snap.badges = vec![Vec::new(); snap.commits.len()];
        snap.graph = layout_graph(&snap.commits);
        app
    }

    /// 一段最小的统一差异：一条 hunk 头、两行加、一行删、两行上下文。
    const PATCH: &str = "--- a/src/loose.rs\n+++ b/src/loose.rs\n@@ -8,4 +8,5 @@\n 上下文甲\n-删掉的一行\n+加上的一行\n+又加一行\n 上下文乙\n";

    /// 同一份补丁的 ASCII 版（行结构一字不差，只换正文语言）。给 `the_english_shell_paints_no_chinese`
    /// 用——差异正文是仓库内容，它画成什么样都不算漏翻；hunk 头前面那个「块」才是外壳的文案。
    const PATCH_EN: &str = "--- a/src/loose.rs\n+++ b/src/loose.rs\n@@ -8,4 +8,5 @@\n context alpha\n-a line removed\n+a line added\n+another line\n context beta\n";

    /// 英文档那份「三条提交 + 一段补丁」：数据是 ASCII，文案由 EN 档位现算。
    fn loaded_en() -> Gitx {
        filled_en(3, &layout(PATCH_EN, false))
    }

    /// 无头跑一帧。为什么绕开截图：屏幕会锁屏/休眠，`screencapture` 拿回来的可能是一张无关的图；
    /// 而「边界差 1pt 就露馅」「行距不是 21pt 就是排版塌了」这种判据本来就该是断言。
    /// 截图留给颜色、字号那种主观核对。
    /// 空事件的一帧。`frame_events` 是同一件事的完整版（点击、敲字、回车都得从那儿喂）。
    /// 无头跑没有后端去应用字体纹理增量，所以那边统一 `clear`，不 clear 的话 `out` 落栈就 panic。
    fn frame(app: &mut Gitx) -> egui::FullOutput {
        frame_events(app, Vec::new())
    }

    /// 顶栏那 46pt 里**任何两块文字都不许交叠**。
    /// 上一批的重叠就是这么量出来的：`书签 ▼` 压在 `⤴` 上、`添加仓库` 压在 `≡` 上，
    /// 目视只看到「顶部栏有点乱」，说不清是谁压了谁。
    /// 仓库给到 6 个、提示给到 30 字，是为了把这一条塞满——空列表那帧什么都压不到。
    /// §2 写了「窗口收窄时溢出收进 `»` 菜单」，收纳那一条由 `fit_header_tabs` 加上
    /// `the_more_button_holds_the_repos_that_did_not_fit` 那组判据结清；tab 组超出宽度会被面板
    /// 裁掉（预览稿 `.tabs{min-width:0}` 也是这个行为），裁掉不算压住。
    ///
    /// 抽成函数是因为同一条量两遍：中文档一遍、英文档一遍（见这两个 `#[test]`）。
    /// 返回「认出几块文字 + 哪些两两压住了」。
    fn header_overlap(chinese_data: bool) -> (usize, Vec<String>) {
        let _lang = gitx::lang::scoped(if chinese_data { gitx::lang::Lang::Zh } else { gitx::lang::Lang::En });
        let mut app = filled_from(
            chinese_data,
            3,
            &layout(if chinese_data { PATCH } else { PATCH_EN }, false),
        );
        for i in 0..6 {
            app.repos.push(Repo {
                id: None,
                path: format!("/fixture{i}"),
                name: if chinese_data { format!("仓库{i}") } else { format!("repo-{i}") },
                added_at: None,
                last_fetched_at: None,
                group_name: String::new(),
            });
        }
        // 提示那句是**测试自己写的填充物**（为的是把顶栏塞满），不是外壳的文案：
        // 外壳那句由 `没有仓库时按工具条` 那几帧去扫。两档各写一句差不多长的。
        app.note = Some(
            if chinese_data {
                "egui 版还没接：搜索面板（SourceTree 是带作用域条的独立面板）".to_owned()
            } else {
                "Not wired in the egui shell: the search panel (SourceTree keeps it separate, with its own scope bar)".to_owned()
            },
        );
        let out = frame(&mut app);
        let items: Vec<(String, Rect)> = out
            .shapes
            .iter()
            .filter_map(|c| match &c.shape {
                egui::Shape::Text(t) => {
                    let r = t.galley.rect.translate(t.pos.to_vec2());
                    (r.center().y <= HEADER_H).then(|| (t.galley.text().to_owned(), r))
                }
                _ => None,
            })
            .collect();
        let mut bad = Vec::new();
        for i in 0..items.len() {
            for j in (i + 1)..items.len() {
                let o = items[i].1.intersect(items[j].1);
                // 交叠超过 1×3pt 才算压住：同一块文字的多 section 会自交几个像素。
                if o.width() > 1.0 && o.height() > 3.0 {
                    bad.push(format!("{:?} 压住 {:?}（{:.1}×{:.1}pt）", items[i].0, items[j].0, o.width(), o.height()));
                }
            }
        }
        (items.len(), bad)
    }

    #[test]
    fn the_header_has_no_overlapping_widgets() {
        let (n, bad) = header_overlap(true);
        // 探针：这一条至少得认出 6 枚 tab + 1 枚幽灵 + 11 枚图标 + 分支名 + 计数 = 20 块文字。
        // 以前是 `> 20`：那时 11 枚按钮**各带一个中文标签**（图标在上、中文在下），整条带有 30 几块。
        // §4.1 把顶栏收成纯图标之后文字数掉了十块，阈值跟着 spec 走，不是放松判据。
        assert!(n >= 20, "顶栏只认出 {n} 块文字（6 tab + 幽灵 + 11 图标 + 分支 + 计数），这一帧大概什么都没画");
        assert!(bad.is_empty(), "顶部栏重叠：\n{}", bad.join("\n"));
    }

    /// 同一条量英文档：英文普遍比中文长，**中文排得下不代表英文排得下**。
    /// 这一条不做的话，切到 English 的第一眼就是顶栏糊成一排。
    ///
    /// 它绿着的方式正是下面那条收纳判据：英文那枚「+ Add repository」比中文宽 20 出头，
    /// 1050 的带上排不下全部六枚仓库 tab，`fit_header_tabs` 把溢出的收进 `»`。
    /// 把收纳改回「一律平铺」（`fit_header_tabs` 恒返回 `(len, false)`），这条先红。
    #[test]
    fn the_header_still_fits_in_english() {
        let (n, bad) = header_overlap(false);
        assert!(n >= 20, "英文档的顶栏只认出 {n} 块文字，这一帧大概什么都没画");
        assert!(bad.is_empty(), "顶部栏在英文档重叠：\n{}", bad.join("\n"));
    }

    /// 顶栏收窄时的收纳（§2「窗口收窄时溢出收进 `»` 菜单」）。四问，缺一问就是假绿：
    /// `»` 画出来了 / 被收走那枚**确实不在栏里** / 真点 `»` 能在菜单里找到它 / 真点那一项仓库真换过去。
    /// 前三问只证明「有个会摊开的东西」，第四问才证明它接在 `open()` 这条真路上。
    #[test]
    fn the_more_button_holds_the_repos_that_did_not_fit() {
        let mut app = blank();
        for i in 0..10 {
            app.repos.push(Repo {
                id: None,
                path: format!("/overflow-{i}"),
                name: format!("repository-{i}-with-a-long-name"),
                added_at: None,
                last_fetched_at: None,
                group_name: String::new(),
            });
        }
        // 全程共用一个 Context：`»` 的菜单开合记在它的 memory 里，
        // 换一个 Context 就等于菜单已经关了，第二步永远找不到那一项（假绿，同 `menu_pick`）。
        let ctx = egui::Context::default();
        style(&ctx);
        let last = "repository-9-with-a-long-name";
        let out = run_at(&ctx, &mut app, MIN_W, WIN_H, Vec::new());
        let band = band_texts(&out);
        assert!(
            band.iter().any(|(t, _)| t == MORE_GLYPH),
            "地板宽 + 十枚长名字的仓库，顶栏却没画 `»`：{:?}",
            band.iter().map(|(t, _)| t).collect::<Vec<_>>()
        );
        assert!(!band.iter().any(|(t, _)| t == last), "「{last}」还平铺在栏里：收纳根本没发生");
        let at = band.iter().find(|(t, _)| t == MORE_GLYPH).map(|(_, r)| r.center()).unwrap();
        click_at_size(&ctx, &mut app, at, MIN_W, WIN_H);
        // 菜单挂在 `Order::Foreground`，按完那一帧才排进层里，所以要多跑一帧才数得到里面的字。
        let opened = run_at(&ctx, &mut app, MIN_W, WIN_H, vec![egui::Event::PointerMoved(at)]);
        let rows: Vec<(String, Rect)> = visible_texts(&opened);
        assert!(
            rows.iter().any(|(t, _)| t == last),
            "点了 `»`，菜单里没有被收走的那一枚：{:?}",
            rows.iter().map(|(t, _)| t).collect::<Vec<_>>()
        );
        let item = rows.iter().find(|(t, _)| t == last).map(|(_, r)| r.center()).unwrap();
        click_at_size(&ctx, &mut app, item, MIN_W, WIN_H);
        assert_eq!(app.repo.as_deref(), Some("/overflow-9"), "从 `»` 菜单点「{last}」没把仓库换过去");
    }

    /// 收纳的**另一半**：宽度够用时不许冒出 `»`。只写上一条的话，「永远收纳」和「从不收纳」
    /// 一样是坏实现，而前者照样能让上一条绿着（它只问地板宽那一帧）。
    #[test]
    fn nothing_overflows_while_everything_fits() {
        let mut app = blank();
        for i in 0..3 {
            app.repos.push(Repo {
                id: None,
                path: format!("/roomy-{i}"),
                name: format!("app-{i}"),
                added_at: None,
                last_fetched_at: None,
                group_name: String::new(),
            });
        }
        let out = frame_at(&mut app, 1400.0, WIN_H);
        let band = band_texts(&out);
        let names = band.iter().map(|(t, _)| t.as_str()).collect::<Vec<_>>();
        for i in 0..3 {
            assert!(names.contains(&format!("app-{i}").as_str()), "1400 的顶栏放不下三枚短名字？栏里只有 {names:?}");
        }
        assert!(!names.contains(&MORE_GLYPH), "全都放得下却画了一枚没人需要的 `»`：{names:?}");
    }

    /// `»` 只在**收纳发生的那一帧**露面，而 `every_rune_the_shell_paints_has_a_glyph`
    /// 跑的是常态壳（默认 1050、几枚短名字）——它扫不到这枚字形。`×`（卡上的关闭）当年
    /// 就是这么漏成豆腐块的，所以这里对着字体表单独查一次。
    #[test]
    fn the_more_button_is_not_a_tofu_box() {
        // 字体表要跑过一帧才装好（`No fonts available until first call to Context::run`）。
        let mut app = blank();
        let ctx = warm(&mut app);
        let rune = MORE_GLYPH.chars().next().unwrap();
        assert!(
            ctx.fonts_mut(|f| f.has_glyph(&FontId::proportional(12.0), rune)),
            "「{MORE_GLYPH}」不在字体链里：顶栏那枚溢出按钮会画成豆腐块"
        );
    }

    /// 收纳这本账的三条规矩，直接量函数而不靠帧：帧只能证明「这一屏没撞」，
    /// 证不了「`»` 那一格是从预算里**扣**出来的」。把第二遍的 `more_w` 写成 `0.0`
    /// （等于「收纳不花钱」）在这里红，而不是等某个恰好卡在边界上的窗口尺寸才红。
    #[test]
    fn the_overflow_budget_is_spent_before_tabs_are_painted() {
        let fit = crate::ui::app::fit_header_tabs;
        // 全都放得下 → 不收纳，一枚都不许抽走。
        assert_eq!(fit(&[50.0, 50.0], 200.0, 40.0), (2, false));
        // 一枚放不下 → 收纳，且留下的是**前缀**（书签顺序不许被抽成 1、3）。
        assert_eq!(fit(&[50.0, 50.0, 50.0, 50.0], 180.0, 46.0), (2, true));
        // 预算是负的也走得通：一枚不留，`»` 还是要画（「首页」「添加仓库」不在这本账上）。
        assert_eq!(fit(&[50.0], 0.0, 46.0), (0, true));
        // 不变量：画出来的那一串（含 `»` 自己那格）永远不超预算。
        for (widths, budget, more_w) in [
            (&[50.0, 50.0, 50.0, 50.0][..], 180.0, 46.0),
            (&[50.0, 50.0, 50.0, 50.0][..], 223.0, 46.0),
            (&[120.0, 40.0, 120.0][..], 200.0, 32.0),
            (&[10.0; 8][..], 120.0, 30.0),
        ] {
            let (n, more) = fit(widths, budget, more_w);
            let used: f32 = widths[..n].iter().sum::<f32>() + n as f32 * TAB_GAP;
            let used = if more { used + more_w + TAB_GAP } else { used };
            assert!(
                used <= budget,
                "留下的 {n} 枚 + `»` 一共 {used}，预算只有 {budget}：右边那组会被压住（宽度 {widths:?}）"
            );
            assert!(n <= widths.len(), "留下的枚数超过了总数：{n} > {}", widths.len());
        }
    }

    /// 顶栏那 46pt 里画出来的文字（含矩形）。栏外的（首页卡片、侧栏、菜单）一律不算。
    fn band_texts(out: &egui::FullOutput) -> Vec<(String, Rect)> {
        out.shapes
            .iter()
            .filter_map(|c| match &c.shape {
                egui::Shape::Text(t) => {
                    let r = t.galley.rect.translate(t.pos.to_vec2());
                    (r.center().y <= HEADER_H).then(|| (t.galley.text().to_owned(), r))
                }
                _ => None,
            })
            .collect()
    }

    /// `frame_at` 的留住 Context 版：菜单、hover 这类记在 ctx memory 里的状态要跨帧活着才量得到。
    fn run_at(
        ctx: &egui::Context,
        app: &mut Gitx,
        w: f32,
        h: f32,
        events: Vec<egui::Event>,
    ) -> egui::FullOutput {
        let mut out = ctx.run_ui(raw_input_at(w, h, events), |ui| app.shell(ui));
        out.textures_delta.clear();
        out
    }

    /// `click_at` 的定尺寸版：地板宽那一帧的 `»` 不在默认窗口尺寸上，
    /// 点它得把尺寸一起给——用默认 1050 点，按到的是另一枚 tab。
    fn click_at_size(ctx: &egui::Context, app: &mut Gitx, at: Pos2, w: f32, h: f32) {
        let btn = |pressed: bool| egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        for events in [
            vec![egui::Event::PointerMoved(at)],
            vec![egui::Event::PointerMoved(at), btn(true)],
            vec![egui::Event::PointerMoved(at), btn(false)],
        ] {
            run_at(ctx, app, w, h, events);
        }
    }

    /// 顶栏的胶囊 tab 点一枚 = 开那个仓库。这一条是 #23 的全部行为：列表摊成 tab，点就是开。
    #[test]
    fn a_repo_tab_opens_that_repo() {
        let mut app = filled(3, &layout(PATCH, false));
        app.repos.push(Repo {
            id: None,
            path: "/other".to_owned(),
            name: "comic".to_owned(),
            added_at: None,
            last_fetched_at: None,
            group_name: String::new(),
        });
        assert_eq!(app.repo.as_deref(), Some("/fixture"));
        let ctx = egui::Context::default();
        style(&ctx);
        let at = locate(&ctx, &mut app, "comic").expect("tab 条上没有「comic」这枚 tab");
        click_at(&ctx, &mut app, at);
        assert_eq!(app.repo.as_deref(), Some("/other"), "点了 tab 没换仓库");
    }

    /// 无头滚一滚：同一份数据、同一个 `Context`，先站住，喂进滚轮事件，再站几帧把滚动放完。
    /// 两个坑都是从 egui 源码读出来的：
    /// * `ScrollArea` 只给**指针悬停的那一块**吃滚轮（scroll_area.rs:1324），所以每帧都得有
    ///   一个落在日志带里的 `PointerMoved`；
    /// * 一次离散的滚轮事件会被 egui **摊平到后面几帧**（`wheel_state.rs` 顶部那段注释），
    ///   所以 `time` 必须往前走、还要多跑几帧，不然这一帧只放出 42pt 里的一小段。
    /// 返回「滚动前」和「滚停之后」两帧的（提交描述 → 落点 y）。
    fn scroll_log(dy: f32) -> (Vec<(String, f32)>, Vec<(String, f32)>) {
        let ctx = egui::Context::default();
        style(&ctx);
        let over_log = pos2((SIDEBAR_W + WIN_W) / 2.0, (HEADER_H + (WIN_H - STATUS_H - STAGING_H)) / 2.0);
        let hover = vec![egui::Event::PointerMoved(over_log)];
        let raw = |time: f64, events: Vec<egui::Event>| egui::RawInput {
            screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(WIN_W, WIN_H))),
            time: Some(time),
            events,
            ..Default::default()
        };
        let subjects = |out: &mut egui::FullOutput| {
            let rows: Vec<(String, f32)> = texts(out)
                .into_iter()
                .filter(|(s, _)| s.starts_with("主题"))
                .map(|(s, p)| (s, p.y))
                .collect();
            out.textures_delta.clear();
            rows
        };
        let mut app = filled(200, &[]);
        let before = subjects(&mut ctx.run_ui(raw(0.0, hover.clone()), |ui| app.shell(ui)));
        let mut after = before.clone();
        for i in 0..40 {
            let events = if i == 0 {
                vec![
                    egui::Event::PointerMoved(over_log),
                    egui::Event::MouseWheel {
                        unit: egui::MouseWheelUnit::Point,
                        delta: vec2(0.0, -dy),
                        phase: egui::TouchPhase::Move,
                        // 只认「来自滚轮」：source 换成 Trackpad 那条门禁就不吃。
                        source: egui::MouseWheelSource::Wheel,
                        modifiers: egui::Modifiers::NONE,
                    },
                ]
            } else {
                hover.clone()
            };
            // 每帧 16ms。egui 的滚轮是**按帧衰减**摊到 `smooth_scroll_delta` 里的，
            // 尾巴要几十帧才收干净：跑 12 帧时滚 52pt 只落到 51，判据会误报成「内容和位置分家」。
            after = subjects(&mut ctx.run_ui(raw(0.016 * (i as f64 + 1.0), events), |ui| app.shell(ui)));
        }
        (before, after)
    }

    /// 把嵌在 `Shape::Vec` 组里的矩形**拆出来**（带上整组的 clip）。egui 有时把几笔折成
    /// 一组发出——toast 卡片（底色+阴影一笔一笔算）就是这么画的，不拆组的话整张卡
    /// 对 `rects()`/`rounded()` 隐形（toast 两判据全红就是它）。
    fn collect_rects<'a>(shape: &'a egui::Shape, clip: Rect, into: &mut Vec<(&'a egui::epaint::RectShape, Rect)>) {
        match shape {
            egui::Shape::Rect(r) => into.push((r, clip)),
            egui::Shape::Vec(v) => {
                for s in v {
                    collect_rects(s, clip, into);
                }
            }
            _ => {}
        }
    }

    /// 这一帧画出的**所有有底色的矩形**：四块带的底色、增删行的底色都是纯色矩形。
    /// **`blur_width != 0` 的那些不算「面」**：egui 的投影（`Shadow::as_shape`）就是一条带模糊
    /// 宽的 `RectShape`，底色非透明、圆角跟着卡走——不筛掉它，`card_back` 的「面积最大那一块」
    /// 会撞上它（卡底和投影**同尺寸**，只差 offset 那 8pt，纯靠图层顺序的平局裁决赢），
    /// 「卡底是白的」那条断言就变成运气。
    fn rects(out: &egui::FullOutput) -> Vec<(Color32, Rect)> {
        let mut found = Vec::new();
        for c in &out.shapes {
            collect_rects(&c.shape, c.clip_rect, &mut found);
        }
        found
            .into_iter()
            .filter(|(r, _)| r.fill != Color32::TRANSPARENT && r.blur_width == 0.0)
            // 和 clip_rect 求交后再比：Frame 底色按「内容+边距」画，内容比面板高一丝时
            // （换字体行高会变），多出来的那条**被面板裁掉、屏幕上根本不出现**——
            // 判据只对看得见的部分负责。
            .map(|(r, clip)| (r.fill, clip.intersect(r.rect)))
            .filter(|(_, v)| v.is_positive())
            .collect()
    }

    /// 这一帧画出的**圆角矩形**（药丸那一类底色块）：底色、矩形、四个圆角。
    /// 带圆角的矩形在 egui 里仍是 `Shape::Rect`，只是 `corner_radius` 非 0——
    /// 分成两份问是因为 `rects()` 那份要把四块带的**方角**底色认出来，混进药丸就没法数了。
    fn rounded(out: &egui::FullOutput) -> Vec<(Color32, Rect, egui::CornerRadius)> {
        let mut found = Vec::new();
        for c in &out.shapes {
            collect_rects(&c.shape, c.clip_rect, &mut found);
        }
        found
            .into_iter()
            .filter(|(r, _)| r.fill != Color32::TRANSPARENT && r.corner_radius != egui::CornerRadius::ZERO && r.blur_width == 0.0)
            .map(|(r, _)| (r.fill, r.rect, r.corner_radius))
            .collect()
    }

    /// 卡背后那一块：这一帧里**面积最大**的圆角矩形，连底色一起给。
    /// 按面积取最大是量出来的——最小的确认卡也有 380×126，而卡里第二大的圆角块是那条输入框
    /// （宽卡那一档 528×30；提交卡描述那一格撑到 528×94，同档卡底 560×318 还是压它一头）；
    /// 改成按颜色取最大就会被淡入那一格乘灰，见 `settled_frame`。
    /// 投影那一笔（同尺寸、只是往下挪 8pt）**不在这儿竞争**：`rounded()` 把 `blur_width != 0` 筛掉了。
    fn card_back(out: &egui::FullOutput) -> Option<(Color32, Rect)> {
        rounded(out)
            .into_iter()
            .max_by_key(|(_, r, _)| (r.width() * r.height()) as i64)
            .map(|(fill, r, _)| (fill, r))
    }

    /// 这一帧画出的**只有描边、没有底色**的圆角矩形，连描边颜色一起给。
    /// `rects()` 和 `rounded()` 都按「底色非透明」筛，看不见空心那一枚——未勾选的方框正是空心，
    /// 它的边框有没有画出来只能问这里。
    fn stroked(out: &egui::FullOutput) -> Vec<(Color32, Rect)> {
        out.shapes
            .iter()
            .filter_map(|c| match &c.shape {
                egui::Shape::Rect(r)
                    if r.fill == Color32::TRANSPARENT
                        && r.stroke.color != Color32::TRANSPARENT
                        && r.corner_radius != egui::CornerRadius::ZERO =>
                {
                    Some((r.stroke.color, r.rect))
                }
                _ => None,
            })
            .collect()
    }

    /// 虚拟行那枚**空心环**的圆心：白底 + `RING_GREY` 灰边。提交是车道色实心点，两者一眼分得开。
    fn rings(out: &egui::FullOutput) -> Vec<Pos2> {
        out.shapes
            .iter()
            .filter_map(|c| match &c.shape {
                egui::Shape::Circle(d) if d.fill == Color32::WHITE && d.stroke.color == RING_GREY => Some(d.center),
                _ => None,
            })
            .collect()
    }

    /// 这一块文字的**落笔颜色**（第一个 section 的）。药丸那枚深藏青要白字，
    /// 颜色只能问 galley，`texts()` 给的是内容 + 位置。
    fn text_color(out: &egui::FullOutput, label: &str, y: std::ops::RangeInclusive<f32>) -> Color32 {
        out.shapes
            .iter()
            .find_map(|c| match &c.shape {
                egui::Shape::Text(t) => {
                    let r = t.galley.rect.translate(t.pos.to_vec2());
                    let in_band = t.galley.text().starts_with(label)
                        && r.center().y >= *y.start()
                        && r.center().y <= *y.end();
                    in_band.then(|| t.galley.job.sections.first().map(|s| s.format.color))
                }
                _ => None,
            })
            .flatten()
            .unwrap_or_else(|| panic!("y {y:?} 里没有以「{label}」开头的文字"))
    }

    /// 一块文字被切成的几段，连每段的底色一起给（`LayoutJob` 的 `sections`）。
    /// 词级改动那一层在形状层只有这一处看得见：底色不是画成一条 Rect，是 epaint 按
    /// `TextFormat.background` 直接铺进文字的 mesh 里，`rounded()` 捞不到。
    fn backgrounds(out: &egui::FullOutput, prefix: &str) -> Vec<(String, Color32)> {
        out.shapes
            .iter()
            .filter_map(|c| match &c.shape {
                egui::Shape::Text(t) if t.galley.text().starts_with(prefix) => Some(t),
                _ => None,
            })
            .flat_map(|t| {
                t.galley
                    .job
                    .sections
                    .iter()
                    .map(|s| (t.galley.job.text[s.byte_range.start.0..s.byte_range.end.0].to_owned(), s.format.background))
                    .collect::<Vec<_>>()
            })
            .collect()
    }

    /// 这一块文字用的**字号**。§4.1「图标按钮……图标 14px」和 §3.4 那四档层级里「字号」
    /// 这一半，在形状层都问不到别的：画出来的只有一块 galley，尺寸只能回它 `font_id.size`。
    /// 为什么字号要单独钉：§3.4 的层级是「字号 + 字重 + 灰度」三个维度，只钉后两个的话，
    /// 把提交信息从 13px 偷偷改回 12px 判据不会红——而那一档正是「正文 / 次要」的分界。
    fn text_size(out: &egui::FullOutput, label: &str, y: std::ops::RangeInclusive<f32>) -> f32 {
        out.shapes
            .iter()
            .find_map(|c| match &c.shape {
                egui::Shape::Text(t) => {
                    let r = t.galley.rect.translate(t.pos.to_vec2());
                    let in_band = t.galley.text().starts_with(label)
                        && r.center().y >= *y.start()
                        && r.center().y <= *y.end();
                    in_band.then(|| t.galley.job.sections.first().map(|s| s.format.font_id.size))
                }
                _ => None,
            })
            .flatten()
            .unwrap_or_else(|| panic!("y {y:?} 里没有以「{label}」开头的文字"))
    }

    /// 这一块文字用的**字面名**（`inter-semibold` 那类命名字族；默认字族返回 `proportional`）。
    /// §6 那条「强调改走字重、不再走更深一档的灰」要问的就是这个：只换颜色也能让
    /// `text_color` 那条绿，字面没动等于没落地。
    fn text_family(out: &egui::FullOutput, label: &str, y: std::ops::RangeInclusive<f32>) -> String {
        out.shapes
            .iter()
            .find_map(|c| match &c.shape {
                egui::Shape::Text(t) => {
                    let r = t.galley.rect.translate(t.pos.to_vec2());
                    let in_band = t.galley.text().starts_with(label)
                        && r.center().y >= *y.start()
                        && r.center().y <= *y.end();
                    in_band.then(|| {
                        t.galley.job.sections.first().map(|s| match &s.format.font_id.family {
                            // 命名字族给出的是注册时那个名字（`inter-semibold`）；四种自带
                            // 字族退成 `Proportional` 这类调试名，判据只认前者等于「没换字面」。
                            egui::FontFamily::Name(n) => n.to_string(),
                            other => format!("{other:?}"),
                        })
                    })
                }
                _ => None,
            })
            .flatten()
            .unwrap_or_else(|| panic!("y {y:?} 里没有以「{label}」开头的文字"))
    }

    /// 这一帧画出的**所有文字块**（内容 + 左上角）。行距、行序这类判据只能问它们。
    fn texts(out: &egui::FullOutput) -> Vec<(String, Pos2)> {
        out.shapes
            .iter()
            .filter_map(|c| match &c.shape {
                egui::Shape::Text(t) => Some((t.galley.text().to_owned(), t.pos)),
                _ => None,
            })
            .collect()
    }

    /// 表头那一行的 y 带。按「图表」定位——它是表头独有的词，行高一改它自己跟着走。
    /// 判据里别再抄 78/95/96 这种数字：这一批把行距从 21 改成 26，抄过数字的三条全红了。
    fn head_band(out: &egui::FullOutput) -> std::ops::RangeInclusive<f32> {
        let r = text_rect(out, "图表", 55.0..=(WIN_H - STATUS_H - STAGING_H));
        (r.center().y - LOG_HEAD_H / 2.0)..=(r.center().y + LOG_HEAD_H / 2.0)
    }

    /// 日志数据区的 y 带：表头下沿一直到暂存带上沿。
    fn rows_band(out: &egui::FullOutput) -> std::ops::RangeInclusive<f32> {
        *head_band(out).end()..=(WIN_H - STATUS_H - STAGING_H)
    }

    /// 日志数据区**四列**的左缘（图那一列画的是图元，没有文字起笔位）。
    /// `COL_INSET` 只有一个来源，判据不再各抄一份 `+8.0`——那一批改间距时，抄了常量的判据绿、
    /// 硬编码的那条恰好把旧值钉死了。
    /// 2026-10-26 起提交号那一列回来了（§2：图 48 | 提交号 66 | 提交信息 | 作者 96 | 日期 78），
    /// 所以这里从三条变四条。
    fn col_edges(min_x: f32, right: f32) -> [f32; 4] {
        [
            min_x + COL_GRAPH + COL_INSET,
            min_x + COL_GRAPH + COL_SHA + COL_INSET,
            right - COL_DATE - COL_AUTHOR + COL_INSET,
            right - COL_DATE + COL_INSET,
        ]
    }

    /// 一块文字的**绝对**矩形：`t.pos` 是偏移，`galley.rect` 是它自己的局部矩形。
    /// 判据要的是「这一格的左缘在哪」，那正是 `rect.min.x`。
    fn text_rect(out: &egui::FullOutput, label: &str, y: std::ops::RangeInclusive<f32>) -> Rect {
        all_text_rects(out, y.clone(), &[label])
            .into_iter()
            .next()
            .map(|(_, r)| r)
            .unwrap_or_else(|| panic!("y {y:?} 这条带子里没有以「{label}」开头的文字"))
    }

    /// 同 [`text_rect`]，但找不到返回 `None` 而不是 panic——「不许出现」类的判据
    /// 要的正是不存在的证据。
    fn text_rect_or_none(
        out: &egui::FullOutput,
        label: &str,
        y: std::ops::RangeInclusive<f32>,
    ) -> Option<Rect> {
        all_text_rects(out, y, &[label]).into_iter().next().map(|(_, r)| r)
    }

    /// 某条 y 带子里所有以 `prefixes` 之一开头的文字，按绘制顺序返回（文字, 绝对矩形）。
    /// **注意**：这里的矩形**没有**裁到 `clip_rect`——ScrollArea 把滚出界外的行剪掉但形状照发，
    /// 所以这一族能看到「屏幕上一个像素都没有」的文字。问「看不看得见」用 `visible_texts`。
    fn all_text_rects(
        out: &egui::FullOutput,
        y: std::ops::RangeInclusive<f32>,
        prefixes: &[&str],
    ) -> Vec<(String, Rect)> {
        out.shapes
            .iter()
            .filter_map(|c| match &c.shape {
                egui::Shape::Text(t) => {
                    let text = t.galley.text();
                    if !prefixes.iter().any(|p| text.starts_with(p)) {
                        return None;
                    }
                    let r = t.galley.rect.translate(t.pos.to_vec2());
                    (r.center().y >= *y.start() && r.center().y <= *y.end()).then(|| (text.to_owned(), r))
                }
                _ => None,
            })
            .collect()
    }

    /// **裁剪后还看得见**的文字矩形（文字, 绝对矩形），整帧。
    /// 求交叠、找「压住」必须用它：拿未裁剪的矩形扫一整帧，会把滚一半出界的文件行
    /// 当成压在提交框上（这一批第一版就是这么误判的）。完全在界外的条目直接丢掉。
    fn visible_texts(out: &egui::FullOutput) -> Vec<(String, Rect)> {
        out.shapes
            .iter()
            .filter_map(|c| match &c.shape {
                egui::Shape::Text(t) => {
                    let r = t.galley.rect.translate(t.pos.to_vec2()).intersect(c.clip_rect);
                    (!r.is_negative()).then(|| (t.galley.text().to_owned(), r))
                }
                _ => None,
            })
            .collect()
    }

    /// 有多少块文字被 `clip_rect` **切掉了一部分**（裁剪后的高比原 galley 少 1pt 以上）。
    /// 用来证明「这帧确实溢出了」——不然裁剪后的求交可能只是在比一堆屏幕外的矩形。
    fn cut_texts(out: &egui::FullOutput) -> usize {
        out.shapes
            .iter()
            .filter_map(|c| match &c.shape {
                egui::Shape::Text(t) => Some((t.galley.rect.translate(t.pos.to_vec2()), c.clip_rect)),
                _ => None,
            })
            .filter(|(r, clip)| {
                let v = r.intersect(*clip);
                // 只算**切掉一部分**的：整块都在界外的（交集是负矩形）不算溢出，
                // 那种条目 egui 直接把行裁掉了，用它当「这帧有内容放不下」的证据是假的。
                !v.is_negative() && v.height() < r.height() - 1.0
            })
            .count()
    }

    /// 找一块四边都落在 `want` ±1.5pt 内的矩形，返回它的底色。
    /// 容差 1.5 是给 egui 那条 1px 分隔线的：带与带之间画线，底色矩形让出这一像素。
    /// 失败时把整帧的矩形打出来——第一次跑挂的时候这就是现场。
    fn band(rects: &[(Color32, Rect)], want: Rect) -> Color32 {
        let near = |a: f32, b: f32| (a - b).abs() < 1.5;
        match rects.iter().find(|(_, r)| {
            near(r.min.x, want.min.x) && near(r.min.y, want.min.y) && near(r.max.x, want.max.x) && near(r.max.y, want.max.y)
        }) {
            Some((color, _)) => *color,
            None => panic!("没有这块带 {want:?}\n画出来的：{rects:?}"),
        }
    }

    /// 四块带的**底色与边界**逐条对 §2 那张示意图（`docs/DESIGN.md` §2 + 预览稿 CSS）。
    /// 名字里的「measured_reference」是上一代：那批数是从 SourceTree 截图量的。
    /// S6-2 起顶栏只有一条 46pt（旧的 52+24 两条带合并，§6 迁移表第一行），
    /// 顶栏和状态栏的底色也从"比内容区暗一格的灰"改成 `BG_WINDOW` 白 + 1px 分隔线。
    /// PROCESS 的改名对照记在 S6-2 那一节，历史台账里的旧名字不动。
    #[test]
    fn bands_match_the_design_spec() {
        let r = rects(&frame(&mut blank()));
        let bottom = WIN_H - STATUS_H;
        let staging_top = bottom - STAGING_H;
        // 顶栏：横贯顶部的一条 46pt，白底（§2「HEADER 46pt … 白底 + 下 1px 分隔线」）。
        // 字面值写在这儿，不是拿 `BG_WINDOW` 自比——把顶栏涂成别的灰也照样得红。
        assert_eq!(
            band(&r, Rect::from_min_max(pos2(0.0, 0.0), pos2(WIN_W, HEADER_H))),
            Color32::from_rgb(0xFF, 0xFF, 0xFF),
            "顶栏带（§2 BG_WINDOW）"
        );
        // 侧栏：从顶带下沿一直贯穿到状态栏顶，灰底取 §3.1 的 `BG_SIDEBAR` `#F7F8FA`
        // （旧那枚 `#F1F1F3` 是参考图量的，S6-3 起作废；这里同样写**字面值**，不比常量）。
        assert_eq!(
            band(&r, Rect::from_min_max(pos2(0.0, HEADER_H), pos2(SIDEBAR_W, bottom))),
            Color32::from_rgb(0xF7, 0xF8, 0xFA),
            "侧栏带（§3.1 BG_SIDEBAR）"
        );
        // 暂存带：侧栏右边、贴着状态栏上沿的一条 245pt；带内再切 435pt 文件表 + 差异区。
        assert_eq!(band(&r, Rect::from_min_max(pos2(SIDEBAR_W, staging_top), pos2(WIN_W, bottom))), Color32::WHITE, "暂存带");
        assert_eq!(
            band(&r, Rect::from_min_max(pos2(SIDEBAR_W, staging_top), pos2(SIDEBAR_W + FILES_W, bottom))),
            Color32::WHITE,
            "文件表"
        );
        assert_eq!(
            band(&r, Rect::from_min_max(pos2(SIDEBAR_W + FILES_W, staging_top), pos2(WIN_W, bottom))),
            Color32::WHITE,
            "差异区"
        );
        // 状态栏：贴着窗底，**也是白底**（§2「STATUS：白底 + 上 1px 分隔线」）。
        // 这一条以前断言的是灰（`TOOLBAR_BG`）——那枚 token 已经随 §6 删掉了。
        assert_eq!(
            band(&r, Rect::from_min_max(pos2(0.0, bottom), pos2(WIN_W, WIN_H))),
            Color32::from_rgb(0xFF, 0xFF, 0xFF),
            "状态栏带（§2 BG_WINDOW）"
        );
        // 日志带 = 谁都没要走的那块。
        assert_eq!(
            band(&r, Rect::from_min_max(pos2(SIDEBAR_W, HEADER_H), pos2(WIN_W, staging_top))),
            Color32::WHITE,
            "日志带"
        );
    }

    /// 反向变异的靶子：把任何一个面板从 `shell` 里摘掉，这条就该红。
    #[test]
    fn every_band_is_painted() {
        let r = rects(&frame(&mut blank()));
        assert!(r.len() > 4, "整帧只有 {} 个色块，多半是某个面板没跑", r.len());
    }

    /// 侧栏这一带的**数**本身：S6-3a 换锚时定下的十四枚，逐个对 §2/§3.4 的字面值。
    /// 下面那批帧判据问的是「画出来对不对」，这一条问的是「常量还是不是 spec 那两个数」——
    /// 缺了它，把 `SIDEBAR_W` 改成 200 只会让帧判据跟着一起挪，谁都不红。
    #[test]
    fn the_sidebar_numbers_are_the_design_md_values() {
        assert_eq!(SIDEBAR_W, 188.0, "§2 侧栏宽 188");
        assert_eq!((SIDE_INSET, SIDE_VPAD), (8, 12), "§3.5 面板内边距：横 8 竖 12");
        assert_eq!((SIDE_GROUP_X, SIDE_TEXT_X), (16.0, 24.0), "§2.1 两列：组头 8+8、子项再缩进 8");
        assert_eq!((SIDE_GROUP_H, SIDE_ROW_H), (26.0, 26.0), "§2 子项行高 26；组头 §2 没给，自拍同档");
        assert_eq!(
            (SIDE_PILL_L, SIDE_PILL_R, SIDE_PILL_RAD),
            (4.0, 184.0, 6),
            "§2 选中药丸：圆角 6（§3.5），左右各让 4 为自拍"
        );
        assert_eq!((SIDE_GROUP_FONT, SIDE_ITEM_FONT, SIDE_COUNT_FONT), (11.0, 13.0, 11.0), "§3.4 辅助 11 / 正文 13");
        assert_eq!((SIDE_DOT_X, SIDE_DOT_R), (12.0, 3.5), "§2「蓝点」没给尺寸，沿用旧档 7pt 直径");
        assert_eq!(SIDE_COUNT_X, 172.0, "计数右缘 = 面板右 188 − 16；§2 只说「右对齐」，离边多远是自拍");
        assert_eq!(BG_SIDEBAR, Color32::from_rgb(0xF7, 0xF8, 0xFA), "§3.1 BG_SIDEBAR");
        assert_eq!(SIDE_FILTER_H, 34.0, "§2 底置筛选框 26 + 上间距 8（和 §4.2 的 30 撞车，取 §2，见 DESIGN.md §7）");
    }

    /// §3.1 那批灰/蓝/差异 token 的**字面值**判据。上面各带的帧判据全是拿常量去比常量，
    /// 少了这一条就意味着：把 `TEXT_SECONDARY` 从 `#59636E` 挪成别的灰，全绿。
    #[test]
    fn the_grey_and_status_tokens_are_the_design_md_values() {
        assert_eq!(BG_WINDOW, Color32::from_rgb(0xFF, 0xFF, 0xFF), "§3.1 BG_WINDOW");
        assert_eq!(BG_SIDEBAR, Color32::from_rgb(0xF7, 0xF8, 0xFA), "§3.1 BG_SIDEBAR");
        assert_eq!(BG_HOVER, Color32::from_rgb(0xEF, 0xF1, 0xF4), "§3.1 BG_HOVER");
        assert_eq!(BG_INSET, Color32::from_rgb(0xF0, 0xF1, 0xF3), "§3.1 BG_INSET");
        assert_eq!(BORDER_SUBTLE, Color32::from_rgb(0xE5, 0xE7, 0xEB), "§3.1 BORDER_SUBTLE");
        assert_eq!(BORDER_STRONG, Color32::from_rgb(0xD0, 0xD5, 0xDD), "§3.1 BORDER_STRONG");
        assert_eq!(TEXT_PRIMARY, Color32::from_rgb(0x1F, 0x23, 0x28), "§3.1 TEXT_PRIMARY（取代 INK 38,38,38）");
        assert_eq!(TEXT_SECONDARY, Color32::from_rgb(0x59, 0x63, 0x6E), "§3.1 TEXT_SECONDARY");
        assert_eq!(TEXT_MUTED, Color32::from_rgb(0x8B, 0x94, 0x9E), "§3.1 TEXT_MUTED");
        assert_eq!(ACCENT, Color32::from_rgb(0x09, 0x69, 0xDA), "§3.1 ACCENT");
        assert_eq!(ACCENT_SOFT, Color32::from_rgb(0xE8, 0xF1, 0xFD), "§3.1 ACCENT_SOFT");
        assert_eq!(ACCENT_LINE, Color32::from_rgb(0xB9, 0xD6, 0xF9), "§3.1 ACCENT_LINE");
        assert_eq!(ACCENT_INK, Color32::from_rgb(0x05, 0x50, 0xAE), "§3.1 ACCENT_INK");
        assert_eq!(
            (ADD_BG, ADD_FG, DEL_BG, DEL_FG),
            (
                Color32::from_rgb(0xE6, 0xF4, 0xEA),
                Color32::from_rgb(0x1A, 0x7F, 0x37),
                Color32::from_rgb(0xFC, 0xEB, 0xEA),
                Color32::from_rgb(0xCF, 0x22, 0x2E),
            ),
            "§3.1 差异两行"
        );
    }

    /// §3.2 六枚状态色块 + 见方 12 + 圆角 3 的字面值。旧的三枚（琥珀/玫瑰/紫）是参考图量的，
    /// `badge_of` 里「没量到就落灰底」那一条出口已经跟着 `BADGE_NONE` 一起删了——所以这里
    /// 必须六枚全钉：少钉一枚，就等于让那一枚重新变成"没人看着的自拍值"。
    #[test]
    fn the_status_badges_are_the_design_md_six_colors() {
        assert_eq!(
            (BADGE_MOD, BADGE_ADD, BADGE_DEL),
            (
                Color32::from_rgb(0xD2, 0x99, 0x22),
                Color32::from_rgb(0x1A, 0x7F, 0x37),
                Color32::from_rgb(0xCF, 0x22, 0x2E),
            ),
            "§3.2 修改/新增/删除"
        );
        assert_eq!(
            (BADGE_REN, BADGE_UNK, BADGE_CONF),
            (
                Color32::from_rgb(0x82, 0x50, 0xDF),
                Color32::from_rgb(0x6E, 0x76, 0x81),
                Color32::from_rgb(0xFB, 0x85, 0x00),
            ),
            "§3.2 重命名/未跟踪/冲突"
        );
        assert_eq!((BADGE_S, BADGE_R), (12.0, 3.0), "§3.2 见方 12（旧 14 作废）、§3.5 圆角 3");
    }

    /// 差异区那格文件标题带换锚到 §3.1：底色就是 `BG_INSET`（那张表的「用途」列明写了
    /// 「输入底、**hunk 头**、虚拟行」），旧那枚从参考图上量的 `(236,236,236)` 作废。
    /// 高 30、色块离带左缘 8 **spec 没给**，仍是自拍，留在 §7 的欠账里——所以这一条钉的是
    /// 「底色跟着 token」+「那两位没静默漂移」，不是「三位都来自 spec」。
    /// 反向变异实测：`DIFF_HEAD_BG` 换回 `from_rgb(236,236,236)` → 红在本条第一句；
    /// `app.rs` 那两处 `rect_filled(.., DIFF_HEAD_BG)` 改成 `BG_HOVER` → 红在
    /// `the_staging_band_is_two_panes_wide_at_the_spec_numbers` 和
    /// `the_diff_header_is_a_grey_band_with_the_status_badge`（本条只钉常量，画出来的那一遍由那两条接手）。
    #[test]
    fn the_diff_head_band_is_on_the_spec_inset_grey() {
        assert_eq!(
            DIFF_HEAD_BG, BG_INSET,
            "§3.1 把 hunk 头归在 `BG_INSET` 的用途里，差异区不该再用自己的灰"
        );
        assert_eq!(
            DIFF_HEAD_BG,
            Color32::from_rgb(0xF0, 0xF1, 0xF3),
            "`BG_INSET` 本身也不是 §3.1 那枚 `#F0F1F3` 了"
        );
        assert_eq!(
            (DIFF_HEAD_H, DIFF_HEAD_PAD),
            (30.0, 8.0),
            "这两位 spec 没给、还从参考图来；要动就连着 §7 一起动"
        );
    }

    /// 侧栏那一栏里的一块文字（含它的落笔颜色/字号/字族）。`text_color` 那几个只按 y 带筛，
    /// 而「main」「3」这些词在顶栏、状态栏、日志里也有，所以这里 **x 也要筛**：
    /// 左缘落在 `SIDEBAR_W` 里面、y 在顶栏和状态栏之间才算侧栏的。
    /// 字族按 `text_family` 同一套退路：命名字族给出注册名（`inter-medium`），
    /// 其余打成调试名（`Proportional`），判据只认前者等于「真换了字面」。
    fn side_galley(out: &egui::FullOutput, label: &str) -> (Color32, f32, String, Rect) {
        out.shapes
            .iter()
            .find_map(|c| match &c.shape {
                egui::Shape::Text(t) => {
                    let r = t.galley.rect.translate(t.pos.to_vec2());
                    let hit = t.galley.text().starts_with(label)
                        && r.min.x < SIDEBAR_W
                        && r.center().y > HEADER_H
                        && r.center().y < WIN_H - STATUS_H;
                    hit.then(|| {
                        let s = t.galley.job.sections.first().expect("galley 没有 section");
                        let family = match &s.format.font_id.family {
                            egui::FontFamily::Name(n) => n.to_string(),
                            other => format!("{other:?}"),
                        };
                        (s.format.color, s.format.font_id.size, family, r)
                    })
                }
                _ => None,
            })
            .unwrap_or_else(|| panic!("侧栏里没有「{label}」"))
    }

    /// 分组头右边那枚计数：和标题同一行、右缘最接近 `SIDE_COUNT_X` 的一块文字。
    /// 按**右缘**找而不是按内容找：计数就是 "0"/"1"/"2"，按内容筛会把行号、徽标数字全捞进来。
    /// 返回 `(颜色, 字号, 文字, 矩形)`——第三个是**内容**，和 `side_galley` 的位置不同：
    /// 这一条要拿它对上"这一组有几条"，字族反而没人问。
    fn side_count(out: &egui::FullOutput, cy: f32) -> (Color32, f32, String, Rect) {
        let mut best: Option<(f32, (Color32, f32, String, Rect))> = None;
        for c in &out.shapes {
            if let egui::Shape::Text(t) = &c.shape {
                let r = t.galley.rect.translate(t.pos.to_vec2());
                if r.min.x >= SIDEBAR_W || (r.center().y - cy).abs() > 6.0 {
                    continue;
                }
                let d = (r.max.x - SIDE_COUNT_X).abs();
                if d < 1.0 && best.as_ref().map_or(true, |(b, _)| d < *b) {
                    let s = t.galley.job.sections.first().expect("galley 没有 section");
                    best = Some((d, (s.format.color, s.format.font_id.size, t.galley.text().to_owned(), r)));
                }
            }
        }
        best.unwrap_or_else(|| panic!("侧栏 y={cy} 那一行右缘 {SIDE_COUNT_X} 上没有计数")).1
    }

    /// 分组头左边的**空槽**（x < `SIDE_GROUP_X`）里有没有"有形状的墨"——圆、线段、带描边的方框。
    /// §2 明写分组头**无图标**，也没有折叠三角。填充矩形（药丸）不算，那种只出现在子项行。
    fn gutter_ink(out: &egui::FullOutput, cy: f32) -> usize {
        let hit = |_x0: f32, x1: f32, y0: f32, y1: f32| {
            x1 <= SIDE_GROUP_X + 0.01 && y0 >= cy - 12.0 && y1 <= cy + 12.0
        };
        out.shapes
            .iter()
            .filter(|c| match &c.shape {
                egui::Shape::Circle(d) => hit(d.center.x - d.radius, d.center.x + d.radius, d.center.y - d.radius, d.center.y + d.radius),
                egui::Shape::LineSegment { points, .. } => hit(
                    points[0].x.min(points[1].x),
                    points[0].x.max(points[1].x),
                    points[0].y.min(points[1].y),
                    points[0].y.max(points[1].y),
                ),
                egui::Shape::Rect(q) => q.stroke.width > 0.0 && hit(q.rect.min.x, q.rect.max.x, q.rect.min.y, q.rect.max.y),
                _ => false,
            })
            .count()
    }

    /// 侧栏的两列：**分组头起在 16、子项起在 24**（§2.1 的 8 内边距 + 8 缩进）。
    /// 旧判据是「九条标签全起在同一列 x=41」——那是参考图量的，§2 换成了两列网格。
    #[test]
    fn the_sidebar_texts_sit_on_the_8_16_grid() {
        let out = frame(&mut loaded());
        for label in ["工作区", "分支", "标签", "远端", "已贮藏"] {
            assert_eq!(side_galley(&out, label).3.min.x, SIDE_GROUP_X, "「{label}」是分组头，该起在 16");
        }
        for label in ["文件状态", "历史", "main"] {
            assert_eq!(side_galley(&out, label).3.min.x, SIDE_TEXT_X, "「{label}」是子项，该起在 24");
        }
    }

    /// §2/§3.4 的两档字级与配色：分组头 11px `TEXT_SECONDARY`、子项 13px `TEXT_PRIMARY`。
    #[test]
    fn the_sidebar_font_ranks_are_the_spec_two_steps() {
        let out = frame(&mut loaded());
        for label in ["工作区", "分支", "标签", "远端", "已贮藏"] {
            let (color, size, _, _) = side_galley(&out, label);
            assert_eq!((size, color), (11.0, Color32::from_rgb(0x59, 0x63, 0x6E)), "分组头「{label}」不是 §3.4 的 11px 次要档");
        }
        for label in ["文件状态", "历史", "main"] {
            let (color, size, _, _) = side_galley(&out, label);
            assert_eq!((size, color), (13.0, Color32::from_rgb(0x1F, 0x23, 0x28)), "子项「{label}」不是 §3.4 的 13px 正文档");
        }
    }

    /// §2 分组头右边那枚计数：11px `TEXT_MUTED`（比组头再淡一档，颜色自拍）、右缘贴 172，
    /// **报的是这一组有几条**。夹具里给「标签」塞两条，那一档就得写 2——
    /// 写死一个数的实现对这条杀不死（假绿一族「只验一半」）。
    #[test]
    fn the_sidebar_group_headers_carry_a_right_aligned_count() {
        let mut app = loaded();
        // 夹具默认 1 分支 / 0 标签 / 0 远端 / 0 贮藏：全是 0 和 1，分不清"数出来的"和"写死的"。
        let oid = "0".repeat(40);
        app.snap.as_mut().unwrap().tags = vec![
            Tag { name: "v1.0".to_owned(), target: oid.clone(), annotated: false },
            Tag { name: "v1.1".to_owned(), target: oid, annotated: false },
        ];
        let out = frame(&mut app);
        for (title, want) in [("工作区", "3"), ("分支", "1"), ("标签", "2")] {
            let row = side_galley(&out, title).3;
            let (color, size, text, rect) = side_count(&out, row.center().y);
            assert_eq!(text.trim(), want, "「{title}」那组的计数写了「{text}」，应该是 {want} 条");
            assert_eq!((size, color), (11.0, Color32::from_rgb(0x8B, 0x94, 0x9E)), "计数不是 11px 辅助档");
            assert!((rect.max.x - SIDE_COUNT_X).abs() < 1.0, "计数右缘 {:+.1}，§2 说的右对齐落在 {SIDE_COUNT_X}", rect.max.x);
        }
    }

    /// §2：分组头**无图标**（也没有折叠三角）。上一批这条是反的——"每个分类都带一枚图标"，
    /// 图标是照着参考图那五枚线描画的；换锚之后 spec 明写不要，那批线描整个删掉。
    #[test]
    fn the_sidebar_group_headers_are_iconless_and_triangleless() {
        let out = frame(&mut loaded());
        for label in ["工作区", "分支", "标签", "远端", "已贮藏"] {
            let cy = side_galley(&out, label).3.center().y;
            assert_eq!(gutter_ink(&out, cy), 0, "「{label}」左边那格还有墨：§2 的分组头无图标、无折叠三角");
        }
    }

    /// 行距：**分组头 26 + 子项 26**（§2）。这里抄的是字面量而不是常量——上一批 M2 抓到过
    /// 「拿常量和自己比」：把 26 改成别的，比常量的那条照样绿，只有钉死数字的才会红。
    /// 分支→标签中间只有一条 `main`，所以差 52 = 26 + 26；标签→远端之间没有子项，差 26。
    #[test]
    fn the_sidebar_rows_step_by_26pt() {
        let out = frame(&mut loaded());
        let c = |l: &str| side_galley(&out, l).3.center().y;
        let near = |a: f32, b: f32| (a - b).abs() < 0.6;
        assert!(near(c("远端") - c("标签"), 26.0), "标签→远端 = {}，§2 的行高是 26", c("远端") - c("标签"));
        assert!(near(c("已贮藏") - c("远端"), 26.0), "远端→已贮藏 = {}，§2 的行高是 26", c("已贮藏") - c("远端"));
        assert!(near(c("标签") - c("分支"), 52.0), "分支→标签中间只有一条 main 子项，应该是 52：实际 {}", c("标签") - c("分支"));
    }

    /// §2 的选中态：子项选中时铺一枚**浅蓝**药丸（`ACCENT_SOFT`、圆角 6、x 4..184、高 = 行高 26），
    /// 罩在选中的那一条上。旧的那枚是灰色 `#CCD0CD`、x 10..129.5、圆角 5——参考图量的，作废。
    #[test]
    fn the_selected_sidebar_row_wears_the_accent_pill() {
        let out = frame(&mut loaded());
        let pills: Vec<_> = rounded(&out)
            .into_iter()
            .filter(|(fill, rect, _)| *fill == Color32::from_rgb(0xE8, 0xF1, 0xFD) && rect.max.x <= SIDEBAR_W + 0.5)
            .collect();
        assert_eq!(pills.len(), 1, "侧栏里该只有一枚浅蓝药丸（选中的那一条）：{pills:?}");
        let (_, rect, radius) = pills[0];
        assert_eq!((rect.min.x, rect.max.x), (SIDE_PILL_L, SIDE_PILL_R), "药丸左右缘不是 4..184");
        assert_eq!(rect.height(), SIDE_ROW_H, "药丸高 {}，应该等于 §2 的子项行高 26", rect.height());
        assert_eq!(radius.nw, SIDE_PILL_RAD, "§3.5 行/药丸的圆角是 6");
        let row = side_galley(&out, "文件状态").3;
        assert!((rect.center().y - row.center().y).abs() < 0.6, "药丸没罩住选中的那一条");
    }

    /// §2「底置筛选输入框 26pt」——**画出来**的那一格高 26、并贴着侧栏下沿。
    /// `the_sidebar_numbers_are_the_design_md_values` 钉的是 `SIDE_FILTER_H = 8 + 26` 这个数，
    /// 这一条钉的是"预算扣完真摆出一个 26 高的框"。两句都不许只靠自己：
    /// 反向变异实测（2026-10-25）——把 `app.rs` 那句 `SIDE_FILTER_H - SIDE_FILTER_GAP` 的减法去掉
    /// 只有这一条红（框成 34 高，常量还是 34，数字判据照样绿）；
    /// 把 `SIDE_FILTER_H` 里那个 26 改成 24 则**两条一起红**（这里的 26 也是字面量，不跟常量走）。
    #[test]
    fn the_sidebar_filter_box_is_26_tall_and_sits_at_the_bottom() {
        let out = frame(&mut loaded());
        let boxes: Vec<Rect> = out
            .shapes
            .iter()
            .filter_map(|c| match &c.shape {
                egui::Shape::Rect(r) if r.rect.max.x <= SIDEBAR_W && r.rect.min.y > WIN_H - STATUS_H - 60.0 => Some(r.rect),
                _ => None,
            })
            .collect();
        assert_eq!(boxes.len(), 1, "侧栏最底下应该只有一格输入框：{boxes:?}");
        let b = boxes[0];
        assert_eq!(b.height(), 26.0, "§2 的底置筛选框高 26（实测 {}", b.height());
        assert!(
            (WIN_H - STATUS_H - SIDE_VPAD as f32 - b.max.y).abs() < 0.6,
            "框没贴在侧栏下沿的内边距上：底 {} 而窗口内边距该落在 {}",
            b.max.y,
            WIN_H - STATUS_H - SIDE_VPAD as f32
        );
    }

    /// §2「当前分支 = 蓝点 + 中黑字」：点画在文字列左边的空槽（x=12）、走主色 `ACCENT`，
    /// 文字用真字重 `inter-medium`。旧实现画的是 (36,93,184) 那颗参考图蓝、而且和灰色药丸
    /// 同时出现（选中=当前混成一档），现在两件事拆开：药丸跟选中走，蓝点跟当前分支走。
    #[test]
    fn the_current_branch_wears_the_accent_dot_and_medium_ink() {
        let out = frame(&mut loaded());
        let (_, _, family, row) = side_galley(&out, "main");
        assert_eq!(family, "inter-medium", "当前分支没走 §2 的「中黑字」（真字重 medium）");
        let dots: Vec<Pos2> = out
            .shapes
            .iter()
            .filter_map(|c| match &c.shape {
                egui::Shape::Circle(d) if d.fill == Color32::from_rgb(0x09, 0x69, 0xDA) => Some(d.center),
                _ => None,
            })
            .collect();
        assert!(
            dots.iter().any(|p| (p.x - SIDE_DOT_X).abs() < 0.01 && (p.y - row.center().y).abs() < 0.6),
            "当前分支前面没有落在 x={SIDE_DOT_X} 的主色圆点：{dots:?}"
        );
        // 非当前的子项行（「历史」）不许也长出蓝点：一个值两条出口只验一半是假绿。
        let other = side_galley(&out, "历史").3;
        assert!(!dots.iter().any(|p| (p.y - other.center().y).abs() < 0.6), "「历史」那一行也画了蓝点");
        // 字重同一条路：反向变异实测——把 `side_row` 里那句 `if current` 拆掉、给每一行都上
        // `medium`，上面「main 是 inter-medium」照样绿（它只验了一条出口）。这一条补上另一半。
        let (_, _, other_family, _) = side_galley(&out, "历史");
        assert_ne!(other_family, "inter-medium", "「历史」不是当前分支也中了中黑字：字重没按「当前」分流");
    }

    /// 提示（`note`）现在是底部 toast：悬在状态栏上方、水平居中、8 秒自己消失。
    /// 以前它挤在 tab 条右端的 240pt 定格里，长提示被截断（判据随之改写）。
    #[test]
    fn the_note_shows_as_a_toast_above_the_status_bar() {
        let mut app = loaded();
        app.note = Some("egui 版还没接：搜索面板（SourceTree 是带作用域条的独立面板）".to_owned());
        // toast 挂在 `Order::Foreground`，而全新 Context 的第一遍不画那一层（见 `warm`）；
        // 另外 Area 要几帧才把尺寸/位置收敛（第一遍只量尺寸，落位在下一帧），无头里时间
        // 不走，收敛只能靠多跑几遍。
        let ctx = warm(&mut app);
        for _ in 0..3 {
            let _ = ctx.run_ui(raw_input(Vec::new()), |ui| app.shell(ui));
        }
        let mut out = ctx.run_ui(raw_input(Vec::new()), |ui| app.shell(ui));
        out.textures_delta.clear();
        // 卡片底缘贴着「状态栏顶 - 8pt」那条线，水平居中。找圆角矩形：内容区那些白带
        // 底缘都不到这里，只有 toast 悬在这个高度。（底色带 Area 的淡入透明度，
        // 无头时间停在 0 永远到不了纯白，所以只认位置和宽度。）
        let want_bottom = WIN_H - STATUS_H - 8.0;
        let all = rounded(&out);
        let card = all
            .iter()
            .find(|(_, r, _)| {
                (r.max.y - want_bottom).abs() < 1.5
                    && (r.center().x - WIN_W / 2.0).abs() < 2.0
                    && r.width() > 100.0
            })
            .unwrap_or_else(|| panic!("状态栏上方没有 toast 卡片：{all:#?}"));
        assert!(card.1.width() <= 544.0, "toast 卡片超宽：{}", card.1.width());
        // 文字真的在卡片里。
        let t = text_rect(&out, "egui 版还没接", (want_bottom - 40.0)..=want_bottom);
        assert!(card.1.contains(t.center()), "toast 文字跑出了卡片 {t:?}");
    }

    /// toast 的三段生命周期：出现 → 点 × 立刻关 → 不点也活不过 8 秒。
    #[test]
    fn the_toast_closes_on_click_and_fades_after_eight_seconds() {
        let mut app = loaded();
        app.note = Some("egui 版还没接：搜索面板".to_owned());
        // 点击 × 的位置：卡片右端那枚 20×20。先量出来再按下抬起。
        // 量卡片和点卡片必须共用同一个 Context：toast 在 Foreground 层，换 Context 就等于
        // 那一层从没画过（见 `warm`），点击会落到空气里。Area 还要几帧才落位。
        let ctx = warm(&mut app);
        for _ in 0..3 {
            let _ = ctx.run_ui(raw_input(Vec::new()), |ui| app.shell(ui));
        }
        let mut out = ctx.run_ui(raw_input(Vec::new()), |ui| app.shell(ui));
        out.textures_delta.clear();
        let want_bottom = WIN_H - STATUS_H - 8.0;
        let card = rounded(&out)
            .iter()
            .find(|(_, r, _)| {
                (r.max.y - want_bottom).abs() < 1.5
                    && r.center().x > WIN_W / 2.0 - 200.0
                    && r.width() > 100.0
            })
            .expect("toast 没出现")
            .1;
        let close_at = pos2(card.max.x - 16.0, card.center().y);
        click_at(&ctx, &mut app, close_at);
        assert!(app.note.is_none(), "点了 × 提示还在");
        // 再来一条，不点它：8 秒后必须自己消失。
        app.note = Some("第二条提示".to_owned());
        app.note_at = None;
        let _ = frame_at_time(&mut app, 0.0);
        assert!(app.note.is_some(), "toast 没出现");
        let _ = frame_at_time(&mut app, 8.5);
        assert!(app.note.is_none(), "8 秒了 toast 还赖着");
    }

    /// 状态栏贴着窗底横贯整窗；暂存带、文件表、日志带的整体底边都因为让出这 24pt
    /// 而上移。这条把「谁在窗底」钉死。
    #[test]
    fn the_status_bar_bands_the_bottom_edge() {
        // §2「STATUS **24pt**，横贯整窗」——S6-5 落地的这一档。旧注释说"等 S6-5"，现在等了。
        // 24 也是 §2 那条地板公式对得上的前提：`46 + 84 + 240 + 24 = 394`（`MIN_H` 那条判据）。
        assert_eq!(STATUS_H, 24.0, "状态栏高度取 §2 的 24（不是按行节奏凑的 26）");
        let out = frame(&mut blank());
        let bottom = WIN_H - STATUS_H;
        // 白底（§2「STATUS：白底 + 上 1px 分隔线」）。以前这里是 `TOOLBAR_BG` 那枚灰。
        assert_eq!(
            band(&rects(&out), Rect::from_min_max(pos2(0.0, bottom), pos2(WIN_W, WIN_H))),
            Color32::from_rgb(0xFF, 0xFF, 0xFF),
            "状态栏带（§2 BG_WINDOW）"
        );
        let staging_top = bottom - STAGING_H;
        assert_eq!(
            band(&rects(&out), Rect::from_min_max(pos2(SIDEBAR_W, staging_top), pos2(WIN_W, bottom))),
            Color32::WHITE,
            "暂存带底边让出了状态栏"
        );
    }

    /// 版本号常驻状态栏最右：读的是 `Cargo.toml` 那一份（`ui::VERSION`），
    /// 空态（没开仓库）也必须在——它和包名、release 标签是同一个字符串。
    #[test]
    fn the_status_bar_shows_the_package_version() {
        let band = (WIN_H - STATUS_H)..=WIN_H;
        let want = format!("v{}", crate::ui::VERSION);
        for (name, mut app) in [("有仓库", loaded()), ("空态", blank())] {
            let out = frame(&mut app);
            let r = text_rect(&out, &want, band.clone());
            assert!(
                r.max.x > WIN_W - 40.0,
                "{name}状态栏里版本号没贴右缘：{}（找的是「{want}」）",
                r.max.x
            );
        }
    }

    /// 状态栏的内容：分支名 + 有上游才有的 ↑↓ + 仓库路径。
    /// 契约第②条变体：**没有上游时绝不出现 ↑0 ↓0**——比「不显示全零」更严，
    /// 连个位数都不许冒出来骗人。
    #[test]
    fn the_status_bar_names_the_branch_and_counts() {
        let out = frame(&mut loaded());
        let band = (WIN_H - STATUS_H)..=WIN_H;
        let branch = text_rect(&out, "main", band.clone());
        assert!(branch.min.x < SIDEBAR_W + 20.0, "分支名没贴左：{}", branch.min.x);
        let up = text_rect(&out, "↑2", band.clone());
        assert!(up.min.x > branch.max.x, "↑2 没跟在分支名后面");
        assert!(text_rect_or_none(&out, "↓0", band.clone()).is_none(), "落后 0 不许显示 ↓0");
        assert!(text_rect_or_none(&out, "↑0", band).is_none(), "超前 0 不许显示 ↑0");
    }

    /// 状态栏的字级只有**一档**：§2「STATUS 24pt：… 11px 灰字」，而 §3.4 的用途列
    /// （「分组头、**状态栏**、药丸、占位、行号」）和 §3.1 `TEXT_MUTED` 的用途列
    /// （「占位、辅助、**状态栏**」）各自把这一档点名给了状态栏。
    /// 旧代码是三档：分支名/↑↓ 12px `TEXT_PRIMARY`、路径 11.5px、灰字用的还不是 token。
    /// 判据问的是**带子里的每一块字**，不是一处样本——分支、`↑2`、右边路径全得是 11 + `TEXT_MUTED`。
    /// 唯一的例外是分离 HEAD 那格「回到 main」：§3.1 把 `ACCENT` 的用途写成「链接、主按钮、焦点」，
    /// 它是这条带子里唯一可点的一段（见 §7「STATUS 在分离 HEAD 时写什么」那行），
    /// 所以它跟着带子的**字号**、跟 `ACCENT` 的**颜色**。——这条判据跑的是 `loaded()`，带子里
    /// **没有**那一格，所以「例外」目前只是代码里的形状，没被这条判据认过（记 PROCESS 台账）。
    /// 反向变异实测：分支那段换回 `TEXT_PRIMARY` → 红在「main」；换回 12px → 也红在「main」
    /// （循环里一 assert 就 panic，`↑2` 那一格不再被问）；只把右边路径换成 11.5 → 红在「/fixture」。
    /// 三处杀得掉各自是因为三处是三个字面量，不是靠某一条蒙中全部。
    #[test]
    fn the_status_bar_is_one_tier_of_muted_eleven_pointer_text() {
        let out = frame(&mut loaded());
        let band = (WIN_H - STATUS_H)..=WIN_H;
        let mut n = 0;
        for c in &out.shapes {
            if let egui::Shape::Text(t) = &c.shape {
                let r = t.galley.rect.translate(t.pos.to_vec2());
                if !band.contains(&r.center().y) {
                    continue;
                }
                let s = t.galley.job.sections.first().expect("galley 没有 section");
                assert_eq!(
                    s.format.font_id.size,
                    11.0,
                    "状态栏「{}」不是 §2 的 11px：{}",
                    t.galley.text(),
                    s.format.font_id.size
                );
                assert_eq!(
                    s.format.color, TEXT_MUTED,
                    "状态栏「{}」不是 §3.1 那枚给状态栏的灰字",
                    t.galley.text()
                );
                n += 1;
            }
        }
        assert!(n >= 3, "状态栏带子里只认到 {n} 块字：分支、↑2、右边路径至少该有这三块");
    }

    /// §2「STAGING 带 **240pt**：文件表 **330pt** │ 差异区」这一条把两个数钉在**画出来的带子**上，
    /// 不钉常量——钉常量的判据遇上「把 `FILES_W` 从 330 改回 435、同时把所有引用它的判据一起改」
    /// 那种改动谁也红不了。认的是差异区顶上那条灰带：它的**左缘 = 侧栏 188 + 文件表 330 = 518**，
    /// 它的**顶 = 窗底 545 − 状态栏 24 − 暂存带 240 = 281**（带的上沿再加面板那 2pt 内边距）。
    /// 反向变异实测：`STAGING_H` 240→245 红在顶边（差 5pt），`FILES_W` 330→435 红在左缘（差 105pt）。
    #[test]
    fn the_staging_band_is_two_panes_wide_at_the_spec_numbers() {
        let mut app = loaded();
        app.file = Some("src/loose.rs".to_owned());
        app.patch_label = "未暂存 · src/loose.rs".to_owned();
        let out = frame(&mut app);
        let head = rects(&out)
            .into_iter()
            .filter(|(c, _)| *c == DIFF_HEAD_BG)
            .map(|(_, r)| r)
            .find(|r| r.max.x > WIN_W - 2.0 && r.height() == DIFF_HEAD_H)
            .expect("差异区顶上那条灰带没进帧");
        assert_eq!(head.min.x, SIDEBAR_W + 330.0, "文件表那一栏不是 §2 的 330pt：差异带从左 {} 起", head.min.x);
        assert!(
            (head.min.y - (WIN_H - 24.0 - 240.0 + 2.0)).abs() < 1.5,
            "暂存带顶边不在「窗底 − 状态栏 24 − 带 240」那一档，实测 {}",
            head.min.y
        );
        // 状态栏那 24pt 真的让出来了：带的下沿正好压在状态栏上缘。
        let bottom = rects(&out)
            .into_iter()
            .filter(|(c, _)| *c == Color32::WHITE)
            .map(|(_, r)| r)
            .filter(|r| r.min.x >= SIDEBAR_W && r.max.x >= WIN_W - 2.0)
            .fold(f32::NEG_INFINITY, |m, r| m.max(r.max.y));
        assert!((bottom - (WIN_H - 24.0)).abs() < 1.5, "白底带一直铺到 {}，没在状态栏 24pt 前收住", bottom);
    }

    /// §3.2 那六枚状态色块，**每一枚都得在帧里真画出来**。
    /// 以前只有 `the_status_badges_are_the_design_md_six_colors` 钉**常量**的颜色：把 `badge_of`
    /// 里 `Deleted` 那一支换成 `(BADGE_UNK, "D")`，六枚常量一个字没动、全套判据照样绿——
    /// 而用户看到的是删除的文件顶着一枚灰块。这条按状态各认一次，认的是**画出来的东西**：
    /// 该颜色的 12×12、圆角 3 的色块，落在自己那一行的图标档（有方框那一栏 47、
    /// 没方框那一栏 8），块里那颗字母是 **11px 白字**（§3.2 那一列的三个条件一次问全）。
    /// 六个状态分六帧跑：一帧里塞六行会把列表撑出 `ScrollArea` 的裁剪框，而
    /// `put_left` 里的子 `Ui` 整块不可见时 egui **根本不落字**（S6-4 那条 `FILE_ROW_H` 的教训），
    /// 到时候"没画出来"和"被裁掉了"分不清。
    /// 反向变异实测：`Deleted` 那支换成 `BADGE_UNK` → 红在删除那一行；`Renamed` 换成 `BADGE_MOD`
    /// → 红在改名那一行；`Unmerged` 那支换成灰 → 红在冲突那一行（连没方框那档的 x=8 一起认到）。
    /// 字母字号 11.0→12.0 → 红，但红在**第一帧**（`mod.rs`）就中止了：循环里一 assert 就 panic，
    /// 后面五帧不再跑。说"六行全红"是吹的，实际只看到一条——判据成立，别把它当覆盖面。
    #[test]
    fn every_file_state_badge_is_drawn_in_its_row() {
        let one = |path: &str, st: ChangeStatus, conflict: bool| FileStatus {
            path: path.to_owned(),
            old_path: None,
            index_status: if conflict { ChangeStatus::Unmerged } else { ChangeStatus::Unknown },
            worktree_status: if conflict { ChangeStatus::Unmerged } else { st },
            staged: false,
        };
        // (状态, 文件名, 该出现的颜色, 该出现的字母)。字母与颜色都出自 §3.2 那张表。
        let cases = [
            (ChangeStatus::Modified, "s/mod.rs", BADGE_MOD, "M"),
            (ChangeStatus::Added, "s/add.rs", BADGE_ADD, "A"),
            (ChangeStatus::Deleted, "s/del.rs", BADGE_DEL, "D"),
            (ChangeStatus::Renamed, "s/ren.rs", BADGE_REN, "R"),
            (ChangeStatus::Untracked, "s/new.rs", BADGE_UNK, "?"),
            (ChangeStatus::Unmerged, "s/con.rs", BADGE_CONF, "!"),
        ];
        let mut seen = Vec::new();
        for (st, path, color, letter) in cases {
            let conflict = st == ChangeStatus::Unmerged;
            let mut app = filled(1, &[]);
            app.snap.as_mut().unwrap().status.files = vec![one(path, st, conflict)];
            let out = frame(&mut app);
            let band = (WIN_H - STATUS_H - STAGING_H)..=(WIN_H - STATUS_H);
            let row = text_rect(&out, path, band.clone());
            // 没方框那一栏（冲突、以及某条提交的改动列表）色块顶到 +8，有方框的走图标档 +47。
            let want_x = if conflict { 8.0 } else { 47.0 };
            let badge = rounded(&out)
                .into_iter()
                .filter(|(c, _, _)| *c == color)
                .map(|(_, r, rad)| (r, rad))
                .find(|(r, _)| {
                    (r.width() - 12.0).abs() < 0.6
                        && (r.height() - 12.0).abs() < 0.6
                        && (r.min.x - (SIDEBAR_W + want_x)).abs() < 1.5
                        && (r.center().y - row.center().y).abs() < 1.5
                })
                .unwrap_or_else(|| {
                    panic!("「{path}」（{letter}）这一行没画出 §3.2 那枚 12×12 的色块（颜色 {color:?}、离面板左缘 {want_x}）")
                });
            assert_eq!(badge.1.nw, 3, "「{path}」的色块圆角不是 §3.5 的 3");
            // 块里那颗字母：**白**、**11px**、中心落在色块里。
            // 比的是**中心**而不是 `badge.contains(t.pos)`：11 号字的行盒实测 14~16pt，
            // 比 12 见方的色块还高，`Align2::CENTER_CENTER` 算出的 `t.pos`（galley 左上角）
            // 会落在色块**上沿外面**一两个像素——按 contains 判等于永远判不中。
            let glyph = out.shapes.iter().find_map(|c| match &c.shape {
                egui::Shape::Text(t) if t.galley.text() == letter => {
                    let r = t.galley.rect.translate(t.pos.to_vec2());
                    if (r.center() - badge.0.center()).length() >= 3.0 {
                        return None;
                    }
                    t.galley.job.sections.first().map(|s| (s.format.color, s.format.font_id.size))
                }
                _ => None,
            });
            assert_eq!(
                glyph,
                Some((Color32::WHITE, 11.0)),
                "「{path}」色块里那颗 {letter:?} 不是 §3.2 的白字 11px：{glyph:?}"
            );
            seen.push(letter);
        }
        assert_eq!(seen, vec!["M", "A", "D", "R", "?", "!"], "六枚状态一枚都没跑全");
    }

    /// 差异区顶上那格：参考图那条灰带 (236,236,236) 已换锚成 §3.1 的 `BG_INSET`
    /// （见 `the_diff_head_band_is_on_the_spec_inset_grey`），里面「状态色块 + 加粗、靠左的文件名」。
    /// 「靠左」是用户 2026-10-20 特别点过的一条，所以这条问的不是「有没有那块文字」，
    /// 而是**文字左缘贴没贴着色块右缘**——把名字改回居中，这条必红。
    #[test]
    fn the_diff_header_is_a_grey_band_with_the_status_badge() {
        let mut app = loaded();
        app.file = Some("src/loose.rs".to_owned());
        app.patch_label = "未暂存 · src/loose.rs".to_owned();
        let out = frame(&mut app);
        let near = |a: f32, b: f32| (a - b).abs() < 1.5;
        let (left, top) = (SIDEBAR_W + FILES_W, WIN_H - STATUS_H - STAGING_H);
        let head = rects(&out)
            .into_iter()
            .filter(|(c, _)| *c == DIFF_HEAD_BG)
            .map(|(_, r)| r)
            .find(|r| near(r.min.x, left) && near(r.max.x, WIN_W) && r.height() == DIFF_HEAD_H && near(r.min.y, top + 2.0))
            .unwrap_or_else(|| panic!("差异区顶上没那条灰带：左 {} 右 {} 顶 {} 高 {DIFF_HEAD_H}", left, WIN_W, top + 2.0));
        let badge = rounded(&out)
            .into_iter()
            .filter(|(c, _, _)| *c == BADGE_MOD)
            .map(|(_, r, _)| r)
            .find(|r| head.contains_rect(*r) && near(r.width(), 12.0) && near(r.height(), 12.0))
            .expect("灰带里没有那枚状态色块（§3.2：12×12，改动那枚是琥珀底）");
        assert!(
            near(badge.min.x - head.min.x, DIFF_HEAD_PAD),
            "色块离带左缘 {}pt，参考图两张都是 {DIFF_HEAD_PAD}",
            badge.min.x - head.min.x
        );
        let label = text_rect(&out, "未暂存 · src/loose.rs", head.min.y..=head.max.y);
        assert!(
            label.min.x - badge.max.x < 12.0,
            "文件名没贴着色块：左缘 {}，色块右缘 {}",
            label.min.x,
            badge.max.x
        );
        assert!(label.max.x <= head.max.x + 0.01, "文件名溢出灰带：右缘 {}", label.max.x);
        // 预览稿 `.dp`（差异区顶上那条）取 `--text-secondary`，不是正文黑、也不是旧那枚近黑。
        assert_eq!(
            text_color(&out, "未暂存 · src/loose.rs", head.min.y..=head.max.y),
            Color32::from_rgb(0x59, 0x63, 0x6E),
            "灰带里的文件名不是 §3.1 那枚次要灰"
        );
    }

    /// hunk 头在人眼里是「块 1： 行 8-11（新 8-12）」，不是 `@@ -8,4 +8,5 @@`。这条钉两件事：
    /// 整帧**没有** git 原始的那串（翻译只许写在 `layout` 一处，删掉它这条就红），
    /// 以及两侧区间各自按 `start,count` 算（旧 8,4 → 8-11，新 8,5 → 8-12；把 count 当末行号就是 8-4/8-5）。
    #[test]
    fn a_hunk_row_reads_as_a_block_number_and_line_range() {
        let out = frame(&mut loaded());
        let t = texts(&out);
        let hit = t.iter().find(|(s, _)| s.contains("块 1： 行 8-11（新 8-12）"));
        assert!(
            hit.is_some(),
            "hunk 行没翻译成「块 N： 行 A-B（新 C-D）」：{:?}",
            t.iter().map(|(s, _)| s).filter(|s| s.contains("行") || s.contains("@@")).collect::<Vec<_>>()
        );
        assert!(t.iter().all(|(s, _)| !s.contains("@@")), "帧里还留着原始的 @@ 头");
        // §3.1 把 hunk 头的文字记在**辅助**那一档（预览稿 `.hk` 同色）。以前这条只问内容、
        // 不问颜色：反向变异实测把 `src/ui/app.rs` 那句 `.color(TEXT_MUTED)` 换成 `TEXT_PRIMARY`，
        // 全量 156 条全绿。历史面板那一格的颜色由
        // `the_file_history_lists_the_commits_that_touched_the_file` 钉，这里钉主差异区这一格。
        // `texts()` 给的是落笔点（左上），band 往下多留一行高，免得把行中心算漏。
        let y = hit.unwrap().1.y;
        assert_eq!(
            text_color(&out, "块 1", (y - 2.0)..=(y + DIFF_ROW_H)),
            Color32::from_rgb(0x8B, 0x94, 0x9E),
            "hunk 头的文字没走 §3.1 的辅助档"
        );
    }

    /// 差异区**一行 git 文件头都不许有**。参考图 `sourcetree-4.2.19-repo-window.png`：
    /// 文件名那条灰带（`BG_INSET`，S6-5 前是量出来的 (236,236,236)）止于 y=368pt，y=368..396 直接就是 hunk 那条带
    /// (240,244,241) —— 中间一行 `diff --git`/`index`/`---`/`+++` 都没有。
    ///
    /// 反向变异：把 `layout` 里那句 `continue` 删掉。`+++ b/src/loose.rs` 首字节是 `+`、
    /// `--- a/…` 是 `-`，两条会被当成真的增/删行画出来（还带行号），第一行也就不是「块 1」了。
    /// 所以这条**不吃 `META` 那份名单**：把名单清空它照样红 —— 名单是筛的理由，落点是结果。
    ///
    /// 「commit / Author: / Date: / 提交说明」那四行是 `git show` 自己塞的，不是我们排的，
    /// 判据因此在核心层（`gitx::git` 的 `commit_patch_carries_no_log_header`，
    /// 用真临时仓库跑真 git）。
    #[test]
    fn the_diff_pane_starts_at_the_first_hunk() {
        let out = frame(&mut loaded());
        let top = WIN_H - STATUS_H - STAGING_H + DIFF_HEAD_H;
        let mut rows: Vec<(String, Rect)> = visible_texts(&out)
            .into_iter()
            // 空串是**行号那两格**为 hunk 行画的（那一行没有旧/新行号，画的是空文本），
            // 它和 hunk 文字同一条 y，不排掉就会顶到第一格上（实测 y 都是 334，空串先出）。
            // 会漏进正文的文件头每一行都带字（`--- a/…`、`+++ b/…`、`index …`），排掉空的不会放水。
            .filter(|(s, _)| !s.is_empty())
            .filter(|(_, r)| r.min.x > SIDEBAR_W + FILES_W && r.min.y >= top - 0.5)
            .collect();
        assert!(rows.len() > 4, "差异区这一帧没画出正文：{rows:?}");
        rows.sort_by(|a, b| a.1.min.y.total_cmp(&b.1.min.y));
        assert!(
            rows[0].0.contains("块 1"),
            "差异区第一行是 {:?}，不是 hunk 头 —— git 的文件头又画回来了",
            rows[0].0
        );
        let leaks: Vec<&String> = rows.iter().map(|(s, _)| s).filter(|s| s.starts_with("+++ ") || s.starts_with("--- ") || s.starts_with("index ") || s.starts_with("diff ")).collect();
        assert!(leaks.is_empty(), "文件头混进正文：{leaks:?}");
    }

    /// 词级改动只标**真正改掉的那几个字**：`+` 变 `-` 就只加深那一个字符，
    /// 整行其余部分仍是浅底。这一格是 omnidiff 那类工具的核心卖点（“paints only the
    /// parts that changed”）。
    ///
    /// 同时钉两件事：配对是 `layout` 里按「删一段 + 加一段」顺序做的；
    /// 行首那个 `+`/`-` 不进词对齐（把前缀算进去，整行会从第 0 字节开始变色）。
    #[test]
    fn a_paired_line_marks_only_the_words_that_changed() {
        const P: &str = "--- a/a.rs\n+++ b/a.rs\n@@ -1,1 +1,1 @@ fn parse\n-let x = a + b;\n+let x = a - b;\n";
        let mut app = filled(1, &layout(P, false));
        let out = frame(&mut app);
        // 块头带上了 git 给的最近函数：只报行号的话，人还得自己去找这是哪个函数。
        let t = texts(&out);
        assert!(
            t.iter().any(|(s, _)| s.contains("块 1： 行 1-1 · fn parse")),
            "块头没带函数名：{:?}",
            t.iter().map(|(s, _)| s).filter(|s| s.contains('块')).collect::<Vec<_>>()
        );

        let add = backgrounds(&out, "+let x");
        let hot: Vec<&(String, Color32)> = add.iter().filter(|(_, bg)| *bg != Color32::TRANSPARENT).collect();
        assert_eq!(hot.len(), 1, "加行上该只有一处深底：{add:?}");
        assert_eq!(hot[0].0, "-", "加深的不是改掉的那个字符：{hot:?}");
        assert_eq!(hot[0].1, ADD_MARK, "加行的深底不是 §3.1 的增色档");

        let del = backgrounds(&out, "-let x");
        let hot: Vec<&(String, Color32)> = del.iter().filter(|(_, bg)| *bg != Color32::TRANSPARENT).collect();
        assert_eq!(hot.len(), 1, "删行上该只有一处深底：{del:?}");
        assert_eq!(hot[0].0, "+", "加深的不是改掉的那个字符：{hot:?}");
        assert_eq!(hot[0].1, DEL_MARK, "删行的深底不是 §3.1 的删色档");
    }

    /// 词对齐本身：公共头尾剥掉、中文按字符边界、只改缩进不算改字。
    #[test]
    fn changed_spans_strips_the_shared_head_and_tail() {
        let (d, a) = changed_spans("let x = a + b;", "let x = a - b;");
        assert_eq!(d, vec![(10, 11)], "删侧标的不是那个运算符");
        assert_eq!(a, vec![(10, 11)], "加侧标的不是那个运算符");

        let (d, a) = changed_spans("名称 = \"甲\"", "名称 = \"乙\"");
        assert_eq!(&"名称 = \"甲\""[d[0].0..d[0].1], "甲", "中文被切在字符中间或标错");
        assert_eq!(&"名称 = \"乙\""[a[0].0..a[0].1], "乙", "中文被切在字符中间或标错");
        assert_eq!((d.len(), a.len()), (1, 1), "一整句只改一个字，该各只有一段");

        // 一行几乎整行都换了：不标词——深底是给「只动几个字」看的。
        let (d, a) = line_marks("fn alpha() {", "struct Beta;");
        assert!(d.is_empty() && a.is_empty(), "整行换掉还标词：{d:?} {a:?}");

        // 缩进变宽：删侧一个字节都没少（空），加侧只标那两格空白。
        let (d, a) = changed_spans("foo()", "foo(  )");
        assert!(d.is_empty(), "删侧没有少东西却也标了：{d:?}");
        assert_eq!(a, vec![(4, 6)], "加侧标的不是那两格空白：{a:?}");
    }

    /// 词级标记**算一次就存住**：切词 + 排 LCS 是补丁级的事，不该跟着滚动每帧重来。
    ///
    /// 判据用一只假值当探针：先往缓存里塞一条明显不对的 `(0,1)`，再画一帧。
    /// 如果帧里又现算一遍，假值会被真值盖掉（`-let x` 的真值是第 11 字节）；
    /// 画出来的字底也会跟着假值走——第一格 `-` 被加深，那才是「用的是缓存」。
    /// 换补丁之后缓存必须整份作废，不然新补丁的第 n 行会顶着旧补丁的标记。
    #[test]
    fn word_marks_are_cached_until_the_patch_changes() {
        const P: &str = "--- a/a.rs\n+++ b/a.rs\n@@ -1,1 +1,1 @@\n-let x = a + b;\n+let x = a - b;\n";
        let mut app = filled(1, &layout(P, false));
        // 1 = 删行（0 是块头）。
        app.diff_marks.borrow_mut().insert(1, std::sync::Arc::from(vec![(0usize, 1usize)]));
        let out = frame(&mut app);
        let probe = app.diff_marks.borrow().get(&1).cloned().expect("缓存里的探针没了");
        assert_eq!(probe.as_ref(), &[(0, 1)], "画一帧就把已经算好的标记重算了");
        let del = backgrounds(&out, "-let x");
        let hot: Vec<&(String, Color32)> = del.iter().filter(|(_, bg)| *bg != Color32::TRANSPARENT).collect();
        assert_eq!(hot.len(), 1, "没按缓存画：{del:?}");
        assert_eq!(hot[0].0, "-", "没按缓存画（加深的不是探针指的那一格）：{hot:?}");

        // 换一份补丁：缓存整份作废。
        const Q: &str = "--- a/b.rs\n+++ b/b.rs\n@@ -1,1 +1,1 @@\n-fn a() {}\n+fn b() {}\n";
        let q = layout(Q, false);
        let cols = q.iter().map(|l| columns(&l.text)).max().unwrap_or(0);
        app.set_patch(q, "b.rs".to_owned(), cols);
        assert!(app.diff_marks.borrow().is_empty(), "换了补丁，旧词级标记还留着");
    }

    /// 一段「删 k 行 + 加 m 行」按顺序配对，配到短的为止；离开这一段（上下文/块头）就断开。
    #[test]
    fn deleted_and_added_rows_are_paired_in_order_within_a_block() {
        const P: &str = "@@ -1,3 +1,2 @@\n-a\n-b\n+A\n+B\n c\n";
        let rows = layout(P, false);
        // 0 = 块头，1..=2 删，3..=4 加，5 上下文。
        assert_eq!(rows[1].pair, Some(3));
        assert_eq!(rows[3].pair, Some(1));
        assert_eq!(rows[2].pair, Some(4));
        assert_eq!(rows[5].pair, None, "上下文行不该有配对的另一行");

        const ONE: &str = "@@ -1,1 +1,1 @@\n-a\n+A\n";
        let rows = layout(ONE, false);
        assert_eq!(rows[1].pair, Some(2));
        assert_eq!(rows[2].pair, Some(1));
    }

    /// 同一句话的另一半：**新旧等长时不许带「（新 …）」**。
    /// 参考图那句就是光秃秃的「块 1： 行 569-575」，多带一段就成了我们自己的排版。
    /// 只测不等长那条的话，把 `if` 写成永远走 else 也照样绿——所以两条都得在。
    #[test]
    fn an_equal_length_hunk_reads_as_a_single_range() {
        // 与 `PATCH` 只差 hunk 头：删一行、加一行，新旧都是 4 行。
        const EVEN: &str = "--- a/src/loose.rs\n+++ b/src/loose.rs\n@@ -8,4 +8,4 @@\n 上下文甲\n-删掉的一行\n+加上的一行\n 上下文乙\n 上下文丙\n";
        let t = texts(&frame(&mut filled(3, &layout(EVEN, false))));
        let hit = t.iter().find(|(s, _)| s.contains("块 1： 行 8-11"));
        assert!(hit.is_some(), "等长的块没照参考图写成单区间：{:?}", t.iter().map(|(s, _)| s).filter(|s| s.contains("行")).collect::<Vec<_>>());
        let said = &hit.unwrap().0;
        assert!(!said.contains("（新"), "等长还多带一句新行号：{said}");
    }

    /// hunk 头那一行的右端钉着两枚小按钮（参考图 x 977..1032、1041..1096，带右缘 1105）。
    /// 断的是**尺寸与落点**，不只是「字在不在」：这两枚是差异区唯一的写操作入口，
    /// 排歪一点就压到正文，或者干脆掉到裁剪框外面（上一批的提交框就是这么丢的）。
    ///
    /// 这儿一律写**字面量**，不引用 `HUNK_BTN_*` 常量：引用常量就成了「常量比自己」——
    /// 把 `HUNK_BTN_W` 从 55 改成 60，画的那头和断的那头一起挪，判据永远绿。
    /// 第一版就是这么绿的（改宽试验没红），常量的出处交给
    /// `the_hunk_button_constants_are_the_measured_reference_numbers` 去钉。
    #[test]
    fn the_hunk_row_has_two_measured_buttons_at_the_right() {
        let mut app = loaded();
        app.target = Some(Target::Working { staged: false, path: Some("src/loose.rs".to_owned()), untracked: false });
        let out = frame(&mut app);
        let near = |a: f32, b: f32| (a - b).abs() < 1.5;
        // 先找到那一行本身（底色带），再问带里的两枚按钮。
        // S6-5 把文件标题带也换成 `BG_INSET` 之后，**只按颜色筛会捞到那条 30pt 的标题带**
        // （它画得更早，`find` 拿到的就是它，里面那两枚圆角是搜索框不是按钮——一条假绿）。
        // 所以再钉一层高度：hunk 行是 15pt，字面量，理由同上。
        let row = rects(&out)
            .into_iter()
            .filter(|(c, _)| *c == Color32::from_rgb(0xF0, 0xF1, 0xF3))
            .map(|(_, r)| r)
            .find(|r| r.min.x > SIDEBAR_W + FILES_W - 1.0 && r.height() == 15.0)
            .expect("差异区里没有 hunk 头那一条带");
        let btns: Vec<Rect> = rounded(&out)
            .into_iter()
            .filter(|(_, r, _)| row.contains_rect(*r) && near(r.height(), 15.0))
            .map(|(_, r, _)| r)
            .collect();
        assert_eq!(btns.len(), 2, "hunk 行右端该有两枚按钮，找到 {btns:?}");
        let (a, b) = (btns[0].min.x.min(btns[1].min.x), btns[0].max.x.max(btns[1].max.x));
        for r in &btns {
            assert!(near(r.width(), 55.0), "按钮宽 {}，参考图两枚都是 55", r.width());
        }
        assert!(near(b - a, 2.0 * 55.0 + 9.0), "两枚加中间间隔合起来 {}，参考图是 {}", b - a, 2.0 * 55.0 + 9.0);
        assert!(near(btns[0].max.x.max(btns[1].max.x), row.max.x - 9.0), "按钮没贴到带的右缘（差 9pt 那一格）");
        // 文案：未暂存那格是「暂存区块 / 放弃区块」。
        let t = texts(&out);
        for want in ["暂存区块", "放弃区块"] {
            let hit = t.iter().find(|(s, _)| s.contains(want)).unwrap_or_else(|| panic!("按钮上没有「{want}」：{:?}", t.iter().map(|(s, _)| s).collect::<Vec<_>>()));
            assert!(hit.1.y >= row.min.y - 1.0 && hit.1.y <= row.max.y, "「{want}」没落在 hunk 那一行里：{}", hit.1);
        }
    }

    /// 上面那条用的字面量，得有个地方钉住它们是**量来 / 规定**的数——否则改常量把画的那头挪走，
    /// 只有几何判据红，没人知道「本来该是多少」。hunk 按钮那几枚还是参考图量的
    /// （§2 只说「命中 28pt」，那一档跟着差异带落地时再换）；`BG_INSET` 这枚现在归 DESIGN.md §3.1。
    #[test]
    fn the_hunk_button_constants_are_the_measured_reference_numbers() {
        assert_eq!((HUNK_BTN_W, HUNK_BTN_H), (55.0, 15.0), "参考图那两枚按钮 55×15");
        assert_eq!((HUNK_BTN_GAP, HUNK_BTN_EDGE), (9.0, 9.0), "两枚之间 9pt、离带右缘 9pt");
        assert_eq!(HUNK_BTN_STROKE, Color32::from_rgb(228, 232, 229), "1pt 描边");
        assert_eq!(HUNK_BTN_FG, Color32::from_rgb(109, 110, 109), "按钮上的灰字");
        assert_eq!(BG_INSET, Color32::from_rgb(240, 241, 243), "hunk 头那条带的底色（§3.1 BG_INSET）");
    }

    /// 已暂存那一格只有「取消暂存区块」，**没有**「放弃区块」：索引里的东西不会被这一格丢掉。
    /// 某条提交的差异换成**另一枚**「回滚区块」：它不动索引也不动历史，只把那一块反打回工作区。
    /// 问的是**整组文案**而不是「有没有某个词」——「取消暂存区块」里含着「暂存区块」，
    /// 逐词 `contains` 的写法会把这一条判据自己骗过去（第一版就是这么假绿了一次）。
    #[test]
    fn the_buttons_follow_which_pane_the_diff_is() {
        let labels = |app: &mut Gitx| {
            let mut v: Vec<String> = texts(&frame(app))
                .into_iter()
                .map(|(s, _)| s)
                .filter(|s| s.contains("区块"))
                .collect();
            v.sort();
            v
        };
        let unstaged = {
            let mut a = loaded();
            a.target = Some(Target::Working { staged: false, path: Some("src/loose.rs".to_owned()), untracked: false });
            labels(&mut a)
        };
        assert_eq!(unstaged, ["放弃区块", "暂存区块"], "未暂存那格该是这两枚，多一枚少一枚都算错");
        let staged = {
            let mut a = loaded();
            a.target = Some(Target::Working { staged: true, path: Some("src/loose.rs".to_owned()), untracked: false });
            labels(&mut a)
        };
        assert_eq!(staged, ["取消暂存区块"], "已暂存那格的按钮组不对");
        let commit = {
            let mut a = loaded();
            a.target = Some(Target::Commit { oid: "0".repeat(40), path: Some("src/loose.rs".to_owned()) });
            labels(&mut a)
        };
        assert_eq!(commit, ["回滚区块"], "某条提交那一格该是这一枚（它不落提交、只反打回工作区）");
        for (what, t) in [
            ("贮藏的差异", Target::Stash { oid: "0".repeat(40), path: Some("src/loose.rs".to_owned()) }),
            ("整份差异（没有单一文件）", Target::Working { staged: false, path: None, untracked: false }),
            ("未跟踪文件", Target::Working { staged: false, path: Some("src/loose.rs".to_owned()), untracked: true }),
        ] {
            let mut a = loaded();
            a.target = Some(t);
            assert!(labels(&mut a).is_empty(), "{what}里冒出了区块按钮：{:?}", labels(&mut a));
        }
    }

    /// 当前文件那一行铺一条灰带（参考图选中行是灰的，不是蓝的——焦点蓝留给目视那批）。
    /// 「没有当前文件时一帧都不该有这条带」也在同一条里问：不这么钉的话，
    /// 把 `current` 判断删掉——每行都涂灰——判据照样绿。
    #[test]
    fn the_current_file_row_gets_the_grey_band() {
        let none = rects(&frame(&mut loaded()));
        assert!(
            none.iter().all(|(c, _)| *c != PICK_BG),
            "没选中任何文件，文件表里却冒出了灰带"
        );

        let mut app = loaded();
        app.file = Some("src/loose.rs".to_owned());
        let out = frame(&mut app);
        let bands: Vec<Rect> = rects(&out)
            .into_iter()
            .filter(|(c, _)| *c == PICK_BG)
            .map(|(_, r)| r)
            .collect();
        assert_eq!(bands.len(), 1, "当前文件行该只铺一条灰带：{bands:?}");
        let band = bands[0];
        // **字面量 24**，引 `FILE_ROW_H` 就成了常量比自己（改常量两边一起挪，判据永不变红）。
        // 24 的出处是 §2「STAGING 带：文件表 330pt：**行高 24**」——注意这里**不是** `ROW_H`：
        // `ROW_H` 28 是日志行距（§2「表头 28 + 行 28 × N」），S6-4 换它的时候曾把文件行一起
        // 顶高，最后一条文件行被挤出 `ScrollArea` 的可见框、egui 根本不落字（灰带还在、文件名没了）。
        assert_eq!(band.height(), 24.0, "灰带不是整整一行高");
        assert!(band.min.x >= SIDEBAR_W && band.max.x <= SIDEBAR_W + FILES_W, "灰带不在文件表那一栏里：{band:?}");
        let label = text_rect(&out, "src/loose.rs", (WIN_H - STATUS_H - STAGING_H)..=(WIN_H - STATUS_H));
        assert!((label.center().y - band.center().y).abs() < 1.0, "灰带没套在文件名那一行上：带 {:.1}、字 {:.1}", band.center().y, label.center().y);
        assert!(label.min.x >= band.min.x, "文件名跑到灰带左边去了");
    }

    /// 文件行那三列画在哪儿，断的是**画出来的位置**，字面量写死在这儿（引 `CHK_*`/`ICON_X`/
    /// `NAME_X` 就成了常量比自己，改常量两边一起挪、判据永不变红——上一批 `HUNK_BTN_W` 就是这么假绿的）。
    /// 25 / 47 / 68 是参考图实测（面板左缘 141 起算，方框 x 165、图标 x 188、名字 x 208.5），
    /// 出处与取整记在 `the_file_row_columns_are_the_reference_offsets`。
    ///
    /// 文件行**按文件名那一格找**，不按 x 找：没有方框那一栏的色块现在挪到了 +8，
    /// 和分类行的全选框同列，用 x 分列分不出谁是谁。
    #[test]
    fn the_file_row_columns_are_where_the_reference_puts_them() {
        let out = frame(&mut loaded());
        let near = |a: f32, b: f32| (a - b).abs() < 1.5;
        let squares: Vec<(Color32, Rect)> = rounded(&out)
            .into_iter()
            .filter(|(_, r, _)| {
                (r.width() - r.height()).abs() < 1.0
                    && r.width() > 11.5
                    && r.width() < 15.0
                    && r.min.x > SIDEBAR_W
                    && r.min.x < SIDEBAR_W + FILES_W
            })
            .map(|(c, r, _)| (c, r))
            .collect();
        let mut blanks = 0usize;
        for path in ["src/staged.rs", "src/loose.rs", "notes.md"] {
            let name = text_rect(&out, path, (WIN_H - STATUS_H - STAGING_H)..=(WIN_H - STATUS_H));
            let row: Vec<&(Color32, Rect)> = squares
                .iter()
                .filter(|(_, r)| (r.center().y - name.center().y).abs() < 1.0)
                .collect();
            assert!(!row.is_empty(), "「{path}」这一行左边没有方框：{squares:?}");
            // 这一行该有一枚方框（§2 的 13）+ 一枚状态色块（§3.2 的 12pt），两枚尺寸不同档，
            // 但都落在 11.5..15 这一筛里，所以只能按 x 分档问。
            let at = |x: f32| row.iter().any(|(_, r)| near(r.min.x - SIDEBAR_W, x));
            assert!(at(25.0), "「{path}」的方框不在离面板左缘 25 这一档（参考图 x 165）：{row:?}");
            assert!(at(47.0), "「{path}」的状态图标不在离面板左缘 47 这一档（参考图 x 188）：{row:?}");
            assert_eq!(row.len(), 2, "「{path}」一行画了 {} 枚方框大小的东西，应该是方框 + 图标两枚", row.len());
            assert!(
                near(name.min.x - SIDEBAR_W, 68.0),
                "「{path}」离面板左缘 {}，参考图是 68（x 208.5 取整）",
                name.min.x - SIDEBAR_W
            );
            if row.iter().any(|(c, _)| *c == Color32::WHITE) {
                blanks += 1;
            }
        }
        // 未勾选的两枚（未暂存 + 未跟踪）必须是白底，勾上的那枚必须是参考图那枚蓝。
        assert_eq!(blanks, 2, "未暂存与未跟踪那两行的方框该是白底：{squares:?}");
        let blues: Vec<&Color32> = squares.iter().map(|(c, _)| c).filter(|c| **c == CHK_BLUE).collect();
        assert_eq!(blues.len(), 2, "两枚勾上（已暂存分类标题 + src/staged.rs）：找到 {blues:?}");
        assert_eq!(blues[0], &Color32::from_rgb(71, 141, 247), "勾上的方框不是参考图那枚蓝");
    }

    /// 分类标题那一行的方框：钉「标题行有一枚、离面板左缘 8、文字在它右边 7pt」。
    /// 按**标题文字那一格的 y** 去认（文件行的方框在 +25，本可用 x 分列，
    /// 但按行认对布局改动更钝感）。把 `CHK_HEAD_X` 挪走只会红这一条，
    /// 把 `CHK_ROW_X`/`ICON_X`/`NAME_X` 挪走红的是上面那条。
    #[test]
    fn the_section_box_sits_in_its_own_column() {
        let out = frame(&mut loaded());
        let near = |a: f32, b: f32| (a - b).abs() < 1.5;
        // 方框那一档**单独收到 ±0.6**：上面那枚 `near` 的容差是 ±1.5，拿它认方框的话
        // `CHK_S` 从 13 改成 12（§3.2 状态色块那一档！）照样被认成方框，判据就成了摆设。
        // ±0.6 的窗口是 12.4..13.6：装得下 13 的框，装不下 12 的色块、也装不下 15 的药丸。
        let box_side = |s: f32| (s - 13.0).abs() < 0.6;
        let squares: Vec<Rect> = rounded(&out)
            .into_iter()
            .map(|(_, r, _)| r)
            .filter(|r| box_side(r.width()) && box_side(r.height()) && r.min.x > SIDEBAR_W && r.min.x < SIDEBAR_W + FILES_W)
            .collect();
        for title in ["已暂存文件", "未暂存文件"] {
            let t = text_rect(&out, title, (WIN_H - STATUS_H - STAGING_H)..=(WIN_H - STATUS_H));
            let row: Vec<&Rect> = squares.iter().filter(|r| (r.center().y - t.center().y).abs() < 1.0).collect();
            assert_eq!(row.len(), 1, "「{title}」这一行找到 {} 枚方框，分类标题只该有一枚全选框", row.len());
            assert!(near(row[0].min.x - SIDEBAR_W, 8.0), "「{title}」的方框离面板左缘 {}，要的是 8（和文件行齐平）", row[0].min.x - SIDEBAR_W);
            assert!(t.min.x > row[0].max.x, "「{title}」的文字压到方框左边去了");
            assert!(near(t.min.x - row[0].max.x, 7.0), "标签离方框 {}，参考图是 7", t.min.x - row[0].max.x);
        }
    }

    /// 未勾选那几枚方框必须有**一圈描边**：白底铺在白面板上，没边框等于没画，用户无从知道能点。
    /// 上面两条只认底色（`rounded()` 按「底色非透明」筛），删掉 `check_box` 里 `rect_stroke`
    /// 那行它们照样绿，所以描边单独问一次。
    ///
    /// 描边的**颜色**以前问不到（`rects()`/`rounded()` 只看 `fill`）。DESIGN.md §3.1 给了
    /// 「控件描边」这一档之后就能问了：`stroked()` 连颜色一起返回，下面按中心点配对来问。
    /// 反向变异两条：删掉 `rect_stroke` 那行 = 第一圈断言红；把它的颜色换成别的灰 =
    /// 第二条红（旧写法换颜色全绿，那是一处登记过的假绿）。
    #[test]
    fn an_unchecked_box_has_a_border_and_a_checked_one_does_not() {
        let out = frame(&mut loaded());
        let near = |a: f32, b: f32| (a - b).abs() < 1.5;
        let is_box = |r: &Rect| near(r.width(), CHK_S) && near(r.height(), CHK_S);
        let in_pane = |r: &Rect| r.min.x > SIDEBAR_W && r.min.x < SIDEBAR_W + FILES_W;
        let filled = |c: Color32| -> Vec<Rect> {
            rounded(&out)
                .into_iter()
                .filter(|(col, r, _)| *col == c && is_box(r) && in_pane(r))
                .map(|(_, r, _)| r)
                .collect()
        };
        let borders: Vec<(Color32, Rect)> = stroked(&out)
            .into_iter()
            .filter(|(_, r)| is_box(r) && in_pane(r))
            .collect();
        let (white, blue) = (filled(Color32::WHITE), filled(CHK_BLUE));
        assert_eq!((white.len(), blue.len()), (3, 2), "这一帧该有三枚未勾选（未暂存分类标题 + 两行文件）和两枚勾上（已暂存分类标题 + 一行文件）的方框");
        for w in &white {
            assert!(
                borders.iter().any(|(_, b)| (b.center() - w.center()).length() < 1.0),
                "{w:?} 这枚白方框没有描边，铺在白面板上等于没画"
            );
        }
        for b in &blue {
            assert!(
                !borders.iter().any(|(_, s)| (s.center() - b.center()).length() < 1.0),
                "{b:?} 这枚勾上的方框是实心的，参考图没有边框"
            );
        }
        // §3.1「输入框 / 按钮 / 未勾选方框的描边」= `BORDER_STRONG` #D0D5DD，字面值写在这儿。
        let edge = Color32::from_rgb(0xD0, 0xD5, 0xDD);
        assert_eq!(borders.len(), white.len(), "方框描边的枚数和白底方框对不上：{borders:?}");
        for (c, r) in &borders {
            assert_eq!(*c, edge, "{r:?} 那枚未勾选方框的描边不是 §3.1 那一档");
        }
    }

    /// 上面那条用的字面量，出处钉在这儿。参考图实测是 **8 / 24 / 47 / 67.5**
    /// （面板左缘 141 起算：方框 x 149、165，图标 x 188，名字 x 208.5），取整为 8 / 25 / 47 / 68。
    /// 中间有一批各减 8 又各减 9，这一批改回参考图（缘由见常量那条的注释）。
    /// 断言右侧写成 `24.0 + 1.0` 这样的**字面量算式**：把取整改成别的（比如 `- 1.0`）就会红，
    /// 而它不吃 `CHK_ROW_X` 本身。
    #[test]
    fn the_file_row_columns_are_the_reference_offsets() {
        assert_eq!(CHK_S, 13.0, "§2「圆角勾选框 13pt」。参考图量到 13.5，差的那半像素归 §7");
        assert_eq!(CHK_HEAD_X, 8.0, "分类行的方框照参考图（x 149 → 离面板左缘 8）");
        assert_eq!((CHK_ROW_X, ICON_X, NAME_X), (24.0 + 1.0, 47.0, 67.5 + 0.5), "文件行三档 = 参考图取整（方框 165、图标 188、名字 208.5）");
        assert_eq!(CHK_BLUE, Color32::from_rgb(71, 141, 247), "勾上的方框中心色");
    }

    /// 某条提交的改动列表**没有方框**（早就落库了，勾不动索引），所以那一档不能照留空位。
    /// 用户 2026-10-21 的原话：「勾选的 box 没了，但是没有移动位置」。
    /// 断的是**画出来的位置**（28 是字面量，= 8 + §2 的 13 号方框 + 7，和分类标题那一列同一个数），不吃 `NO_BOX_*` 常量。
    /// 反向变异：把 `file_row` 里那句 `if check.is_some()` 的两个分支写成一样（= 不回收），
    /// 这一条两行都红；把色块那一档单独改回 `ICON_X`（只收文字）也只红这一条。
    #[test]
    fn a_commit_file_row_collapses_the_missing_box_column() {
        let mut app = commit_list();
        let out = frame(&mut app);
        let near = |a: f32, b: f32| (a - b).abs() < 1.5;
        let band = (WIN_H - STATUS_H - STAGING_H)..=(WIN_H - STATUS_H);
        for path in ["src/changed.rs", "docs/added.md"] {
            let name = text_rect(&out, path, band.clone());
            assert!(
                near(name.min.x - SIDEBAR_W, 28.0),
                "「{path}」离面板左缘 {}，没有方框那一栏该收到 28（= 8 + 13 + 7，和分类标题同列）",
                name.min.x - SIDEBAR_W
            );
            // 这一行只该有一枚方块大的东西：**状态色块**（§3.2 的 12pt），在方框那一档（+8）。
            let squares: Vec<(Color32, Rect)> = rounded(&out)
                .into_iter()
                .filter(|(_, r, _)| {
                    (r.width() - r.height()).abs() < 1.0
                        && r.width() > 11.5
                        && r.width() < 15.0
                        && r.min.x > SIDEBAR_W
                        && r.min.x < SIDEBAR_W + FILES_W
                        && (r.center().y - name.center().y).abs() < 1.0
                })
                .map(|(c, r, _)| (c, r))
                .collect();
            assert_eq!(squares.len(), 1, "「{path}」一行找到 {squares:?}，只该有一枚状态色块（方框没了就别再占一格）");
            let (fill, rect) = &squares[0];
            assert!(near(rect.min.x - SIDEBAR_W, 8.0), "状态色块离面板左缘 {}，方框收掉后它顶到 +8", rect.min.x - SIDEBAR_W);
            assert!(*fill != Color32::WHITE && *fill != CHK_BLUE, "{rect:?} 这枚是方框的配色，说明方框还画着");
        }
    }

    /// 窗口缩到**地板尺寸**时，不许有任何两块看得见的文字互相压着。
    /// **它守的是"地板窗口不撞字"，不守 `MIN_W` 这个数**——2026-10-25 实测：`MIN_W` 降到 800
    /// 这一条还是绿的，760 才红（旧顶栏带中文标签时是 765 撞；S6-2 换成 §4.1 的 28pt 纯图标之后
    /// 让出了约 40pt 的空档）。所以 860 由 `the_header_numbers_are_the_design_md_values` 的
    /// 字面值钉，这一条只负责"地板那一帧是干净的"。别把这两条的职责混着写。
    #[test]
    fn no_visible_text_overlaps_at_the_smallest_allowed_window() {
        let mut app = many_unstaged(24);
        // 先确认这一帧**真的溢出了**：地板尺寸上有滚出界外的文件行和差异行。没有的话，
        // 下面这个求交只是在比一堆根本不在屏幕上的矩形，绿得没有意义。
        let tight = frame_at(&mut app, MIN_W, MIN_H);
        assert!(cut_texts(&tight) > 0, "地板尺寸那一帧一块被剪掉的文字都没有：内容没溢出，探针失效");
        for (w, h) in [(MIN_W, MIN_H), (MIN_W, WIN_H), (WIN_W, WIN_H), (WIN_W, 900.0), (1400.0, 900.0)] {
            let out = frame_at(&mut app, w, h);
            let vis = visible_texts(&out);
            assert!(vis.len() > 40, "{w}×{h} 只认出 {} 块文字，这一帧大概什么都没画", vis.len());
            let mut bad = Vec::new();
            for (s, r) in &vis {
                if r.min.x < -0.5 || r.min.y < -0.5 || r.max.x > w + 0.5 || r.max.y > h + 0.5 {
                    bad.push(format!("出界 {s:?} {:?}", (r.min.x, r.min.y, r.max.x, r.max.y)));
                }
            }
            for i in 0..vis.len() {
                for j in (i + 1)..vis.len() {
                    let o = vis[i].1.intersect(vis[j].1);
                    // 交叠超过 1×3pt 才算压住：同一块文字的多 section 会自交几个像素。
                    if o.width() > 1.0 && o.height() > 3.0 {
                        bad.push(format!("{:?} 压住 {:?}（{:.1}×{:.1}pt）", vis[i].0, vis[j].0, o.width(), o.height()));
                    }
                }
            }
            assert!(bad.is_empty(), "{w}×{h}：\n{}", bad.join("\n"));
        }
    }

    /// 地板这条线必须真的交给窗口，不然上面那条只是在测一个没人用的常量。
    /// `viewport()` 拆成函数就是为了让判据读得到——无头画布管不了窗口约束。
    #[test]
    fn the_window_itself_is_floored_at_the_spec_size() {
        let v = viewport();
        assert_eq!(v.min_inner_size, Some(vec2(MIN_W, MIN_H)), "窗口的地板没交给窗口系统：{:?}", v.min_inner_size);
        assert_eq!(v.inner_size, Some(vec2(WIN_W, WIN_H)), "窗口不是按 §2 那张预览稿的尺寸开的：{:?}", v.inner_size);
    }

    /// §2 那条 46pt 的带里同时有红绿灯、仓库 tab、分支、动作按钮 —— 它**就是标题栏**。
    /// 所以窗口必须配成"内容铺到标题栏底下、系统标题不画"，否则我们是在标题栏下面
    /// 又画一条带，窗口顶上白占一条，而且第一枚 tab 会被红绿灯压住。
    /// 这三条开关在 `egui::ViewportBuilder` 上是可读字段（eframe 把它们映射给 winit 的
    /// macOS 扩展），所以这条判据读的是配置对象，不是帧。
    #[test]
    fn the_toolbar_band_is_the_window_titlebar() {
        let v = viewport();
        assert_eq!(v.titlebar_shown, Some(false), "标题栏还单独占一条：内容没铺到标题栏底下");
        assert_eq!(v.fullsize_content_view, Some(true), "内容没开 full-size：顶栏会在标题栏下面另起一行");
        assert_eq!(v.title_shown, Some(false), "系统标题还在画：会和我们左对齐的仓库 tab 撞成两个标题");
    }

    /// 红绿灯是操作系统画的，占 x 20..72（§2 + 预览稿 `.lights`：三枚 12pt 圆、间距 8），
    /// 盖在我们内容上面。所以顶栏左边 **92pt 里不许有任何东西**，第一枚胶囊 tab 从 92 起。
    #[test]
    fn nothing_is_drawn_under_the_traffic_lights() {
        // 带高 `HEADER_H = 46` 由 `the_header_numbers_are_the_design_md_values` 钉字面值；
        // 下面所有断言拿它当尺子，所以那条不能省。
        let mut app = loaded();
        // 夹具默认**没往书签列表里放仓库**（`repos` 是空的），所以这里补一本：
        // 这一条要钉的是"左组第一枚 tab 起在 92"，没有 tab 就只剩那枚幽灵按钮，钉不到点上。
        app.repos.push(Repo {
            id: None,
            path: "/other".to_owned(),
            name: "comic".to_owned(),
            added_at: None,
            last_fetched_at: None,
            group_name: String::new(),
        });
        let out = frame(&mut app);
        let vis = visible_texts(&out);
        assert!(vis.len() > 40, "这一帧大概什么都没画");
        let under: Vec<&String> = vis
            .iter()
            .filter(|(_, r)| r.min.y < HEADER_H && r.min.x < TRAFFIC_RIGHT)
            .map(|(s, _)| s)
            .collect();
        assert!(under.is_empty(), "红绿灯底下有文字：{under:?}");
        // 左组第一项是**固定的「首页」tab**（2026-10-26：首页就是固定顶部 tab 左侧的首页 tab），
        // 仓库 tab 排在它右边。胶囊的底从 92 起，里面的字再让 11 的内边距（`.tab{padding:3px 11px}`）。
        let tab = vis.iter().find(|(s, _)| **s == *home_tab()).expect("顶栏没有最左那枚「首页」tab");
        assert!(
            (tab.1.min.x - 103.0).abs() < 1.0,
            "第一枚 tab 的文字左沿 {:+.1}pt，应该是 inset 92 + 内边距 11 = 103",
            tab.1.min.x
        );
        // 「首页」必须真的在仓库 tab 左边：只钉 x=103 的话，把它挪到仓库后面照样绿。
        let repo = vis.iter().find(|(s, _)| **s == *"comic").expect("顶栏没有仓库 tab");
        assert!(tab.1.min.x < repo.1.min.x, "「首页」没有排在仓库 tab 左边");
    }

    /// §2 的胶囊 tab：选中那一枚**铺主色浅底 + 深字 + 真字重**，高 26、圆角 = 半高、
    /// 底从 inset 92 起；未选中的**不铺底**，只落次要灰字。
    /// 反向变异的靶子：把 `repo_tab` 的 `fill` 换回旧的 `Color32::WHITE`（顶栏同色，等于没选中）、
    /// 把 `CornerRadius::same(TAB_PILL_R)` 换成 `ZERO`（变方角）、把 `ACCENT_INK` 换成
    /// `TEXT_PRIMARY`、把 `semibold_family()` 摘掉——这四处分各红一条。
    #[test]
    fn the_active_repo_tab_is_an_accent_capsule() {
        let mut app = loaded();
        // 夹具的 `repos` 是空的（`self.repo` 只指着 `/fixture`）：补两本，第一本对上当前仓库，
        // 这样"选中那一枚"和"未选中那一枚"在同一帧里都有。
        app.repos.push(Repo { id: None, path: "/fixture".to_owned(), name: "gitx".to_owned(), added_at: None, last_fetched_at: None, group_name: String::new() });
        app.repos.push(Repo { id: None, path: "/other".to_owned(), name: "comic".to_owned(), added_at: None, last_fetched_at: None, group_name: String::new() });
        let out = frame(&mut app);
        let band = 0.0..=HEADER_H;
        let pills: Vec<(Color32, Rect, egui::CornerRadius)> = rounded(&out)
            .into_iter()
            .filter(|(_, r, _)| r.min.y >= 0.0 && r.max.y <= HEADER_H)
            .collect();
        assert_eq!(pills.len(), 1, "顶栏铺底的胶囊只该有选中那一枚（未选中不铺底）：{pills:?}");
        let (fill, rect, radius) = pills[0];
        assert_eq!(fill, Color32::from_rgb(0xE8, 0xF1, 0xFD), "选中胶囊的底色不是 §3.1 的 ACCENT_SOFT");
        assert!((rect.height() - 26.0).abs() < 1.0, "胶囊高 {}，§2 写的是 26", rect.height());
        // 2026-10-26 起最左是固定的「首页」tab，仓库胶囊不再从 92 起——所以不再钉死
        // 那个数，改成「胶囊左沿 = 自己那枚文字左沿 − 内边距 11」，仍然能抓住「胶囊没包住字」。
        let name = text_rect(&out, "gitx", band.clone());
        assert!(
            (rect.min.x - (name.min.x - TAB_PILL_PAD)).abs() < 1.0,
            "选中胶囊的左沿 {}，没有包住自己的名字（字左沿 {}）",
            rect.min.x,
            name.min.x
        );
        assert_eq!(radius.nw, 13, "圆角不是半高（§2 的 999 就是胶囊）");
        assert_eq!(text_color(&out, "gitx", band.clone()), Color32::from_rgb(0x05, 0x50, 0xAE), "选中的仓库名不是 §3.1 的 ACCENT_INK");
        assert_eq!(text_family(&out, "gitx", band.clone()), "inter-semibold", "选中的仓库名没走真字重（§3.4 的 600）");
        assert_eq!(text_color(&out, "comic", band), Color32::from_rgb(0x59, 0x63, 0x6E), "未选中的仓库名不是 §3.1 的次要档");
    }

    /// §4.1：顶栏那组动作按钮是**纯图标**的 28×28、图标 14px、整组贴右沿让 12。
    /// 反向变异：把 `icon_button` 里旧的中文标签画回去 → 「顶栏还写着『提交』」红；
    /// 把 `ICON_PX` 改回 13 → 字号那条红；把 `ICON_BTN`(28) 或 `ICON_BTN_GAP`(2) 改了 →
    /// 中心距那条红；把 `HEADER_RIGHT` 从 12 改回旧的 21 → 贴右沿那条红。
    ///
    /// **标签那一条第一版是假绿，变异当场被抓**：它按 `all_text_rects` 筛带（中心点在 0..=46
    /// 才算顶栏），而 28 的按钮框正好占满内容高（`46 − 9 − 9`），标签画在框底下时中心落在 47——
    /// 越了带、屏幕上却照样看得见。现在按 `min.y < HEADER_H` 筛，并先钉「筛子收满了东西」。
    #[test]
    fn the_action_group_is_icon_only_and_flush_right() {
        let out = frame(&mut loaded());
        // 「顶栏里」= 文字矩形**起在** 46pt 那条线上面。按中心点筛会漏：28 的按钮框正好占满
        // 内容高（46 − 9 − 9），标签画在框底下时中心落在 47，越了带却照样看得见。
        let in_header: Vec<String> = visible_texts(&out)
            .iter()
            .filter(|(_, r)| r.min.y < HEADER_H)
            .map(|(s, _)| s.clone())
            .collect();
        // 先钉这条筛子**确实在收东西**（11 枚图标 + 分支名 + 计数），否则下面的空命中
        // 可能只是"什么都没筛到"的假绿。
        assert!(in_header.len() >= 12, "顶栏只筛出 {} 块文字，这条判据的筛子没生效", in_header.len());
        for tool in TOOLS.iter() {
            // 两种语言的名字都不许出现在顶栏：切到 English 时这里同样要过。
            for label in [tool.1, tool.2] {
                assert!(
                    !in_header.iter().any(|t| t.starts_with(label)),
                    "顶栏还写着「{label}」：§4.1 的按钮是纯图标，文案归 tooltip"
                );
            }
        }
        let band = 0.0..=HEADER_H;
        // ⊙ = 最右那枚（设置）。图标 14px（§4.1）。
        assert_eq!(text_size(&out, "⊙", band.clone()), 14.0, "图标的字号不是 §4.1 的 14px");
        let last = all_text_rects(&out, band.clone(), &["⊙"]).into_iter().next().expect("顶栏没有 ⊙ 那枚图标").1;
        // 28 的命中框贴右沿让 12 → 框中心在 1050 − 12 − 14 = 1024，图标画在框正中。
        assert!((last.center().x - 1024.0).abs() < 1.0, "最右一枚图标的中心 x={}，应该贴右沿让 12", last.center().x);
        // 相邻两枚的中心距 = 28 + 2（`.btns{gap:2}`）。⊙ 左边那枚是 ▣。
        let prev = all_text_rects(&out, band.clone(), &["▣"]).into_iter().next().expect("顶栏没有 ▣ 那枚图标").1;
        assert!((last.center().x - prev.center().x - 30.0).abs() < 1.0, "按钮间距不是 28+2：{}", last.center().x - prev.center().x);
    }

    /// §2 的分支那一格（`.branch-chip`）：分支名 12px 次要灰，`↑n ↓m` 同字号走正文档 + 真字重。
    /// `main` 这一帧在顶栏、侧栏、状态栏**三处**都出现，`↑2 ↓0` 也在顶栏和状态栏各一处——
    /// 所以这三条全按 y 带筛，只问顶栏那 46pt。
    #[test]
    fn the_branch_chip_reads_name_then_counts() {
        let out = frame(&mut loaded());
        let band = 0.0..=HEADER_H;
        assert_eq!(text_color(&out, "main", band.clone()), Color32::from_rgb(0x59, 0x63, 0x6E), "分支名不是 §3.1 的次要档");
        assert_eq!(text_size(&out, "main", band.clone()), 12.0, "分支名不是 §2 的 12px");
        assert_eq!(text_color(&out, "↑2 ↓0", band.clone()), Color32::from_rgb(0x1F, 0x23, 0x28), "↑↓ 计数不是 §3.1 的正文档");
        assert_eq!(text_family(&out, "↑2 ↓0", band), "inter-semibold", "↑↓ 计数没走真字重（§3.4：数字归 600 那档）");
    }

    /// §2 那句「白底 + 下 1px 分隔线」：顶栏和内容区之间只有**一条** `BORDER_SUBTLE` 的
    /// 横线，横贯整窗、贴着带的下沿。底色那条判据（`bands_match_the_design_spec`）问的是
    /// "带是不是白的"，问不到这条线——删掉 `toolbar` 末尾那句 `line_segment`，
    /// 只有这一条会红。
    #[test]
    fn the_header_divides_itself_with_a_1px_line() {
        let out = frame(&mut blank());
        let lines: Vec<f32> = out
            .shapes
            .iter()
            .filter_map(|c| match &c.shape {
                egui::Shape::LineSegment { points, stroke }
                    if stroke.color == BORDER_SUBTLE && stroke.width == 1.0
                        && (points[0].y - points[1].y).abs() < 0.01
                        && points[0].y < HEADER_H
                        && points[0].x <= 1.5
                        && points[1].x >= WIN_W - 1.5 => Some(points[0].y),
                _ => None,
            })
            .collect();
        assert_eq!(lines.len(), 1, "顶栏下沿该有且只有一条横贯整窗的分隔线：{lines:?}");
        assert!((lines[0] - 45.5).abs() < 1.0, "分隔线画在 y={}，应该贴着 46 那条带的下沿", lines[0]);
    }

    /// 「＋ 添加仓库」那一枚是**幽灵**胶囊（预览稿 `.tab.add`）：不铺底、只描一圈
    /// `BORDER_STRONG`、字走 §3.1 的辅助档 12px。它是空书签列表里**唯一**的入口，
    /// 所以"画得轻"不能等于"没画"。
    /// 反向变异：把 `ghost_tab` 的 `Stroke::new(1.0, BORDER_STRONG)` 换成 `Stroke::NONE`
    /// （= 描边没了，`stroked()` 那一格空）；把颜色换成 `BORDER_SUBTLE`；把 12 换成 13；
    /// 把 `TEXT_MUTED` 换成 `TEXT_SECONDARY`——四条各红一次。
    /// spec 写的是 `1px dashed`：egui 0.37 的圆角矩形描边给不了虚线，这条只钉"有一圈实线"，
    /// 虚线那一档作为已知让步登记在 PROCESS。
    #[test]
    fn the_add_repo_entry_is_a_ghost_pill() {
        // 空列表那一帧：顶栏左组只有这一枚，描边不会有第二块来掺。
        let out = frame(&mut blank());
        let pills: Vec<(Color32, Rect)> = stroked(&out)
            .into_iter()
            .filter(|(_, r)| r.min.y >= 0.0 && r.max.y <= HEADER_H)
            .collect();
        assert_eq!(pills.len(), 1, "顶栏该只有一枚描边胶囊：{pills:?}");
        let (edge, rect) = pills[0];
        assert_eq!(edge, Color32::from_rgb(0xD0, 0xD5, 0xDD), "幽灵 tab 的描边不是 §3.1 的 BORDER_STRONG");
        assert!((rect.height() - 26.0).abs() < 1.0, "幽灵 tab 高 {}，§2 的胶囊都是 26", rect.height());
        let band = 0.0..=HEADER_H;
        // 最左那格现在归固定的「首页」tab，幽灵 tab 排在它后面——不再钉 92，
        // 改成「描边包住自己那枚文字」：把内边距改坏照样红。
        let label = text_rect(&out, "＋ 添加仓库", band.clone());
        assert!(
            (rect.min.x - (label.min.x - TAB_PILL_PAD)).abs() < 1.0,
            "幽灵 tab 的左沿 {} 没有包住自己的文字（字左沿 {}）：{rect:?}",
            rect.min.x,
            label.min.x
        );
        assert_eq!(text_color(&out, "＋ 添加仓库", band.clone()), Color32::from_rgb(0x8B, 0x94, 0x9E), "幽灵 tab 的字不是 §3.1 的辅助档");
        assert_eq!(text_size(&out, "＋ 添加仓库", band), 12.0, "幽灵 tab 的字不是 `.tab.add` 的 12px");
    }

    /// 2026-10-26：首页是顶栏**最左**那枚固定 tab。点它把主区换成仓库列表（侧栏 / 日志 /
    /// 暂存带整块让位）；点仓库卡再回到仓库视图。首页主体是仓库列表（A），
    /// 当前仓库能认出代码托管时再补一小块 provider（B）。
    #[test]
    fn the_home_tab_opens_the_repo_list_and_a_card_goes_back() {
        let mut app = loaded();
        app.repos.push(Repo {
            id: None,
            path: "/fixture".to_owned(),
            name: "gitx".to_owned(),
            added_at: None,
            last_fetched_at: None,
            group_name: String::new(),
        });
        app.repos.push(Repo {
            id: None,
            path: "/other".to_owned(),
            name: "comic".to_owned(),
            added_at: None,
            last_fetched_at: None,
            group_name: String::new(),
        });
        let out = frame(&mut app);
        let home = text_rect(&out, home_tab(), 0.0..=HEADER_H);
        let repo = text_rect(&out, "gitx", 0.0..=HEADER_H);
        assert!(home.min.x < repo.min.x, "「首页」不是顶栏最左的 tab");

        assert!(click_text_exact(&mut app, home_tab()), "点不到顶栏那枚「首页」");
        assert!(app.home, "点了「首页」没换到首页");
        let out = frame(&mut app);
        let vis = visible_texts(&out);
        let has = |needle: &str| vis.iter().any(|(s, _)| s == needle);
        assert!(has("打开仓库…"), "首页没有「打开仓库…」那枚入口");
        assert!(has("仓库"), "首页没有仓库列表的标题");
        assert!(has("/fixture"), "首页没有列出书签里的仓库路径");
        assert!(!has("文件状态"), "首页还在画仓库的侧栏（那三块该整块让位）");

        // 点卡上的路径（不是顶栏 tab，也不是状态栏那格的当前仓库路径）回仓库视图。
        assert!(click_text_exact(&mut app, "/other"), "点不到首页那张仓库卡");
        assert!(!app.home, "点了仓库卡还停在首页");
        assert_eq!(app.repo.as_deref(), Some("/other"), "点了仓库卡没换仓库");
    }

    /// 首页那张仓库卡右端那枚 ×：**只从列表里移出，不打开仓库**。
    /// 用户报的正是「加进来的项目删不掉」——所以这一枚是常驻的，不是 hover 才现形。
    #[test]
    fn the_cross_on_a_home_card_removes_it_without_opening_it() {
        let mut app = blank();
        app.home = true;
        app.repos = vec![Repo {
            id: None,
            path: "/r/comic".to_owned(),
            name: "comic".to_owned(),
            added_at: None,
            last_fetched_at: None,
            group_name: String::new(),
        }];
        let out = frame(&mut app);
        assert!(visible_texts(&out).iter().any(|(s, _)| s == "comic"), "首页没画出那张仓库卡");
        assert!(click_home_cross(&mut app), "首页卡片右端没有那枚 ×");
        assert!(app.repos.is_empty(), "点了 ×，仓库还在列表里");
        assert!(app.repo.is_none(), "点 × 把仓库打开了（那等于「删一个又开一个」）");
        assert!(app.home, "点 × 之后离开了首页");
    }

    /// 点**首页正文**里那枚 ×（卡片右端）。顶栏那枚仓库 tab 现在也有 ×，`click_text_exact("×")`
    /// 会先点到顶栏那一枚上去（点到它只是关 tab，首页那张卡还在），所以这里按行分开取。
    fn click_home_cross(app: &mut Gitx) -> bool {
        let ctx = egui::Context::default();
        style(&ctx);
        let mut out = ctx.run_ui(raw_input(Vec::new()), |ui| app.shell(ui));
        let pos = visible_texts(&out)
            .iter()
            .filter(|(t, r)| t == "×" && r.center().y > HEADER_H)
            .map(|(_, r)| r.center())
            .next();
        out.textures_delta.clear();
        let Some(pos) = pos else { return false };
        click_at(&ctx, app, pos);
        true
    }

    /// 顶栏那枚 × 的中心（关 tab 的判据都要用）：先找顶栏上那枚 tab 的字，再取它右边
    /// 最近的那枚 ×。首页正文里的 × 不在这一行，按 `y < HEADER_H` 就已经分开了。
    fn header_cross(app: &mut Gitx, label: &str) -> Pos2 {
        let out = frame(app);
        let vis = visible_texts(&out);
        let tab = vis
            .iter()
            .find(|(t, r)| t == label && r.center().y < HEADER_H)
            .map(|(_, r)| *r)
            .unwrap_or_else(|| panic!("顶栏没有「{label}」那枚 tab：{vis:?}"));
        vis.iter()
            .filter(|(t, r)| t == "×" && r.center().y < HEADER_H && r.center().x > tab.max.x)
            .map(|(_, r)| *r)
            .min_by(|a, b| (a.center().x - tab.max.x).partial_cmp(&(b.center().x - tab.max.x)).unwrap())
            .unwrap_or_else(|| panic!("「{label}」那枚 tab 上没有 ×：{vis:?}"))
            .center()
    }

    /// 顶栏 tab 能关，但**关 tab ≠ 从首页移出**（用户原话：「两码事」）：点右端那枚 ×，
    /// 只把胶囊从顶栏收起来，`repos` 那份书签一本不少、首页那张卡照旧列着；再点那张卡，
    /// tab 自己就回来。这一下也不能被「打开」抢走。首页那枚 tab 上没有 ×。
    #[test]
    fn closing_a_tab_hides_it_but_leaves_the_home_bookmark() {
        let mut app = blank();
        app.home = true;
        app.repos = vec![shelf_repo("alpha", "/r/alpha", ""), shelf_repo("beta", "/r/beta", "")];

        let ctx = egui::Context::default();
        style(&ctx);
        let mut out = ctx.run_ui(raw_input(Vec::new()), |ui| app.shell(ui));
        let vis = visible_texts(&out);
        out.textures_delta.clear();
        // 两枚仓库 tab 各一枚 ×，首页那枚没有。
        let crosses: Vec<Rect> = vis
            .iter()
            .filter(|(t, r)| t == "×" && r.center().y < HEADER_H)
            .map(|(_, r)| *r)
            .collect();
        assert_eq!(crosses.len(), 2, "两枚仓库 tab 该有两枚 ×（首页那枚不许有）：{vis:?}");
        let alpha = vis
            .iter()
            .find(|(t, r)| t == "alpha" && r.center().y < HEADER_H)
            .map(|(_, r)| *r)
            .expect("顶栏没有「alpha」那枚 tab");
        let close = crosses
            .iter()
            .copied()
            .min_by(|a, b| {
                (a.center().x - alpha.max.x).abs().partial_cmp(&(b.center().x - alpha.max.x).abs()).unwrap()
            })
            .expect("alpha 那枚 tab 上没有 ×");
        assert!(
            (close.center().y - alpha.center().y).abs() <= 1.5,
            "× 没钉在 tab 的中线上：× 中线 {}，字中线 {}",
            close.center().y,
            alpha.center().y
        );
        // × 得**让出**自己那一格：压到字上就是「点名字点歪了仓库就被关掉」。
        assert!(
            close.min.x >= alpha.max.x,
            "× 压在 tab 的字上：字到 {}，× 从 {} 起",
            alpha.max.x,
            close.min.x
        );

        click_at(&ctx, &mut app, close.center());
        // 书签一本不少：关 tab 不动首页列表。
        let names: Vec<String> = app.repos.iter().map(|r| r.name.clone()).collect();
        assert_eq!(names, vec!["alpha".to_owned(), "beta".to_owned()], "关 tab 把首页书签也删了：{names:?}");
        assert_eq!(app.hidden_tabs, vec!["/r/alpha".to_owned()], "关掉的那枚没记进 hidden_tabs");
        assert!(app.repo.is_none(), "点 × 把仓库打开了（那等于「关一个又开一个」）");
        let vis = visible_texts(&frame(&mut app));
        let in_header = |t: &str| vis.iter().any(|(s, r)| s == t && r.center().y < HEADER_H);
        let in_home = |t: &str| vis.iter().any(|(s, r)| s == t && r.center().y > HEADER_H);
        assert!(!in_header("alpha"), "关掉的 tab 还画在顶栏：{vis:?}");
        assert!(in_header("beta"), "beta 那枚 tab 跟着没了：{vis:?}");
        assert!(in_home("alpha"), "首页那张 alpha 卡也被一起收走了（两码事）：{vis:?}");

        // 再点首页那张卡 = 打开它，那枚 tab 自己就回来了（不用手动「还原」）。
        assert!(click_text_exact(&mut app, "alpha"), "首页那张 alpha 卡点不开");
        assert!(app.hidden_tabs.is_empty(), "从首页打开之后那枚 tab 还关着");
        assert_eq!(app.repo.as_deref(), Some("/r/alpha"), "点了卡没打开这本");
        assert!(app.home == false, "从首页点了卡却还停在首页");
        assert!(in_header_visible(&mut app, "alpha"), "回到仓库视图，顶栏却没画那枚 tab");

        // 关的若是**当前打开**的那本：工作区收回首页，书签依旧一本不少。
        let cross = header_cross(&mut app, "alpha");
        click_at(&ctx, &mut app, cross);
        assert!(app.home, "关掉当前这本的 tab，工作区没收回首页");
        assert!(app.repo.is_none(), "关掉当前这本的 tab，工作区还挂着它");
        let names: Vec<String> = app.repos.iter().map(|r| r.name.clone()).collect();
        assert_eq!(names, vec!["alpha".to_owned(), "beta".to_owned()], "关当前这枚 tab 顺手删了书签：{names:?}");
    }

    /// 顶栏上这会儿画没画某枚 tab（按 `visible_texts` 的顶栏那一行判）。
    fn in_header_visible(app: &mut Gitx, label: &str) -> bool {
        visible_texts(&frame(app)).iter().any(|(t, r)| t == label && r.center().y < HEADER_H)
    }

    /// 关掉的 tab 落库：下一次开窗（`load_hidden_tabs`）那本还是收着的，首页那份书签还在。
    /// 与「从列表移出」分开钉，因为两条动作的落库键不同（`gitx_hidden_tabs` / `repos` 表）。
    #[test]
    fn a_closed_tab_stays_closed_after_a_restart() {
        let db_file = temp_db("hidden_tabs");
        let mut app = blank();
        app.home = true;
        app.conn = Some(db::open(db_file.to_str().expect("utf-8 路径")).expect("临时库"));
        let shelf = vec![shelf_repo("alpha", "/r/alpha", ""), shelf_repo("beta", "/r/beta", "")];
        app.repos = shelf.clone();
        let cross = header_cross(&mut app, "alpha");
        let ctx = egui::Context::default();
        style(&ctx);
        click_at(&ctx, &mut app, cross);
        let stored = db::get_setting(app.conn.as_ref().unwrap(), KEY_HIDDEN_TABS).ok().flatten();
        let paths: Vec<String> =
            serde_json::from_str(stored.as_deref().expect("关了 tab 没落库")).expect("落库的不是 JSON 数组");
        assert_eq!(paths, vec!["/r/alpha".to_owned()], "关掉哪一枚没整份写进 settings");

        // 「重启」：同一个库读回来（`Gitx::new` 走的就是 `load_hidden_tabs`）。
        drop(app.conn.take());
        let mut again = blank();
        again.home = true;
        again.conn = Some(db::open(db_file.to_str().expect("utf-8 路径")).expect("临时库"));
        again.repos = shelf;
        again.hidden_tabs = load_hidden_tabs(again.conn.as_ref());
        let vis = visible_texts(&frame(&mut again));
        assert!(
            !vis.iter().any(|(t, r)| t == "alpha" && r.center().y < HEADER_H),
            "重启之后那枚关掉的 tab 又冒出来了：{vis:?}"
        );
        assert!(
            vis.iter().any(|(t, r)| t == "alpha" && r.center().y > HEADER_H),
            "重启之后首页那张 alpha 卡也没了（书签还在才对）：{vis:?}"
        );
        assert!(vis.iter().any(|(t, r)| t == "beta" && r.center().y < HEADER_H), "另一枚 tab 跟着没了");
    }

    /// 移掉的正是**当前打开**的那一本：列表里没有它的卡了，顶栏也不该再挂着一枚 tab
    /// 假装它还在。判据同时钉「工作区那一份快照也放掉」——只清 `repos` 的话，顶栏 tab
    /// 还在、日志还在画，用户看到的是「没删掉」。
    #[test]
    fn removing_the_open_repo_from_the_home_list_drops_the_workspace_view() {
        let mut app = loaded();
        app.home = true;
        app.repos = vec![Repo {
            id: None,
            path: "/fixture".to_owned(),
            name: "gitx".to_owned(),
            added_at: None,
            last_fetched_at: None,
            group_name: String::new(),
        }];
        assert!(click_home_cross(&mut app), "首页卡片右端没有那枚 ×");
        assert!(app.repos.is_empty(), "点了 ×，仓库还在列表里");
        assert!(app.repo.is_none(), "移出当前仓库之后它还是「当前仓库」");
        assert!(app.snap.is_none(), "移出当前仓库之后快照还挂着，日志/状态栏照旧画它");
        assert!(app.home, "移出之后没有回到首页");
    }

    /// 首页按 `repos.group_name` 分层：有名组按名字排、未分组（空串）单独一桶排最后。
    /// 一个组都没有时整列保持平铺——「未分组」这一行只在真有组要区分时才画。
    #[test]
    fn the_home_list_splits_into_named_groups_with_ungrouped_last() {
        let mut app = blank();
        app.home = true;
        app.repos = vec![
            Repo { id: None, path: "/r/web".to_owned(), name: "web".to_owned(), added_at: None, last_fetched_at: None, group_name: "前端".to_owned() },
            Repo { id: None, path: "/r/api".to_owned(), name: "api".to_owned(), added_at: None, last_fetched_at: None, group_name: "后端".to_owned() },
            Repo { id: None, path: "/r/loose".to_owned(), name: "loose".to_owned(), added_at: None, last_fetched_at: None, group_name: String::new() },
        ];
        let out = frame(&mut app);
        let vis = visible_texts(&out);
        let y = |t: &str| {
            // 顶栏的仓库 tab 也写着同样的名字（web / api），所以只在首页正文里找。
            vis.iter()
                .filter(|(_, r)| r.min.y > HEADER_H)
                .find(|(s, _)| s == t)
                .map(|(_, r)| r.min.y)
                .unwrap_or_else(|| panic!("首页正文里没有「{t}」：{vis:?}"))
        };
        let (front, back, loose) = (y("前端"), y("后端"), y("未分组"));
        assert!(front < back, "有名组没有按名字排序：前端 {front} / 后端 {back}");
        assert!(back < loose, "「未分组」没有排在最后：后端 {back} / 未分组 {loose}");
        // 成员挂在**自己那一组**的标题下面，不是全堆在最后。
        let (web, api) = (y("web"), y("api"));
        assert!(front < web && web < back, "web 没挂在「前端」下面：{front} / {web} / {back}");
        assert!(back < api && api < loose, "api 没挂在「后端」下面：{back} / {api} / {loose}");

        // 全部移出分组：一个组都没有，整列回到平铺，「未分组」标题跟着消失。
        for r in &mut app.repos {
            r.group_name.clear();
        }
        let out = frame(&mut app);
        assert!(
            !visible_texts(&out).iter().any(|(s, _)| s == "未分组"),
            "一个组都没有时也画了「未分组」标题"
        );
    }

    /// 分组的两条动作真的会重排首页：把仓库挪进一个组、再整组解散。
    /// 走 `land`（和菜单同一条出口），不直接调方法——「菜单点下去没反应」正是要拦的那件事。
    #[test]
    fn moving_a_repo_into_a_group_and_dissolving_it_regroups_the_list() {
        let mut app = blank();
        app.home = true;
        app.repos = vec![Repo {
            id: None,
            path: "/r/comic".to_owned(),
            name: "comic".to_owned(),
            added_at: None,
            last_fetched_at: None,
            group_name: String::new(),
        }];
        assert!(app.land(Intent {
            act: Some(Action::SetRepoGroup { path: "/r/comic".to_owned(), group: "阅读".to_owned() }),
            ..Default::default()
        }));
        assert_eq!(app.repos[0].group_name, "阅读");
        let out = frame(&mut app);
        let vis = visible_texts(&out);
        assert!(vis.iter().any(|(s, _)| s == "阅读"), "挪进分组之后首页没有那个组头");
        assert!(vis.iter().any(|(s, _)| s == "comic"), "挪进分组之后仓库卡消失了");
        assert!(
            !vis.iter().any(|(s, _)| s == "未分组"),
            "未分组那一桶是空的，不该画出标题"
        );

        assert!(app.land(Intent {
            act: Some(Action::RenameGroup { from: "阅读".to_owned(), to: String::new() }),
            ..Default::default()
        }));
        assert_eq!(app.repos[0].group_name, "");
        let out = frame(&mut app);
        let vis = visible_texts(&out);
        assert!(!vis.iter().any(|(s, _)| s == "阅读"), "解散之后「阅读」那个组头还在");
        assert!(!vis.iter().any(|(s, _)| s == "未分组"), "没有组时还画了「未分组」标题");
    }

    /// 首页卡片右下角那句「多久以前抓过」：按 `last_fetched_at` 分三档说，
    /// 从没抓过的不编一句话；**当前这一本**仍旧说分支（那一角只有一格）。
    #[test]
    fn a_home_card_says_how_long_ago_that_repo_was_fetched() {
        let mut app = blank();
        app.home = true;
        let now = chrono::Local::now();
        let ago = |d: chrono::Duration| Some((now - d).to_rfc3339());
        let card = |name: &str, when: Option<String>| Repo {
            id: None,
            path: format!("/r/{name}"),
            name: name.to_owned(),
            added_at: None,
            last_fetched_at: when,
            group_name: String::new(),
        };
        app.repos = vec![
            card("fresh", ago(chrono::Duration::seconds(5))),
            card("old", ago(chrono::Duration::minutes(180))),
            card("ancient", ago(chrono::Duration::hours(50))),
            card("never", None),
        ];
        let out = frame(&mut app);
        let vis = visible_texts(&out);
        let has = |t: &str| vis.iter().any(|(s, _)| s == t);
        assert!(has("刚刚抓过"), "五分钟以内那本没说「刚刚抓过」：{vis:?}");
        assert!(has("3 小时前抓过"), "三小时前那本没按小时说：{vis:?}");
        assert!(has("2 天前抓过"), "五十小时前那本没按天说：{vis:?}");
        // 从没抓过的那本**一句都不说**：它第一次打开就会抓一次，写「从没抓过」只是告示。
        assert!(
            !vis.iter().any(|(s, _)| s.contains("从没")),
            "没抓过的那本被编了一句话：{vis:?}"
        );

        // 当前这一本那一角留给分支名：不能同时塞两种「现在是什么情况」。
        app.repo = Some("/r/fresh".to_owned());
        let out = frame(&mut app);
        let vis = visible_texts(&out);
        assert!(
            !vis.iter().any(|(s, _)| s == "刚刚抓过"),
            "当前那本的备注格被「刚抓过」抢了：{vis:?}"
        );
    }

    /// 抓成功才落账：`Msg::Fetched { ok: true }` 之后库和内存那两份都得记上，
    /// `ok: false` 一个字都不许动——那一列说的是「远端 refs 最后一次被刷新」。
    #[test]
    fn a_finished_fetch_stamps_the_age_but_a_failed_one_leaves_it() {
        let dir = scratch_repo("stamp");
        let path = dir.to_str().expect("utf-8 路径").to_owned();
        let dbp = std::env::temp_dir().join(format!("gitx-stamp-{}.db", std::process::id()));
        let _ = std::fs::remove_file(&dbp);
        let conn = db::open(dbp.to_str().expect("utf-8 路径")).expect("建库");
        db::add_repo(&conn, &path, "stamp").expect("放一本进去");

        let mut app = blank();
        app.repos = db::list_repos(&conn).expect("读回来");
        assert_eq!(app.repos.len(), 1);
        assert!(app.repos[0].last_fetched_at.is_none(), "夹具里这本还没抓过");
        app.conn = Some(conn);

        app.tx.send(Msg::Fetched { repo: path.clone(), ok: true }).expect("送得进去");
        frame(&mut app);
        assert!(
            app.repos[0].last_fetched_at.is_some(),
            "抓成功了，首页卡片读的那份却没记上"
        );
        let stored = db::list_repos(app.conn.as_ref().unwrap()).expect("读库")[0]
            .last_fetched_at
            .clone();
        assert!(stored.is_some(), "库里的 last_fetched_at 没写");
        assert_eq!(
            stored, app.repos[0].last_fetched_at,
            "库和界面那两份写成了两个时刻"
        );

        // 失败那一次把两处都清空再发：不许借失败把年龄往后拨。
        app.repos[0].last_fetched_at = None;
        app.conn
            .as_ref()
            .unwrap()
            .execute("UPDATE repos SET last_fetched_at = NULL", [])
            .expect("清空库");
        app.tx.send(Msg::Fetched { repo: path.clone(), ok: false }).expect("送得进去");
        frame(&mut app);
        assert!(
            app.repos[0].last_fetched_at.is_none(),
            "没抓成却把「刚抓过」写上了"
        );
        assert!(
            db::list_repos(app.conn.as_ref().unwrap()).expect("读库")[0]
                .last_fetched_at
                .is_none(),
            "没抓成却把库里的那一格写了"
        );

        let _ = std::fs::remove_file(&dbp);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// 「新建分组」那张卡把打的字变成「把这一本放进去」那条动作；空名字和
    /// 「未分组」都按不动——后者是空串在界面上的说法，真起一个同名组会出现两个「未分组」。
    #[test]
    fn a_new_group_name_becomes_a_move_action_but_the_reserved_one_does_not() {
        let mut m = Modal::new_group("/r/comic".to_owned(), "comic".to_owned());
        m.text = Some("阅读".to_owned());
        match primary_action(&mut m) {
            Some(Action::SetRepoGroup { path, group }) => {
                assert_eq!(path, "/r/comic");
                assert_eq!(group, "阅读");
            }
            _ => panic!("新建分组没有产出「把仓库放进这一组」那条动作"),
        }
        let mut m = Modal::new_group("/r/comic".to_owned(), "comic".to_owned());
        m.text = Some(group_title("").to_owned());
        assert!(primary_action(&mut m).is_none(), "「未分组」被当成了一个能起的组名");
    }

    /// 首页那一列卡的排版，三条一起钉：卡高恒为 `HOME_CARD_H`、同组两张卡之间正好
    /// `HOME_CARD_GAP`、组头整行落在上一张卡下面而不是压进卡里、× 钉在卡的垂直中线上。
    ///
    /// 这四条互相牵着。旧写法让卡里的两行字（`Frame::show`）撑高度——14pt 那行 galley
    /// 其实是 17 不是 13，卡就长到 73，而布局只前进 63.5，下一张卡叠上来 9.5，× 也跟着
    /// 掉到卡底。所以这里量的是**画出来的矩形**，不是某一行文字——
    /// 文字自己永远量不出「画得比占位高」这件事。
    #[test]
    fn home_cards_keep_their_height_and_gap_so_nothing_overlaps() {
        let mut app = blank();
        app.home = true;
        app.repos = vec![
            shelf_repo("api", "/Users/dev/9nmcenter/api", "9nm"),
            shelf_repo("small", "/Users/dev/9nmcenter/small", "9nm"),
            shelf_repo("Commic", "/Users/dev/Commic", ""),
        ];
        let out = frame(&mut app);
        // 卡片底是整幅宽的那块圆角矩形；收一下高度，别的宽块（面板底）落不进来。
        let mut cards: Vec<Rect> = rounded(&out)
            .into_iter()
            .map(|(_, r, _)| r)
            .filter(|r| r.width() > 400.0 && r.height() < HOME_CARD_H + 4.0)
            .collect();
        cards.sort_by(|a, b| a.min.y.total_cmp(&b.min.y));
        assert_eq!(cards.len(), 3, "首页该有三张卡，实际 {}", cards.len());
        for r in &cards {
            assert!(
                (r.height() - HOME_CARD_H).abs() < 0.5,
                "卡高 {} 不是 {HOME_CARD_H}：卡里的内容又把卡片撑高了",
                r.height()
            );
        }
        // 同一个组里的两张卡：间距就是 `HOME_CARD_GAP`，不多不少（多出来是补了两遍）。
        let gap = cards[1].min.y - cards[0].max.y;
        assert!(
            (gap - HOME_CARD_GAP).abs() < 0.5,
            "同组两张卡的间距是 {gap}，不是 {HOME_CARD_GAP}"
        );
        // 组头在第二张卡和第三张卡之间，整行（高 `HOME_GROUP_H`）都要让开上面那张卡。
        let head = visible_texts(&out)
            .into_iter()
            .find(|(t, _)| t == &group_title(""))
            .map(|(_, r)| r)
            .expect("首页没有「未分组」那行组头");
        assert!(
            head.center().y - HOME_GROUP_H / 2.0 >= cards[1].max.y + HOME_CARD_GAP - 0.5,
            "组头压进了上一张卡：组头中线 {}，上一张卡底 {}",
            head.center().y,
            cards[1].max.y
        );
        assert!(
            cards[2].min.y >= head.center().y + HOME_GROUP_H / 2.0,
            "组头压进了下一张卡：组头中线 {}，下一张卡顶 {}",
            head.center().y,
            cards[2].min.y
        );
        // ×：每张卡一个，且落在卡的中线上、离右边 12 + 半个按钮宽的地方。
        // 只在首页正文里数——顶栏那几枚仓库 tab 右端也各有一枚 ×（2026-12-18 起 tab 能关）。
        let crosses: Vec<Rect> = visible_texts(&out)
            .into_iter()
            .filter(|(t, r)| t == "×" && r.min.y > HEADER_H)
            .map(|(_, r)| r)
            .collect();
        assert_eq!(crosses.len(), 3, "三张卡该有三个 ×，实际 {}", crosses.len());
        for r in &cards {
            let x = crosses
                .iter()
                .find(|x| x.center().y > r.min.y && x.center().y < r.max.y)
                .unwrap_or_else(|| panic!("这张卡上没有 ×：{r:?}"));
            assert!(
                (x.center().y - r.center().y).abs() <= 1.5,
                "× 没有钉在卡的中线上：× 中线 {}，卡中线 {}",
                x.center().y,
                r.center().y
            );
        }
    }

    /// 一本挂在首页书架上的仓库（判据只关心名字 / 路径 / 组）。
    fn shelf_repo(name: &str, path: &str, group: &str) -> Repo {
        Repo {
            id: None,
            path: path.to_owned(),
            name: name.to_owned(),
            added_at: None,
            last_fetched_at: None,
            group_name: group.to_owned(),
        }
    }

    /// 点组头 = 折起那一组：标题还在、计数还在，成员卡一张都不画；再点一下摊开。
    /// 组没了（最后一本挪走）时折叠键要跟着走，否则以后同名的组会一出生就是折着的。
    #[test]
    fn clicking_a_home_group_header_folds_its_cards_away() {
        let mut app = blank();
        app.home = true;
        app.repos = vec![shelf_repo("web", "/r/web", "前端"), shelf_repo("api", "/r/api", "后端")];
        assert!(click_text_exact(&mut app, "前端"), "首页没有「前端」那行组头");
        assert!(
            app.collapsed_groups.iter().any(|k| k == &group_key("前端")),
            "点了组头却没有记下折叠状态"
        );
        let vis = visible_texts(&frame(&mut app));
        // 顶栏的仓库 tab 也写着 web / api，折叠只管首页正文，所以只看 y 在标题栏以下的。
        let body = |t: &str| vis.iter().any(|(s, r)| s == t && r.center().y > HEADER_H);
        assert!(!body("web"), "折叠之后成员卡还在画");
        assert!(body("前端"), "折叠把组头也弄没了");
        assert!(body("api"), "折叠一组把另一组也折了");

        assert!(click_text_exact(&mut app, "前端"), "折起来之后再点组头没有反应");
        let vis = visible_texts(&frame(&mut app));
        assert!(vis.iter().any(|(s, r)| s == "web" && r.center().y > HEADER_H), "再点一下没有摊开");

        // 把折着的那组里最后一本挪走：组消失，折叠键也得清掉。
        assert!(click_text_exact(&mut app, "前端"));
        assert!(app.land(Intent {
            act: Some(Action::SetRepoGroup { path: "/r/web".to_owned(), group: String::new() }),
            ..Default::default()
        }));
        assert!(
            !app.collapsed_groups.iter().any(|k| k == &group_key("前端")),
            "组已经没了，折叠键还留着"
        );
    }

    /// 折叠不是一次会话的临时视线：折 / 摊一下立刻写进 `settings`（整份数组重写），
    /// 下一次开窗按同一份读回来还是折着的。未分组那一桶的键是一个 NUL，JSON 转义之后
    /// 也要能原样回来——单独钉这一格，是因为它是唯一一个不是「组名本身」的键。
    #[test]
    fn folding_a_group_is_written_to_settings_and_read_back_after_a_restart() {
        let db_file = temp_db("collapsed");
        let mut app = blank();
        app.home = true;
        app.conn = Some(db::open(db_file.to_str().expect("utf-8 路径")).expect("临时库"));
        let shelf = vec![
            shelf_repo("web", "/r/web", "前端"),
            shelf_repo("api", "/r/api", "后端"),
            shelf_repo("comic", "/r/comic", ""),
        ];
        app.repos = shelf.clone();
        assert!(click_text_exact(&mut app, "前端"), "首页没有「前端」那行组头");
        assert!(click_text_exact(&mut app, group_title("")), "首页没有「未分组」那行组头");
        let stored = db::get_setting(app.conn.as_ref().unwrap(), KEY_HOME_COLLAPSED).ok().flatten();
        let keys: Vec<String> =
            serde_json::from_str(stored.as_deref().expect("折了没落库")).expect("落库的不是 JSON 数组");
        assert_eq!(
            keys,
            vec![group_key("前端"), group_key("")],
            "折了哪几组没整份写进 settings"
        );

        // 「重启」：同一个库读回来（`Gitx::new` 走的就是 `load_collapsed`），两组都该还折着。
        drop(app.conn.take());
        let mut again = blank();
        again.home = true;
        again.conn = Some(db::open(db_file.to_str().expect("utf-8 路径")).expect("临时库"));
        again.repos = shelf;
        again.collapsed_groups = load_collapsed(again.conn.as_ref());
        let vis = visible_texts(&frame(&mut again));
        let body = |t: &str| vis.iter().any(|(s, r)| s == t && r.center().y > HEADER_H);
        assert!(!body("web"), "重启之后「前端」又摊开了");
        assert!(!body("comic"), "重启之后「未分组」又摊开了");
        assert!(body("api"), "另一组不该被连带折掉");

        // 摊开一组 = 整份重写：库里只剩未分组那一格。
        assert!(click_text_exact(&mut again, "前端"), "重启后点组头没有反应");
        let stored = db::get_setting(again.conn.as_ref().unwrap(), KEY_HOME_COLLAPSED).ok().flatten();
        let keys: Vec<String> =
            serde_json::from_str(stored.as_deref().expect("摊开没落库")).expect("落库的不是 JSON 数组");
        assert_eq!(keys, vec![group_key("")], "摊开一组之后库里那份不是整份重写");
        let _ = std::fs::remove_file(&db_file);
    }

    /// 按住一张卡拖到某个组头上松手 = 放进那一组。走真的指针事件：
    /// 「拖了没反应」和「拖到别处也乱放」都要在这一条里挡住。
    #[test]
    fn dragging_a_card_onto_a_group_header_moves_it_there() {
        let mut app = blank();
        app.home = true;
        app.repos = vec![shelf_repo("web", "/r/web", "前端"), shelf_repo("comic", "/r/comic", "")];
        let ctx = egui::Context::default();
        style(&ctx);
        let mut out = ctx.run_ui(raw_input(Vec::new()), |ui| app.shell(ui));
        out.textures_delta.clear();
        let vis = visible_texts(&out);
        let at = |t: &str| {
            // 顶栏 tab 也写着同样的名字，所以只取正文里那一块。
            vis.iter()
                .filter(|(s, r)| s == t && r.center().y > HEADER_H)
                .map(|(_, r)| r.center())
                .next()
                .unwrap_or_else(|| panic!("首页正文里没有「{t}」"))
        };
        let card = at("comic");
        let head = at("前端");
        let btn = |pos: Pos2, pressed: bool| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        for events in [
            vec![egui::Event::PointerMoved(card)],
            vec![egui::Event::PointerMoved(card), btn(card, true)],
            // 先横着挪过阈值（egui 靠位移认「这是一次拖拽」），再往组头上走。
            vec![egui::Event::PointerMoved(card + vec2(0.0, 12.0))],
            vec![egui::Event::PointerMoved(head)],
            vec![egui::Event::PointerMoved(head), btn(head, false)],
            Vec::new(),
        ] {
            run_at(&ctx, &mut app, WIN_W, WIN_H, events);
        }
        assert_eq!(
            app.repos.iter().find(|r| r.path == "/r/comic").map(|r| r.group_name.as_str()),
            Some("前端"),
            "把卡拖到组头上松手，仓库没有进那一组"
        );
        assert!(app.home_drag.is_none(), "拖拽收尾之后 `home_drag` 还挂着");
    }

    /// 顶栏仓库 tab 右键也能把那一本从列表里移出（同一个出口，不碰磁盘）。
    /// 移出的不是当前这本时，当前仓库视图不许跟着关。
    #[test]
    fn a_header_tab_removes_its_repo_from_the_list_by_right_click() {
        let mut app = loaded();
        app.repos = vec![shelf_repo("gitx", "/fixture", ""), shelf_repo("comic", "/r/comic", "")];
        menu_pick(&mut app, "comic", "从列表移出");
        assert!(
            app.repos.iter().all(|r| r.path != "/r/comic"),
            "tab 右键移出之后仓库还在列表里"
        );
        assert_eq!(app.repo.as_deref(), Some("/fixture"), "移出一本不该把当前这本也关掉");
    }

    /// 首页那块「代码托管」是**少量 B**：只画当前仓库快照里认得出的平台，
    /// 认不出就整块不画。平台名与 `owner/repo` 都来自核心层那套 `provider::parse_remote`，
    /// 不另写一份地址解析。
    #[test]
    fn the_home_page_names_the_github_project_of_the_open_repo() {
        let mut app = loaded();
        app.home = true;
        app.snap.as_mut().expect("loaded 有快照").remotes = vec![Remote {
            name: "origin".to_owned(),
            url: "git@github.com:acme/app.git".to_owned(),
            push_url: None,
        }];
        let out = frame(&mut app);
        let vis = visible_texts(&out);
        let has = |needle: &str| vis.iter().any(|(s, _)| s == needle);
        assert!(has("代码托管"), "首页没有代码托管那一格");
        assert!(has("GitHub"), "平台名不是 GitHub");
        assert!(has("acme/app"), "没有画出 owner/repo");
        assert!(has("在浏览器打开"), "没有那颗真能用的入口");

        // 不认识的域名（gitlab）不许被硬归到 GitHub，也不许摆一个空壳。
        app.snap.as_mut().expect("loaded 有快照").remotes = vec![Remote {
            name: "origin".to_owned(),
            url: "https://gitlab.example.com/a/b.git".to_owned(),
            push_url: None,
        }];
        let out = frame(&mut app);
        let vis = visible_texts(&out);
        assert!(
            !vis.iter().any(|(s, _)| s == "代码托管"),
            "认不出的远端也画了「代码托管」空壳"
        );
    }

    /// 用户 2026-10-26：左侧栏 **origin 默认展示分支**。初值走产品同一个
    /// `default_remote_open()`——夹具自己摆一个 `origin` 也能绿，但那样产品把默认改空了没人红。
    #[test]
    fn the_origin_is_open_before_anyone_clicks_it() {
        let mut app = remote_branches(3);
        app.remote_open = crate::ui::app::default_remote_open();
        let out = frame(&mut app);
        let vis = visible_texts(&out);
        for i in 1..=3 {
            assert!(
                vis.iter().any(|(s, _)| s == &format!("topic-{i}")),
                "origin 收着：没看到 topic-{i}"
            );
        }
    }

    /// 搭同一份数据再验「默认不超过 3 条」：第 4 条起折进「还有 N 个分支」，
    /// 点一下才摊开（用户 2026-10-26 的补充）。
    #[test]
    fn a_remote_shows_three_branches_until_the_rest_is_asked_for() {
        let mut app = remote_branches(5);
        app.remote_open = crate::ui::app::default_remote_open();
        let out = frame(&mut app);
        let vis = visible_texts(&out);
        let has = |needle: &str| vis.iter().any(|(s, _)| s == needle);
        for i in 1..=3 {
            assert!(has(&format!("topic-{i}")), "前 3 条里有 topic-{i} 没露出来");
        }
        assert!(!has("topic-4"), "第 4 条没有折起来");
        assert!(!has("topic-5"), "第 5 条没有折起来");
        assert!(has("还有 2 个分支"), "没有「还有 2 个分支」这枚收口");

        assert!(click_text_exact(&mut app, "还有 2 个分支"), "点不到「还有 2 个分支」");
        assert_eq!(app.remote_all, vec!["origin".to_owned()], "点了「还有 N 个」没记住整组摊开");
        let out = frame(&mut app);
        let vis = visible_texts(&out);
        for i in 1..=5 {
            assert!(
                vis.iter().any(|(s, _)| s == &format!("topic-{i}")),
                "摊开后没有 topic-{i}"
            );
        }
        assert!(
            !vis.iter().any(|(s, _)| s == "还有 2 个分支"),
            "摊开后收口还在"
        );
    }

    /// 文件多到一屏装不下时，提交框**必须还在窗口里**。真窗口目视抓到过一次（2026-10-20）：
    /// 未暂存 7 个文件就把摘要行推到带的下沿，描述框和提交按钮整格掉到窗口外面——
    /// 因为列表不滚、提交框排在列表后面。修法就是「列表滚、两头钉」。
    #[test]
    fn the_commit_box_stays_inside_a_short_band() {
        let mut app = many_unstaged(24);
        let t = texts(&frame(&mut app));
        let has = |needle: &str| t.iter().any(|(s, _)| s.contains(needle));
        assert!(has("提交到"), "提交按钮掉到窗口外面（列表把提交框挤下去了）");
        assert!(has("扩展描述"), "描述框整个不见了");
        assert!(has("src/staged.rs"), "列表第一行都没画出来");
        assert!(!has("src/overflow/23.rs"), "第 24 行也画了出来：列表根本没滚");
    }

    /// §2 把计数从"不许有"改成了"必须有"（分组头 = 11px 灰字 + **右对齐计数**），所以这条
    /// 从上一代的「侧栏没有计数」翻了过来：它现在钉的是**括号计数**和**字符画的三角/黑点**
    /// 都不许回来——计数只能是指甲盖右边那枚裸数字（`the_sidebar_group_headers_carry_a_right_aligned_count`
    /// 钉它的字号、颜色和落位），当前分支只能用 §2 那颗真圆点形状。
    #[test]
    fn the_sidebar_has_no_parenthesised_counts_or_character_glyph_markers() {
        let out = frame(&mut loaded());
        let t: Vec<String> = all_text_rects(&out, HEADER_H..=WIN_H, &[""])
            .into_iter()
            .filter(|(_, r)| r.min.x < SIDEBAR_W)
            .map(|(s, _)| s)
            .collect();
        assert!(t.iter().all(|s| !s.contains('（')), "侧栏标题里还挂着括号计数「（3）」：{t:?}");
        assert!(t.iter().all(|s| !s.contains('▼') && !s.contains('●')), "侧栏还在用字符画三角/黑点：{t:?}");
    }

    /// 行距判据：`show_rows` 的周期 = row_height + item_spacing.y，所以 `style()` 把
    /// `item_spacing.y` 钉成 0 才有意义。这条把「有意义」变成断言——把 0 改成 4，它必红。
    #[test]
    fn log_rows_step_by_exactly_one_row_height() {
        let t = texts(&frame(&mut loaded()));
        // 只认描述列那几块：提交号、作者、日期也都是文字，它们和描述同一行、不同列。
        let subject = |s: &str| s.starts_with("主题") || s.starts_with("Uncommitted changes");
        let mut rows: Vec<(f32, String)> = t
            .iter()
            .filter(|(s, _)| subject(s))
            .map(|(s, p)| (p.y, s.clone()))
            .collect();
        rows.sort_by(|a, b| a.0.total_cmp(&b.0));
        assert_eq!(rows.len(), 4, "日志里应该出现虚拟行 + 三条提交：{rows:?}");
        // 参考图第 2 条：虚拟行常驻第一行。
        assert!(
            rows[0].1.starts_with("Uncommitted changes"),
            "第一行不是虚拟行，而是「{}」",
            rows[0].1
        );
        for w in rows.windows(2) {
            assert!(
                (w[1].0 - w[0].0 - ROW_H).abs() < 0.01,
                "相邻两行间距 {} 不是 ROW_H {ROW_H}",
                w[1].0 - w[0].0
            );
        }
    }

    /// 差异区：增删行整行铺底、行周期 = DIFF_ROW_H、并且只在差异区那块里铺。
    #[test]
    fn diff_rows_are_painted_row_by_row() {
        let out = frame(&mut loaded());
        let r = rects(&out);
        let top = WIN_H - STATUS_H - STAGING_H;
        let rows = |bg: Color32| {
            let mut ys: Vec<(f32, f32)> = r
                .iter()
                .filter(|(c, rc)| *c == bg && rc.min.x > SIDEBAR_W + FILES_W - 1.0 && rc.min.y > top)
                .map(|(_, rc)| (rc.min.y, rc.height()))
                .collect();
            ys.sort_by(|a, b| a.0.total_cmp(&b.0));
            ys
        };
        let (add, del) = (rows(ADD_BG), rows(DEL_BG));
        assert_eq!(add.len(), 2, "补丁里有两行新增，铺了几行：{add:?}");
        assert_eq!(del.len(), 1, "补丁里有一行删除：{del:?}");
        for w in add.windows(2) {
            assert!(
                (w[1].0 - w[0].0 - DIFF_ROW_H).abs() < 0.01,
                "差异行周期 {} 不是 {DIFF_ROW_H}，全部行：{add:?}",
                w[1].0 - w[0].0
            );
        }
        // 整行铺底：宽度必须吃掉差异区那一整块，只铺到文字末尾就不是 SourceTree 那个观感。
        let wide = r.iter().find(|(c, _)| *c == ADD_BG).map(|(_, rc)| *rc).expect("没有增行底色");
        assert!((wide.max.x - WIN_W).abs() < 1.5, "增行底色右边没收齐到窗口：{wide:?}");
    }

    /// §3.1 把增/删两行记成**底 + 字一对**（预览稿 `.dl.a`/`.dl.d` 的 `background` 与 `color` 同批给出）。
    /// 上面那条只问底色；字色没人问的话，把 `ADD_FG`/`DEL_FG` 从两处画字的地方摘掉、恢复成正文黑，
    /// 全量 153 条照样绿（这一批的反向变异实测过）——绿得毫无意义。
    /// 两边都写**字面量**：拿 `ADD_FG` 自己比，改常量就是两头一起挪。
    #[test]
    fn added_and_deleted_lines_carry_their_own_text_colour() {
        let out = frame(&mut loaded());
        let top = WIN_H - STATUS_H - STAGING_H;
        // 取差异区里**第一条**那种底色的行，拿到它的 y 档；补丁夹具里增行在前、删行在后各有一条。
        let band = |bg: Color32| {
            let mut ys: Vec<f32> = rects(&out)
                .into_iter()
                .filter(|(c, rc)| *c == bg && rc.min.x > SIDEBAR_W + FILES_W - 1.0 && rc.min.y > top)
                .map(|(_, rc)| rc.center().y)
                .collect();
            ys.sort_by(|a, b| a.total_cmp(b));
            let y = *ys.first().expect("差异区里没有那一行底色带");
            (y - DIFF_ROW_H / 2.0 + 1.0)..=(y + DIFF_ROW_H / 2.0 - 1.0)
        };
        assert_eq!(
            text_color(&out, "+加上的一行", band(ADD_BG)),
            Color32::from_rgb(0x1A, 0x7F, 0x37),
            "增行的字色（§3.1 ADD_FG）"
        );
        assert_eq!(
            text_color(&out, "-删掉的一行", band(DEL_BG)),
            Color32::from_rgb(0xCF, 0x22, 0x2E),
            "删行的字色（§3.1 DEL_FG）"
        );
    }

    /// 行距判据的**动态那一半**。`Ui::put` 会把父游标倒回行中间（见 `fix_pitch`），
    /// 倒回的量静态看只是 3.4pt；但 `ScrollArea::show_rows` 用 `cursor.min.y / row_height`
    /// 反解可见区间，游标每行少走 3.4pt，滚过一段之后**画的内容和画的位置就分家了**。
    /// 判据：滚两行（`2 * ROW_H`），前后两帧都在的那几行提交，落点必须也精确移动那么多。
    #[test]
    fn scrolling_moves_every_log_row_by_exactly_the_scrolled_pixels() {
        let scroll = 2.0 * ROW_H;
        let (before, after) = scroll_log(scroll);
        let after: std::collections::HashMap<String, f32> = after.into_iter().collect();
        let moved: Vec<(String, f32)> = before
            .iter()
            .filter_map(|(s, y)| after.get(s).map(|y2| (s.clone(), y2 - y)))
            .collect();
        assert!(
            moved.len() >= 3,
            "滚 {scroll}pt 后两帧只剩 {} 行可对照，滚动多半根本没生效：前 {} 行、后 {} 行",
            moved.len(),
            before.len(),
            after.len()
        );
        for (s, d) in &moved {
            assert!((d.abs() - scroll).abs() < 0.5, "滚 {scroll}pt，「{s}」移动了 {d}：内容和位置不同步");
        }
    }

    /// 文件表：三条文件一行不多一行不少，且「未跟踪」那条也在（它走的是另一条分支）。
    #[test]
    fn file_list_shows_every_working_change_once() {
        let t = texts(&frame(&mut loaded()));
        let top = WIN_H - STATUS_H - STAGING_H;
        // 只看文件表那一格：差异区的补丁头「+++ b/src/loose.rs」也以同样的路径结尾。
        let listed = |path: &str| {
            t.iter()
                .filter(|(s, p)| {
                    s.ends_with(path) && p.x > SIDEBAR_W && p.x < SIDEBAR_W + FILES_W && p.y > top
                })
                .count()
        };
        for path in ["src/staged.rs", "src/loose.rs", "notes.md"] {
            assert_eq!(listed(path), 1, "{path} 在文件表里不止出现一次");
        }
        // 分组标题自带条数（参考图第 5 条）。
        assert!(t.iter().any(|(s, _)| s.contains("已暂存文件（1）")), "没有「已暂存文件（1）」");
        assert!(t.iter().any(|(s, _)| s.contains("未暂存文件（2）")), "没有「未暂存文件（2）」");
    }

    /// 「比 SourceTree 快」这句口号里，目前唯一能被机器验证的那一半：一帧排多少行只跟窗口高度
    /// 有关，跟仓库多大无关。判据读 `ROWS_PAINTED`（行闭包真跑了几次），**不是**落图形状数——
    /// egui 在细分阶段按 clip_rect 剪掉屏幕外的行，「4000 条全排一遍」和「只排视口那 9 行」
    /// 在 `FullOutput` 里长得一模一样（实测都是 9 行），只有这个计数分得开。
    #[test]
    fn a_frame_paints_the_window_not_the_repo() {
        let rows = |app: &mut Gitx| {
            frame(app);
            rows_painted()
        };
        let patch = |n: usize| -> String {
            (0..n).map(|i| format!("+行{i}\n")).collect()
        };

        // 日志：差异区空着，计数就只剩日志行（外加那条常驻的「未提交」行）。
        let (log_few, log_many) = (rows(&mut filled(40, &[])), rows(&mut filled(4_000, &[])));
        assert!(log_few > 1 && log_few < 20, "日志排了 {log_few} 行：不是没数据就是没虚拟化");
        assert_eq!(log_few, log_many, "提交 40→4000，日志行数 {log_few}→{log_many}：虚拟化失效");

        // 差异区：只给一条提交，日志那边固定占两行，多出来的都是差异行。
        let (diff_few, diff_many) = (
            rows(&mut filled(1, &layout(patch(400), false))),
            rows(&mut filled(1, &layout(patch(40_000), false))),
        );
        assert!(diff_few > log_few, "差异区总共才排 {} 行，比日志还少：差异没进帧", diff_few);
        assert_eq!(diff_few, diff_many, "差异 400→40000 行，行数 {diff_few}→{diff_many}：虚拟化失效");
    }

    /// 任务 #9（真实数据通路）的证据：真的开一次仓库——就用这个仓库自己，走
    /// `open()` → 工作线程 `snapshot_of` → mpsc → 下一帧 `poll` 的**真通路**，不是假数据。
    /// 「异步」这件事是**结构**上断言的，不靠时序赌运气：`open()` 返回的那一刻 `busy` 已是 true、
    /// `snap` 还是 None（同步加载的话这里就有数据了）；之后每帧只做一次非阻塞 `try_recv`，
    /// 帧照样画得出来。判据：几十帧之内数据必须自己冒出来，且中间每一帧都不是空白。
    #[test]
    fn a_real_repo_arrives_through_the_worker_without_blocking_a_frame() {
        // 合并后 crate 根就是仓库根，真仓库就是本仓库自己。
        let repo = env!("CARGO_MANIFEST_DIR").to_owned();
        let mut app = blank();
        app.open(&repo);
        assert!(
            app.busy && app.snap.is_none(),
            "open() 刚返回就有 snapshot 了：那是同步加载，帧会被 git 卡住"
        );

        let mut frames = 0;
        while app.snap.is_none() && frames < 600 {
            let out = frame(&mut app);
            assert!(!out.shapes.is_empty(), "第 {frames} 帧一个形状都没有");
            frames += 1;
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        let Some(snap) = app.snap.as_ref() else {
            panic!(
                "600 帧（{}s）还没等到 snapshot。note = {:?}",
                frames, app.note
            );
        };
        assert!(!snap.status.branch.is_empty(), "真仓库的当前分支名是空的");
        assert!(!snap.commits.is_empty(), "真仓库一条提交都没有");
        // 图序列也必须是**这一次 snapshot 一起排好**送回来的，行数跟提交数一一对上。
        assert_eq!(snap.graph.len(), snap.commits.len(), "图序列和提交列表对不上行号");
        // `open()` 现在还会顺手取一份工作区差异（选中行得和右边对得上，见
        // `opening_a_dirty_repo_shows_its_working_diff_without_a_click`），所以快照落地
        // 这一刻 busy 可以是 true——那是第二件事还在途。等它自己清掉、标签自己落下来；
        // 清不掉就是真卡死，`pump` 600 帧会红。
        assert!(app.target.is_some(), "开仓库没给差异区派活：选中行和右边对不上");
        pump(&mut app, |a| !a.busy && !a.patch_label.is_empty());
        // 排布局的线程不是主线程：帧里一次都没排，图序列却已经画得出来了。
        assert_eq!(graph_layouts(), 0, "主线程排了 {} 次图序列：这笔开销又回到帧里了", graph_layouts());
    }

    // ------------------------------------------------------------ 图序列（提交 DAG）

    /// 图序列那一列里落出来的形状：`(圆点, 直线段, 弯线)`。
    /// 按**车道配色**认，不按图元自己的坐标认——「形状有没有越出这一列」恰恰是判据本身，
    /// 先用坐标筛掉就等于把判据筛没了。
    /// 但**要按 `clip_rect` 筛一道**：§3.3 把第 0 道钉成 `#0969DA`，那和 §3.1 的主色
    /// `ACCENT` 是同一个值，于是侧栏那颗「当前分支」蓝点（widgets.rs 的 `SIDE_DOT_R`）
    /// 会被按颜色误认成提交点（实测 3 条提交数出 4 个点、半径表里多出一格 3.5）。
    /// `clip_rect` 是**画它的那个面板**的边界，不是图元位置：图元往右越出 48pt 那一列时
    /// clip 仍然是内容区，所以 `the_graph_never_escapes_its_column` 照旧能红。
    fn graph_marks(out: &egui::FullOutput) -> (Vec<Pos2>, Vec<[Pos2; 2]>, Vec<[Pos2; 4]>) {
        let lane32 = |c: Color32| LANE_COLORS.contains(&c);
        let lane = |m: &egui::epaint::ColorMode| {
            matches!(m, egui::epaint::ColorMode::Solid(c) if lane32(*c))
        };
        let in_content = |c: &egui::epaint::ClippedShape| c.clip_rect.min.x >= SIDEBAR_W - 0.5;
        let (mut dots, mut lines, mut arms) = (Vec::new(), Vec::new(), Vec::new());
        for c in &out.shapes {
            if !in_content(c) {
                continue;
            }
            match &c.shape {
                egui::Shape::Circle(d) if lane32(d.fill) => dots.push(d.center),
                egui::Shape::LineSegment { points, stroke } if lane32(stroke.color) => lines.push(*points),
                egui::Shape::CubicBezier(b) if lane(&b.stroke.color) => arms.push(b.points),
                _ => {}
            }
        }
        (dots, lines, arms)
    }

    /// 把落图的圆点按行序读成车道号：最左边那颗算第 0 道，往后每 `LANE_W` 一条。
    /// 不写死绝对 x——那一列的左边距由面板 margin 决定，margin 一改就是一片假红；
    /// 但**相邻两道之差必须是整条车道**，这条用 0.6pt 的残差兜住。
    fn lanes_of(dots: &[Pos2]) -> Vec<usize> {
        let left = dots.iter().map(|d| d.x).fold(f32::INFINITY, f32::min);
        let mut by_row = dots.to_vec();
        by_row.sort_by(|a, b| a.y.total_cmp(&b.y).then(a.x.total_cmp(&b.x)));
        by_row
            .iter()
            .map(|d| {
                let raw = (d.x - left) / LANE_W;
                assert!((raw - raw.round()).abs() < 0.6, "圆心落在 {raw} 道上，不是整条车道：{d:?}");
                raw.round() as usize
            })
            .collect()
    }

    /// 无头点一下写着 `label` 的那个控件。坐标不是猜的：从**这一帧真的画出来的文字**
    /// 反推它的矩形中心，控件挪了位置它也跟得上。按下、抬起分两帧喂，egui 才算一次点击。
    /// 返回 false 表示这一帧里没找到那块文字。
    /// 注意它只在**面板**那一层可靠：新 Context 的第一遍画不出模态卡，卡上的东西用 `click_warm`。
    fn click_text(app: &mut Gitx, label: &str) -> bool {
        let ctx = egui::Context::default();
        style(&ctx);
        let Some(at) = locate(&ctx, app, label) else { return false };
        click_at(&ctx, app, at);
        true
    }

    /// 按**整串相等**找落点。`locate` 是前缀匹配，而这一批里「搜索」同时是侧栏那一行的名字、
    /// 搜索框占位词「搜索提交（说明 / 文件名）」的开头、还有状态词「搜索中…」的开头 ——
    /// 前缀匹配会按绘制顺序撞上第一块，于是「点侧栏那一行」有可能其实点到别处，
    /// 判据还以为点中了（假绿）。侧栏那一行必须用这个。
    fn locate_exact(ctx: &egui::Context, app: &mut Gitx, label: &str) -> Option<Pos2> {
        let mut out = ctx.run_ui(raw_input(Vec::new()), |ui| app.shell(ui));
        let hit = out.shapes.iter().find_map(|c| match &c.shape {
            egui::Shape::Text(t) if t.galley.text() == label => {
                Some(t.galley.rect.translate(t.pos.to_vec2()).center())
            }
            _ => None,
        });
        out.textures_delta.clear();
        hit
    }

    /// `click_text` 的整串相等版。找不到返回 false，和它同一条规矩。
    fn click_text_exact(app: &mut Gitx, label: &str) -> bool {
        let ctx = egui::Context::default();
        style(&ctx);
        let Some(at) = locate_exact(&ctx, app, label) else { return false };
        click_at(&ctx, app, at);
        true
    }

    /// 方框上没有文字，`locate` 那一套按字定位的用不上：先按**同一行的文件名**找到 y，
    /// 再在那一行的 `col` 列上认那枚 13.5 的方框。名字在帧里出现好几处（差异区那格标题也写着
    /// 路径），所以逐个试、返回第一个真找到方框的 —— 只有文件表那一行旁边才画着方框。
    fn box_at(out: &egui::FullOutput, name: &str, col: f32) -> Option<Pos2> {
        let boxes = rounded(out);
        texts(out).into_iter().filter(|(s, _)| s.contains(name)).find_map(|(_, p)| {
            boxes.iter().find(|(c, r, _)| {
                (*c == Color32::WHITE || *c == CHK_BLUE)
                    && (r.width() - CHK_S).abs() < 1.0
                    && (r.min.x - (SIDEBAR_W + col)).abs() < 1.0
                    && (r.center().y - p.y - 6.0).abs() < 10.0
            })
            .map(|(_, r, _)| r.center())
        })
    }

    /// 无头点某一行的方框。**找不到就 panic，不返回 false** —— 静默的 false 会让端到端判据
    /// 在「方框根本没画出来」那种改坏下照样绿。
    fn click_box_in_row(app: &mut Gitx, name: &str, col: f32) {
        let ctx = egui::Context::default();
        style(&ctx);
        let mut out = ctx.run_ui(raw_input(Vec::new()), |ui| app.shell(ui));
        let at = box_at(&out, name, col);
        // 和 `locate`/`frame` 同一套规矩：`FullOutput` 带着没交给 GPU 的纹理增量，
        // 不清掉就在 Drop 的 debug_assert 里炸。
        out.textures_delta.clear();
        let Some(at) = at else { panic!("「{name}」那一行 {col} 列上没有方框"); };
        click_at(&ctx, app, at);
    }

    fn click_file_box(app: &mut Gitx, name: &str) {
        click_box_in_row(app, name, CHK_ROW_X);
    }

    fn click_section_box(app: &mut Gitx, title: &str) {
        click_box_in_row(app, title, CHK_HEAD_X);
    }

    /// 表头那四条**可以拖**的列边界在屏幕上的落点。要哪一条就报它**右边那一列**的表头词：
    /// 「提交号」= 图 | 提交号、「提交信息」= 提交号 | 提交信息、「作者」= 提交信息 | 作者、
    /// 「日期」= 作者 | 日期。
    /// 从**画出来的表头文字**量，不拿常量加加减减自己算自己：那条竖线在哪，命中条就该在哪。
    fn boundary_at(app: &mut Gitx, column: &str) -> Pos2 {
        boundary_at_size(app, column, WIN_W, WIN_H)
    }

    /// 同上，指定窗口尺寸：§2 的窗口地板那一档才是「四列合起来挤没弹性列」的现场。
    fn boundary_at_size(app: &mut Gitx, column: &str, w: f32, h: f32) -> Pos2 {
        let out = frame_at(app, w, h);
        let head = head_band(&out);
        let y = (*head.start() + *head.end()) / 2.0;
        // 表头每格文字都从自己列的左缘往里缩 `COL_INSET`，反推就是列边界。
        pos2(text_rect(&out, column, head).min.x - COL_INSET, y)
    }

    /// 一帧里表头**后四格**文字的左缘（提交号、提交信息、作者、日期；图那一格画的是图元）。
    /// 列宽判据全靠它：拖之前量一次、拖之后再量一次，比的是屏幕上的竖线而不是 `log_cols` 自己报的数。
    fn header_edges(app: &mut Gitx) -> [f32; 4] {
        header_edges_at(app, WIN_W, WIN_H)
    }

    /// 同上，指定窗口尺寸。
    fn header_edges_at(app: &mut Gitx, w: f32, h: f32) -> [f32; 4] {
        let out = frame_at(app, w, h);
        let head = head_band(&out);
        let mut edges = [0.0; 4];
        for (e, label) in edges.iter_mut().zip(["提交号", "提交信息", "作者", "日期"]) {
            *e = text_rect(&out, label, head.clone()).min.x;
        }
        edges
    }

    /// 在表头那条列边界上按住、横拖 `dx`、（`release` 时）松手。默认窗口尺寸。
    fn drag_boundary(app: &mut Gitx, from: Pos2, dx: f32, release: bool) {
        drag_boundary_in(app, from, dx, release, WIN_W, WIN_H)
    }

    /// 同上，但换成指定尺寸的窗口：`col_room` 那一挡吃的是**带宽**，
    /// 只在 §2 的窗口地板 860 上才判得出来。
    /// 分四帧走完：`Response::drag_delta` 报的是**这一帧比上一帧**挪了多少，
    /// 一帧到位虽然也加得出来，但分几帧才像真人的手，顺带把「中途不落库」走一遍。
    fn drag_boundary_in(app: &mut Gitx, from: Pos2, dx: f32, release: bool, w: f32, h: f32) {
        let ctx = egui::Context::default();
        style(&ctx);
        let btn = |pos: Pos2, pressed: bool| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        let mut frames: Vec<Vec<egui::Event>> = vec![
            vec![egui::Event::PointerMoved(from)],
            vec![egui::Event::PointerMoved(from), btn(from, true)],
        ];
        for i in 1..=4 {
            let at = pos2(from.x + dx * (i as f32 / 4.0), from.y);
            frames.push(vec![egui::Event::PointerMoved(at)]);
        }
        if release {
            let end = pos2(from.x + dx, from.y);
            frames.push(vec![egui::Event::PointerMoved(end), btn(end, false)]);
        }
        for events in frames {
            ctx.run_ui(raw_input_at(w, h, events), |ui| app.shell(ui)).textures_delta.clear();
        }
    }

    /// 一次完整点击的三帧。焦点记在 `Context` 的 memory 里，所以要留住同一个 ctx 让它跨帧活著
    /// ——换个 Context 就等于换了个窗口，前面那下点的焦点就没了（`type_into` 靠这一点）。
    fn click_at(ctx: &egui::Context, app: &mut Gitx, at: Pos2) {
        let btn = |pressed: bool| egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        for events in [
            vec![egui::Event::PointerMoved(at)],
            vec![egui::Event::PointerMoved(at), btn(true)],
            vec![egui::Event::PointerMoved(at), btn(false)],
        ] {
            // 这三帧的输出没人读，但 `textures_delta` 还是得清：无头跑没有后端去应用它，
            // `FullOutput` 落栈会 panic。
            ctx.run_ui(raw_input(events), |ui| app.shell(ui)).textures_delta.clear();
        }
    }

    /// 滚一下、把鼠标按在日志某一行上、`hold` 秒后松手；`settle` 是滚动之后、按下之前空跑的帧数。
    /// 返回松手那刻选中了哪一条——`Sel::Uncommitted`（夹具的初始值）就等于「这一点击被吞了」。
    fn click_after_wheel(settle: usize, hold: f64) -> Sel {
        let ctx = egui::Context::default();
        style(&ctx);
        let mut app = filled(200, &[]);
        let over = pos2((SIDEBAR_W + WIN_W) / 2.0, HEADER_H + 120.0);
        let btn = |pressed: bool| egui::Event::PointerButton {
            pos: over,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        let wheel = egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: vec2(0.0, -40.0),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Wheel,
            modifiers: egui::Modifiers::NONE,
        };
        let mut frames: Vec<(f64, Vec<egui::Event>)> = vec![
            (0.0, vec![egui::Event::PointerMoved(over)]),
            (1.0, vec![egui::Event::PointerMoved(over), wheel]),
        ];
        for i in 0..settle {
            frames.push((2.0 + i as f64 * 0.016, vec![egui::Event::PointerMoved(over)]));
        }
        frames.push((3.0, vec![egui::Event::PointerMoved(over), btn(true)]));
        frames.push((3.0 + hold, vec![egui::Event::PointerMoved(over), btn(false)]));
        for (t, events) in frames {
            ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(WIN_W, WIN_H))),
                    time: Some(t),
                    focused: true,
                    events,
                    ..Default::default()
                },
                |ui| app.shell(ui),
            )
            .textures_delta
            .clear();
        }
        app.sel
    }

    /// 滚完**下一帧**就点，点击不能丢。丢的原因见 `log_band` 里那段 `push_id`：
    /// egui 松开那一帧在注册表里找不到按下的 Id，就把 `potential_click_id` 清空
    /// （`interaction.rs:117-123`）——表现就是「滚完这一下点什么都点不中」。
    /// 把行 Id 换成按提交编号发之前，`settle = 0` 那一档是红的。
    #[test]
    fn a_click_on_the_frame_right_after_the_wheel_still_lands() {
        for settle in [0usize, 1, 2, 12] {
            assert!(
                matches!(click_after_wheel(settle, 0.016), Sel::Commit(_)),
                "滚完静置 {settle} 帧再点，什么都没选中——点击被丢了"
            );
        }
    }

    /// 按住一秒才松手，仍然算一次点击。锁的是 `style()` 里那条 `max_click_duration`：
    /// egui 默认 0.8 秒，超过就把这次按下当成拖拽，慢一点的点击全被吞掉。
    #[test]
    fn a_slow_click_is_still_a_click() {
        assert!(
            matches!(click_after_wheel(0, 1.0), Sel::Commit(_)),
            "按住 1 秒再松手，点击被当成拖拽丢了"
        );
    }

    /// 点在**行内那块文字上**必须还是选中这一行。egui 默认 `selectable_labels = true`
    /// （style.rs:1599），开着文字选择的 `Label` 会给自己叠一层 `Sense::click_and_drag()`
    /// （label.rs:154-170），它就压在整行那个 `Sense::click()` 矩形**上面**：按下被文字选择
    /// 抢走，行什么都收不到，光标还变成插入态（label_text_selection.rs:645）。
    /// 「鼠标移到描述上就点不中」是这一条，不是命中区有缝。日志行和侧栏行同一个病，
    /// 所以两处在一张判据里验。
    #[test]
    fn a_click_on_a_rows_text_selects_the_row() {
        let ctx = egui::Context::default();
        style(&ctx);
        let mut app = loaded();
        let at = locate(&ctx, &mut app, "主题1").expect("描述列没画出来");
        click_at(&ctx, &mut app, at);
        assert!(app.sel == Sel::Commit(1), "点在描述文字上没选中那一行");
        let at = locate(&ctx, &mut app, "历史").expect("侧栏没有「历史」那一行");
        click_at(&ctx, &mut app, at);
        assert!(app.sel == Sel::Commit(0), "点在侧栏文字上没跳到第一条提交");
    }

    /// 文件行同理，而且更狠：那几行写的是 `Label::selectable(on)`，`on` 想表达
    /// 「这一行是当前看的文件」，但 egui 的 `selectable` 管的是**文字能不能拖选**——
    /// 传 false 时那块矩形只剩 `Sense::hover()`（label.rs:143-170），`clicked()` 根本不响。
    /// 于是「没选中的文件点不动」，而初始状态就是**所有**文件都没选中 = 整列点不动。
    #[test]
    fn a_click_on_an_unpicked_file_row_switches_to_it() {
        let ctx = egui::Context::default();
        style(&ctx);
        let mut app = loaded();
        assert!(app.file.is_none(), "夹具一开始就选中了文件，这一格就没法验「从没选中到选中」");
        let at = locate_has(&ctx, &mut app, "notes.md").expect("文件表里没有 notes.md 那一行");
        click_at(&ctx, &mut app, at);
        assert_eq!(app.file.as_deref(), Some("notes.md"), "点未选中的文件行没反应");
    }

    /// 三条各管一件事：点数（没画多余的）、车道（没乱开新道）、行距（图元跟着行走）。
    /// 直排历史：一行一个点、全在第 0 道、点与点的行距正好 `ROW_H`。
    #[test]
    fn a_linear_history_keeps_one_dot_per_row_in_the_first_lane() {
        let out = frame(&mut loaded());
        let (dots, _, arms) = graph_marks(&out);
        assert_eq!(dots.len(), 3, "三条提交该有三个圆点，实际 {} 个：{dots:?}", dots.len());
        assert_eq!(lanes_of(&dots), vec![0, 0, 0], "直排历史不该开出第二条车道");
        assert!(arms.is_empty(), "直排历史没有合并，却画了 {} 条弯线", arms.len());
        let mut ys: Vec<f32> = dots.iter().map(|d| d.y).collect();
        ys.sort_by(|a, b| a.total_cmp(b));
        for w in ys.windows(2) {
            assert!(
                (w[1] - w[0] - ROW_H).abs() < 0.01,
                "相邻两个提交点差了 {}，图元没跟着行走",
                w[1] - w[0]
            );
        }
    }

    /// 车道分配的**语义**判据（直接读 `layout_graph`，不经过画）。这份形状要钉住三件事：
    /// 合并开新道；支线并回主线之后**它那条道腾出来**；尾巴上的空道裁掉。
    /// 旧 React 版的 `layoutGraph` 从不释放，两次合并就永久占三条道、列宽一路涨。
    #[test]
    fn a_rejoin_frees_the_lane_it_had_borrowed() {
        let rows = layout_graph(&branch_commits());
        let lanes: Vec<usize> = rows.iter().map(|r| r.lane).collect();
        assert_eq!(lanes, vec![0, 0, 0, 2, 1, 0, 0], "每行提交落在哪条车道：{rows:?}");
        let mut arms = Vec::new();
        for r in &rows {
            for s in &r.segs {
                if let Seg::Arm { from, to } = s {
                    arms.push((*from, *to));
                }
            }
        }
        assert_eq!(arms, vec![(0, 1), (0, 2)], "两次合并该留两条弯线");
        assert_eq!(
            rows[0].segs,
            vec![Seg::Tail(0), Seg::Arm { from: 0, to: 1 }],
            "顶上那条合并没开出新道：{rows:?}"
        );
        assert_eq!(
            rows[2].segs,
            vec![Seg::Stem(0), Seg::Through(1), Seg::Through(2), Seg::Tail(0)],
            "两条支线都得从主线这一行穿过去，一条都不能少"
        );
        // 最后两行（并回主线之后）只剩第 0 条道：上面那些道一个都不许还占着。
        // 而那两条腾出来的道**不是「不画了」**——各留一段并回圆点的弯线，
        // 否则上面走进来的线到这一行的行顶就没人接了（`every_line_that_enters_a_row_leaves_it`）。
        assert_eq!(
            rows[5].segs,
            vec![
                Seg::Stem(0),
                Seg::Join { from: 1, to: 0 },
                Seg::Join { from: 2, to: 0 },
                Seg::Tail(0)
            ],
            "并回那一行要么还占着别的道，要么把它上面那两截线丢了：{rows:?}"
        );
        assert_eq!(rows[6].segs, vec![Seg::Stem(0)], "根提交那行画了多余的东西");
        assert!(
            lanes.iter().max().map(|m| *m + 1).unwrap_or(0) <= 4,
            "用掉了 {} 条道，{COL_GRAPH}pt 只装得下 4 条",
            lanes.iter().max().unwrap_or(&0) + 1
        );
    }

    /// 「线条不连贯」的**结构**判据，不数像素也不赌某个形状：
    /// 上一行**行底**还接着走的那些车道，必须正好是下一行**行顶**有东西画进去的那些。
    /// 少一条 = 上面有一截线走进这一行就没人接，画出来就是断的；多一条 = 凭空冒出一截线。
    /// 杀伤路径：把 `layout_graph` 里腾车道那一段的 `joins.push(k)` 去掉 ——
    /// 上面那个 `a_rejoin…` 会跟着红，但这一条红的正是「断」这件事本身。
    #[test]
    fn every_line_that_enters_a_row_leaves_it_again() {
        // 行顶有线的道：竖着穿过去的、从上一行接着往下走的（Stem 只画在本行道那一个点之上）、
        // 以及从别的道并回本行圆点的那一段。
        let at_top = |r: &GraphRow| -> Vec<usize> {
            let mut v: Vec<usize> = r
                .segs
                .iter()
                .filter_map(|s| match s {
                    Seg::Stem(k) | Seg::Through(k) => Some(*k),
                    Seg::Join { from, .. } => Some(*from),
                    Seg::Arm { .. } | Seg::Tail(_) => None,
                })
                .collect();
            v.sort_unstable();
            v.dedup();
            v
        };
        // 行底有线的道：贯穿的、本行提交往下接第一个父提交的、合并另一端弯过去的。
        let at_bottom = |r: &GraphRow| -> Vec<usize> {
            let mut v: Vec<usize> = r
                .segs
                .iter()
                .filter_map(|s| match s {
                    Seg::Through(k) | Seg::Tail(k) => Some(*k),
                    Seg::Arm { to, .. } => Some(*to),
                    Seg::Stem(_) | Seg::Join { .. } => None,
                })
                .collect();
            v.sort_unstable();
            v.dedup();
            v
        };
        let check = |rows: &[GraphRow], what: &str| {
            for (i, r) in rows.iter().enumerate() {
                if i + 1 < rows.len() {
                    assert_eq!(
                        at_bottom(r),
                        at_top(&rows[i + 1]),
                        "{what}：第 {i} 行行底是 {:?}，第 {} 行行顶却接住 {:?}",
                        at_bottom(r),
                        i + 1,
                        at_top(&rows[i + 1])
                    );
                }
            }
            // 顶上不许有悬空的线走进来，尾巴上也不许有走不完的都裁干净。
            if let Some(first) = rows.first() {
                assert!(at_top(first).is_empty(), "{what}：第一行之上就有线：{:?}", at_top(first));
            }
            if let Some(last) = rows.last() {
                assert!(
                    at_bottom(last).is_empty(),
                    "{what}：最后一行下面还挂着 {:?} 截没人接的线",
                    at_bottom(last)
                );
            }
        };
        // 直排历史（全在第 0 道）和菱形（同一条提交被排在几道上）是两种截然不同的接法，
        // 只钉一种等于给另一半留了盲区。列表是**新的在上**，`layout_graph` 认的就是这个顺序。
        check(&layout_graph(&branch_commits()), "菱形 + 两次合并");
        let linear: Vec<Commit> = (0..6)
            .rev()
            .map(|i| Commit {
                id: format!("c{i}"),
                short_id: format!("c{i}"),
                author: "包融".to_owned(),
                author_email: "br@example.com".to_owned(),
                date: "2026-10-20T11:41:07+08:00".to_owned(),
                subject: format!("主题{i}"),
                parents: if i == 0 { vec![] } else { vec![format!("c{}", i - 1)] },
            })
            .collect();
        check(&layout_graph(&linear), "直排历史");
    }

    /// 图元里的**线段与弯线**，各带上自己那一笔的颜色。`graph_marks` 只要形状，
    /// 「颜色连不连贯」那条判据必须连色一起问——线条接得上却换了色，看着还是一截断的。
    fn graph_strokes(out: &egui::FullOutput) -> (Vec<([Pos2; 2], Color32)>, Vec<([Pos2; 4], Color32)>) {
        let in_content = |c: &egui::epaint::ClippedShape| c.clip_rect.min.x >= SIDEBAR_W - 0.5;
        let lane32 = |col: Color32| LANE_COLORS.contains(&col);
        let solid = |m: &egui::epaint::ColorMode| match m {
            egui::epaint::ColorMode::Solid(c) if lane32(*c) => Some(*c),
            _ => None,
        };
        let mut lines = Vec::new();
        let mut curves = Vec::new();
        for c in &out.shapes {
            if !in_content(c) {
                continue;
            }
            match &c.shape {
                egui::Shape::LineSegment { points, stroke } if lane32(stroke.color) => lines.push((*points, stroke.color)),
                egui::Shape::CubicBezier(b) => {
                    if let Some(col) = solid(&b.stroke.color) {
                        curves.push((b.points, col));
                    }
                }
                _ => {}
            }
        }
        (lines, curves)
    }

    /// 一截弯线的颜色由**还悬着的那一头**定：往下甩去接别的道的那头（`Arm`）、
    /// 从上面一路走进本行的那头（`Join`）。接住圆点的那一头不算——那颗点是它 own 那道的色。
    /// 上面那条 `every_line_that_enters_a_row_leaves_it_again` 判的是「线接得上」，
    /// 这一条判的是「颜色也接得上」：换色在行的边界上等于又断了一截，而这正是这次报上来的症状。
    #[test]
    fn a_curve_is_coloured_by_the_end_that_is_still_hanging() {
        let out = frame_at(&mut branched(), WIN_W, WIN_H + STATUS_H);
        let (dots, _, _) = graph_marks(&out);
        let left = dots.iter().map(|d| d.x).fold(f32::INFINITY, f32::min);
        // 圆点所在的 y 就是那一行的中心：弯线有一头必须正好落在那儿，另一头落在行边界上。
        let at_dot = |y: f32| dots.iter().any(|d| (d.y - y).abs() < 0.6);
        let lane_of = |x: f32| ((x - left) / LANE_W).round() as usize;
        let (_, curves) = graph_strokes(&out);
        assert!(!curves.is_empty(), "帧里一条弯线都没有，下面那圈断言是空判");
        let mut down = 0;
        let mut up = 0;
        for (pts, col) in &curves {
            let (a, b) = (pts[0], pts[3]);
            let (hanging, joined) = match (at_dot(a.y), at_dot(b.y)) {
                (false, true) => (a, b),
                (true, false) => (b, a),
                both => panic!("一条弯线的两端落在圆点中心线上的个数是 {both:?}，两头都该有去处：{pts:?}"),
            };
            let lane = lane_of(hanging.x);
            assert_eq!(
                *col,
                lane_color(lane),
                "弯线悬着的那头在第 {lane} 道（{:?}），上的却是 {col:?} 的色——行的边界上会换色，看着就是断了一截",
                hanging
            );
            assert!(
                (lane_of(joined.x) as f32 - (joined.x - left) / LANE_W).abs() < 0.2,
                "弯线接圆点的那头没落在车道中心上：{:?}",
                joined
            );
            // 悬着的那头在下面 = 本行往别的道甩出去（`Arm`），在上面 = 别的道走进本行（`Join`）。
            if hanging.y > joined.y {
                down += 1;
            } else {
                up += 1;
            }
        }
        assert!(down > 0 && up > 0, "这一帧只出现了一种弯线（往下 {down} 条、往上 {up} 条），两种颜色的走法只验了一半");
    }

    /// 整列都得待在那 49pt 里。圆点、竖线、弯线的端点一个都不许越界——越出去就是压到提交号那一列。
    #[test]
    fn the_graph_never_escapes_its_column() {
        // 窗口临时加高一格状态栏的高度：这条判的是图元越不越出列，不是一屏塞得下几条。
        let out = frame_at(&mut branched(), WIN_W, WIN_H + STATUS_H);
        let (dots, lines, arms) = graph_marks(&out);
        assert_eq!(dots.len(), 7, "七条提交该有七个点");
        // 两次合并各一条 `Arm`，并回 `L1` 那一行再把上面两条道各自接回圆点、各一条 `Join`
        // ——两种在形状上是同一种图元（弯线），所以这里一起数。
        assert_eq!(arms.len(), 4, "两次合并 + 两截并回，该有四条弯线");
        for x in dots
            .iter()
            .map(|d| d.x)
            .chain(lines.iter().flat_map(|p| [p[0].x, p[1].x]))
            .chain(arms.iter().flat_map(|p| [p[0].x, p[3].x]))
        {
            assert!(
                x > SIDEBAR_W && x < SIDEBAR_W + COL_GRAPH,
                "图元落在 x={x}，越出 {COL_GRAPH}pt 那一列"
            );
        }
    }

    /// §2 的图列只有 **48pt**，`theme.rs` 里那句「四道落在 12/22/32/42、圆点最右到 46」是
    /// S6-4 拍的（`LANE0_X 12` + `LANE_W 10`）。这条判据存在的全部理由：**原来的夹具一条都不
    /// 验它**——`branch_commits()` 最多同时占 3 条道，反向变异把 `LANE_W` 从 10 换成 12 时
    /// 全套 177 条只红了一条（那条还是钉字面值的），第 3 道的圆心 188+12+36=**236** 正好压在
    /// 列的右边界上、圆点右沿 240 已经越出去 4pt，而 `the_graph_never_escapes_its_column`
    /// 比的是**圆心**、且拿 `COL_GRAPH` 常量比自己，两头都看不见。
    /// 于是这里用一枚**八爪合并**（一个提交四个父亲）把四条道真占满，再按**圆点右沿**判，
    /// 边界写死字面量 48（§2 给的列宽）而不是 `COL_GRAPH`。
    #[test]
    fn four_lanes_stay_inside_the_forty_eight_point_column() {
        let node = |id: &str, parents: &[&str]| Commit {
            id: id.to_owned(),
            short_id: id.to_owned(),
            subject: format!("主题{id}"),
            author: "包融".to_owned(),
            author_email: "br@example.com".to_owned(),
            date: "2026-10-20T11:41:07+08:00".to_owned(),
            parents: parents.iter().map(|p| p.to_string()).collect(),
        };
        let commits = vec![
            node("O", &["L", "B", "C", "D"]),
            node("D", &["L"]),
            node("C", &["L"]),
            node("B", &["L"]),
            node("L", &["R"]),
            node("R", &[]),
        ];
        let lanes: Vec<usize> = layout_graph(&commits).iter().map(|r| r.lane).collect();
        assert_eq!(
            lanes.iter().max(),
            Some(&3),
            "夹具自己没占满四条道（读到 {lanes:?}），下面那条越界判据就成了空判"
        );
        let mut app = filled(1, &[]);
        let snap = app.snap.as_mut().expect("filled 造好了快照");
        snap.graph = layout_graph(&commits);
        snap.commits = commits;
        let out = frame_at(&mut app, WIN_W, WIN_H + STATUS_H);
        let (dots, _, _) = graph_marks(&out);
        assert!(dots.len() >= 4, "六条提交只画了 {} 个点，图序列没进帧", dots.len());
        // 第 0 道到第 3 道都得有圆点落过，否则「四条道装得下」没被真画出来验过。
        assert_eq!(
            lanes_of(&dots).into_iter().collect::<std::collections::HashSet<_>>(),
            (0..4).collect::<std::collections::HashSet<_>>(),
            "落图的圆点没铺满四条道：{dots:?}"
        );
        for d in &dots {
            assert!(
                d.x - 4.0 >= SIDEBAR_W && d.x + 4.0 <= SIDEBAR_W + 48.0,
                "半径 4 的圆点落在 x={:?}，左右沿 {:?}..{:?} 越出 §2 那 48pt 的图列（{SIDEBAR_W}..{}）",
                d.x,
                d.x - 4.0,
                d.x + 4.0,
                SIDEBAR_W + 48.0
            );
        }
    }

    /// 排一遍图序列是**整份提交列表**的遍历。放在帧里，500 条提交会把每帧都变成一次图算法，
    /// 所以它只在取数据那一步跑：造好数据 = 一次，之后五帧还是一次。
    #[test]
    fn the_graph_is_laid_out_once_per_snapshot_not_per_frame() {
        let before = graph_layouts();
        let mut app = loaded();
        assert_eq!(graph_layouts(), before + 1, "造快照时该排一次图序列");
        for _ in 0..5 {
            frame(&mut app);
        }
        assert_eq!(
            graph_layouts(),
            before + 1,
            "跑完五帧多排了 {} 次：图序列没跟着 snapshot 缓存",
            graph_layouts() - before - 1
        );
    }

    /// 筛过的日志**不画图序列**：行与行断了，竖线会连到一条没显示的提交上，看着像 bug。
    #[test]
    fn a_filtered_log_leaves_the_graph_column_empty() {
        let mut app = loaded();
        app.log_filter = "主题2".to_owned();
        let out = frame(&mut app);
        let (dots, lines, arms) = graph_marks(&out);
        assert!(
            dots.is_empty() && lines.is_empty() && arms.is_empty(),
            "筛过的日志里还画了 {} 个点、{} 条线、{} 条弯线",
            dots.len(),
            lines.len(),
            arms.len()
        );
        // 但文字照排——留空的是那一列，不是整块日志。
        assert!(
            texts(&out).iter().any(|(s, _)| s.starts_with("主题")),
            "筛完连提交行都没了"
        );
        // 虚拟行那枚**空心环**照画：它标的不是图序列，而是「这一行不是提交」。
        // 上面那条「一条线都没有」必须靠砍掉环下面那根线来满足，不能连环一起砍掉。
        assert_eq!(rings(&out).len(), 1, "筛过之后连虚拟行那枚环也没了");
    }

    /// 提交号那一整列在 §2 里没有（四列 = 图 48 | 提交信息 | 作者 96 | 日期 78），S6-4 把它删了。
    /// **删列不等于删信息**：筛选条还吃 `short_id` 前缀（`app.rs` 里 `c.short_id.starts_with(&q)`
    /// 那一挡），输一段号还能把那条提交捞出来。实测两轮变异：删掉那一挡 → 第一条红（`[]`）；
    /// 把整个谓词写成恒真 → 还是第一条红（捞出三条）。
    /// **所以第二条断言本轮没有独立杀伤路径**（任何放过 `zzzz` 的改法几乎都同时放过 `a0001`，
    /// 先红在第一条）——它留在这儿是为了把「筛过之后真的变少」这件事写进同一格，别当已验。
    #[test]
    fn the_filter_still_finds_a_commit_by_its_short_id() {
        let mut app = filled(3, &[]);
        app.log_filter = "a0001".to_owned();
        let subjects = |out: &egui::FullOutput| -> Vec<String> {
            texts(out)
                .into_iter()
                .map(|(s, _)| s)
                .filter(|s| s.starts_with("主题"))
                .collect()
        };
        let hit = subjects(&frame(&mut app));
        assert_eq!(hit, vec!["主题1：一条中文提交信息"], "按提交号前缀筛，捞出来的不是那一条：{hit:?}");
        app.log_filter = "zzzz".to_owned();
        let miss = subjects(&frame(&mut app));
        assert!(miss.is_empty(), "一个不存在的前缀捞出了 {} 条：筛选没起作用", miss.len());
    }

    /// 图元也必须按窗口排：提交 40 → 4000，一帧里的圆点数不许变。
    /// 这条专门补 `a_frame_paints_the_widget` 那个坑的反面——点数落在图上，所以数得出来。
    #[test]
    fn graph_marks_are_windowed_too() {
        let few = graph_marks(&frame(&mut filled(40, &[]))).0.len();
        let many = graph_marks(&frame(&mut filled(4000, &[]))).0.len();
        assert!(few > 1, "40 条提交只画出 {few} 个点，图序列根本没进帧");
        assert_eq!(few, many, "提交 40→4000，圆点 {few}→{many}：图序列没跟着虚拟化");
    }

    /// 带事件的帧：`frame()` 是它的空事件特例。键盘输入和点击都得走这条路才叫真输入。
    fn frame_events(app: &mut Gitx, events: Vec<egui::Event>) -> egui::FullOutput {
        let ctx = egui::Context::default();
        style(&ctx);
        let mut out = ctx.run_ui(raw_input(events), |ui| app.shell(ui));
        out.textures_delta.clear();
        out
    }

    /// 同 `frame`，但指定这一帧窗口有没有焦点。`失焦 → 聚焦` 那一下的抓取靠它造：
    /// 壳里判的是 `i.focused` 的跳变（`Event::WindowFocused` 被 egui 0.37 从 `i.events` 滤掉了，
    /// 喂事件那条路量不到）。
    fn frame_focus(app: &mut Gitx, focused: bool) -> egui::FullOutput {
        let ctx = egui::Context::default();
        style(&ctx);
        let mut input = raw_input(Vec::new());
        input.focused = focused;
        let mut out = ctx.run_ui(input, |ui| app.shell(ui));
        out.textures_delta.clear();
        out
    }

    /// 同 `frame`，但把 egui 时钟拨到 `secs`——toast 的 8 秒超时判据靠它造「时间已经过去」。
    /// 每帧都是新 `Context`，时钟只来自 `RawInput::time`，state 里的 `note_at` 跨帧留存。
    fn frame_at_time(app: &mut Gitx, secs: f64) -> egui::FullOutput {
        let ctx = egui::Context::default();
        style(&ctx);
        let mut input = raw_input(Vec::new());
        input.time = Some(secs);
        let mut out = ctx.run_ui(input, |ui| app.shell(ui));
        out.textures_delta.clear();
        out
    }

    fn raw_input(events: Vec<egui::Event>) -> egui::RawInput {
        raw_input_at(WIN_W, WIN_H, events)
    }

    fn frame_at(app: &mut Gitx, w: f32, h: f32) -> egui::FullOutput {
        let ctx = egui::Context::default();
        style(&ctx);
        let mut out = ctx.run_ui(raw_input_at(w, h, Vec::new()), |ui| app.shell(ui));
        out.textures_delta.clear();
        out
    }

    /// 带一个「鼠标在这儿」的帧：hover 那一档底色只能这样问（`frame()` 的输入里根本没有指针位）。
    fn frame_with_pointer(app: &mut Gitx, at: egui::Pos2) -> egui::FullOutput {
        let ctx = egui::Context::default();
        style(&ctx);
        let mut out = ctx.run_ui(
            raw_input(vec![egui::Event::PointerMoved(at)]),
            |ui| app.shell(ui),
        );
        out.textures_delta.clear();
        out
    }

    fn raw_input_at(w: f32, h: f32, events: Vec<egui::Event>) -> egui::RawInput {
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(w, h))),
            // 写 true 只是让无头帧长得像真窗口。**实测把它改成 false，全套判据一条都不红**：
            // `TextEdit` 收不收文本看的是 memory 里的**控件焦点**（`filtered_events`），不是这个窗口位。
            // 记在这儿是因为反过来说「焦点靠它」会是假话。
            focused: true,
            events,
            ..Default::default()
        }
    }

    /// 找一块文字在窗口里的落点（按**前缀**匹配第一块）。
    fn locate(ctx: &egui::Context, app: &mut Gitx, label: &str) -> Option<Pos2> {
        let mut out = ctx.run_ui(raw_input(Vec::new()), |ui| app.shell(ui));
        let hit = out.shapes.iter().find_map(|c| match &c.shape {
            egui::Shape::Text(t) if t.galley.text().starts_with(label) => {
                // galley.rect 是文字自己的局部矩形，加上 text.pos 才落到窗口坐标里。
                Some(t.galley.rect.translate(t.pos.to_vec2()).center())
            }
            _ => None,
        });
        out.textures_delta.clear();
        hit
    }

    /// 同上，但按**包含**匹配。文件行前面还带着状态符号（`M  src/loose.rs`），
    /// 按前缀找就永远找不到。
    fn locate_has(ctx: &egui::Context, app: &mut Gitx, needle: &str) -> Option<Pos2> {
        let mut out = ctx.run_ui(raw_input(Vec::new()), |ui| app.shell(ui));
        let hit = out.shapes.iter().find_map(|c| match &c.shape {
            egui::Shape::Text(t) if t.galley.text().contains(needle) => {
                Some(t.galley.rect.translate(t.pos.to_vec2()).center())
            }
            _ => None,
        });
        out.textures_delta.clear();
        hit
    }

    /// 一个**已经空跑过一遍**的 `Context`。egui 0.37 的坑（拿纯 egui 两三行复现过，与本项目无关）：
    /// 刚 `Context::default()` 出来的上下文，**第一遍不画 `Order::Foreground` 那一层**——同一遍里
    /// 面板的 `ui.label` 有形状，`Area::order(Foreground)` 里的 label 一个都没有；第二遍才出现。
    /// 不是「这个 Area 第一次出现」：换一个已经跑过很多遍的 Context，每遍都换全新 id 的卡照样画得出。
    /// 模态卡就画在那一层上，所以**凡是要在卡上定位文字的助手都得先空跑一遍**，否则是假红
    /// （「输入框没找到」）连带假绿（遮罩那条会以为是遮罩挡住了，其实那一遍卡根本没画）。
    fn warm(app: &mut Gitx) -> egui::Context {
        let ctx = egui::Context::default();
        style(&ctx);
        ctx.run_ui(raw_input(Vec::new()), |ui| app.shell(ui))
            .textures_delta
            .clear();
        ctx
    }

    /// 在模态卡上点一项，或隔着卡点它后面那一行。必须走 `warm`，不能用 `click_text`。
    fn click_warm(app: &mut Gitx, label: &str) -> bool {
        let ctx = warm(app);
        let Some(at) = locate(&ctx, app, label) else { return false };
        click_at(&ctx, app, at);
        true
    }

    /// 卡**已经画得出来**的那一帧：先按 `warm` 空跑一遍，再取第二遍的形状。
    /// 直接拿 `frame()` 那一遍问模态卡的形状会问出「遮罩没画」这种假红——也包括假绿。
    fn warm_frame(app: &mut Gitx) -> egui::FullOutput {
        let ctx = warm(app);
        let mut out = ctx.run_ui(raw_input(Vec::new()), |ui| app.shell(ui));
        out.textures_delta.clear();
        out
    }

    /// `warm_frame` 那一套，但**时钟在走**：同一个 Context 里连喂 8 帧，`RawInput::time`
    /// 从 0 涨到 `secs`，取最后一帧。
    /// 为什么要它：egui 的 `Area` 默认带淡入（area.rs:152 `fade_in: true`，算式在 698），
    /// 整层颜色按 `(i.time - 这层第一次出现的时间) / global_style().animation_time`（默认 0.2s）
    /// 乘一遍不透明度。`raw_input` 不给 `time`（留 `None` 时 egui 自己去取墙上时钟），两帧之间
    /// 只隔几十微秒，所以逐帧问下去那一层**停在淡入的第一格**（实测卡底 255 的白被乘成 60，
    /// 连遮罩的 80 也只剩 19）——形状在、位置对，颜色不是本来的颜色。要看「淡完那一格」
    /// 只能把钟拨起来。
    fn settled_frame(app: &mut Gitx, secs: f64) -> egui::FullOutput {
        let ctx = egui::Context::default();
        style(&ctx);
        // 头一帧就是 `warm` 那一遍空跑（`Order::Foreground` 那层要到第二遍才画，见 `warm`），
        // 时间戳从 0 起：`Area` 把「第一次出现」记在 Context 里，所以这一整套必须共用一个
        // Context、且**每一帧都给显式 `time`**——留 `None` 会让 egui 自己取墙上时钟，
        // 那和后面这些 0.05、0.10… 不在同一个刻度上，年龄算出来是负的，淡入永远走不完。
        let mut out = ctx.run_ui(raw_timed(0.0), |ui| app.shell(ui));
        out.textures_delta.clear();
        for i in 1..=8 {
            let mut next = ctx.run_ui(raw_timed(secs * i as f64 / 8.0), |ui| app.shell(ui));
            // 换掉上一帧时那份纹理增量得先 `clear`：中缝里没人消费它，留着不放会在 drop 时 panic。
            next.textures_delta.clear();
            out = next;
        }
        out
    }

    /// `raw_input` 那一格，但把 egui 的时钟钉在 `secs`（见 `settled_frame` 为什么要钉）。
    fn raw_timed(secs: f64) -> egui::RawInput {
        let mut ri = raw_input(Vec::new());
        ri.time = Some(secs);
        ri
    }

    /// 无头往输入框里敲字。焦点必须在**同一个 Context** 里拿到（见 `click_at`）。
    /// 喂的是 `Event::Text`：macOS 拼音输入法上屏那一刻交给控件的就是这个事件，
    /// 所以这条走的是真输入路径，不是绕过控件直接改字段。
    /// 卡里的输入框只有第二遍才画得出来，所以用 `warm` 起帧（见那儿那段实测）。
    fn type_into(app: &mut Gitx, hint: &str, text: &str) -> bool {
        let ctx = warm(app);
        let Some(at) = locate(&ctx, app, hint) else { return false };
        click_at(&ctx, app, at);
        // 点完那帧才 request_focus，所以文本得下一帧才喂。
        ctx.run_ui(
            raw_input(vec![egui::Event::PointerMoved(at), egui::Event::Text(text.to_owned())]),
            |ui| app.shell(ui),
        )
        .textures_delta
        .clear();
        true
    }

    /// 敲字 + 回车，**全程共用一个 `Context`**。这一点是必须的：搜索那格的触发读的是
    /// `resp.lost_focus() && key_pressed(Enter)`，而控件焦点记在 `Context` 的 memory 里
    /// ——`press()` 每帧换一个 Context（见 `frame_events`），拿它按回车等于在没有焦点的窗口里
    /// 按回车，永远接不住。回车按 `press` 同样的两帧（按下、松手）喂。
    /// 返回 false = 那一格的占位词没画出来。
    fn type_into_and_enter(app: &mut Gitx, hint: &str, text: &str) -> bool {
        let ctx = warm(app);
        let Some(at) = locate(&ctx, app, hint) else { return false };
        click_at(&ctx, app, at);
        let mut feed = |events: Vec<egui::Event>| {
            ctx.run_ui(raw_input(events), |ui| app.shell(ui))
                .textures_delta
                .clear();
        };
        feed(vec![egui::Event::PointerMoved(at), egui::Event::Text(text.to_owned())]);
        let key = |pressed: bool| egui::Event::Key {
            key: egui::Key::Enter,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        feed(vec![egui::Event::PointerMoved(at), key(true)]);
        feed(vec![egui::Event::PointerMoved(at), key(false)]);
        true
    }

    // --------------------------------------------------------------- 卡上定位三件套
    //
    // 面板上的词和卡里的词撞得很凶：内联提交框的占位文字「提交摘要… (⌘/Ctrl+Enter 提交)」
    // 把卡里那一格「提交摘要」整个盖在前面，而 `locate` 是**前缀匹配、取 shapes 里第一块**，
    // 于是会把鼠标送到遮罩上、还以为点中了卡里那一格。所以凡在卡上点东西，一律先把范围
    // 收到卡片矩形里；按钮那一类再按整串相等（见 `click_card_button` 那段）。

    /// 此刻那张卡的矩形：和 `modal_layer` 用同一份 `card_rect`、同一块无头屏幕。
    /// 卡片矩形是**算出来的**（`rows()` × 那几条常量），不是从帧里量出来的——所以问尺寸的判据
    /// （`the_settings_card_is_as_tall_as_its_rows` 那三条）都不靠它，靠帧里那块白底。
    fn card_now(app: &Gitx) -> Rect {
        let m = app.modal.as_ref().expect("判据要在卡上点东西，可这会儿没有打开的卡");
        card_rect(m, Rect::from_min_size(pos2(0.0, 0.0), vec2(WIN_W, WIN_H)))
    }

    /// 卡里按文字找落点。`exact` = 整串相等；`foot` = 只看卡脚那一条带子（`modal_layer` 把两枚
    /// 按钮钉在 `card.max.y - MODAL_FOOT_H/2`，按钮只可能在那儿）。两个开关都要：提交卡的**标题**就叫
    /// 「提交」，和主按钮同名，光按整串相等认还是会点到标题上——那一格不吃点击，判据还以为
    /// 「点了没关 = 产品错了」。
    ///
    /// **只看卡底那一笔之后的文字**（和 `body_void` 同一道筛）。以前只按 `card.contains` 裁，
    /// 那句「遮罩后面那层的同名词挡不了道」是**尺寸巧合**：卡 268 高的时候暂存带里那格内联
    /// 提交框（占位词也是「提交摘要」）还在卡外头。S6-6 把行距 28→32、卡换成 560 宽那一档之后
    /// 卡长到 318，那格文字被装进了卡的矩形里，`find` 按**图层顺序**先撞上背景那一层，
    /// 点下去落到遮罩上 = 关卡（三条判据同时红在「这会儿没有打开的卡」）。
    /// 矩形包含 ≠ 那一层，判据自己也得按图层认。
    fn locate_card(
        ctx: &egui::Context,
        app: &mut Gitx,
        label: &str,
        exact: bool,
        foot: bool,
    ) -> Option<Pos2> {
        let card = card_now(app);
        let band = (card.max.y - MODAL_FOOT_H)..=card.max.y;
        let mut out = ctx.run_ui(raw_input(Vec::new()), |ui| app.shell(ui));
        let from = out
            .shapes
            .iter()
            .position(|c| {
                matches!(&c.shape, egui::Shape::Rect(r) if r.rect == card && r.fill != egui::Color32::TRANSPARENT)
            })
            .unwrap_or(0);
        let hit = out.shapes[from..].iter().find_map(|c| match &c.shape {
            egui::Shape::Text(t) => {
                let text = t.galley.text();
                let r = t.galley.rect.translate(t.pos.to_vec2());
                let named = if exact { text == label } else { text.starts_with(label) };
                let placed = card.contains(r.center()) && (!foot || band.contains(&r.center().y));
                (named && placed).then_some(r.center())
            }
            _ => None,
        });
        out.textures_delta.clear();
        hit
    }

    /// 在卡上点一项：说明行、勾选框、页签这一类按前缀就够。
    fn click_card(app: &mut Gitx, label: &str) -> bool {
        let ctx = warm(app);
        match locate_card(&ctx, app, label, false, false) {
            Some(at) => {
                click_at(&ctx, app, at);
                true
            }
            None => false,
        }
    }

    /// 在卡上点**按钮**（`hunk_button` 那一格落的文字就是按钮名本身）。
    fn click_card_button(app: &mut Gitx, label: &str) -> bool {
        let ctx = warm(app);
        match locate_card(&ctx, app, label, true, true) {
            Some(at) => {
                click_at(&ctx, app, at);
                true
            }
            None => false,
        }
    }

    /// 往卡里那一格文本框敲字（喂 `Event::Text`，和 `type_into` 同一条真输入通路）。
    fn type_into_card(app: &mut Gitx, hint: &str, text: &str) -> bool {
        let ctx = warm(app);
        let Some(at) = locate_card(&ctx, app, hint, false, false) else { return false };
        click_at(&ctx, app, at);
        ctx.run_ui(
            raw_input(vec![egui::Event::PointerMoved(at), egui::Event::Text(text.to_owned())]),
            |ui| app.shell(ui),
        )
        .textures_delta
        .clear();
        true
    }

    /// 卡上画没画出这个词（前缀）。第二遍才有卡，所以走 `warm`。
    fn card_has(app: &mut Gitx, label: &str) -> bool {
        let ctx = warm(app);
        locate_card(&ctx, app, label, false, false).is_some()
    }

    /// 卡脚上画没画出那枚**按钮**（整串相等 + 落在卡脚那一条带子里）。
    fn card_has_button(app: &mut Gitx, label: &str) -> bool {
        let ctx = warm(app);
        locate_card(&ctx, app, label, true, true).is_some()
    }

    /// 从顶栏那枚幽灵 tab「＋ 添加仓库」端出卡片（§2：入口住在 46pt 那条带里，旧的第二行
    /// tab 条已经并掉了）。字面以 `＋ ` 开头，所以按**包含**找、并且**问一嘴在不在顶栏**。
    fn open_add_card(app: &mut Gitx) {
        let ctx = egui::Context::default();
        style(&ctx);
        let at = locate_has(&ctx, app, "添加仓库").expect("顶栏上没有「＋ 添加仓库」那枚幽灵 tab");
        assert!(at.y < HEADER_H, "「＋ 添加仓库」不在顶栏那 46pt 里：y={}", at.y);
        click_at(&ctx, app, at);
        assert!(app.modal.is_some(), "点了「＋ 添加仓库」没开出卡");
    }

    /// ⌘/Ctrl+Enter。修饰键要**单独发一条 `ModifiersChanged`**——egui 的 `i.modifiers` 只由那条
    /// 事件更新，键盘事件自带的那份它不看（winit 也是这么发的：先修饰键、再按键）。
    fn press_mod_enter(app: &mut Gitx, m: egui::Modifiers) {
        let key = |pressed: bool| egui::Event::Key {
            key: egui::Key::Enter,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: m,
        };
        let mods = |e: egui::Modifiers| egui::Event::ModifiersChanged(e);
        frame_events(app, vec![mods(m), key(true)]).textures_delta.clear();
        frame_events(
            app,
            vec![key(false), mods(egui::Modifiers::NONE)],
        )
        .textures_delta
        .clear();
    }

    /// 起一个真 git 仓库：一次初始提交 + 一个**已暂存**的改动。
    /// 提交那条通路（点按钮 → core `git::commit` → 重新取快照）只有真仓库能验，
    /// 假 `Snapshot` 里的 `commit` 是会失败的。目录跑完删；断言挂了就留着看。
    /// `tag` 必须**每条判据一个**：目录名只有 pid + tag，并行跑的两条判据撞同一个 tag 会
    /// 互相 `remove_dir_all`，另一边正跑一半的 `git init` 就报「unable to get current working directory」。
    fn scratch_repo(tag: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "gitx-scratch-{}-{tag}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("造临时目录");
        let git = |args: &[&str]| {
            let out = std::process::Command::new("git")
                .args(args)
                .current_dir(&dir)
                .output()
                .expect("跑 git");
            assert!(
                out.status.success(),
                "git {args:?} 失败：{}",
                String::from_utf8_lossy(&out.stderr)
            );
        };
        git(&["init", "-q"]);
        // 默认分支名不能交给本机的 `init.defaultBranch`：本机配的是 `main`，CI 上是
        // `master`，而判据里到处把 `main` 写死（推送的 refspec、命中行的 `⤴main` 药丸）。
        // 用 `symbolic-ref` 而不是 `init -b`：前者任何 git 2.x 都有，后者要 2.28。
        git(&["symbolic-ref", "HEAD", "refs/heads/main"]);
        git(&["config", "user.email", "t@t.com"]);
        git(&["config", "user.name", "tester"]);
        std::fs::write(dir.join("a.txt"), "一行\n").unwrap();
        git(&["add", "a.txt"]);
        git(&["commit", "-q", "-m", "起点"]);
        // 再来一处改动并 `git add`，这样壳一打开就有「已暂存文件（1）」可提交。
        std::fs::write(dir.join("a.txt"), "一行\n第二行\n").unwrap();
        git(&["add", "a.txt"]);
        dir
    }

    /// 一帧一帧等到 `done` 成立；600 帧（约 3s）不够就带着 `note` 一起 panic。
    fn pump(app: &mut Gitx, done: impl Fn(&Gitx) -> bool) -> usize {
        let mut frames = 0;
        while !done(app) && frames < 600 {
            frame(app);
            frames += 1;
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert!(done(app), "{frames} 帧还没等到。note = {:?}", app.note);
        frames
    }

    /// 让壳自己跑一阵子真钟（至少 `dur`）。`pump` 等的是「发生了」，节流那两条判据
    /// 要的是「这段时间里什么都没发生」——反向等不了，只能给一段钟然后断言没有。
    fn idle(app: &mut Gitx, dur: std::time::Duration) {
        let end = std::time::Instant::now() + dur;
        while std::time::Instant::now() < end {
            frame(app);
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    }

    /// 打开真仓库，等到快照落地。
    fn open_repo(tag: &str) -> (Gitx, std::path::PathBuf) {
        let dir = scratch_repo(tag);
        let path = dir.to_str().expect("utf-8 路径").to_owned();
        let mut app = blank();
        app.open(&path);
        pump(&mut app, |a| a.snap.is_some());
        (app, dir)
    }

    /// 端到端：真敲字 → 真点击 → core 真提交 → 快照回来。
    /// 上一批留的那句「按钮 → 列表真的换了新内容，app 侧没断言」到这里才闭上。
    #[test]
    fn a_typed_message_and_a_click_lands_a_real_commit() {
        let (mut app, dir) = open_repo("land");
        let before = app.snap.as_ref().unwrap().commits.len();
        assert_eq!(
            app.snap.as_ref().unwrap().status.files.iter().filter(|f| f.staged).count(),
            1,
            "临时仓库该有一条已暂存的改动"
        );
        assert!(
            type_into(&mut app, "提交摘要", "补一条中文提交"),
            "提交框的占位文字没找到"
        );
        assert_eq!(app.commit_msg, "补一条中文提交", "敲的字没落到绑定上");
        assert!(click_text(&mut app, "提交到"), "没有「提交到 …」那颗按钮");
        pump(&mut app, |a| a.snap.as_ref().map(|s| s.commits.len()) == Some(before + 1));

        let snap = app.snap.as_ref().unwrap();
        assert_eq!(snap.commits.len(), before + 1, "提交没进日志");
        assert_eq!(snap.commits[0].subject, "补一条中文提交", "最新那一条不是刚提交的");
        assert!(snap.status.files.is_empty(), "提交完工作区还有文件：{:?}", snap.status.files);
        assert!(app.commit_msg.is_empty(), "提交成功后没清空那格信息");
        assert!(app.note.is_none(), "提交路上报了 note：{}", app.note.clone().unwrap_or_default());
        // 多出来的这条也得有图元——图序列是跟着 snapshot 一起重排的。
        assert_eq!(snap.graph.len(), snap.commits.len(), "提交完图序列和日志行号对不上");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// 造一份「远端已经推了、本地没拉」的仓库：bare origin + 本地一本（推上去、记了上游）
    /// + 另一本克隆往 origin 再推一条。返回（本地路径，装 origin/克隆的临时根）。
    ///
    /// `tag` 必须**每条判据一个**（同 `scratch_repo`）：两条并行跑在同一个目录上会互相删。
    fn remote_ahead_repo(tag: &str) -> (std::path::PathBuf, std::path::PathBuf) {
        let root = std::env::temp_dir().join(format!("gitx-remote-ahead-{}-{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("造临时目录");
        let origin = root.join("origin.git");
        git_in(&root, &["init", "--bare", "-q", "origin.git"]);

        // 本地这一本：真仓库 + 一条上游。`push -u` 是「上游」那两个字的来源。
        let local = scratch_repo(&format!("{tag}-ahead"));
        git_in(&local, &["remote", "add", "origin", origin.to_str().unwrap()]);
        git_in(&local, &["push", "-q", "-u", "origin", "main"]);

        // 另一本克隆往远端推一条：本地此刻还没抓，`origin/main` 停在「起点」。
        git_in(&root, &["clone", "-q", "origin.git", "other"]);
        let other = root.join("other");
        git_in(&other, &["config", "user.email", "t@t.com"]);
        git_in(&other, &["config", "user.name", "tester"]);
        std::fs::write(other.join("b.txt"), "远端\n").unwrap();
        git_in(&other, &["add", "-A"]);
        git_in(&other, &["commit", "-q", "-m", "远端那条"]);
        git_in(&other, &["push", "-q", "origin", "main"]);
        assert_ne!(
            git_in(&local, &["rev-parse", "origin/main"]),
            git_in(&origin, &["rev-parse", "main"]),
            "前置失效：本地那个远程跟踪指针已经是新的了"
        );
        (local, root)
    }

    /// 端到端：远端已经推了、本地没拉。打开仓库那一下后台**自己抓一次**，
    /// 列表里就该有远端那条，而且挂着 `origin/main` 药丸——不需要用户先按「抓取」。
    ///
    /// 用户报的两个缺口是同一处：「远程分支跟本地冲突」「远程提交了本地没拉」，
    /// 那几条只从 `refs/remotes/...` 可达。抓取是取数的前提（没抓本地连对象都没有），
    /// 试走 `HEAD ∪ 上游` 是画得出来的前提（见核心层 `the_current_scope_walks_the_upstream_too`）。
    #[test]
    fn opening_a_repo_fetches_so_remote_only_commits_appear() {
        let (local, root) = remote_ahead_repo("open");
        let path = local.to_str().expect("utf-8 路径").to_owned();
        let mut app = blank();
        app.open_fresh(&path);
        pump(&mut app, |a| {
            a.snap.as_ref().map(|s| s.commits.iter().any(|c| c.subject == "远端那条")).unwrap_or(false)
        });

        let snap = app.snap.as_ref().unwrap();
        let at = snap
            .commits
            .iter()
            .position(|c| c.subject == "远端那条")
            .unwrap_or_else(|| panic!("远端那条不在列表里：{:?}", snap.commits.iter().map(|c| &c.subject).collect::<Vec<_>>()));
        assert!(
            snap.badges[at].iter().any(|b| b.label == "origin/main"),
            "远端那条没挂 `origin/main` 药丸：{:?}",
            snap.badges[at]
        );
        assert_eq!(
            app.snap.as_ref().unwrap().status.behind,
            1,
            "快照里的「落后」没跟着抓取更新"
        );
        let _ = std::fs::remove_dir_all(&root);
        let _ = std::fs::remove_dir_all(&local);
    }

    /// 点顶栏那枚仓库 tab 也要抓一次：用户从别的仓库切回来，第一眼就该是远端最新的样子。
    /// 这条钉的是**入口**而不是 `open_fresh` 自己——「打开」那一族（首页卡片 / tab / 添加 / 克隆 /
    /// 启动恢复）走的是同一个函数，可 tab 那条路要穿过顶栏的点击分发，写丢一次就只剩首页能用。
    #[test]
    fn clicking_a_repo_tab_fetches_the_remote() {
        let (local, root) = remote_ahead_repo("tab");
        let path = local.to_str().expect("utf-8 路径").to_owned();
        let mut app = blank();
        app.repos.push(Repo {
            id: None,
            path: path.clone(),
            name: "tabrepo".to_owned(),
            added_at: None,
            last_fetched_at: None,
            group_name: String::new(),
        });
        let ctx = egui::Context::default();
        style(&ctx);
        let at = locate(&ctx, &mut app, "tabrepo").expect("顶栏没有「tabrepo」这枚 tab");
        click_at(&ctx, &mut app, at);
        assert_eq!(app.repo.as_deref(), Some(path.as_str()), "点了 tab 没换仓库");
        pump(&mut app, |a| {
            a.snap.as_ref().map(|s| s.commits.iter().any(|c| c.subject == "远端那条")).unwrap_or(false)
        });
        assert_eq!(app.snap.as_ref().unwrap().status.behind, 1, "点 tab 开仓库没抓远端");
        // 状态栏那格是「真的抓了一下」唯一看得见的地方：抓完留一句「已抓取」。
        pump(&mut app, |a| matches!(a.fetch_state, Some(FetchPhase::Done(_))));
        let out = frame(&mut app);
        assert!(
            visible_texts(&out).iter().any(|(s, _)| s == "已抓取"),
            "抓完了状态栏没报「已抓取」：{:?}",
            visible_texts(&out)
        );

        // 再点一次**同一枚** tab：刚抓过 5 分钟之内，这一下**不该**再问远端
        // （`FETCH_GAP`）。它和「切回来要抓」只差一个时间条件，写丢了就是每次点 tab
        // 都拿一次网络往返换一份不会变的列表。
        let other = root.join("other");
        std::fs::write(other.join("c.txt"), "又一条\n").unwrap();
        git_in(&other, &["add", "-A"]);
        git_in(&other, &["commit", "-q", "-m", "远端第二条"]);
        git_in(&other, &["push", "-q", "origin", "main"]);
        let at = locate(&ctx, &mut app, "tabrepo").expect("再点那一下找不到 tab 了");
        // 先清掉上一轮的回执：无头帧的 egui 时钟不动，`Done(t)` 不会自己过期。
        app.fetch_state = None;
        click_at(&ctx, &mut app, at);
        // 点 tab 会先把 `snap` 清掉再发本地快照：等它落地，不然下面读到的是 None。
        pump(&mut app, |a| a.snap.is_some());
        // 排队那 350ms 也走过一遍：到点了也不该有请求发出去。
        idle(&mut app, FETCH_DEBOUNCE + std::time::Duration::from_millis(250));
        assert!(app.fetch_state.is_none(), "5 分钟之内又发了一次抓取");
        assert!(
            app.snap.as_ref().unwrap().commits.iter().all(|c| c.subject != "远端第二条"),
            "5 分钟之内又抓了一遍远端"
        );
        assert_eq!(app.snap.as_ref().unwrap().status.behind, 1, "5 分钟之内又抓了一遍远端");

        // 把「上次抓过」往前拨到 5 分钟以外：同一下点击就该真的去抓了。
        // 这条把上一段钉成「只差时间条件」——不是那一下点击根本没被接住。
        app.last_fetch.insert(
            path.clone(),
            std::time::Instant::now() - FETCH_GAP - std::time::Duration::from_secs(1),
        );
        let at = locate(&ctx, &mut app, "tabrepo").expect("过点之后再点，找不到 tab 了");
        click_at(&ctx, &mut app, at);
        pump(&mut app, |a| {
            a.snap.as_ref().map(|s| s.commits.iter().any(|c| c.subject == "远端第二条")).unwrap_or(false)
        });
        assert_eq!(app.snap.as_ref().unwrap().status.behind, 2, "过了 5 分钟点 tab 还是没抓");
        let _ = std::fs::remove_dir_all(&root);
        let _ = std::fs::remove_dir_all(&local);
    }

    /// 切出去再切回来：回前台那一下也抓一次，但同样受 5 分钟闸门管住
    /// （`FETCH_GAP`）——alt-tab 比点 tab 频繁得多，每次都抓就是拿往返换一份不会变的列表。
    ///
    /// 这条同时钉住「这一路写在 `shell` 里」：写在 `eframe::App::ui` 里的话，无头判据
    /// 调的是 `shell()`，那一段根本走不到，这条判据直接等不到那一下。
    #[test]
    fn coming_back_to_the_window_fetches_but_not_more_often_than_the_gap() {
        let (local, root) = remote_ahead_repo("focus");
        let path = local.to_str().expect("utf-8 路径").to_owned();
        let mut app = blank();
        app.open_fresh(&path);
        // 等抓到之后那一份列表（`behind == 1` 才是抓后的快照；第一份是本地的）。
        // 只看回执不够：`Fetched` 可能先于**抓后**那份 `Loaded` 到，甚至先于第一份。
        pump(&mut app, |a| a.snap.as_ref().map(|s| s.status.behind == 1).unwrap_or(false));
        assert_eq!(app.snap.as_ref().unwrap().status.behind, 1, "开仓库那一下没抓到");

        let other = root.join("other");
        std::fs::write(other.join("d.txt"), "回前台\n").unwrap();
        git_in(&other, &["add", "-A"]);
        git_in(&other, &["commit", "-q", "-m", "远端第二条"]);
        git_in(&other, &["push", "-q", "origin", "main"]);

        // 刚抓过就切回来：排队进了 `schedule_fetch`，但 5 分钟那条挡着，到点也不发。
        // 先把上一轮的回执（`已抓取`）清掉：无头帧的 egui 时钟不动，`Done(t)` 不会自己过期，
        // 留着它就分不清「这一轮没抓」和「上一轮抓完了」。
        app.fetch_state = None;
        frame_focus(&mut app, false);
        frame_focus(&mut app, true);
        idle(&mut app, FETCH_DEBOUNCE + std::time::Duration::from_millis(250));
        // 「一个请求都没发」比「列表没变」更准：`Fetching` 在 `fetch_quiet` 之前就发出来了，
        // 只要这一格没亮，就没有网络往返——而列表没变还可能是抓了但没成。
        assert!(app.fetch_state.is_none(), "刚抓过，切回来又发了一次抓取");
        assert!(
            app.snap.as_ref().unwrap().commits.iter().all(|c| c.subject != "远端第二条"),
            "刚抓过，切回来又抓了一遍"
        );

        // 拨过 5 分钟：同一下切回来就该真的抓了。
        app.last_fetch.insert(
            path.clone(),
            std::time::Instant::now() - FETCH_GAP - std::time::Duration::from_secs(1),
        );
        frame_focus(&mut app, false);
        frame_focus(&mut app, true);
        pump(&mut app, |a| {
            a.snap.as_ref().map(|s| s.commits.iter().any(|c| c.subject == "远端第二条")).unwrap_or(false)
        });
        assert_eq!(app.snap.as_ref().unwrap().status.behind, 2, "回前台没把第二条抓回来");
        let _ = std::fs::remove_dir_all(&root);
        let _ = std::fs::remove_dir_all(&local);
    }

    /// 抓不到也要说一句。抓一次之后 5 分钟之内不会再自己抓（`FETCH_GAP`），
    /// 那段安静期里「没抓到远端」是用户唯一能得知列表不是最新的地方——
    /// 只报成功的话，离线打开仓库看到的是一份陈列表配一句「已抓取」。
    #[test]
    fn a_failed_fetch_says_so_instead_of_pretending() {
        let (local, root) = remote_ahead_repo("fail");
        // 远端地址指向一条不存在的路：`git fetch --all` 立刻失败，不碰网络也不等超时。
        git_in(&local, &["remote", "set-url", "origin", "/nonexistent/gitx-origin.git"]);
        let path = local.to_str().expect("utf-8 路径").to_owned();
        let mut app = blank();
        app.open_fresh(&path);
        pump(&mut app, |a| matches!(a.fetch_state, Some(FetchPhase::Failed(_))));
        let out = frame(&mut app);
        assert!(
            visible_texts(&out).iter().any(|(s, _)| s == "没抓到远端"),
            "抓失败了状态栏没说一句：{:?}",
            visible_texts(&out)
        );
        // 失败不弹 toast：离线打开仓库是常态，不该每次开仓库都糊一条横幅。
        assert!(app.note.is_none(), "抓失败弹了 toast：{:?}", app.note);
        let _ = std::fs::remove_dir_all(&root);
        let _ = std::fs::remove_dir_all(&local);
    }

    /// 连着开两本：只有最后停留那一本真的抓。前一那一本一个请求都不该发——
    /// 一串切换里每本都抓一次，换来的是几次没人看的网络往返（`FETCH_DEBOUNCE`）。
    ///
    /// 前一本**没抓过**这件事只能从它自己的列表看出来：它那边「远端已经推了、本地没拉」
    /// 的那条不在，`behind` 还是 0。真抓了的话这两条都会变。
    #[test]
    fn switching_tabs_quickly_fetches_only_the_last_one() {
        let (first, first_root) = remote_ahead_repo("switch-a");
        let (second, second_root) = remote_ahead_repo("switch-b");
        let (a, b) = (
            first.to_str().expect("utf-8 路径").to_owned(),
            second.to_str().expect("utf-8 路径").to_owned(),
        );
        let mut app = blank();
        app.open_fresh(&a);
        // 第二下在排队那段里落到：槽位只有一个，后一次顶掉前一次。
        app.open_fresh(&b);
        pump(&mut app, |app| {
            app.snap
                .as_ref()
                .map(|s| s.commits.iter().any(|c| c.subject == "远端那条"))
                .unwrap_or(false)
        });
        assert_eq!(app.snap.as_ref().unwrap().status.behind, 1, "最后停留那一本没抓");

        // 回头看第一本：它那一次的队被顶掉了，远端那条不该在。
        app.open(&a);
        pump(&mut app, |app| app.snap.is_some());
        let snap = app.snap.as_ref().unwrap();
        assert!(
            snap.commits.iter().all(|c| c.subject != "远端那条"),
            "被顶掉的那一本也抓了一次：{:?}",
            snap.commits.iter().map(|c| &c.subject).collect::<Vec<_>>()
        );
        assert_eq!(snap.status.behind, 0, "被顶掉的那一本也抓了一次");
        let _ = std::fs::remove_dir_all(&first_root);
        let _ = std::fs::remove_dir_all(&first);
        let _ = std::fs::remove_dir_all(&second_root);
        let _ = std::fs::remove_dir_all(&second);
    }

    /// amend：勾上「修正上一条」之后，提交按钮/⌘Enter 落地的是 `--amend`——
    /// 提交条数不变、上一条换成新信息、已暂存内容并进同一条，落地后勾自动去掉。
    #[test]
    fn ticking_amend_rewrites_head_instead_of_adding_a_commit() {
        let (mut app, dir) = open_repo("amend");
        let before = app.snap.as_ref().unwrap().commits.len();
        assert!(click_text(&mut app, "修正上一条"), "提交框里没有「修正上一条」");
        assert!(app.amend, "点了勾但 app.amend 还是 false");
        assert!(type_into(&mut app, "提交摘要", "改写后的提交"), "提交摘要没找到");
        // 用按钮而不是 ⌘Enter：勾选框刚被点过，焦点还在它身上，Enter 可能被当成
        // 勾选框的激活键（把勾又按掉）。按钮和回车最终都走同一个 `Action::Amend`。
        assert!(click_text(&mut app, "修正上一条提交"), "勾上之后按钮没换成「修正上一条提交」");
        assert!(app.modal.is_some(), "amend 没先问一句");
        assert!(click_warm(&mut app, "确定"), "确认卡上没有「确定」");
        pump(&mut app, |a| {
            a.snap
                .as_ref()
                .and_then(|s| s.commits.first())
                .map(|c| c.subject == "改写后的提交")
                .unwrap_or(false)
        });

        let snap = app.snap.as_ref().unwrap();
        assert_eq!(snap.commits.len(), before, "amend 多出了一条提交");
        assert!(!app.amend, "amend 落地后勾还留着");
        assert!(
            git_in(&dir, &["show", "HEAD:a.txt"]).contains("第二行"),
            "已暂存的内容没并进 amend 后的 HEAD"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// 整份差异里有多个文件时，每个文件前有一条文件头带；点它只折叠自己名下的行，
    /// 再点一次展开。整份补丁不画文件头的话，两个文件的首尾是连着的，分不出哪儿换了文件。
    #[test]
    fn a_multi_file_diff_folds_one_file_at_a_time() {
        let (mut app, dir) = open_repo("fold");
        // 造第二个未暂存文件：先入库、再改，这样 `git diff` 里才有它。
        std::fs::write(dir.join("b.txt"), "b 一行\n").unwrap();
        git_in(&dir, &["add", "b.txt"]);
        std::fs::write(dir.join("b.txt"), "b 一行\nb 第二行\n").unwrap();
        // a.txt 上一批的改动已经暂存，再改一次，让它在未暂存差异里也有一块。
        std::fs::write(dir.join("a.txt"), "一行\n第二行\n第三行\n").unwrap();

        app.request(Target::Working { staged: false, path: None, untracked: false });
        pump(&mut app, |a| a.diff.iter().filter(|l| l.kind == Kind::File).count() == 2);

        let headers: Vec<&str> = app
            .diff
            .iter()
            .filter(|l| l.kind == Kind::File)
            .map(|l| l.text.as_str())
            .collect();
        assert_eq!(headers, ["a.txt", "b.txt"], "两个文件该各有一条文件头");

        let t = texts(&frame(&mut app));
        assert!(t.iter().any(|(s, _)| s.contains("第三行")), "a.txt 的改动没画出来");
        assert!(t.iter().any(|(s, _)| s.contains("b 第二行")), "b.txt 的改动没画出来");

        let before = app.diff_rows.len();
        assert!(click_text(&mut app, "文件  a.txt"), "找不到 a.txt 的文件头带");
        assert!(app.collapsed.contains(&1), "点了 a.txt 的文件头但它没被折叠");
        assert!(app.diff_rows.len() < before, "折叠之后可见行没变少");
        let t = texts(&frame(&mut app));
        assert!(!t.iter().any(|(s, _)| s.contains("第三行")), "折叠了 a.txt，它的内容还画着");
        assert!(t.iter().any(|(s, _)| s.contains("b 第二行")), "折叠 a.txt 把 b.txt 也藏了");
        assert!(t.iter().any(|(s, _)| s.contains("已折叠  a.txt")), "折叠后文件头没换文案");

        assert!(click_text(&mut app, "已折叠  a.txt"), "折叠后的文件头带点不到");
        assert!(!app.collapsed.contains(&1), "再点一次没有展开");
        let t = texts(&frame(&mut app));
        assert!(t.iter().any(|(s, _)| s.contains("第三行")), "展开之后 a.txt 的内容没回来");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// 差异区灰带右端那格搜索：只留命中的内容行，以及它们的文件头与 hunk 头。
    /// 文件头/hunk 头不是装饰——没有它们，几段命中混在一起就不知道各自属于哪个文件、
    /// 从第几行起。宽度是估的（参考图没量到这条），所以这里只测行为不测宽高。
    #[test]
    fn the_diff_search_keeps_only_matching_lines_with_their_context() {
        let (mut app, dir) = open_repo("diff-search");
        std::fs::write(dir.join("b.txt"), "b 一行\n").unwrap();
        git_in(&dir, &["add", "b.txt"]);
        std::fs::write(dir.join("b.txt"), "b 一行\nb 第二行\n").unwrap();
        std::fs::write(dir.join("a.txt"), "一行\n第二行\n第三行\n").unwrap();

        app.request(Target::Working { staged: false, path: None, untracked: false });
        pump(&mut app, |a| a.diff.iter().filter(|l| l.kind == Kind::File).count() == 2);

        assert!(type_into(&mut app, "搜索差异", "第三行"), "灰带上没有搜索框");
        let t = texts(&frame(&mut app));
        assert!(t.iter().any(|(s, _)| s.contains("第三行")), "命中的行被筛掉了");
        assert!(!t.iter().any(|(s, _)| s.contains("b 第二行")), "没命中的行还画着");
        assert!(t.iter().any(|(s, _)| s.contains("文件  a.txt")), "命中行的文件头没留下");
        assert!(!t.iter().any(|(s, _)| s.contains("文件  b.txt")), "整份文件都没命中，它的头还留着");
        assert!(t.iter().any(|(s, _)| s.starts_with("块 ")), "hunk 头被筛掉了，行号没了上下文");

        // 在同一格输入框里连按三次退格清空。框里此刻写着「第三行」，而差异里也有一行
        // `+第三行`——`locate` 取的是帧里**先画**的那块字，灰带在滚动区之前，所以点到的是框。
        let ctx = warm(&mut app);
        let at = locate(&ctx, &mut app, "第三行").expect("搜索框里的字找不到");
        click_at(&ctx, &mut app, at);
        let key = |pressed: bool| egui::Event::Key {
            key: egui::Key::Backspace,
            physical_key: Some(egui::Key::Backspace),
            pressed,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        // 点中间落下的光标不一定在行尾，先按 End 顶到末尾；退格删到行首就停了。
        let end = |pressed: bool| egui::Event::Key {
            key: egui::Key::End,
            physical_key: Some(egui::Key::End),
            pressed,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        for pressed in [true, false] {
            ctx.run_ui(raw_input(vec![end(pressed)]), |ui| app.shell(ui))
                .textures_delta
                .clear();
        }
        for _ in 0..3 {
            for pressed in [true, false] {
                ctx.run_ui(raw_input(vec![key(pressed)]), |ui| app.shell(ui))
                    .textures_delta
                    .clear();
            }
        }
        assert_eq!(app.diff_search, "", "三下退格没把搜索框清空");
        let t = texts(&frame(&mut app));
        assert!(t.iter().any(|(s, _)| s.contains("b 第二行")), "清空搜索之后 b.txt 没回来");
        assert!(t.iter().any(|(s, _)| s.contains("文件  b.txt")), "清空搜索之后 b.txt 的文件头没回来");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// 摘要 + 描述 = 一条**两段式**的提交信息。这条不能只比字符串拼得对不对：
    /// `commit_text` 拼好了、`git commit` 却用两个 `-m` 发出去的话，第二段会被 git 当成
    /// 注释丢掉。所以走真仓库，提交完用 `git log -1 --format=%B` 把它读回来问。
    #[test]
    fn the_description_box_joins_the_summary_with_a_blank_line() {
        let (mut app, dir) = open_repo("describe");
        let before = app.snap.as_ref().unwrap().commits.len();
        assert!(type_into(&mut app, "提交摘要", "一行标题"), "没有摘要框");
        assert!(type_into(&mut app, "扩展描述", "第二行说清楚为什么"), "没有描述框");
        assert_eq!(app.commit_desc, "第二行说清楚为什么", "敲的字没落到描述框上");
        assert!(click_text(&mut app, "提交到"), "没有「提交到 …」那颗按钮");
        pump(&mut app, |a| a.snap.as_ref().map(|s| s.commits.len()) == Some(before + 1));
        let oid = app.snap.as_ref().unwrap().commits[0].id.clone();
        let msg = git::commit_message(dir.to_str().unwrap(), &oid).expect("把提交信息读回来");
        assert_eq!(msg, "一行标题\n\n第二行说清楚为什么", "两段之间少了那个空行，或第二段被吞了");
        assert!(app.commit_msg.is_empty() && app.commit_desc.is_empty(), "提交成功后两格没清空");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// 一份两块改动的夹具：30 行的文件先提交，再把第 2 行和第 20 行各自改掉。
    /// 两处隔得比 git 的 3 行上下文远，`git diff` 就会切成两块——少了这个前提，
    /// 「只暂存一块」根本没有第二块可对照，判据会退化成「整份文件都暂存了」。
    fn two_blocks_repo(tag: &str) -> (Gitx, std::path::PathBuf) {
        let (mut app, dir) = open_repo(tag);
        let path = dir.join("thirty.txt");
        let base: String = (1..=30).map(|i| format!("第 {i} 行\n")).collect();
        std::fs::write(&path, &base).unwrap();
        let git = |args: &[&str]| {
            let out = std::process::Command::new("git")
                .args(args)
                .current_dir(&dir)
                .output()
                .expect("跑 git");
            assert!(out.status.success(), "git {args:?}：{}", String::from_utf8_lossy(&out.stderr));
        };
        git(&["add", "thirty.txt"]);
        git(&["commit", "-q", "-m", "三十行"]);
        let edited: String = (1..=30)
            .map(|i| match i {
                2 => "第 2 行改过了\n".to_owned(),
                20 => "第 20 行改过了\n".to_owned(),
                _ => format!("第 {i} 行\n"),
            })
            .collect();
        std::fs::write(&path, &edited).unwrap();
        // 选中那一个文件、把差异区切到它的未暂存补丁上——按钮只在这一格出现。
        app.file = Some("thirty.txt".to_owned());
        app.request(Target::Working { staged: false, path: Some("thirty.txt".to_owned()), untracked: false });
        pump(&mut app, |a| !a.diff.is_empty());
        (app, dir)
    }

    /// 一帧差异里有几块，问的是画出来的那句「块 N」——和按钮往 core 传的数是同一个。
    fn blocks(app: &mut Gitx) -> Vec<usize> {
        let t = texts(&frame(app));
        let mut v: Vec<usize> = t
            .iter()
            .filter_map(|(s, _)| {
                let rest = s.strip_prefix("块 ")?;
                rest[..rest.find('：')?].parse().ok()
            })
            .collect();
        v.sort_unstable();
        v
    }

    /// 端到端：点「暂存区块」= 只把那一块放进索引，另一块留在工作区，文件内容一个字都不动。
    /// 这条必须走真仓库：`git apply --cached` 收不收这份单块补丁，只有真 git 说了算。
    #[test]
    fn clicking_the_block_button_stages_only_that_block() {
        let (mut app, dir) = two_blocks_repo("blocks");
        let p = dir.to_str().unwrap();
        assert_eq!(blocks(&mut app), vec![1, 2], "夹具没造出两块，后面什么都没验");
        assert!(click_text(&mut app, "暂存区块"), "hunk 行上没有「暂存区块」");
        pump(&mut app, |_| {
            git::working_patch(p, true, Some("thirty.txt")).map(|s| s.contains("+第 2 行改过了")).unwrap_or(false)
        });
        let staged = git::working_patch(p, true, Some("thirty.txt")).unwrap();
        let rest = git::working_patch(p, false, Some("thirty.txt")).unwrap();
        assert_eq!(staged.lines().filter(|l| l.starts_with("@@")).count(), 1, "索引里不止一块：{staged}");
        assert!(staged.contains("+第 2 行") && !staged.contains("+第 20 行"), "暂存的不是第 1 块：{staged}");
        assert_eq!(rest.lines().filter(|l| l.starts_with("@@")).count(), 1, "工作区该还剩一块：{rest}");
        assert!(rest.contains("+第 20 行"), "剩下的该是第 2 块：{rest}");
        assert_eq!(
            std::fs::read_to_string(dir.join("thirty.txt")).unwrap(),
            (1..=30).map(|i| if i == 2 || i == 20 { format!("第 {i} 行改过了\n") } else { format!("第 {i} 行\n") }).collect::<String>(),
            "暂存一块的时候动了工作区的文件内容"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// 一本「HEAD 那条提交改了两块」的真仓库，差异区停在**那条提交的整份补丁**上。
    /// 起点用 `scratch_repo`（它自带一本 main 仓库 + 一条已暂存改动），先把那处改动落成提交，
    /// 再摆三十行、把第 2/20 行改掉提交——两块隔得比 3 行上下文远，`git show` 才切成两块。
    fn commit_blocks_repo(tag: &str) -> (Gitx, std::path::PathBuf, String) {
        let dir = scratch_repo(tag);
        git_in(&dir, &["commit", "-q", "-m", "落掉暂存"]);
        let base: String = (1..=30).map(|i| format!("第 {i} 行\n")).collect();
        std::fs::write(dir.join("thirty.txt"), &base).unwrap();
        git_in(&dir, &["add", "thirty.txt"]);
        git_in(&dir, &["commit", "-q", "-m", "三十行"]);
        let edited: String = (1..=30)
            .map(|i| match i {
                2 => "第 2 行改过了\n".to_owned(),
                20 => "第 20 行改过了\n".to_owned(),
                _ => format!("第 {i} 行\n"),
            })
            .collect();
        std::fs::write(dir.join("thirty.txt"), &edited).unwrap();
        git_in(&dir, &["commit", "-q", "-am", "两处"]);
        let oid = git_in(&dir, &["rev-parse", "HEAD"]);
        let path = dir.to_str().expect("utf-8 路径").to_owned();
        let mut app = blank();
        app.open(&path);
        pump(&mut app, |a| a.snap.is_some());
        app.select(Sel::Commit(0));
        pump(&mut app, |a| !a.diff.is_empty() && a.patch_label.contains("提交的全部改动"));
        (app, dir, oid)
    }

    /// 一本「HEAD 那条提交加了一行」的真仓库，差异区停在那条提交的整份补丁上。
    fn commit_one_line_repo(tag: &str) -> (Gitx, std::path::PathBuf, String) {
        let dir = scratch_repo(tag);
        // `scratch_repo` 把那处改动留在索引里；落成提交之后工作区是干净的，
        // 「回滚」才只能来自那条提交的补丁。
        git_in(&dir, &["commit", "-q", "-m", "加第二行"]);
        let oid = git_in(&dir, &["rev-parse", "HEAD"]);
        let path = dir.to_str().expect("utf-8 路径").to_owned();
        let mut app = blank();
        app.open(&path);
        pump(&mut app, |a| a.snap.is_some());
        app.select(Sel::Commit(0));
        pump(&mut app, |a| !a.diff.is_empty() && a.patch_label.contains("提交的全部改动"));
        (app, dir, oid)
    }

    /// 右键按住某一行、松手、再空跑一帧（菜单在松开那一帧才排进层里）。
    /// 和 `menu_pick` 同一套规矩：全程共用一个 `Context`，换一个就等于菜单已经关了。
    fn right_click(app: &mut Gitx, ctx: &egui::Context, over: &str) {
        let Some(at) = locate(ctx, app, over) else {
            panic!("窗口里没有「{over}」这一行");
        };
        let btn = |pressed: bool| egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        for events in [
            vec![egui::Event::PointerMoved(at)],
            vec![egui::Event::PointerMoved(at), btn(true)],
            vec![egui::Event::PointerMoved(at), btn(false)],
            vec![egui::Event::PointerMoved(at)],
        ] {
            ctx.run_ui(raw_input(events), |ui| app.shell(ui))
                .textures_delta
                .clear();
        }
    }

    /// 端到端：点「回滚区块」= 只把那**一块**反打回工作区，另一块原样留着，历史一条不动。
    /// 走的是真仓库 + 真 `git apply -R`：一份单块补丁 git 收不收，只有真 git 说了算。
    #[test]
    fn clicking_the_revert_block_button_reverts_that_block_into_the_working_tree() {
        let (mut app, dir, oid) = commit_blocks_repo("revert-block");
        assert_eq!(blocks(&mut app), vec![1, 2], "夹具没造出两块，后面什么都没验");
        let before = std::fs::read_to_string(dir.join("thirty.txt")).unwrap();
        assert!(before.contains("第 2 行改过了") && before.contains("第 20 行改过了"), "夹具起点不对：{before}");
        assert!(click_text(&mut app, "回滚区块"), "hunk 行上没有「回滚区块」");
        pump(&mut app, |a| {
            std::fs::read_to_string(dir.join("thirty.txt"))
                .map(|s| !s.contains("第 2 行改过了") && s.contains("第 20 行改过了"))
                .unwrap_or(false)
                && a.note.as_deref().map(|n| n.contains("回滚")).unwrap_or(false)
        });
        let after = std::fs::read_to_string(dir.join("thirty.txt")).unwrap();
        assert!(after.contains("第 2 行\n"), "第 1 块没还原成上一版：{after}");
        assert!(after.contains("第 20 行改过了"), "把第 2 块也一起回滚了：{after}");
        assert_eq!(git_in(&dir, &["rev-parse", "HEAD"]), oid, "回滚一块动了历史");
        assert_eq!(git_in(&dir, &["rev-list", "--count", "HEAD"]), "4", "回滚一块改写了提交数");
        assert!(app.note.as_deref().unwrap_or("").contains("回滚"), "成功之后一个字都没说：{:?}", app.note);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// 端到端：右键「回滚这一行」= 只删掉那条提交新增的那一行，历史不动、索引不碰。
    /// 正文里那个 `+` 必须**被去掉**才交给 core（`revert_line` 要的是「这一行本来是什么」）；
    /// 带着 `+` 去比对会在「第 2 行已经不一样了」那档被拒，文件一个字都不会变——这条判据一并钉住。
    #[test]
    fn the_line_menu_reverts_only_that_line_into_the_working_tree() {
        let (mut app, dir, oid) = commit_one_line_repo("revert-line");
        let before = std::fs::read_to_string(dir.join("a.txt")).unwrap();
        assert_eq!(before, "一行\n第二行\n", "夹具起点不对");
        menu_pick(&mut app, "+第二行", "回滚这一行");
        pump(&mut app, |a| {
            std::fs::read_to_string(dir.join("a.txt")).map(|s| s == "一行\n").unwrap_or(false)
                && a.note.as_deref().map(|n| n.contains("回滚")).unwrap_or(false)
        });
        assert_eq!(std::fs::read_to_string(dir.join("a.txt")).unwrap(), "一行\n", "那一行没删干净");
        assert_eq!(git_in(&dir, &["rev-parse", "HEAD"]), oid, "回滚一行动了历史");
        assert_eq!(git_in(&dir, &["diff", "--cached", "--name-only"]), "", "回滚一行把东西放进了索引");
        // 菜单关掉之后 latch 必须清掉：留着的话下一次右键会指向上一次那一行。
        assert_eq!(app.diff_menu_line, None, "菜单关掉之后还 latch 着");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// 整条提交的补丁里跨文件那一档：右键第二个文件里的新增行，路径要从**那条文件头**上取，
    /// 不能拿第一个文件的名字顶上去（顶错了回滚的就是别的文件）。
    #[test]
    fn the_line_menu_picks_the_file_that_line_belongs_to() {
        let dir = scratch_repo("revert-line-files");
        git_in(&dir, &["commit", "-q", "-m", "落掉暂存"]);
        std::fs::write(dir.join("a.txt"), "一行\n甲新增\n").unwrap();
        std::fs::write(dir.join("b.txt"), "乙\n乙新增\n").unwrap();
        git_in(&dir, &["add", "a.txt", "b.txt"]);
        git_in(&dir, &["commit", "-q", "-m", "两个文件各加一行"]);
        let oid = git_in(&dir, &["rev-parse", "HEAD"]);
        let path = dir.to_str().expect("utf-8 路径").to_owned();
        let mut app = blank();
        app.open(&path);
        pump(&mut app, |a| a.snap.is_some());
        app.select(Sel::Commit(0));
        pump(&mut app, |a| !a.diff.is_empty() && a.patch_label.contains("提交的全部改动"));

        menu_pick(&mut app, "+乙新增", "回滚这一行");
        pump(&mut app, |a| {
            std::fs::read_to_string(dir.join("b.txt")).map(|s| s == "乙\n").unwrap_or(false)
                && a.note.as_deref().map(|n| n.contains("回滚")).unwrap_or(false)
        });
        assert_eq!(std::fs::read_to_string(dir.join("b.txt")).unwrap(), "乙\n", "b.txt 那一行没删掉");
        assert!(
            std::fs::read_to_string(dir.join("a.txt")).unwrap().contains("甲新增"),
            "把 a.txt 那一行也一起回滚了（路径取错文件）"
        );
        assert_eq!(git_in(&dir, &["rev-parse", "HEAD"]), oid, "回滚一行动了历史");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// 工作区那两格**不出现**「回滚这一行」：同一处改动已经有「暂存区块 / 放弃区块」，
    /// 再来一条同名不同义的项只会让人点错。菜单本身照开（复制那几项还在）。
    #[test]
    fn the_line_menu_is_only_offered_for_a_commit() {
        let (mut app, dir) = open_repo("revert-line-scope");
        // 先把索引里那条改动落掉，再在工作区留一条**未暂存**的改动——差异区才有正文可右键。
        git_in(&dir, &["commit", "-q", "-m", "落掉暂存"]);
        std::fs::write(dir.join("a.txt"), "一行\n新的一行\n").unwrap();
        app.request(Target::Working { staged: false, path: Some("a.txt".to_owned()), untracked: false });
        pump(&mut app, |a| !a.diff.is_empty());

        let ctx = egui::Context::default();
        style(&ctx);
        right_click(&mut app, &ctx, "+新的一行");
        assert!(
            locate(&ctx, &mut app, "回滚这一行").is_none(),
            "工作区那格也长出了「回滚这一行」"
        );
        // 菜单没整个坏掉：复制那几项还在。
        assert!(locate(&ctx, &mut app, "整份差异").is_some(), "工作区的右键菜单整个没了");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// 「放弃区块」要按两下。**第一下只翻按钮，仓库一个字节不许动**——这一条钉的就是这半步：
    /// 少了它，误点一下「放弃」直接把用户没提交的行删掉，而且没有任何判据会红。
    #[test]
    fn a_discard_needs_two_clicks() {
        let (mut app, dir) = two_blocks_repo("discard");
        let before = std::fs::read_to_string(dir.join("thirty.txt")).unwrap();
        assert!(click_text(&mut app, "放弃区块"), "hunk 行上没有「放弃区块」");
        assert_eq!(app.pending_discard, Some(1), "第一下没把按钮武装起来");
        assert_eq!(std::fs::read_to_string(dir.join("thirty.txt")).unwrap(), before, "第一下就删了内容");
        // 武装之后文案换成「确认放弃」，再点第二下才真丢。
        assert!(click_text(&mut app, "确认放弃"), "第一下之后按钮没换成「确认放弃」");
        pump(&mut app, |_| {
            !std::fs::read_to_string(dir.join("thirty.txt")).unwrap().contains("第 2 行改过了")
        });
        let after = std::fs::read_to_string(dir.join("thirty.txt")).unwrap();
        assert!(!after.contains("第 2 行改过了"), "第二下没丢掉第 1 块：{after}");
        assert!(after.contains("第 20 行改过了"), "把第 2 块也一起丢了：{after}");
        assert_eq!(app.pending_discard, None, "打完之后还武装着");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// 两个「已跟踪、改了但没暂存」的文件。为什么不用 `scratch_repo` 那一个：只有一处改动时，
    /// 「只暂存这一个」和「暂存全部」落出去的结果一模一样，方框那两条判据就杀不死「点方框其实
    /// 把整组都暂存了」这种改坏。
    fn two_dirty_files(tag: &str) -> (Gitx, std::path::PathBuf) {
        let (mut app, dir) = open_repo(tag);
        let git = |args: &[&str]| {
            let out = std::process::Command::new("git")
                .args(args)
                .current_dir(&dir)
                .output()
                .expect("跑 git");
            assert!(out.status.success(), "git {args:?}：{}", String::from_utf8_lossy(&out.stderr));
        };
        std::fs::write(dir.join("b.txt"), "乙\n").unwrap();
        std::fs::write(dir.join("c.txt"), "丙\n").unwrap();
        git(&["add", "b.txt", "c.txt"]);
        git(&["commit", "-q", "-m", "两个文件"]);
        std::fs::write(dir.join("b.txt"), "乙\n乙改\n").unwrap();
        std::fs::write(dir.join("c.txt"), "丙\n丙改\n").unwrap();
        app.open(dir.to_str().expect("utf-8 路径"));
        pump(&mut app, |a| a.snap.as_ref().map(|s| s.status.files.len()).unwrap_or(0) >= 2);
        (app, dir)
    }

    /// app 快照里「已暂存」那一栏都有谁。等状态变化必须等**这个**，不能只等 git 的索引：
    /// core 的动作跑完到快照回到 app 之间隔着一轮后台线程，那中间界面上还是旧的两栏——
    /// 再点一次就点到**别的行**上去了（本批的第二次点击就是这么打空的）。
    fn staged_in_app(app: &Gitx) -> Vec<String> {
        let mut v: Vec<String> = app
            .snap
            .as_ref()
            .map(|s| s.status.files.iter().filter(|f| f.staged).map(|f| f.path.clone()).collect())
            .unwrap_or_default();
        v.sort();
        v
    }

    /// 点文件行的方框 = **只动那一个文件**，而且不许顺带把选中项换走。
    /// 整行仍然是「选中看差异」，两件事挤在同一行里，所以两头都要钉：
    /// 少了 `!toggled` 那一句，点方框会连带把差异区切到 b.txt —— 这条先红在「选中项被换走」。
    #[test]
    fn ticking_a_file_box_stages_only_that_file() {
        let (mut app, dir) = two_dirty_files("boxes");
        let p = dir.to_str().unwrap();
        app.file = Some("c.txt".to_owned());
        click_file_box(&mut app, "b.txt");
        pump(&mut app, |a| staged_in_app(a) == vec!["b.txt".to_owned()]);
        let staged = git::working_patch(p, true, Some("b.txt")).unwrap();
        assert!(staged.contains("+乙改"), "b.txt 没进索引：{staged}");
        assert_eq!(git::working_patch(p, true, Some("c.txt")).unwrap(), "", "c.txt 被一起暂存了");
        assert!(git::working_patch(p, false, Some("c.txt")).unwrap().contains("+丙改"), "c.txt 该还在工作区");
        assert_eq!(app.file.as_deref(), Some("c.txt"), "点方框顺带把选中项换走了");
        // 再点一下 = 取消暂存，回到起点（工作区那个文件从头到尾没被写过）。
        let work = std::fs::read_to_string(dir.join("b.txt")).unwrap();
        click_file_box(&mut app, "b.txt");
        pump(&mut app, |a| staged_in_app(a).is_empty());
        assert!(git::working_patch(p, false, Some("b.txt")).unwrap().contains("+乙改"), "退回工作区时把改动弄丢了");
        assert_eq!(std::fs::read_to_string(dir.join("b.txt")).unwrap(), work, "暂存/取消暂存动了文件内容");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// 分类行那枚方框管**整组**：勾未暂存 = 全部进索引，勾已暂存 = 全部退回工作区。
    /// 这条钉的是「分类方框和文件方框不是一回事」——两枚画得几乎一样，列不同、动的范围也不同。
    #[test]
    fn the_section_box_toggles_the_whole_group() {
        let (mut app, dir) = two_dirty_files("groups");
        let p = dir.to_str().unwrap();
        click_section_box(&mut app, "未暂存文件");
        pump(&mut app, |a| staged_in_app(a) == vec!["b.txt".to_owned(), "c.txt".to_owned()]);
        assert!(git::working_patch(p, true, Some("b.txt")).unwrap().contains("+乙改"), "整组没把 b.txt 带上");
        assert!(git::working_patch(p, true, Some("c.txt")).unwrap().contains("+丙改"), "整组没把 c.txt 带上");
        click_section_box(&mut app, "已暂存文件");
        pump(&mut app, |a| staged_in_app(a).is_empty());
        assert!(git::working_patch(p, false, Some("b.txt")).unwrap().contains("+乙改"), "整组取消没把 b.txt 退回去");
        assert!(git::working_patch(p, false, Some("c.txt")).unwrap().contains("+丙改"), "取消暂存把改动弄丢了");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// ⌘/Ctrl+Enter 是键盘通路：不碰鼠标也能提交（参考版 placeholder 里就写着这条）。
    #[test]
    fn cmd_enter_commits_without_the_mouse() {
        let (mut app, dir) = open_repo("enter");
        let before = app.snap.as_ref().unwrap().commits.len();
        assert!(type_into(&mut app, "提交摘要", "用回车提交"), "提交框没了");
        assert_eq!(app.commit_msg, "用回车提交", "回车前那格还是空的");
        press_mod_enter(&mut app, egui::Modifiers::COMMAND);
        pump(&mut app, |a| a.snap.as_ref().map(|s| s.commits.len()) == Some(before + 1));
        assert_eq!(app.snap.as_ref().unwrap().commits[0].subject, "用回车提交");
        assert!(app.commit_msg.is_empty(), "回车提交后没清空");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Windows/Linux 上那枚键不叫 ⌘，winit 交过来的是 `CTRL`。产品代码两种都得认，
    /// 而**只测 mac 那一半的话，删掉 `|| i.modifiers.ctrl` 不会有任何判据变红**——这条就是补那一半。
    #[test]
    fn ctrl_enter_commits_on_a_windows_keyboard() {
        let (mut app, dir) = open_repo("ctrl-enter");
        let before = app.snap.as_ref().unwrap().commits.len();
        assert!(type_into(&mut app, "提交摘要", "用 Ctrl 回车提交"), "提交框没了");
        press_mod_enter(&mut app, egui::Modifiers::CTRL);
        pump(&mut app, |a| a.snap.as_ref().map(|s| s.commits.len()) == Some(before + 1));
        assert_eq!(app.snap.as_ref().unwrap().commits[0].subject, "用 Ctrl 回车提交");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// 没暂存任何东西时那颗按钮**点不动**：提交信息写得再好也不行——
    /// 禁用的判据和「什么算能提交」是同一个规则，两处必须一致（React 版 `WorkingCopy.tsx:337` 的
    /// `canCommit` 就是这个式子）。`git commit` 在空暂存上报「nothing to commit」，那是白跑一个进程。
    #[test]
    fn the_commit_rule_is_stated_in_one_place() {
        let (mut app, dir) = open_repo("disabled");
        // `before` 必须在点下去之前读：提交是异步的，点完再读可能已经落地，`pump` 会一直等下去。
        let before = app.snap.as_ref().unwrap().commits.len();
        assert!(type_into(&mut app, "提交摘要", "清空暂存区"), "提交框没了");
        assert!(click_text(&mut app, "提交到"), "「提交到」那行字不见了");
        pump(&mut app, |a| a.snap.as_ref().unwrap().commits.len() == before + 1);

        // 工作区现在干净：同样的点击不该再有第二次提交。
        assert!(type_into(&mut app, "提交摘要", "第二条"), "提交框没了");
        let painted = frame(&mut app);
        assert!(
            texts(&painted)
                .iter()
                .any(|(s, _)| s.starts_with("先勾选要提交的文件")),
            "干净的工作区没告诉用户为什么点不动"
        );
        assert!(click_text(&mut app, "提交到"));
        for _ in 0..20 {
            frame(&mut app);
        }
        assert_eq!(
            app.snap.as_ref().unwrap().commits.len(),
            before + 1,
            "没暂存也提交了：按钮的禁用没生效"
        );
        assert!(!app.commit_msg.is_empty(), "点不动却把信息清空了");

        // 另一半：有暂存但**没写字**，同样点不动，报的得是 core 那句措辞。
        std::fs::write(dir.join("b.txt"), "新文件\n").unwrap();
        let out = std::process::Command::new("git")
            .args(["add", "b.txt"])
            .current_dir(&dir)
            .output()
            .expect("git add");
        assert!(out.status.success(), "git add 失败");
        app.open(dir.to_str().unwrap());
        // 上一段故意留下的「第二条」得擦掉：这一半要测的是「有暂存但没写字」。
        app.commit_msg.clear();
        pump(&mut app, |a| a
            .snap
            .as_ref()
            .map(|s| s.status.files.iter().any(|f| f.staged))
            .unwrap_or(false));
        let painted = frame(&mut app);
        assert!(
            texts(&painted)
                .iter()
                .any(|(s, _)| s.starts_with("提交信息不能为空")),
            "没写信息时没说出原因：{:?}",
            texts(&painted)
                .iter()
                .map(|(s, _)| s.clone())
                .filter(|s| s.contains("提交"))
                .collect::<Vec<_>>()
        );
        assert!(click_text(&mut app, "提交到"));
        for _ in 0..20 {
            frame(&mut app);
        }
        let snap = app.snap.as_ref().unwrap();
        assert_eq!(snap.commits.len(), before + 1, "没写字也提交了：禁用没生效");
        assert!(
            snap.status.files.iter().any(|f| f.staged),
            "b.txt 被那次点不动的提交吃掉了"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// pre-commit 钩子拦下一次提交时，那格信息必须**还在**。
    /// 「按下提交就清空」看着合理，其实是把用户写的字丢在一个他控制不了的失败上——
    /// 所以清空只跟着 `Msg::Loaded`（真落地）走，`Msg::Failed` 不碰（见 `clear_msg_on_load`）。
    #[cfg(unix)]
    #[test]
    fn a_rejected_commit_keeps_the_message() {
        use std::os::unix::fs::PermissionsExt;
        let (mut app, dir) = open_repo("hook");
        let hook = dir.join(".git/hooks/pre-commit");
        std::fs::write(&hook, "#!/bin/sh\nexit 1\n").expect("写钩子");
        std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755)).expect("钩子加可执行位");
        let before = app.snap.as_ref().unwrap().commits.len();
        assert!(type_into(&mut app, "提交摘要", "被钩子拦下的一条"), "提交框没了");
        assert!(click_text(&mut app, "提交到"), "「提交到」那行字不见了");
        pump(&mut app, |a| a.note.is_some() && !a.busy);
        assert_eq!(app.snap.as_ref().unwrap().commits.len(), before, "钩子 exit 1 却还是提交了");
        assert_eq!(app.commit_msg, "被钩子拦下的一条", "提交失败把用户写的字弄丢了");

        // 失败之后紧接着做**别的**动作（这里「全部暂存」）也不能吃掉那格信息：
        // 「哪一次 `Loaded` 该清空」由 `act` 里那行 `matches!` 决定，每次动作重算一遍，
        // 所以一个没提交成功的动作绝不能把清空权留给下一个动作。
        app.act(Action::StageAll);
        pump(&mut app, |a| !a.busy);
        assert_eq!(app.commit_msg, "被钩子拦下的一条", "失败的提交把清空标记留给了下一个动作");

        // 拆掉钩子，同一句话再点一次就能落地——这才证明它还实在那格里。
        std::fs::remove_file(&hook).expect("删钩子");
        assert!(click_text(&mut app, "提交到"));
        pump(&mut app, |a| a.snap.as_ref().map(|s| s.commits.len()) == Some(before + 1));
        assert_eq!(app.snap.as_ref().unwrap().commits[0].subject, "被钩子拦下的一条");
        assert!(app.commit_msg.is_empty(), "这次成功了却没清空");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// 「层级顺序」这一枚现在是**弹出按钮**：点按钮只把第二层摊开，换排序靠菜单里那一项。
    /// 所以这条既钉「第二层真接上了排序」（点完重取列表、回来的是新顺序），也钉
    /// 「按钮上写的是当前那一项」。
    /// 结尾用真仓库跑：换完顺序得能**取回新快照**，夹具那条路会把重取变成一次失败的 git。
    #[test]
    fn the_order_menu_switches_between_the_two_orders() {
        let (mut app, dir) = open_repo("order-menu");
        // 菜单没摊开时，按钮行上只该有**当前那一档**。
        assert!(filter_text(&mut app, date_order()).is_some(), "默认那一档没写在按钮上");
        assert_eq!(filter_text(&mut app, topo_order()), None, "菜单没摊开，另一档不该出现在按钮行上");
        popup_pick(&mut app, date_order(), topo_order());
        assert!(app.topo, "菜单里点「层级顺序」没换排序");
        assert!(app.busy && app.snap.is_none(), "换了排序没重取列表：日志会停在旧顺序上");
        pump(&mut app, |a| a.snap.is_some());
        assert!(filter_text(&mut app, topo_order()).is_some(), "换了排序，按钮上还是旧那一项");
        assert_eq!(filter_text(&mut app, date_order()), None, "按钮上两档同时出现：文案没跟着换");
        popup_pick(&mut app, topo_order(), date_order());
        assert!(!app.topo, "点「{}」没换回来", date_order());
        pump(&mut app, |a| a.snap.is_some() && !a.topo);
        let _ = dir;
    }

    /// 三枚带**第二层标记**、还没接的那枚不带。标记是哪个码位不归这条管——那是
    /// `every_rune_the_shell_paints_has_a_glyph` 的活，只有它认字形表；这条只数
    /// 「按钮文案比标签多出来几枚非空白字」。
    /// 别写成 `Some(format!("{label} {ARROW}"))`：那和 `ARROW` 常量自比，把箭头改成空串
    /// 后面还留着一个空格，改成一枚别的符号也照样绿——两头的错都抓不住。
    #[test]
    fn only_the_three_switches_carry_an_arrow() {
        let mut app = loaded();
        let mut marks = |label: &str| -> usize {
            let t = filter_text(&mut app, label)
                .unwrap_or_else(|| panic!("筛选条上没有「{label}」这枚按钮"));
            t[label.len()..].chars().filter(|c| !c.is_whitespace()).count()
        };
        for label in [current_branch(), show_remote(), date_order()] {
            assert_eq!(marks(label), 1, "「{label}」那枚的第二层标记不是一枚");
        }
        assert_eq!(marks("紧凑视图"), 0, "还没接的那枚不该带标记");
        // 点它给的还是那句实话，不是开一个空菜单。
        assert!(click_text(&mut app, "紧凑视图"), "「紧凑视图」没画出来");
        assert_eq!(app.note.as_deref(), Some("egui 版还没接：紧凑视图"), "点没接的那枚该说实话");
    }

    /// 四条官方文案**逐字**钉住。字面量写死在这条判据里、**不引用** `widgets.rs` 那几个常量：
    /// 引用常量的话把常量改成任何别的字都照样绿（方法论第 1 条「常量自比」）。
    /// 出处 = 本机 SourceTree 4.2.19 `Contents/Resources/zh_CN.lproj/Localizable.strings`
    /// （UTF-16LE，得 `iconv -f UTF-16 -t UTF-8` 才搜得到）：
    /// `LogDateOrder`=按日期排序、`JumpToRevisionLabelGit`=转到Commit的SHA-1、
    /// `PendingFiles`+`SortedByPath`=待定的文件, 已依照路径排序、`LogBranchesCurrent`=当前分支。
    /// 正向按**整串相等**比：「已依照路径排序」是「已依照路径 (反向) 排序」的子串，
    /// 反向按 `contains` 比：旧自创文案以任何形式回潮都该看得见。
    #[test]
    fn the_filter_bar_and_summary_carry_the_official_strings() {
        let (mut app, dir) = open_repo("official-strings");
        let out = frame(&mut app);
        let t = texts(&out).into_iter().map(|(s, _)| s).collect::<Vec<_>>();
        for want in [
            "按日期排序 ▼",
            "当前分支 ▼",
            "转到Commit的SHA-1",
            "待定的文件, 已依照路径排序",
        ] {
            assert!(t.iter().any(|s| s == want), "没有整串「{want}」，这一帧画的是：{t:?}");
        }
        // 我们自己的旧说法一条都不许留下（「日期顺序」是我们自己写的，官方没这四个字）。
        for gone in ["日期顺序", "跳转到:", "按路径排序"] {
            assert!(!t.iter().any(|s| s.contains(gone)), "自创文案回潮「{gone}」：{t:?}");
        }
        let _ = dir;
    }

    /// 开仓默认那档 = 当前分支。**这条读的是配置对象而不是画布**（方法论第 11 条）：
    /// 无头夹具自己填 `Gitx` 的字段，产品构造函数里那一位在帧里根本读不到。
    /// 和核心层 `commits()` == `commits_on(HEAD)` 是一对：一条钉壳的默认，一条钉核心的默认。
    #[test]
    fn the_log_opens_on_the_current_branch() {
        assert_eq!(crate::ui::app::default_scope(), git::Scope::Current, "开仓默认没走当前分支");
    }

    /// 筛选条最左那枚是**三档**：所有分支（`--all`）/ 当前分支（不传范围，走 HEAD）/
    /// 具体分支（把它当位置参数传给 `git log`）。前两档是 SourceTree 的官方两态，第三档是我们加的。
    /// 支线从**初始提交**分出去、主线再往前走一步，于是两条线各有一个对面拿不到的提交——
    /// 拿长度当判据不行（两边都是 2 条），只能比**提交主题**，每档再拿 `git rev-list` 复核一次长度。
    #[test]
    fn the_scope_menu_switches_between_all_branches_and_the_current_one() {
        let (mut app, dir) = open_repo("scope-three-arm");
        let base = git_in(&dir, &["branch", "--show-current"]);
        git_in(&dir, &["checkout", "-q", "-b", "side"]);
        std::fs::write(dir.join("side.txt"), "侧\n").unwrap();
        git_in(&dir, &["add", "-A"]);
        git_in(&dir, &["commit", "-q", "-m", "只在支线"]);
        git_in(&dir, &["checkout", "-q", base.as_str()]);
        std::fs::write(dir.join("main.txt"), "一\n").unwrap();
        git_in(&dir, &["add", "-A"]);
        git_in(&dir, &["commit", "-q", "-m", "只在主线"]);
        // 开仓那一刻这两条提交都还不存在，先让快照追上仓库。
        let path = dir.to_str().expect("utf-8 路径").to_owned();
        app.open(&path);
        pump(&mut app, |a| line_of(a).contains(&"只在主线".to_owned()));
        // 默认那一档 = 当前分支。**这一条同时钉住"没把默认偷偷换成 --all"**：
        // 换成 --all 的话支线的提交会在第一帧就出现在列表里。
        assert_eq!(app.scope, git::Scope::Current, "默认不该带范围");
        assert!(filter_text(&mut app, current_branch()).is_some(), "按钮上没写「当前分支」");
        assert!(!line_of(&app).contains(&"只在支线".to_owned()), "HEAD 那条线里不该有支线的提交");

        popup_pick(&mut app, current_branch(), all_branches());
        assert_eq!(app.scope, git::Scope::All, "菜单里点「所有分支」没落到范围上");
        assert!(app.busy && app.snap.is_none(), "换了范围没重取列表：日志会停在旧范围上");
        pump(&mut app, |a| a.snap.is_some() && a.scope == git::Scope::All);
        let l = line_of(&app);
        for want in ["只在主线", "只在支线"] {
            assert!(l.contains(&want.to_owned()), "「所有分支」那一档没有「{want}」：{l:?}");
        }
        let want = git_in(&dir, &["rev-list", "--all", "--count"]).parse::<usize>().expect("数字");
        assert_eq!(l.len(), want, "所有分支的条数和仓库里的对不上：app 说 {l:?}");
        assert!(filter_text(&mut app, all_branches()).is_some(), "换了档，按钮上还是旧那一项");
        assert_eq!(filter_text(&mut app, current_branch()), None, "按钮上两档同时出现：文案没跟着换");

        popup_pick(&mut app, all_branches(), "side");
        assert_eq!(app.scope, git::Scope::Rev("side".to_owned()), "菜单里点了分支没落到范围上");
        pump(&mut app, |a| a.snap.is_some() && a.scope == git::Scope::Rev("side".to_owned()));
        let l = line_of(&app);
        assert!(l.contains(&"只在支线".to_owned()), "按支线筛完，列表里没有支线独有的提交：{l:?}");
        assert!(!l.contains(&"只在主线".to_owned()), "支线列表里混进了只有主线走得到的提交：{l:?}");
        let want = git_in(&dir, &["rev-list", "--count", "side"]).parse::<usize>().expect("数字");
        assert_eq!(l.len(), want, "列表长度和仓库里的对不上：app 说 {l:?}");

        // 回到「当前分支」= 范围清空，支线的提交得再消失一次。
        popup_pick(&mut app, "side", current_branch());
        assert_eq!(app.scope, git::Scope::Current, "点「当前分支」没把范围清空");
        pump(&mut app, |a| a.snap.is_some() && a.scope == git::Scope::Current);
        assert!(!line_of(&app).contains(&"只在支线".to_owned()), "回到「当前分支」还留着支线");
    }

    /// 「显示远程分支」那一枚**只决定远程药丸画不画**：不重取列表（`git log` 的参数一个字没动，
    /// argv 那层由核心层的 `the_rev_argument_only_adds_the_rev_before_the_pathspec` 钉住）。
    /// 远程跟踪指针用 `update-ref` 造，**不碰网络**。
    #[test]
    fn hiding_remote_branches_drops_only_the_remote_pill() {
        let (mut app, dir) = open_repo("remote-pill");
        let head = git_in(&dir, &["rev-parse", "HEAD"]);
        git_in(&dir, &["update-ref", "refs/remotes/origin/main", head.as_str()]);
        let path = dir.to_str().expect("utf-8 路径").to_owned();
        app.open(&path);
        let remote_pill = format!("{}origin/main", pill_glyph(RefKind::Remote));
        let branch_pill = format!("{}{}", pill_glyph(RefKind::Branch), git_in(&dir, &["branch", "--show-current"]));
        // 等的是**应用状态**（新快照里真带上了远程指针），画没画下一步单独问——
        // `pump` 的判据只拿得到 `&Gitx`，帧得由 `&mut` 起。
        pump(&mut app, |a| {
            a.snap.as_ref().is_some_and(|s| s.badges.iter().any(|r| r.iter().any(|b| b.kind == RefKind::Remote)))
        });
        assert!(row_texts(&mut app).contains(&remote_pill), "远程药丸没画在行上");
        let before = app.snap.as_ref().unwrap().commits.len();

        // 「有没有重取一遍」看 `log_seq`（每发一次快照请求才加一），不看 `busy`：`busy` 那时
        // 可能正被别的在途请求占着，它落没落回来跟这一枚没关系。
        let refetch = app.log_seq;
        popup_pick(&mut app, show_remote(), hide_remote());
        assert!(!app.show_remote, "点「隐藏远程分支」没关掉");
        assert!(app.snap.is_some(), "这一枚不该把列表清空");
        assert_eq!(app.log_seq, refetch, "这一枚只决定画不画，不该把列表重取一遍");
        let l = row_texts(&mut app);
        assert!(!l.contains(&remote_pill), "关掉之后远程药丸还画在行上");
        assert!(l.iter().any(|t| t.starts_with(&branch_pill)), "本地分支药丸跟着没了：过滤写宽了");
        assert_eq!(app.snap.as_ref().unwrap().commits.len(), before, "提交列表被这枚动了");

        popup_pick(&mut app, hide_remote(), show_remote());
        assert!(app.show_remote, "点回「显示远程分支」没打开");
        assert!(row_texts(&mut app).contains(&remote_pill), "重新打开后远程药丸没回来");
    }

    /// 日志五列**全部靠左**：每一格的数据都贴住自己表头的左缘。
    /// 一条判据同时管三种错法：右对齐（左缘随文字宽度漂）、`Ui::put` 的居中与两端对齐、
    /// 以及把提交号画在图列**里面**（圆点压在提交号上）。数据必须长短不齐，见 `ragged()`。
    #[test]
    fn every_log_column_starts_at_its_own_header() {
        let mut app = ragged();
        let out = frame(&mut app);
        let (head, rows) = (head_band(&out), rows_band(&out));
        let head = || head.clone();
        let rows = rows.clone();
        let x = |label: &str, y: std::ops::RangeInclusive<f32>| text_rect(&out, label, y).min.x;
        let flush = |col: &str, header: f32, cells: [(f32, &str); 3]| {
            for (got, what) in cells {
                assert!(
                    (got - header).abs() < 1.0,
                    "{col} 列里「{what}」的左缘 {got} 没贴住表头 {header}——右对齐或居中都会让它随字宽漂"
                );
            }
        };
        // 提交号那一列回来了（§2 五列），但**认行**仍按提交信息找：这三条 subject 各自只在一行里出现。
        let subjects = ["短", "一条长得多的", "中等长度的一条"];
        let subject: Vec<f32> = subjects.iter().map(|s| x(s, rows.clone())).collect();
        let author = [x("包融", rows.clone()), x("baorong", rows.clone()), x("R", rows.clone())];
        // 提交号：夹具给的是 2 / 3 / 4 位短号，长短不齐——右对齐的话左缘会漂。
        let shas = ["a1", "b22", "c333"];
        let sha: Vec<f32> = shas.iter().map(|s| x(s, rows.clone())).collect();
        let row_band = |label: &str| {
            let r = text_rect(&out, label, rows.clone());
            (r.center().y - ROW_H / 2.0 + 1.0)..=(r.center().y + ROW_H / 2.0 - 1.0)
        };
        // 日期列这一格给的是**相对文案**（「今天 09:05」「昨天 23:58」），文字本身跟着本机时区漂：
        // 同一条 `2020-03-04T05:06+08:00` 换到 UTC 机器上是 03-03。所以按内容找它会假红，
        // 改成按**位置**找——一行里最靠右的那块文字就是日期，它的左缘即这一列的左缘。
        let rightmost = |band: std::ops::RangeInclusive<f32>| {
            all_text_rects(&out, band, &[""])
                .into_iter()
                .map(|(_, rc)| rc.min.x)
                .fold(f32::NEG_INFINITY, f32::max)
        };
        let date: Vec<f32> = subjects.iter().map(|s| rightmost(row_band(s))).collect();
        flush("提交号", x("提交号", head()), [(sha[0], "a1"), (sha[1], "b22"), (sha[2], "c333")]);
        flush("提交信息", x("提交信息", head()), [(subject[0], "短"), (subject[1], "一条长得多的…"), (subject[2], "中等长度的一条")]);
        flush("作者", x("作者", head()), [(author[0], "包融"), (author[1], "baorong <…>"), (author[2], "R")]);
        flush("日期", x("日期", head()), [(date[0], "第 1 行"), (date[1], "第 2 行"), (date[2], "第 3 行")]);
        // 绝对位置钉在**字面量**上：表头各词的左缘、数据跟自己的表头同一条竖线起笔。
        // 拿 `COL_*` 加加减减比给自己看等于没判——那一批改间距从 8 改成 5 时，那种写法照样绿。
        //
        // 侧栏 188 + 图列 48 + 内缩 12 = **248**（提交号起笔）；再加提交号 66 = **314**
        // （提交信息起笔）；作者/日期从右缘 1050 往左定 = **888** / **984**，与侧栏宽无关。
        assert_eq!(sha[0], 248.0, "提交号列的左缘（§2：侧栏 188 + 图 48 + 内缩 12）");
        assert_eq!(subject[0], 314.0, "提交信息列的左缘（248 + 提交号 66）");
        assert_eq!(author[0], 888.0, "作者列的左缘（1050 − 日期 78 − 作者 96 + 内缩 12）");
        assert_eq!(date[0], 984.0, "日期列的左缘（1050 − 日期 78 + 内缩 12）");
        // 行距与表头高钉 §2 的 28/28：上面那些判据全是「间距 == ROW_H」的相对关系，
        // 把 ROW_H 改回旧的 26 它们一个都不会红，所以这两个字面值各钉一条。
        assert_eq!(ROW_H, 28.0, "§2「表头 28 + 行 28 × N」里的行距");
        assert_eq!(LOG_HEAD_H, 28.0, "§2 的日志表头那一条");
        // 三枚定宽列也各钉一条字面值。上面 248/314/888/984 那几条是**加减之后的和**：
        // 把 `COL_GRAPH` 48→50 同时把 `COL_INSET` 12→10，和不变、判据不红，但 §2 的列宽已经改了。
        // 各拆一条字面值之后，任何一枚单独动都会红。
        assert_eq!(
            (COL_GRAPH, COL_SHA, COL_AUTHOR, COL_DATE),
            (48.0, 66.0, 96.0, 78.0),
            "§2 的定宽列：图 48 | 提交号 66 | 作者 96 | 日期 78（提交信息那一列弹性）"
        );
        // 下面三枚是 §2 **没给**、我们自己拍的数，出处见 DESIGN.md §7；
        // 钉在这儿是为了让「悄悄改一档」变成一次可见的红色，而不是无声的漂移。
        assert_eq!(COL_INSET, 12.0, "列内缩 12 出自预览稿 `.lr{{padding:0 12px}}`（§2 没给这一档）");
        assert_eq!((LANE0_X, LANE_W), (12.0, 10.0), "第 0 道中心 12、道距 10：48pt 装四道的唯一拍法（§7）");
        assert_eq!(FILE_ROW_H, 24.0, "§2 文件表「行高 24」——它和日志的 28 是两回事，不许共用一枚常量");
    }

    /// 图列右边界往右拖 40pt：**只有图列变宽**。提交号那一格跟着往右挪 40，
    /// 而作者/日期钉在窗口右缘、一个字都不动（§2 的弹性只有提交信息那一格）。
    /// 边界从画出来的表头文字量（`boundary_at`），拖完再量一遍 `header_edges`——
    /// 判的是屏幕上的那条竖线，不是 `app.log_cols` 自己怎么说。
    #[test]
    fn dragging_the_graph_boundary_widens_only_the_graph_column() {
        let mut app = ragged();
        let from = boundary_at(&mut app, "提交号");
        let before = header_edges(&mut app);
        drag_boundary(&mut app, from, 40.0, true);
        assert!(
            (app.log_cols.graph - (COL_GRAPH + 40.0)).abs() < 0.5,
            "拖了 40pt，图列宽从 {:?} 只走到 {:?}",
            COL_GRAPH,
            app.log_cols.graph
        );
        assert_eq!(app.log_cols.sha, COL_SHA, "拖图列的边界不该动提交号那格的宽");
        let after = header_edges(&mut app);
        assert!(
            (after[0] - (before[0] + 40.0)).abs() < 0.5,
            "提交号列的左缘没跟着往右走 40：{:?} → {:?}",
            before[0],
            after[0]
        );
        assert!(
            (after[1] - (before[1] + 40.0)).abs() < 0.5,
            "提交信息列的左缘没跟着往右走 40：{:?} → {:?}",
            before[1],
            after[1]
        );
        // 反向变异：把 `header_row` 里那条边界从 `rect.min.x + cols.graph` 写成 `min_x + COL_GRAPH`，
        // 上面几条会红；但「作者/日期从右往左定」这条只有在这儿判才抓得住——它抓的是**拖错列**。
        assert_eq!((after[2], after[3]), (before[2], before[3]), "拖图列把作者/日期两格挪走了");
        // 数据行也得跟着走（`log_row` 用的是同一个 `cols`）：只把表头拖宽、行还钉在旧的 48 上，
        // 是这一族最容易漏的那种半截实现。
        let out = frame(&mut app);
        let sha_row = text_rect(&out, "a10000", rows_band(&out)).min.x;
        assert!(
            (sha_row - (SIDEBAR_W + app.log_cols.graph + COL_INSET)).abs() < 0.5,
            "表头拖到 {:?} 了，数据行的提交号还钉在旧列宽上（x={sha_row}）",
            app.log_cols.graph
        );
    }

    /// 提交号右边界往右拖 60pt：**只有提交号那格变宽**，而且真的多看几位哈希。
    /// 「多看几位」判的是**画出来的字**：`ragged()` 的完整号是 `a1` 后面补零，
    /// 所以行上那块文字只要比 `a1` 长、且多出来的全是零，就是**从完整号里往后补的**——
    /// 不是把短号重复了一遍，也不是 `revision_text` 自己算完自己验。
    #[test]
    fn dragging_the_revision_boundary_widens_only_that_column_and_shows_more_hash() {
        let mut app = ragged();
        let from = boundary_at(&mut app, "提交信息");
        let before = header_edges(&mut app);
        let short_sha = {
            let out = frame(&mut app);
            text_rect(&out, "a1", rows_band(&out)).min.x
        };
        drag_boundary(&mut app, from, 60.0, true);
        assert!(
            (app.log_cols.sha - (COL_SHA + 60.0)).abs() < 0.5,
            "拖了 60pt，提交号宽从 {:?} 只走到 {:?}",
            COL_SHA,
            app.log_cols.sha
        );
        assert_eq!(app.log_cols.graph, COL_GRAPH, "拖提交号的边界不该动图列");
        let after = header_edges(&mut app);
        assert!(
            (after[1] - (before[1] + 60.0)).abs() < 0.5,
            "提交信息列的左缘没给提交号让出 60：{:?} → {:?}",
            before[1],
            after[1]
        );
        assert_eq!((after[0], after[2], after[3]), (before[0], before[2], before[3]), "图列与右侧两格跟着漂了");
        // 拖宽之后再看那一格：左缘不变（还是图列 + 内缩），内容变长。
        let out = frame(&mut app);
        let rc = text_rect(&out, "a1", rows_band(&out));
        assert!((rc.min.x - short_sha).abs() < 0.5, "提交号那一格的起笔位漂了");
        let shown = all_text_rects(&out, rows_band(&out), &["a1"])
            .into_iter()
            .next()
            .expect("拖宽后提交号那一格空了")
            .0;
        assert!(shown.len() > 6, "拖宽 60pt 后还是默认那 6 位「{shown}」，没从完整号里补位");
        assert!(shown.starts_with("a1") && shown[2..].bytes().all(|b| b == b'0'), "补出来的不是完整号：「{shown}」");
    }

    /// 某一列现在的宽，按**表头词**取。判据比的是屏幕上那一格，读得懂。
    fn col_w(cols: ColW, column: &str) -> f32 {
        match column {
            "图" => cols.graph,
            "提交号" => cols.sha,
            "作者" => cols.author,
            "日期" => cols.date,
            _ => panic!("没有「{column}」这一列"),
        }
    }

    /// 四档上下限：往界外拖只是顶在天花板/地板上，不越、也不把列拖没。
    /// `drag_delta` 每帧累加，人手能把它加到屏幕外面去——所以这里是**硬夹**，
    /// 而夹紧之后下一帧的边界落点也得跟着回来（不然命中条跑到列外面，第二段就拖不动了）。
    ///
    /// 右边两列的**方向是反的**：作者/日期钉在窗口右缘，拖的是它们的**左缘**，
    /// 所以想拖宽得往左拖。这一条把符号一起判了——只测 `log_cols` 的数字，
    /// 翻错符号的实现照样能顶到同一对常数上。
    #[test]
    fn column_widths_are_clamped_to_the_two_bounds() {
        // (命中条用哪列表头定位, 拖的是哪一列, 往**宽**那一头的越界量, 往**窄**那一头的越界量,
        //  上下限, 边界在列的哪一头：true = 右缘（往右拖变宽）)
        let cases = [
            ("提交号", "图", 400.0, -100.0, (GRAPH_W_MIN, GRAPH_W_MAX), true),
            ("提交信息", "提交号", 400.0, -100.0, (SHA_W_MIN, SHA_W_MAX), true),
            ("作者", "作者", -400.0, 400.0, (AUTHOR_W_MIN, AUTHOR_W_MAX), false),
            ("日期", "日期", -400.0, 400.0, (DATE_W_MIN, DATE_W_MAX), false),
        ];
        for (label, column, wide, narrow, (min, max), right_edge) in cases {
            let mut app = ragged();
            let drag = |app: &mut Gitx, dx: f32| {
                let from = boundary_at(app, label);
                drag_boundary(app, from, dx, true);
            };
            // 先验「这一条边界真的拖得动这一列」，否则下面两行顶在常数档上是空判。
            drag(&mut app, 8.0);
            assert!(
                (col_w(app.log_cols, column) - col_w(ColW::default(), column)).abs() > 0.5,
                "在「{label}」这条边界上拖 8pt，{column} 一列没动——后面上下限都是空判"
            );
            drag(&mut app, narrow);
            assert_eq!(col_w(app.log_cols, column), min, "{column}可以拖到自己的下限 {min} 之下");
            let from = boundary_at(&mut app, label);
            let before = col_w(app.log_cols, column);
            drag(&mut app, wide);
            assert_eq!(col_w(app.log_cols, column), max, "{column}没夹在上限 {max} 上");
            // 顶到上限之后，下一帧的命中条必须回到列边界上（而不是留在手指拖出去的地方）。
            let again = boundary_at(&mut app, label);
            let moved = max - before;
            let want = if right_edge { from.x + moved } else { from.x - moved };
            assert!(
                (again.x - want).abs() < 0.5,
                "{column}顶到上限 {max} 之后，「{label}」的命中条还留在拖出界的那个位置：{:?}（该在 {want}）",
                again.x
            );
        }
        // §2 之外的这八档改了要连 DESIGN.md 一起改（图/提交号那两档是最早拍的，作者/日期沿用同一族）。
        assert_eq!(
            (GRAPH_W_MIN, GRAPH_W_MAX, SHA_W_MIN, SHA_W_MAX, AUTHOR_W_MIN, AUTHOR_W_MAX, DATE_W_MIN, DATE_W_MAX),
            (48.0, 320.0, 48.0, 240.0, 48.0, 320.0, 48.0, 320.0),
            "四列的上下限是 §2 没给的那几档（DESIGN.md §7），动一档就得改账本"
        );
    }

    /// 四条边界**都**跟手：各往右拖 24pt，量的是拖完之后屏幕上那四条竖线，
    /// 不是 `log_cols` 自己报的数；顺带证明**只动自己那一列**。
    ///
    /// 为什么方向在右边两列上是反的：作者/日期从窗口右缘往左排，它们的边界是**左缘**。
    /// 少 `ColEdge::signed` 那个负号的话，指针往右、竖线往左，用户第一下就撞见；
    /// 而只看宽度数字这种实现照样「拖得动」——所以这一条判的是竖线落在哪。
    #[test]
    fn every_column_boundary_follows_the_pointer() {
        // (命中条定位用的表头词, 这一条拖的是哪一列, `header_edges` 里那条竖线的下标, 往右拖 24 之后那一格该走的方向)
        let cases = [
            ("提交号", "图", 0, 24.0),
            ("提交信息", "提交号", 1, 24.0),
            ("作者", "作者", 2, -24.0),
            ("日期", "日期", 3, -24.0),
        ];
        for (label, column, edge, want) in cases {
            let mut app = ragged();
            let from = boundary_at(&mut app, label);
            let before = header_edges(&mut app);
            drag_boundary(&mut app, from, 24.0, true);
            let after = header_edges(&mut app);
            assert!(
                (after[edge] - (before[edge] + 24.0)).abs() < 0.5,
                "在「{label}」这条边界上往右拖 24，屏幕上那条竖线从 {:?} 只走到 {:?}",
                before[edge],
                after[edge]
            );
            assert!(
                (col_w(app.log_cols, column) - (col_w(ColW::default(), column) + want)).abs() < 0.5,
                "拖「{label}」这条边界，{column} 该走 {want:?}，实际走了 {:?}（右边两列的符号翻错了？）",
                col_w(app.log_cols, column) - col_w(ColW::default(), column)
            );
            for other in ["图", "提交号", "作者", "日期"].iter().filter(|c| **c != column) {
                assert_eq!(
                    col_w(app.log_cols, other),
                    col_w(ColW::default(), other),
                    "拖「{label}」把 {other} 那一列也带跑了"
                );
            }
        }
        // 拖最左边那条（图 | 提交号）时，右边两格钉在窗口右缘，**一格竖线都不许挪**。
        let mut app = ragged();
        let from = boundary_at(&mut app, "提交号");
        let before = header_edges(&mut app);
        drag_boundary(&mut app, from, 24.0, true);
        let after = header_edges(&mut app);
        assert_eq!((after[2], after[3]), (before[2], before[3]), "拖图列的边界把作者/日期的竖线挪走了");
        // 拖日期那条边界时**作者整列跟着平移**：它的宽没变，但它的左缘是
        // `右缘 − 日期 − 作者` 定的，日期一窄它就往右挪。这一条钉的是「日期钉在右缘」
        // 这个排法本身——它不在任何一列的宽度里。
        let mut app = ragged();
        let from = boundary_at(&mut app, "日期");
        let before = header_edges(&mut app);
        drag_boundary(&mut app, from, 24.0, true);
        let after = header_edges(&mut app);
        assert_eq!(app.log_cols.author, COL_AUTHOR, "拖日期的边界不该改作者的宽");
        assert!(
            (after[2] - (before[2] + 24.0)).abs() < 0.5,
            "日期窄了 24，作者那一列却没跟着往右挪：{:?} → {:?}",
            before[2],
            after[2]
        );
        assert_eq!((after[0], after[1]), (before[0], before[1]), "拖日期把左边两列的竖线也挪了");
        // 数据行也得跟着表头走（`log_row` 用的是同一份 `cols`）：只把表头拖宽、行里的作者
        // 还钉在旧的 96 上，是这一族最容易漏的那种半截实现——上面那些判据量的都是表头。
        let mut app = ragged();
        let from = boundary_at(&mut app, "作者");
        drag_boundary(&mut app, from, -40.0, true);
        assert!(
            (app.log_cols.author - (COL_AUTHOR + 40.0)).abs() < 0.5,
            "往左拖 40 该把作者拖宽，实际 {:?}（方向翻了？）",
            app.log_cols.author
        );
        let out = frame(&mut app);
        let row = text_rect(&out, "包融", rows_band(&out)).min.x;
        let want = WIN_W - app.log_cols.date - app.log_cols.author + COL_INSET;
        assert!(
            (row - want).abs() < 1.0,
            "表头把作者拖到 {:?} 了，数据行里的作者还钉在旧列宽上（x={row}，该在 {want}）",
            app.log_cols.author
        );
        // 日期列也拖一次（往左 30 = 拖宽到 108），不然这一格只量到默认档、等于没判。
        let from = boundary_at(&mut app, "日期");
        drag_boundary(&mut app, from, -30.0, true);
        assert!(
            (app.log_cols.date - (COL_DATE + 30.0)).abs() < 0.5,
            "往左拖 30 该把日期拖宽，实际 {:?}",
            app.log_cols.date
        );
        // 日期那一格给的是相对文案（「今天 09:05」），文字跟着本机时区漂，按内容找会假红；
        // 改成按位置找——一行里最靠右的那块文字就是日期。
        let out = frame(&mut app);
        let rightmost = all_text_rects(&out, rows_band(&out), &[""])
            .into_iter()
            .map(|(_, rc)| rc.min.x)
            .fold(f32::NEG_INFINITY, f32::max);
        assert!(
            (rightmost - (WIN_W - app.log_cols.date + COL_INSET)).abs() < 1.0,
            "数据行里的日期没贴住当前日期列的左缘（x={rightmost}，该在 {:?}）",
            WIN_W - app.log_cols.date + COL_INSET
        );
        let row = text_rect(&out, "包融", rows_band(&out)).min.x;
        assert!(
            (row - (WIN_W - app.log_cols.date - app.log_cols.author + COL_INSET)).abs() < 1.0,
            "日期拖宽之后作者那一列整列该往左让，数据行里的作者却没跟着走（x={row}）"
        );
    }

    /// 四列**合起来**也不许把弹性那一格（提交信息）挤没。窗口压在 §2 的地板 860 上：
    /// 带宽只有 672，四列各自的上限加起来远超它，所以真正拦人的是 `col_room` 那道带宽闸。
    /// 为什么这一挡非要在壳里算：各列的上下限是常数档，而「还剩多少给提交信息」
    /// 只有知道**带宽**的那一层答得出。同一个 320 在 1050 的窗里没事，在 860 里就把字挤没了。
    ///
    /// 两半各判一种合谋：
    /// 1. 图列先顶到带宽给的 312（不是它自己的上限 320），之后另外三列**一格都拖不动**。
    /// 2. 反过来作者先吃满 320，日期就只能拿到 `672 − 48 − 66 − 320 − 120 = 118`，
    ///    四列之和 + 120 正好等于带宽：弹性那一格一档没多、一档没少。
    #[test]
    fn four_columns_together_cannot_squeeze_out_the_message_column() {
        let band = MIN_W - SIDEBAR_W;
        let drag = |app: &mut Gitx, label: &str, dx: f32| {
            let from = boundary_at_size(app, label, MIN_W, WIN_H);
            drag_boundary_in(app, from, dx, true, MIN_W, WIN_H);
        };
        // —— 1. 图列先顶到带宽那一档。
        let mut app = ragged();
        let room = band - COL_SHA - COL_AUTHOR - COL_DATE - MSG_W_MIN;
        assert!(
            room < GRAPH_W_MAX,
            "夹具失效：窗口地板 860 给图列留的 {room}pt 比它自己的上限 {GRAPH_W_MAX} 还宽，下面几条都成空判"
        );
        drag(&mut app, "提交号", 400.0);
        assert!(
            (app.log_cols.graph - room).abs() < 0.5,
            "图列在 860 的窗里没停在「提交信息还剩 {MSG_W_MIN}」那一档：拖到 {:?}，该停在 {room}",
            app.log_cols.graph
        );
        for (label, column, dx) in [("提交信息", "提交号", 400.0), ("作者", "作者", -400.0), ("日期", "日期", -400.0)] {
            drag(&mut app, label, dx);
            assert_eq!(
                col_w(app.log_cols, column),
                col_w(ColW::default(), column),
                "图列已经顶到带宽给的档了，{column} 还能拖宽 = 拿提交信息换"
            );
        }
        let edges = header_edges_at(&mut app, MIN_W, WIN_H);
        assert!(
            edges[2] - edges[1] >= MSG_W_MIN - 0.5,
            "四列顶到拖不动为止后，提交信息那一格只剩 {:?}（下限 {MSG_W_MIN}）",
            edges[2] - edges[1]
        );

        // —— 2. 作者先吃满自己的上限，日期接着只能拿带宽剩下的那一档。
        let mut app = ragged();
        drag(&mut app, "作者", -400.0);
        assert_eq!(app.log_cols.author, AUTHOR_W_MAX, "作者在自己那一档上没夹住");
        drag(&mut app, "日期", -400.0);
        let left_for_date = band - COL_GRAPH - COL_SHA - AUTHOR_W_MAX - MSG_W_MIN;
        assert!(
            left_for_date > DATE_W_MIN,
            "夹具失效：作者吃满 320 之后带宽连日期的下限都没剩（{left_for_date}），下面那条是空判"
        );
        assert!(
            (app.log_cols.date - left_for_date).abs() < 0.5,
            "日期该停在带宽剩下的 {left_for_date}，实际停在 {:?}",
            app.log_cols.date
        );
        let sum = app.log_cols.graph + app.log_cols.sha + app.log_cols.author + app.log_cols.date;
        assert!(
            (band - sum - MSG_W_MIN).abs() < 0.5,
            "四列宽之和 {sum} 加弹性下限不等于带宽 {band}：提交信息那一格此刻是 {:?}",
            band - sum
        );
        let edges = header_edges_at(&mut app, MIN_W, WIN_H);
        assert!(
            (edges[2] - edges[1] - MSG_W_MIN).abs() < 0.5,
            "屏幕上提交信息那一格不是正好剩 {MSG_W_MIN}，而是 {:?}",
            edges[2] - edges[1]
        );
    }

    /// 松手才落库，中途一个字都不写；落库那一份读回来要跟屏上的一致。
    /// 键名写死字面量：它是**用户机器上的持久状态**，改了等于让所有人回到默认档。
    #[test]
    fn dragging_a_column_boundary_persists_only_on_release() {
        let db_file = temp_db("colw");
        let mut app = ragged();
        app.conn = Some(db::open(db_file.to_str().unwrap()).expect("临时库"));
        assert_eq!(ColW::load(app.conn.as_ref()), ColW::default(), "没存过就该是 §2 的默认档");

        // 按住拖一半（不松手）：宽度已经变了，库里还得是空的。
        let from = boundary_at(&mut app, "提交号");
        drag_boundary(&mut app, from, 24.0, false);
        assert!(
            (app.log_cols.graph - (COL_GRAPH + 24.0)).abs() < 0.5,
            "中途就没跟上手：图列 {:?}",
            app.log_cols.graph
        );
        for key in ["gitx_col_graph_w", "gitx_col_sha_w", "gitx_col_author_w", "gitx_col_date_w"] {
            let stored = db::get_setting(app.conn.as_ref().unwrap(), key).ok().flatten();
            assert_eq!(stored.as_deref(), None, "「{key}」在松手之前就落库了");
        }
        // 松手。
        let from = boundary_at(&mut app, "提交号");
        drag_boundary(&mut app, from, 8.0, true);
        let stored = db::get_setting(app.conn.as_ref().unwrap(), "gitx_col_graph_w").ok().flatten();
        assert_eq!(stored.as_deref(), Some("80"), "松手那一刻没落库（屏上 {:?}）", app.log_cols.graph);
        // 落库写的是**这一整份**：`ColW` 是一个结构，`save` 一次写四格，没拖的那三格按当前值
        // （§2 的 66 / 96 / 78）一起写进去。比「只写动过的那格」少一个能把四格写到一半的机会。
        for (key, want) in [("gitx_col_sha_w", "66"), ("gitx_col_author_w", "96"), ("gitx_col_date_w", "78")] {
            let stored = db::get_setting(app.conn.as_ref().unwrap(), key).ok().flatten();
            assert_eq!(stored.as_deref(), Some(want), "没拖的那一格「{key}」落库成了别的数（默认档是 {want}）");
        }
        assert_eq!(ColW::load(app.conn.as_ref()), app.log_cols, "重启读回来的和拖完屏上的不是同一份");
        // 右边那两列也得真的回得来：`save` 少写一格、或 `load` 少读一格，上面那条比对抓不到
        // （它只比 `log_cols`，而 `log_cols` 是内存里那份）。所以这里走一遍「拖日期 → 落库 → 读回来」。
        let from = boundary_at(&mut app, "日期");
        drag_boundary(&mut app, from, -20.0, true);
        assert!(
            (app.log_cols.date - (COL_DATE + 20.0)).abs() < 0.5,
            "往左拖 20 该把日期拖宽，实际 {:?}（方向翻了？）",
            app.log_cols.date
        );
        assert_eq!(
            db::get_setting(app.conn.as_ref().unwrap(), "gitx_col_date_w").ok().flatten().as_deref(),
            Some("98"),
            "日期松手没落库（屏上 {:?}）",
            app.log_cols.date
        );
        let reloaded = ColW::load(app.conn.as_ref());
        assert_eq!((reloaded.date, reloaded.author), (app.log_cols.date, app.log_cols.author), "日期/作者读回来的不是屏上那一份");
        let _ = std::fs::remove_file(&db_file);
    }

    /// 拖宽图列**买的是车道**：道距写死 10（`LANE_W`，§7），48pt 只够四道，
    /// 那条「八爪合并越出列去」的老边界就此交给用户。这条用五道（一个提交五个父亲）
    /// 走一遍真拖拽：拖到 96pt 后五个圆点的左右沿全在新列里。
    #[test]
    fn widening_the_graph_column_buys_lane_capacity_for_an_octopus_merge() {
        let node = |id: &str, parents: &[&str]| Commit {
            id: id.to_owned(),
            short_id: id.to_owned(),
            subject: format!("主题{id}"),
            author: "包融".to_owned(),
            author_email: "br@example.com".to_owned(),
            date: "2026-10-20T11:41:07+08:00".to_owned(),
            parents: parents.iter().map(|p| p.to_string()).collect(),
        };
        let commits = vec![
            node("P", &["L", "B", "C", "D", "E"]),
            node("E", &["L"]),
            node("D", &["L"]),
            node("C", &["L"]),
            node("B", &["L"]),
            node("L", &["R"]),
            node("R", &[]),
        ];
        let lanes: Vec<usize> = layout_graph(&commits).iter().map(|r| r.lane).collect();
        assert_eq!(lanes.iter().max(), Some(&4), "夹具自己没铺到第 4 道（{lanes:?}），下面那条判据是空判");
        let mut app = filled(1, &[]);
        let snap = app.snap.as_mut().expect("filled 造好了快照");
        snap.commits = commits;
        snap.graph = layout_graph(&snap.commits);

        let from = boundary_at(&mut app, "提交号");
        drag_boundary(&mut app, from, 48.0, true);
        assert!(
            (app.log_cols.graph - (COL_GRAPH + 48.0)).abs() < 0.5,
            "图列没拖到 96pt（{:?}），下面判的是旧列宽",
            app.log_cols.graph
        );
        // 表头那条命中条**跟着列宽走**：图列顶到 96 后边界落在 284，还留在旧位置的话第二段就拖不动了。
        let after = boundary_at(&mut app, "提交号");
        assert!(
            (after.x - (SIDEBAR_W + app.log_cols.graph)).abs() < 0.5,
            "命中条还留在旧边界 x={after:?}，列宽已经到 {:?}",
            app.log_cols.graph
        );
        let out = frame_at(&mut app, WIN_W, WIN_H + STATUS_H);
        let (dots, _, _) = graph_marks(&out);
        assert_eq!(lanes_of(&dots).into_iter().max(), Some(4), "第 4 道的圆点没进帧：{dots:?}");
        for d in &dots {
            assert!(
                d.x - DOT_R >= SIDEBAR_W && d.x + DOT_R <= SIDEBAR_W + app.log_cols.graph,
                "半径 4 的圆点落在 x={:?}，越出拖宽后的图列（{SIDEBAR_W}..{:?}）",
                d.x,
                SIDEBAR_W + app.log_cols.graph
            );
        }
    }

    /// `revision_text` 那三档规则单独钉——上面几条判的是「拖宽之后帧里长了」，这一条钉的是
    /// 帧里看不见的两个边界：**窄的时候一位都不许切**（切了就可能在忙仓库里认错提交），
    /// 以及**完整号不是短号的前缀时不许拼出一个谁也没见过的号**。
    #[test]
    fn the_revision_cell_never_cuts_the_short_id_and_extends_only_from_the_full_id() {
        let full = |tail: &str| format!("a1{tail}{}", "0".repeat(38 - tail.chars().count()));
        // 默认档 66pt 装得下 6 位：2 位的短号从完整号里补到 6 位。
        assert_eq!(revision_text("a1", &full(""), COL_SHA), "a10000");
        // git 自己给的 7 位短号在这一档已经 ≥ fit → 一位不动。
        let git_full = format!("abc1234{}", "d".repeat(33));
        assert_eq!(revision_text("abc1234", &git_full, COL_SHA), "abc1234");
        // 窄到 48（这一档的下限）只装得下 4 位，7 位短号**一位都不许减**：
        // 那几位是「认得出这条提交最少要几位」，切一位就可能在一本忙仓库里撞号。
        assert_eq!(revision_text("abc1234", &git_full, SHA_W_MIN), "abc1234", "列变窄把短号切了");
        // 宽档 130 → 装得下 16 位，从完整号里往后补到 16 位。
        assert_eq!(revision_text("a1", &full("bc"), 130.0).chars().count(), 16);
        // 补到底也不许超过 40 位（完整号一共就 40 位）。
        assert_eq!(revision_text("a1", &full("bc"), 400.0).chars().count(), 40);
        // 短号不是完整号的前缀（别的 git 算过、或带省略号）→ 照原样给短号，
        // 不许拼出一个谁也没见过的号。
        assert_eq!(revision_text("ff…", &full("bc"), 200.0), "ff…");
    }

    /// 提交信息列开头那一串 ref 药丸（§4.5：浅底 + 同色描边 + 深色字、圆角 999、11/600；
    /// 超前/落后那枚是深藏青 `#0550AE` 底白字、**贴死**在前一枚右侧）。
    /// 药丸高 15 / 圆角取半高 7 是 spec 没给、我们拍的（见 `theme.rs` 的 `PILL_H` 那段与 DESIGN.md §7）。
    /// 判据认行**用提交信息**，不用提交号——§2 的四列里没有提交号那一列。
    #[test]
    fn ref_pills_sit_left_of_the_subject_in_their_row() {
        let out = frame(&mut filled(4, &[]));
        let rows = rows_band(&out);
        let y = text_rect(&out, "主题0", rows.clone()).center().y;
        let band = (y - ROW_H / 2.0 + 1.0)..=(y + ROW_H / 2.0 - 1.0);
        let word = |p: &str| {
            all_text_rects(&out, band.clone(), &[p])
                .into_iter()
                .next()
                .unwrap_or_else(|| {
                    panic!("第一条提交那行没有 {p:?}，这一行的文字是 {:?}", all_text_rects(&out, band.clone(), &[""]))
                })
                .1
        };
        let x0 = col_edges(SIDEBAR_W, WIN_W)[1];
        let (main, subject) = (word("⤴main"), word("主题0"));
        // 底色矩形按颜色认领：这一行该有一枚浅蓝 + 一枚深藏青。
        let in_row = |c: Color32| {
            let mut v: Vec<(Rect, egui::CornerRadius)> = rounded(&out)
                .into_iter()
                .filter(|(fill, r, _)| *fill == c && (r.center().y - y).abs() < 1.0)
                .map(|(_, r, k)| (r, k))
                .collect();
            v.sort_by(|a, b| a.0.min.x.total_cmp(&b.0.min.x));
            v
        };
        let (blue, navy) = (in_row(PILL_BG), in_row(PILL_AHEAD_BG));
        assert_eq!(
            (blue.len(), navy.len()),
            (1, 1),
            "第一行该有一枚浅蓝 + 一枚深藏青，实际 {blue:?} {navy:?}"
        );
        for (r, _) in blue.iter().chain(navy.iter()) {
            assert_eq!(r.height(), PILL_H, "药丸高 {r:?} 不是实测的 {PILL_H}pt");
        }
        assert_eq!(blue[0].0.min.x, x0, "第一枚药丸没顶到描述列的左缘");
        assert_eq!(navy[0].0.min.x, blue[0].0.max.x, "「超前」那枚没紧贴前一枚：中间留缝就成两截");
        // 两枚拼起来是**一颗**胶囊：只有朝外的两头是圆的，接缝那两侧收平。
        // 四角都圆会在缝上留两个缺口，参考图没有那两个缺口。
        assert_eq!((blue[0].1.nw, blue[0].1.ne), (PILL_R, 0), "浅蓝那枚：左圆、右贴缝");
        assert_eq!((navy[0].1.nw, navy[0].1.ne), (0, PILL_R), "深藏青那枚：左贴缝、右圆");
        assert_eq!(main.min.x, blue[0].0.min.x + PILL_PAD, "药丸文字没在边框内缩 {PILL_PAD}pt 处起笔");
        assert_eq!(
            subject.min.x,
            navy[0].0.max.x + PILL_AFTER,
            "描述文字没从药丸右边让出 {PILL_AFTER}pt"
        );
        assert_eq!(text_color(&out, "超前2个版本", band.clone()), Color32::WHITE, "深藏青那枚该是白字");
        assert_ne!(text_color(&out, "⤴main", band.clone()), Color32::WHITE, "浅蓝那枚是深色字，白字压在上面看不见");
        // 远程跟踪指针挂在第三行（`filled` 把 origin/main 的 target 定在提交 2），那儿没有深藏青。
        let y2 = text_rect(&out, "主题2", rows).center().y;
        let row2 = (y2 - ROW_H / 2.0 + 1.0)..=(y2 + ROW_H / 2.0 - 1.0);
        assert_eq!(text_rect(&out, "⤴origin/main", row2.clone()).min.x, x0 + PILL_PAD, "远程指针前头不该还有别的药丸");
        // 单独一枚（前头没东西可拼）就该四角都是圆的。
        let lone = rounded(&out)
            .into_iter()
            .filter(|(_, r, _)| (r.center().y - y2).abs() < 1.0)
            .map(|(_, r, k)| (r, k))
            .collect::<Vec<_>>();
        assert_eq!(lone.len(), 1, "第三行只该有一枚远程指针：{lone:?}");
        assert_eq!(lone[0].1, egui::CornerRadius::same(PILL_R), "独个儿那枚该四角都圆");
        assert!(all_text_rects(&out, row2, &["超前"]).is_empty(), "这一行没有超前数，就不该出那枚胶囊");
    }

    /// 虚拟行（工作区）那一条：整行浅灰底、图列里一枚**空心环**、环下面接到第一条提交、
    /// 日期是「今天 HH:MM」。底色是 §3.1 的 `BG_INSET` `#F0F1F3`（§4「虚拟行（未提交）浅灰底整行」）；
    /// 旧的 `#DCDCDC` 实测值随灰阶 token 一起作废。
    /// 参考图这一行**没被选中也是灰的**，所以先把选中挪走——选中那格铺的是 SELECTED，灰底量不到了。
    #[test]
    fn the_uncommitted_row_is_a_grey_band_and_a_hollow_ring() {
        let mut app = loaded();
        // 直接挪字段，不走 `select()`：那会对着假路径 `/fixture` 开线程跑 git，判据要的不是它。
        app.sel = Sel::Commit(0);
        let out = frame(&mut app);
        // 收窄到「整行铺满」的那几条：§3.1 里 `BG_INSET` 一处三色（输入底 / hunk 头 / 虚拟行共用），
        // 不按宽度筛的话 diff 面板那条 hunk 头也会计进来，「只该有一条」就成了假红。
        let grey: Vec<Rect> = rects(&out)
            .into_iter()
            .filter(|(c, r)| {
                *c == BG_INSET
                    && (r.min.x - SIDEBAR_W).abs() < 1.5
                    && (r.max.x - WIN_W).abs() < 1.5
            })
            .map(|(_, r)| r)
            .collect();
        assert_eq!(grey.len(), 1, "整行宽的灰底只该铺虚拟行那一条：{grey:?}");
        // 而且就在日志第一条那一格（紧贴表头下沿）：跑到别的带子里就不是它了。
        let top = *head_band(&out).end();
        assert!(
            (grey[0].min.y - top).abs() < 1.5 && grey[0].min.y < top + ROW_H && grey[0].height() <= ROW_H,
            "灰底不在日志第一条（表头下沿 {top}）：{:?}",
            grey[0]
        );
        // 「整行铺满」已经由上面那个 filter 的两条边负责（改成铺半行，`grey.len()` 就归 0），
        // 这里不再拿同样的两个数重断一遍。
        let y = grey[0].center().y;
        assert_eq!(rings(&out), vec![pos2(lane_x(SIDEBAR_W, 0), y)], "环不在第 0 道那一格");
        // 环下面那根竖线：从环心接到行底，颜色跟着第一条提交的车道。
        let stem = out.shapes.iter().any(|c| {
            matches!(&c.shape, egui::Shape::LineSegment{points, stroke}
                if stroke.color == lane_color(0)
                    && (points[0] - pos2(lane_x(SIDEBAR_W, 0), y)).length() < 0.01
                    && (points[1].x - points[0].x).abs() < 0.01
                    && (points[1].y - (y + ROW_H / 2.0)).abs() < 0.01)
        });
        assert!(stem, "环没接到下面那条提交：缺一根从环心到行底的竖线");
        let band = (y - ROW_H / 2.0 + 1.0)..=(y + ROW_H / 2.0 - 1.0);
        let today = all_text_rects(&out, band.clone(), &["今天 "]);
        assert_eq!(today.len(), 1, "虚拟行的日期该是「今天 HH:MM」：{:?}", all_text_rects(&out, band, &[""]));
        assert_eq!(today[0].1.min.x, col_edges(SIDEBAR_W, WIN_W)[3], "日期列的左缘");
    }

    /// 图元自己的尺寸与颜色钉 §3.3：圆点半径 4.0（「圆点半径 4pt 不变」）、竖线宽 2.0
    /// （「线宽 2pt 不变」）、虚拟行的环外径 10.0 / 环宽 2.5 / `RING` = `#929291`、
    /// 第 0 道 = `LANE_1` `#0969DA`。
    /// 这里**故意写字面量**而不是 `DOT_R`/`LINE_W`：判据要钉的是「spec 给的那个数」，
    /// 拿常量比常量等于没判。旧 React 版那圈是 2.6 / 1.3 加紫色，整体小一圈。
    /// 第 0 道**离边线多远**同样是拍的字面值 12（`LANE0_X`）：反向变异把左边距改成 1 时，
    /// 其余门禁全绿——它们只比 `lane_x(...)`，谁也没问这一道离边线多远。
    #[test]
    fn graph_marks_are_the_design_spec_geometry() {
        let out = frame(&mut loaded());
        let (radii, widths): (Vec<f32>, Vec<f32>) = out
            .shapes
            .iter()
            // 同 `graph_marks`：`LANE_1` 和 `ACCENT` 是同一个蓝，侧栏那颗当前分支点会混进来。
            .filter(|c| c.clip_rect.min.x >= SIDEBAR_W - 0.5)
            .fold(Default::default(), |mut acc, c| {
                match &c.shape {
                    egui::Shape::Circle(d) if LANE_COLORS.contains(&d.fill) => acc.0.push(d.radius),
                    egui::Shape::LineSegment { stroke, .. } if LANE_COLORS.contains(&stroke.color) => {
                        acc.1.push(stroke.width)
                    }
                    _ => {}
                }
                acc
            });
        assert!(radii.len() >= 3, "帧里只数到 {} 个圆点，图序列没进帧", radii.len());
        assert!(radii.iter().all(|r| *r == 4.0), "圆点半径 {radii:?}，§3.3 钉的是 4.0");
        assert!(widths.len() >= 3, "帧里只数到 {} 条线", widths.len());
        assert!(widths.iter().all(|w| *w == 2.0), "线宽 {widths:?}，§3.3 钉的是 2.0");
        let ring = out.shapes.iter().find_map(|c| match &c.shape {
            egui::Shape::Circle(d) if d.fill == Color32::WHITE && d.stroke.color == RING_GREY => {
                Some((d.radius, d.stroke.width))
            }
            _ => None,
        });
        assert_eq!(ring, Some((5.0, 2.5)), "环的外半径/环宽和 §3.3（外直径 10.0、环宽 2.5）不符");
        assert_eq!(lane_color(0), Color32::from_rgb(0x09, 0x69, 0xDA), "第 0 道不是 §3.3 的蓝");
        // §3.3 只有四枚车道色，第五条道只能**回绕**（`lane_color` 里那一句 `% 4`）。
        // 这条不钉的话，把回绕写成 `LANE_COLORS[lane]` 是**越界 panic**、写成 `unwrap_or(0)`
        // 是永远拿第 0 枚——两种改法在四条道以内的夹具里全都绿。
        assert_eq!(
            (lane_color(4), lane_color(5), lane_color(7)),
            (lane_color(0), lane_color(1), lane_color(3)),
            "第五条及以后的道没回绕到那四枚色上"
        );
        // 第 0 道在哪：`LANE0_X 12` 是 S6-4 拍的（§2 的图列只有 48，四道 × 10 才装得下，
        // 见 `theme.rs` 里那段），旧 22.75 是参考图在 57pt 列上量的、随那一列作废。
        let lane0 = SIDEBAR_W + 12.0;
        let (dots, lines, _) = graph_marks(&out);
        assert!(
            dots.iter().all(|p| (p.x - lane0).abs() < 0.01),
            "圆点没落在第 0 道的位置 {lane0}：{dots:?}"
        );
        assert!(
            !dots.is_empty() && lines.iter().all(|[a, b]| (a.x - lane0).abs() < 0.01 && (b.x - lane0).abs() < 0.01),
            "竖线不在第 0 道上：{lines:?}"
        );
        assert!(rings(&out).iter().all(|p| (p.x - lane0).abs() < 0.01), "环不在第 0 道上");
    }

    /// 表头那**四条**列边线：1pt 宽、16pt 高（`RULE_H`）、`BORDER_SUBTLE`，落在 §2 五列的
    /// 边界上 236 / 302 / 876 / 972。上下各一条横线把表头那 28pt 从筛选条与日志里切出来。
    /// 这条判据是来还债的：上一批我用**整带**阈值扫表头，判定「参考图没有竖线」，
    /// 于是把并排一比就能看见的边线漏掉了——线只有 16pt 高，按行取平均会被白盖掉。
    /// 名字里的「measured」跟着 §2 换锚一起作废：数现在是 spec 给的，不是参考图量的。
    #[test]
    fn the_header_carries_the_design_spec_column_rules() {
        let out = frame(&mut loaded());
        let head = head_band(&out);
        let (top, bottom) = (*head.start(), *head.end());
        let mid = (top + bottom) / 2.0;
        let mut vertical: Vec<(f32, f32)> = Vec::new();
        let mut horizontal: Vec<f32> = Vec::new();
        for c in &out.shapes {
            if let egui::Shape::LineSegment { points, stroke } = &c.shape {
                if stroke.color != BORDER_SUBTLE || stroke.width != 1.0 {
                    continue;
                }
                let (a, b) = (points[0], points[1]);
                if (a.x - b.x).abs() < 0.01 && a.y >= top && b.y <= bottom {
                    vertical.push((a.x, b.y - a.y));
                } else if (a.y - b.y).abs() < 0.01
                    && a.y >= top - 1.5
                    && a.y <= bottom + 1.5
                    && a.x <= SIDEBAR_W + 1.5
                    && b.x >= WIN_W - 1.5
                {
                    horizontal.push(a.y);
                }
            }
        }
        vertical.sort_by(|a, b| a.0.total_cmp(&b.0));
        // 这里**故意写字面量**：判据钉的是列边线落在哪，拿 `COL_*` 比 `COL_*` 等于没判。
        //
        // **2026-10-26 加回提交号列**：§2 的五列是 图 48 | 提交号 66 | 提交信息（弹性）|
        // 作者 96 | 日期 78，于是四条边线：
        // `188 + 48 = 236`（图 | 提交号）、`236 + 66 = 302`（提交号 | 提交信息）、
        // `1050 − 78 − 96 = 876`（提交信息 | 作者）、`1050 − 78 = 972`（作者 | 日期）。
        assert_eq!(
            vertical,
            vec![(236.0, RULE_H), (302.0, RULE_H), (876.0, RULE_H), (972.0, RULE_H)],
            "表头的列边线不符（宽 1、高 {RULE_H}、四条在 236/302/876/972；见 §2 五列）"
        );
        assert_eq!(horizontal.len(), 2, "表头该有上下两条横线把它切出来：{horizontal:?}");
        // 横线贴着行的**边框**（rect 86..110），而 `head_band` 是从文字中线量的（97.5），
        // 差半个像素是 galley 取整——所以这里量两条线自己张开的高度，不跟带子比。
        horizontal.sort_by(|a, b| a.total_cmp(b));
        assert!(
            (horizontal[1] - horizontal[0] - LOG_HEAD_H).abs() < 1.5
                && ((horizontal[0] + horizontal[1]) / 2.0 - mid).abs() < 1.5,
            "两条横线不是贴着表头那一条的上下边框：{horizontal:?}（带 {top}..{bottom}，中线 {mid}）"
        );
    }

    /// DESIGN.md §3.4 的层级：提交信息走正文 `TEXT_PRIMARY`，提交号 / 作者 / 日期 / 表头走
    /// 次要 `TEXT_SECONDARY`。旧写法是四列同色（(38,38,38)）、「只靠列宽和字重分主次」，
    /// spec 把这条换掉了（原则②「信息靠层级，用字号字重**和灰度**拉开」）。
    /// 虚拟行**不再取更深一档的字色**（§6：`INK_STRONG` → 加粗），所以这里问两件事：
    /// 它是正文色，**并且**它真的换了字面（`inter-semibold`）——只改颜色不改字面，
    /// 强调就等于没落地，而 `text_color` 那条照样绿。
    #[test]
    fn the_log_list_tiers_its_text_by_weight_and_grey() {
        let mut app = loaded();
        app.sel = Sel::Commit(1);
        let out = frame(&mut app);
        let rows = rows_band(&out);
        let primary = Color32::from_rgb(0x1F, 0x23, 0x28);
        let secondary = Color32::from_rgb(0x59, 0x63, 0x6E);
        assert_eq!(text_color(&out, "主题0", rows.clone()), primary, "提交信息不是正文色");
        assert_eq!(text_size(&out, "主题0", rows.clone()), 13.0, "提交信息不是 §3.4 的正文档 13px");
        // 「次要」那一档是作者与日期；提交号低一档（`TEXT_MUTED` 11px），见下面那一条。
        for label in ["包融 <", "今天 "] {
            assert_eq!(
                text_color(&out, label, rows.clone()),
                secondary,
                "「{label}」没走 §3.4 的次要档——四列同色是复刻期的规则"
            );
            assert_eq!(text_size(&out, label, rows.clone()), 12.0, "「{label}」不是次要档 12px");
        }
        // 提交号：等宽 11px + `TEXT_MUTED`，比作者/日期再低一档——它是指认坐标，不是正文。
        assert_eq!(
            text_color(&out, "a0000", rows.clone()),
            Color32::from_rgb(0x8B, 0x94, 0x9E),
            "提交号不是 `TEXT_MUTED`"
        );
        assert_eq!(text_size(&out, "a0000", rows.clone()), 11.0, "提交号不是 11px");
        for label in ["图表", "提交号", "提交信息", "作者", "日期"] {
            assert_eq!(text_color(&out, label, head_band(&out)), secondary, "表头「{label}」不是次要档");
            assert_eq!(text_size(&out, label, head_band(&out)), 12.0, "表头「{label}」不是次要档 12px");
        }
        let first = *rows.start()..=rows.start() + ROW_H;
        assert_eq!(
            text_color(&out, "Uncommitted", first.clone()),
            primary,
            "虚拟行还给自己更深一档 = §6 那条「INK_STRONG → 加粗」没落地"
        );
        assert_eq!(text_family(&out, "Uncommitted", first), "inter-semibold", "虚拟行的强调没走真字重");
    }

    /// §4.6 的选中态是**所有列表通用**的一条：浅蓝底 `ACCENT_SOFT` + 左缘 2pt `ACCENT` 竖条，
    /// 文字**保持 `TEXT_PRIMARY`**。旧写法（实心蓝 `#1C6CF0` 铺满 + 整行反白）在 §6 迁移表里
    /// 明写作废。这条判据把三件事分开钉：底色、那根条子、以及**选中行不许出现白字**——
    /// 只钉前两样的人会把白字留在原地，而白字压在浅蓝底上是看不见的。
    #[test]
    fn a_selected_log_row_is_a_tinted_band_with_an_accent_bar() {
        let mut app = loaded();
        app.sel = Sel::Commit(0);
        let out = frame(&mut app);
        let rows = rows_band(&out);
        let y = text_rect(&out, "主题0", rows.clone()).center().y;
        let soft = Color32::from_rgb(0xE8, 0xF1, 0xFD);
        let accent = Color32::from_rgb(0x09, 0x69, 0xDA);
        let band = rects(&out)
            .into_iter()
            .filter(|(c, r)| *c == soft && (r.center().y - y).abs() < 1.0 && (r.max.x - WIN_W).abs() < 1.5)
            .map(|(_, r)| r)
            .collect::<Vec<_>>();
        assert_eq!(band.len(), 1, "选中那一行该有一整条浅蓝底：{band:?}");
        let b = &band[0];
        assert!((b.height() - ROW_H).abs() < 0.6, "选中底不是行高：{b:?}");
        assert_eq!(b.min.x, SIDEBAR_W, "浅蓝底没从内容区左缘起");
        let bar = rects(&out)
            .into_iter()
            .filter(|(c, r)| *c == accent && (r.center().y - y).abs() < 1.0 && (r.min.x - SIDEBAR_W).abs() < 0.6)
            .map(|(_, r)| r)
            .collect::<Vec<_>>();
        assert_eq!(bar.len(), 1, "左缘该有一根主色竖条：{bar:?}");
        assert_eq!(bar[0].width(), 2.0, "§4.6 的左缘竖条是 2pt（实测 {}）", bar[0].width());
        assert!((bar[0].height() - ROW_H).abs() < 0.6, "竖条没贯穿整行：{:?}", bar[0]);
        // 第三件：**没有白字**。旧写法整行反白，白字在浅蓝底上等于把这一行抹掉。
        for label in ["主题0", "包融 <", "今天 "] {
            assert_ne!(
                text_color(&out, label, rows.clone()),
                Color32::WHITE,
                "「{label}」选中时还在反白 = §4.6 那条作废没落地"
            );
        }
        assert_eq!(text_color(&out, "主题0", rows.clone()), Color32::from_rgb(0x1F, 0x23, 0x28), "选中行的提交信息该仍是正文色");
        // 选中行加粗（§4.6「可加粗」这一半走真字重，§3.4 的 600 只对拉丁为真）。
        assert_eq!(text_family(&out, "主题0", rows.clone()), "inter-semibold", "选中行没换成真字重");
    }

    /// §2 给 LOG 那一行写的「hover 浅灰」：鼠标停在**没选中**的提交行上铺 `BG_HOVER`。
    /// 选中的那一行不吃 hover（选中色比 hover 深一档，两层底色只会让鼠标位置显得含糊），
    /// 虚拟行也不吃（它常驻一层 `BG_INSET`）。
    /// 无头帧要模拟「鼠标在这儿」得先跑一帧拿到那行的 y，再带着 `PointerMoved` 跑第二帧——
    /// 所以这里用的是 `frame_with_pointer`，不是普通的 `frame`。
    #[test]
    fn a_hovered_log_row_gets_the_grey_band() {
        let hover = Color32::from_rgb(0xEF, 0xF1, 0xF4);
        let mut app = loaded();
        app.sel = Sel::Commit(1);
        let probe = frame(&mut app);
        // 鼠标停在第一条提交那一行的中间（第一条**没被选中**，选中的是第二条）。
        let y = text_rect(&probe, "主题0", rows_band(&probe)).center().y;
        // 两个落点，各钉 `row_hot` 的一半：
        // * **x=388 落在提交信息那块 `Label` 上**（实测文字 galley 占 371.7..522.9，
        //   `put_left` 那个子 `Ui` 的矩形更宽，一直铺到作者列前）。子控件自己带 `Sense`，
        //   会把 `hovered` 抢走 → 整行那份是 false。这条就是「鼠标停在描述上，灰底不画、
        //   只有文字那一小块有反应」的原形，只有 `container_contains_pointer` 认得它。
        // * **x=212 落在图列**（那一列只有 painter 落的点，没有控件）→ 两条都是 true，
        //   它守的是「别把 hover 缩回文字那一条横带」。
        for px in [SIDEBAR_W + 200.0, SIDEBAR_W + 24.0] {
            let out = frame_with_pointer(&mut app, pos2(px, y));
            let b = rects(&out)
                .into_iter()
                .filter(|(c, r)| *c == hover && (r.center().y - y).abs() < 1.0 && (r.max.x - WIN_W).abs() < 1.5)
                .map(|(_, r)| r)
                .collect::<Vec<_>>();
            assert_eq!(b.len(), 1, "鼠标停在 x={px}、y={y} 那一行该有一整条 hover 底：{b:?}");
            assert!((b[0].height() - ROW_H).abs() < 0.6, "hover 底不是行高：{:?}", b[0]);
        }
        let out = frame_with_pointer(&mut app, pos2(SIDEBAR_W + 200.0, y));
        let rows = rows_band(&out);
        // 停在别的行上，这一条就该回落成白底：整列都染一遍等于没判。
        let other = text_rect(&probe, "主题2", rows.clone()).center().y;
        let out2 = frame_with_pointer(&mut app, pos2(SIDEBAR_W + 200.0, other));
        assert!(
            !rects(&out2)
                .into_iter()
                .any(|(c, r)| c == hover && (r.center().y - y).abs() < 1.0),
            "鼠标明明停在第三行，第一条提交还染着 hover"
        );
    }

    /// 视口追上列表尾 = 到底，该问下一页。这一格只管**扳机**：`log_more_busy` 立起来
    /// 就说明这一帧真发了请求（线程跑的 `git log` 对 `/fixture` 必然失败，但失败回复
    /// 不动那块牌子，所以断言不受线程快慢影响）。
    /// 判据把 `range.end >= total` 改成恒假就会红——那是「滚到底没反应」那条 bug 的原形。
    #[test]
    fn reaching_the_bottom_of_the_list_asks_for_the_next_page() {
        let mut app = loaded();
        app.log_more = true;
        frame(&mut app);
        assert!(app.log_more_busy, "列表画到最后一行也没问下一页");
        // 上一页还在路上：不许重发（不然滚轮一格一发，能连着起十几个 git 进程）。
        app.log_more_busy = false;
        app.log_more = false;
        frame(&mut app);
        assert!(!app.log_more_busy, "已经到底了还在问下一页");
    }

    /// 端到端：把「到底要下一页」接到**真 git** 上跑一整趟。
    /// 造四条提交，然后把列表腰斩成两条——剩下那两条就当「还没取的下一页」。
    /// 之后由帧里的扳机起线程、`git log --skip=2` 真跑一次、回复真落回列表。
    /// 这条判据红了 = 扳机、线程、`--skip`、回复落地四段里断了一段；只断在中间那段
    /// 的那两条判据（`reaching_the_bottom…` 管扳机、`a_second_page…` 管落地）都不一定红。
    #[test]
    fn the_bottom_of_the_list_pulls_the_next_page_from_real_git() {
        let dir = scratch_repo("pages");
        let commit = |i: usize| {
            std::fs::write(dir.join("a.txt"), format!("第 {i} 次改动\n")).unwrap();
            let out = std::process::Command::new("git")
                .args(["commit", "-q", "-am", &format!("翻页 {i}")])
                .current_dir(&dir)
                .output()
                .expect("跑 git");
            assert!(out.status.success(), "造提交失败：{}", String::from_utf8_lossy(&out.stderr));
        };
        for i in 1..=3 {
            commit(i);
        }
        let mut app = blank();
        app.open(dir.to_str().expect("utf-8 路径"));
        pump(&mut app, |a| a.snap.is_some());
        assert_eq!(app.snap.as_ref().unwrap().commits.len(), 4, "临时仓库该有 1+3 条提交");
        app.snap.as_mut().unwrap().commits.truncate(2);
        app.log_more = true;
        app.log_more_busy = false;
        pump(&mut app, |a| a.snap.as_ref().unwrap().commits.len() == 4);
        let s = app.snap.as_ref().unwrap();
        assert_eq!(s.graph.len(), 4, "翻页后图序列没重排");
        assert_eq!(s.badges.len(), 4, "翻页后药丸没重排");
        assert_eq!(s.dates.len(), 4, "翻页后日期没重排");
        // `--skip` 数错就会把已有那两条再接一遍：编号必须还是四个不同的。
        let ids: std::collections::HashSet<&str> = s.commits.iter().map(|c| c.id.as_str()).collect();
        assert_eq!(ids.len(), 4, "接上来的页和已有的行重叠了");
        assert!(app.note.is_none(), "翻页路上报了错：{}", app.note.clone().unwrap_or_default());
        assert!(!app.log_more_busy, "在途标记没摘");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// 下一页接上来时，三列「与提交一一对应」的派生数据要**一起**长齐——少一列，
    /// 新行就取到空的图/药丸/日期（画面上是那一列忽然白掉，不报错，所以只能靠断言）。
    /// 顺带钉住「旧页不许接」：切仓库/换排序之后序号会变，对不上号的整页丢掉。
    #[test]
    fn a_second_page_extends_every_parallel_column() {
        let mut app = loaded();
        let node = |i: usize| Commit {
            id: format!("{i:040}"),
            short_id: format!("p{i:03}"),
            subject: format!("第二页 {i}"),
            author: "包融".to_owned(),
            author_email: "br@example.com".to_owned(),
            date: "2026-10-19T11:41:07+08:00".to_owned(),
            parents: Vec::new(),
        };
        let tx = app.tx.clone();
        let _ = tx.send(Msg::More { repo: "/fixture".to_owned(), seq: app.log_seq, commits: vec![node(3), node(4)] });
        frame(&mut app);
        let s = app.snap.as_ref().unwrap();
        assert_eq!(s.commits.len(), 5, "两条一页没接上");
        assert_eq!(s.graph.len(), 5, "翻页后图序列少一列");
        assert_eq!(s.badges.len(), 5, "翻页后药丸少一列");
        assert_eq!(s.dates.len(), 5, "翻页后日期少一列");
        assert!(s.dates.iter().all(|d| !d.is_empty()), "新页的日期没换算");
        // 序号差一轮 = 这份页属于上一个仓库/上一种排序。
        let stale = app.log_seq + 1;
        let _ = tx.send(Msg::More { repo: "/fixture".to_owned(), seq: stale, commits: vec![node(9)] });
        frame(&mut app);
        assert_eq!(app.snap.as_ref().unwrap().commits.len(), 5, "旧序号的页也接了上去");
    }

    /// 「哪个提交上挂着什么引用」→药丸。顺序照参考图：本地分支在最前，紧跟它的超前数，
    /// 再是远程指针、标签。超前那枚只在 `ahead > 0` 时出现——没有可报的数就别占一格。
    #[test]
    fn pills_follow_the_refs_actually_attached_to_a_commit() {
        let node = |id: &str| Commit {
            id: id.to_owned(),
            short_id: id.to_owned(),
            subject: String::new(),
            author: String::new(),
            author_email: String::new(),
            date: String::new(),
            parents: Vec::new(),
        };
        let commits = vec![node("A"), node("B")];
        let at = |ahead: u32, behind: u32| Branch {
            name: "main".to_owned(),
            is_current: true,
            upstream: None,
            ahead,
            behind,
            target: "A".to_owned(),
        };
        let labels = |b: &[Branch], t: &[Tag], r: &[RemoteRef]| {
            ref_badges(&commits, b, t, r)
                .into_iter()
                .map(|row| row.iter().map(|x| (x.label.clone(), x.kind)).collect::<Vec<_>>())
                .collect::<Vec<_>>()
        };
        assert_eq!(
            labels(&[at(2, 0)], &[], &[]),
            vec![
                vec![("main".to_owned(), RefKind::Branch), ("超前2个版本".to_owned(), RefKind::Ahead)],
                Vec::new()
            ],
            "分支该落在它自己的那一行，且紧跟一枚超前数"
        );
        let mut off = at(0, 0);
        off.target = "B".to_owned();
        assert_eq!(labels(&[off], &[], &[])[0], Vec::new(), "B 行才是分支那一行");
        assert_eq!(
            labels(&[at(0, 3)], &[], &[])[0][1],
            ("落后3个版本".to_owned(), RefKind::Ahead),
            "只有落后数时也要报出来"
        );
        assert_eq!(labels(&[at(0, 0)], &[], &[])[0].len(), 1, "不前不后什么数都不该报");
        let stray = Branch { target: "zz".to_owned(), ..at(1, 1) };
        assert!(labels(&[stray], &[], &[]).iter().all(|r| r.is_empty()), "挂在不存在的提交上");
        assert_eq!(
            labels(&[], &[], &[RemoteRef { name: "origin/main".to_owned(), target: "B".to_owned() }])[1][0],
            ("origin/main".to_owned(), RefKind::Remote)
        );
        let all = labels(
            &[at(1, 0)],
            &[Tag { name: "v1.0".to_owned(), target: "A".to_owned(), annotated: true }],
            &[RemoteRef { name: "origin/main".to_owned(), target: "A".to_owned() }],
        );
        assert_eq!(
            all[0].iter().map(|(_, k)| *k).collect::<Vec<_>>(),
            vec![RefKind::Branch, RefKind::Ahead, RefKind::Remote, RefKind::Tag],
            "四枚同行时的先后"
        );
    }

    /// 和图序列同一个规矩：「引用→提交行」是整份列表的遍历（提交数 × 引用数遍字符串比较），
    /// 帧里一条都不许多跑。造一份快照匹配一次，之后五帧还是那一次。
    #[test]
    fn the_frame_never_matches_refs_to_rows() {
        let before = badge_layouts();
        let mut app = loaded();
        assert_eq!(badge_layouts(), before + 1, "取一份快照该匹配一次引用");
        for _ in 0..5 {
            frame(&mut app);
        }
        assert_eq!(
            badge_layouts(),
            before + 1,
            "五帧里又多匹配了 {} 次：药丸没跟着 snapshot 缓存",
            badge_layouts() - before - 1
        );
    }

    /// 字体链里没有这个码位，落出来就是一块豆腐——不是「不好看」，是那个字**没了**。
    /// 这条把一帧里每一块文字按**它自己的 FontId** 逐字查一遍：工具栏那 11 枚图标、
    /// 药丸前缀、下拉箭头全在内。曾经有 7 枚图标是这么死的，而无头状态下肉眼看不见。
    #[test]
    fn every_rune_the_shell_paints_has_a_glyph() {
        let ctx = egui::Context::default();
        style(&ctx);
        let mut app = loaded();
        let mut out = ctx.run_ui(raw_input(Vec::new()), |ui| app.shell(ui));
        // 这台机器没有可用的 CJK 字体时 `fonts::install` 直接 return，汉字本来就不可能绿——
        // 那是机器的事，不是外壳的事。用「修」探一下就知道装没装上。
        if !ctx.fonts_mut(|f| f.has_glyph(&FontId::proportional(12.0), '修')) {
            out.textures_delta.clear();
            eprintln!("跳过：这台机器上没有可用的 CJK 字体");
            return;
        }
        let mut missing: Vec<(char, FontId)> = Vec::new();
        for shape in &out.shapes {
            let egui::Shape::Text(t) = &shape.shape else { continue };
            for s in &t.galley.job.sections {
                let r = s.byte_range.start.0..s.byte_range.end.0;
                for ch in t.galley.job.text[r].chars() {
                    if !ctx.fonts_mut(|f| f.has_glyph(&s.format.font_id, ch))
                        && !missing.iter().any(|(m, _)| *m == ch)
                    {
                        missing.push((ch, s.format.font_id.clone()));
                    }
                }
            }
        }
        // 无头跑没有后端去应用字体纹理增量，不 clear 掉落栈时 panic（同 `fonts::install` 那条）。
        out.textures_delta.clear();
        assert!(missing.is_empty(), "外壳画出了字体链里没有的字形：{missing:?}");
    }

    /// 差异正文每一行都从**同一个 x** 起（SourceTree 的 diff 靠左）。
    /// 只比行首、不比内容：居中与两端对齐恰恰让每行的行首随文字长度漂，五行一比就露馅。
    #[test]
    fn diff_lines_share_one_left_edge() {
        let mut app = loaded();
        let out = frame(&mut app);
        let band = (WIN_H - STATUS_H - STAGING_H)..=(WIN_H - STATUS_H);
        let found = all_text_rects(&out, band, &["块", " 上下文", "-删掉", "+加上", "+又加"]);
        assert_eq!(found.len(), 6, "差异区该有六行文字（一条 hunk 头、两条上下文、一删两加）：{found:?}");
        let first = found[0].1.min.x;
        for (text, r) in &found[1..] {
            assert!(
                (r.min.x - first).abs() < 0.01,
                "差异行 {text:?} 的行首 {} 和 {first} 不齐——这一格被居中或两端对齐了",
                r.min.x
            );
        }
        // 行首要真的在两个行号栏**右边**，不然靠左靠是靠左了，却压在行号上。
        let gutter_right = SIDEBAR_W + FILES_W + NO_W * 2.0;
        assert!(first > gutter_right, "正文起点 {first} 没让出两个行号栏（右缘 {gutter_right}）");
    }

    /// 宽度账本：ASCII 1 格、CJK 2 格、制表符 4 格（egui 不认制表位，保守按四个空格算）。
    /// 差异区能往右滚多远全靠这个数，**估窄了行尾就永远滚不到**。
    #[test]
    fn the_column_ruler_counts_double_wide_glyphs() {
        assert_eq!(columns("abc"), 3);
        assert_eq!(columns("中文字"), 6);
        assert_eq!(columns("\tab"), 6);
        assert_eq!(columns(""), 0);
    }

    /// 在差异区里横向滚一把，返回滚之前/滚停之后那一行的**落点 x**，再加上滚停之后那一帧
    /// 画出的所有文字——「区块按钮跟着内容跑出屏幕没有」只能问最后一帧。
    /// 规矩和 `scroll_log` 一模一样：`ScrollArea` 只吃**指针悬停在那一块**的滚轮，
    /// 一次离散的滚轮事件还要摊到后面几十帧才放得完。
    fn scroll_diff_x(app: &mut Gitx, needle: &str, dx: f32) -> (f32, f32, Vec<(String, Pos2)>) {
        let ctx = egui::Context::default();
        style(&ctx);
        let over_diff = pos2(
            (SIDEBAR_W + FILES_W + WIN_W) / 2.0,
            WIN_H - STATUS_H - STAGING_H + DIFF_HEAD_H + 12.0,
        );
        let hover = vec![egui::Event::PointerMoved(over_diff)];
        let raw = |time: f64, events: Vec<egui::Event>| egui::RawInput {
            screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(WIN_W, WIN_H))),
            time: Some(time),
            events,
            ..Default::default()
        };
        let at = |out: &egui::FullOutput| -> f32 {
            out.shapes
                .iter()
                .find_map(|c| match &c.shape {
                    egui::Shape::Text(t) if t.galley.text() == needle => Some(t.pos.x),
                    _ => None,
                })
                .unwrap_or_else(|| panic!("差异区里没画出那一行（要找 {needle:?}）"))
        };
        let mut out = ctx.run_ui(raw(0.0, hover.clone()), |ui| app.shell(ui));
        let before = at(&out);
        out.textures_delta.clear();
        let mut after = before;
        let mut last = Vec::new();
        for i in 0..40 {
            let events = if i == 0 {
                vec![
                    egui::Event::PointerMoved(over_diff),
                    egui::Event::MouseWheel {
                        unit: egui::MouseWheelUnit::Point,
                        delta: vec2(-dx, 0.0),
                        phase: egui::TouchPhase::Move,
                        source: egui::MouseWheelSource::Wheel,
                        modifiers: egui::Modifiers::NONE,
                    },
                ]
            } else {
                hover.clone()
            };
            let mut f = ctx.run_ui(raw(0.016 * (i as f64 + 1.0), events), |ui| app.shell(ui));
            after = at(&f);
            last = texts(&f);
            f.textures_delta.clear();
        }
        (before, after, last)
    }

    /// 那一行到底**落了几个字**。`galley.text()` 问不出这件事：它返回原始整句，被切掉的
    /// 尾巴照样留在字符串里（第一版判据拿它比全文，`.truncate()` 变异下去还是绿的）。
    /// 要看 `elided`（宽度不够时 epaint 会置位）和各行真有的 glyph 数。
    /// 返回 `(落点 x, 切过没有, 落笔字数, 排版出来的宽度)`。
    fn laid_out(out: &egui::FullOutput, needle: &str) -> (f32, bool, usize, f32) {
        out.shapes
            .iter()
            .find_map(|c| match &c.shape {
                egui::Shape::Text(t) if t.galley.text() == needle => Some((
                    t.pos.x,
                    t.galley.elided,
                    t.galley.rows.iter().map(|r| r.glyphs.len()).sum(),
                    t.galley.size().x,
                )),
                _ => None,
            })
            .unwrap_or_else(|| panic!("这一帧没画出那一行（要找 {needle:?}）"))
    }

    /// 差异区要能**往右看**：一行比这一格宽的时候，行尾不许只剩三个点——整行必须落笔，
    /// 底色条要跟着最长那行铺满，横向滚一把之后尾巴进得来这一格
    /// （用户 2026-10-23：「右侧，文件改动详情不能往右查看内容（目前只有三个点省略）」）。
    /// 宽度那笔账走**真通路**算：`request()` → 后台线程 → `Msg::Patch`。夹具直接填
    /// `diff_cols` 那种写法测不到这一位，改坏生产代码也不会红。
    #[test]
    fn a_long_diff_line_can_be_scrolled_to_its_end() {
        let (mut app, dir) = open_repo("diff-scroll");
        let tail = "行尾那几个字";
        std::fs::write(dir.join("a.txt"), format!("{}\n", "宽".repeat(300) + tail)).unwrap();
        app.request(Target::Working { staged: false, path: Some("a.txt".to_owned()), untracked: false });
        pump(&mut app, |a| !a.diff.is_empty());
        let want = app
            .diff
            .iter()
            .map(|l| l.text.clone())
            .find(|s| s.ends_with(tail))
            .expect("补丁里没有那行长内容");

        // 1) 整行真的落了笔，没有被收成三个点。
        let out = frame(&mut app);
        let (x, elided, glyphs, w) = laid_out(&out, &want);
        assert!(!elided, "那一行被切掉了尾巴（{glyphs}/{} 个字落笔）", want.chars().count());
        assert_eq!(glyphs, want.chars().count(), "那一行只落笔了 {glyphs} 个字");

        // 2) 增行的底色条要铺到那一行的**排版右缘**——这就是 `diff_cols` 唯一该管的活。
        //    条子短了，滚到右边是半截白。`rects()` 拿的是和 clip 求交后的值，这里必须用
        //    没裁过的原矩形，否则尾巴本来就在格子外，判据永远只能等于视口右缘。
        let mut raw: Vec<(&egui::epaint::RectShape, Rect)> = Vec::new();
        for c in &out.shapes {
            collect_rects(&c.shape, c.clip_rect, &mut raw);
        }
        let band_right = raw
            .iter()
            .filter(|(r, _)| r.fill == ADD_BG)
            .map(|(r, _)| r.rect.max.x)
            .fold(f32::MIN, f32::max);
        assert!(
            band_right >= x + w - 1.0,
            "底色条只铺到 {band_right}，那一行的尾巴在 {}：行宽那笔账没跟着最长行撑开",
            x + w
        );

        // 3) 滚一把：整行的落点往左走那么多，行尾才进得来这一格。
        let dx = 200.0;
        let (before, after, last) = scroll_diff_x(&mut app, &want, dx);
        assert!(
            (after - (before - dx)).abs() < 1.0,
            "横向滚 {dx}pt，那一行从 {before} 只走到 {after}：内容根本没跟着滚（或压根没撑开）"
        );

        // 4) 滚过之后「只动这一块」那两枚还得在**看得见**的那一格裡：它们钉的是视口右缘，
        //    不是内容右缘。钉错了行照样滚得动，按钮却跟着跑到屏幕外、再也点不到——
        //    短补丁测不出来（内容根本没超过视口），必须拿这一行长行来测。
        let pane_left = SIDEBAR_W + FILES_W;
        let p = last
            .iter()
            .find(|(s, _)| s == "暂存区块")
            .map(|(_, p)| *p)
            .unwrap_or_else(|| panic!("滚到右边之后连「暂存区块」都没画出来：{last:?}"));
        assert!(
            p.x > pane_left && p.x < WIN_W - HUNK_BTN_EDGE,
            "区块按钮滚完落在 {}，看得见的格子是 {pane_left}..{WIN_W}：它跟着内容跑出去了",
            p.x
        );
    }

    /// 只 `open()`、一下都没点：日志第一行「Uncommitted changes」是选中态，右边就得是
    /// 工作区的差异。真窗口拍到的是「没有差异」（2026-10-23 16:16），而无头判据全绿——
    /// 它们全都先点一行再看，没人看过只开不开点的壳。这条就是补那个视角。
    #[test]
    fn opening_a_dirty_repo_shows_its_working_diff_without_a_click() {
        let dir = scratch_repo("open-diff");
        // `scratch_repo` 那处改动是**已暂存**的，未暂存差异是空的；再补一层没暂存的改动。
        std::fs::write(dir.join("a.txt"), "一行\n第二行\n这行没暂存\n").unwrap();
        let mut app = blank();
        app.open(dir.to_str().unwrap());
        pump(&mut app, |a| !a.diff.is_empty());
        assert!(matches!(app.sel, Sel::Uncommitted), "选中态自己挪走了：{:?}", app.sel);
        let painted = texts(&frame(&mut app));
        assert!(
            !painted.iter().any(|(s, _)| s == "没有差异"),
            "开完仓库右边还写着「没有差异」：{painted:?}"
        );
    }

    /// 新克隆的数据库是空的，`repos` 也就是空的——这一条钉的是「空列表不是死路」：
    /// 工具栏上必须有一个能点的入口，填个路径就能开出仓库来。
    /// 填的是仓库里的**子目录**（`src`），顺带钉住「往上走到仓库根」那一步。
    #[test]
    fn an_empty_bookmark_list_still_offers_a_way_in() {
        let dir = scratch_repo("way-in");
        let sub = dir.join("src");
        std::fs::create_dir_all(&sub).expect("造子目录");
        let mut app = blank();
        open_add_card(&mut app);
        assert!(card_has(&mut app, "打开已有"), "卡上那三档没画出来");
        assert!(card_has_button(&mut app, "添加"), "第一档「打开已有」的主按钮不是「添加」");
        assert!(
            type_into_card(&mut app, "已有仓库的路径", sub.to_str().unwrap()),
            "卡里那一格文本框没画出来"
        );
        assert!(click_card_button(&mut app, "添加"), "「添加」那枚没点到");
        pump(&mut app, |a| a.snap.is_some());
        assert_eq!(app.repo.as_deref(), Some(dir.to_str().unwrap()), "填子目录没走到仓库根");
        assert_eq!(app.repos.len(), 1, "开起来的仓库没进书签列表");
        assert!(app.modal.is_none(), "仓库都开起来了，那张卡还盖在上面");
    }

    /// 拒绝的那条路要留得下来改：给提示、不关卡、不清空，更不能把仓库登记进去。
    /// 「不关卡」这一条走的是 `land` 那个返回值 —— 填错一个字母不该从头再打一遍路径。
    #[test]
    fn a_path_that_is_not_a_repo_is_refused_without_touching_the_list() {
        let mut app = blank();
        open_add_card(&mut app);
        let bad = "/definitely/not/a/repo-20261020";
        assert!(type_into_card(&mut app, "已有仓库的路径", bad));
        assert!(click_card_button(&mut app, "添加"));
        assert!(
            app.note.as_deref().unwrap_or_default().contains("不是仓库"),
            "拒了一条还没给提示：{:?}",
            app.note
        );
        assert!(app.repos.is_empty() && app.repo.is_none(), "不是仓库的路径被登记进去并打开了");
        let m = app.modal.as_ref().expect("拒了一条就把卡关了，打错的那串路径跟着没了");
        assert!(
            matches!(m.form, Form::AddRepo { tab: AddTab::Open, .. }),
            "卡留下了，但换成了另一张"
        );
        assert_eq!(m.text.as_deref(), Some(bad), "卡留下了却把输入清空，等于让用户从头打一遍");
    }

    /// 书签要**落库**：只在内存里记一份的话重启就没了，而这条通路 core 那边早就有函数，
    /// 缺的只是壳里那一次调用。
    #[test]
    fn an_added_repo_is_written_to_the_database() {
        let dir = scratch_repo("persist");
        let mut app = blank();
        let db_dir = std::env::temp_dir().join(format!("gitx-db-{}", std::process::id()));
        std::fs::create_dir_all(&db_dir).expect("造临时库目录");
        app.conn = Some(
            db::open(db_dir.join("gate.db").to_str().unwrap()).expect("临时库"),
        );
        open_add_card(&mut app);
        assert!(type_into_card(&mut app, "已有仓库的路径", dir.to_str().unwrap()));
        assert!(click_card_button(&mut app, "添加"));
        pump(&mut app, |a| a.snap.is_some());
        let listed = db::list_repos(app.conn.as_ref().unwrap()).expect("读回来");
        assert_eq!(
            listed.iter().filter(|r| r.path == dir.to_str().unwrap()).count(),
            1,
            "书签只进了内存，没进库：{listed:?}"
        );
    }

    /// 那三档不是装饰：换一档，占位文字、主按钮、卡的高度都得跟着换。
    /// 克隆那一档独有一格「目标目录」，所以它比另两档高一整行；这一条同时钉住
    /// 「高度这笔账真跟着表单走」（`rows()` 里那条 `+Clone`）。
    #[test]
    fn the_add_repo_card_tabs_change_what_the_field_asks_for() {
        let mut app = blank();
        open_add_card(&mut app);
        let open_h = card_now(&app).height();
        assert!(click_card(&mut app, "克隆到本地"), "三档里没有「克隆到本地」");
        assert!(card_has(&mut app, "源仓库地址"), "换到克隆档，第一格还问的是本地路径");
        assert!(card_has(&mut app, "目标目录"), "克隆档没端出第二格");
        assert!(card_has_button(&mut app, "克隆"), "克隆档的主按钮不是「克隆」");
        let clone_h = card_now(&app).height();
        assert_eq!(clone_h - open_h, MODAL_ROW_H, "多那一格没让卡长高：{open_h} → {clone_h}");
        assert!(click_card(&mut app, "新建仓库"), "三档里没有「新建仓库」");
        assert!(card_has(&mut app, "新仓库的目录"), "换到新建档，第一格还问的是源地址");
        assert!(card_has_button(&mut app, "创建"), "新建档的主按钮不是「创建」");
        assert_eq!(card_now(&app).height(), open_h, "新建档该和打开档一样高");
        assert!(!card_has(&mut app, "目标目录"), "换出克隆档了，第二格还赖在卡上");
    }

    /// 「新建仓库」那一档：填一个**连前导目录都还不存在**的路径 → 真 `git init` →
    /// 地上有了 `.git`、书签里多一条、tab 开到它上面。复核问的是磁盘，不是 app 的说法。
    #[test]
    fn the_new_repo_tab_initializes_a_directory_and_opens_it() {
        let root = std::env::temp_dir().join(format!("gitx-init-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let fresh = root.join("brand/new");
        let mut app = blank();
        open_add_card(&mut app);
        assert!(click_card(&mut app, "新建仓库"));
        assert!(type_into_card(&mut app, "新仓库的目录", fresh.to_str().unwrap()));
        assert!(click_card_button(&mut app, "创建"), "「创建」那枚没点到");
        pump(&mut app, |a| a.snap.is_some());
        assert!(fresh.join(".git").exists(), "落地的目录里没有 .git：{fresh:?}");
        assert_eq!(app.repo.as_deref(), Some(fresh.to_str().unwrap()), "新建完没把 tab 开上去");
        assert_eq!(app.repos.len(), 1, "新建的仓库没进书签");
        assert!(app.modal.is_none(), "仓库都建好了，卡还盖着");
        assert!(app.note.is_none(), "路上报了 note：{}", app.note.clone().unwrap_or_default());
        let _ = std::fs::remove_dir_all(&root);
    }

    // ------------------------------------------------------ 卡片 / 右键菜单
    //
    // 这一批是纯接线（核心层早就有 create_branch / create_tag / stash_* / delete_*），
    // 所以判据一律走端到端：**真点菜单 → 真填卡 → 真跑 git → 用另一条 git 命令复核**。
    // 只钉「界面上出现了什么」的话，接错线（卡关掉但动作没发、动作发了但打错提交）都还能绿。

    /// 无头点工具条第 `i` 枚。走**图标那一格文字**定位，不算格子：这一行是 `right_to_left`，
    /// 枚间距由 `style()` 的 `item_spacing` 说了算（实测 56，不是按钮本身的 50），
    /// 按 50 算出来的落点会点到隔壁那枚上——本批第一条判据就是这么红的。
    fn click_tool(app: &mut Gitx, i: usize) -> bool {
        let ctx = egui::Context::default();
        style(&ctx);
        let Some(at) = locate(&ctx, app, TOOLS[i].0) else {
            panic!("工具条第 {i} 枚（{}）没画出来", TOOLS[i].0);
        };
        click_at(&ctx, app, at);
        true
    }

    /// 在真仓库里跑一条 git、收回显。用来复核「app 说的」和「仓库里真的」是同一件事——
    /// 只信 app 的快照，等于让被测对象自己出证词。
    fn git_in(dir: &std::path::Path, args: &[&str]) -> String {
        let out = std::process::Command::new("git")
            .args(args)
            .current_dir(dir)
            .output()
            .expect("跑 git");
        assert!(
            out.status.success(),
            "git {args:?}：{}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8_lossy(&out.stdout).trim().to_owned()
    }

    /// 按一个不带修饰键的键：按下、松手各一帧。
    fn press(app: &mut Gitx, k: egui::Key) {
        let key = |pressed: bool| egui::Event::Key {
            key: k,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        frame_events(app, vec![key(true)]);
        frame_events(app, vec![key(false)]);
    }

    /// 差异区右键 →「整份差异」：菜单挂在差异区上，点完剪贴板命令里拿到的是整份补丁。
    /// 这一条防的是「正文是 painter 画的，所以哪儿都不能选中/复制」——用户 2026-10-26 点名的。
    /// 和 `menu_pick` 一样必须全程共用一个 `Context`：菜单开合记在 ctx 的 memory 里。
    #[test]
    fn the_diff_pane_copies_the_whole_patch_from_its_context_menu() {
        let mut app = loaded();
        let ctx = egui::Context::default();
        style(&ctx);
        let at = locate(&ctx, &mut app, "+加上的一行").expect("差异正文没画出来");
        let right = |pressed: bool| egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        for events in [
            vec![egui::Event::PointerMoved(at)],
            vec![egui::Event::PointerMoved(at), right(true)],
            vec![egui::Event::PointerMoved(at), right(false)],
            vec![egui::Event::PointerMoved(at)],
        ] {
            ctx.run_ui(raw_input(events), |ui| app.shell(ui))
                .textures_delta
                .clear();
        }
        let on = locate(&ctx, &mut app, "整份差异").expect("差异区右键菜单里没有「整份差异」");
        let left = |pressed: bool| egui::Event::PointerButton {
            pos: on,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        let mut copied: Option<String> = None;
        for events in [
            vec![egui::Event::PointerMoved(on)],
            vec![egui::Event::PointerMoved(on), left(true)],
            vec![egui::Event::PointerMoved(on), left(false)],
            vec![egui::Event::PointerMoved(on)],
        ] {
            let mut out = ctx.run_ui(raw_input(events), |ui| app.shell(ui));
            out.textures_delta.clear();
            for c in &out.platform_output.commands {
                if let egui::OutputCommand::CopyText(t) = c {
                    copied = Some(t.clone());
                }
            }
        }
        let text = copied.expect("点了「整份差异」但没发出剪贴板命令");
        assert!(text.contains("-删掉的一行"), "剪贴板里缺删除行：{text}");
        assert!(text.contains("+加上的一行"), "剪贴板里缺新增行：{text}");
    }

    /// 右键一行、再点它菜单里的某一项。**全程共用一个 `Context`**：菜单开合记在 ctx 的
    /// memory 里，换一个 Context 就等于菜单已经关了，第二步也就永远找不到那项（假绿）。
    /// 找不到行、找不到菜单项都 panic —— 静默的 `false` 会让这条在「菜单根本没画出来」下照样绿。
    fn menu_pick(app: &mut Gitx, over: &str, item: &str) {
        let ctx = egui::Context::default();
        style(&ctx);
        let Some(at) = locate(&ctx, app, over) else {
            panic!("窗口里没有「{over}」这一行");
        };
        let btn = |pressed: bool| egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        for events in [
            vec![egui::Event::PointerMoved(at)],
            vec![egui::Event::PointerMoved(at), btn(true)],
            vec![egui::Event::PointerMoved(at), btn(false)],
            // 菜单挂在 `Order::Foreground`，松开那一帧才排进层里，所以要多跑一帧才数得到里面的字。
            vec![egui::Event::PointerMoved(at)],
        ] {
            ctx.run_ui(raw_input(events), |ui| app.shell(ui))
                .textures_delta
                .clear();
        }
        let Some(on) = locate(&ctx, app, item) else {
            panic!("「{over}」的右键菜单里没有「{item}」这一项");
        };
        click_at(&ctx, app, on);
    }

    /// 点开筛选条上那枚**弹出按钮**，再点菜单里的某一项。
    /// 两件事都得在同一个 `Context` 上做：菜单开合记在 ctx 的 memory 里，换一个 Context
    /// 就等于菜单已经关了（同 `menu_pick`）。而且它和模态卡一样落在 `Order::Foreground`
    /// （`popup.rs:148`），所以按完还得**多跑一帧**才数得到里面的字（见 `warm`）。
    /// 菜单项和按钮**可能同名**（「层级顺序」既是当前那一项、也在菜单里），所以找项时只认
    /// 按钮**下方**那块文字——不然这条会点到按钮自己，菜单开开关关，什么都没改，照样绿。
    fn popup_pick(app: &mut Gitx, button: &str, item: &str) {
        let ctx = warm(app);
        // 按钮和菜单项按同一套规矩找：中央得在侧栏**右边**（整条筛选条就在日志面板里）。
        // 用现成的 `locate` 不行——侧栏也把每条分支画成一行，而侧栏画在日志面板**之前**，
        // 按前缀「side」先撞上的是侧栏那一行：它点不出菜单，于是第二次挑项报「菜单里没这项」。
        let mut first = ctx.run_ui(raw_input(Vec::new()), |ui| app.shell(ui));
        let at = first
            .shapes
            .iter()
            .find_map(|c| match &c.shape {
                egui::Shape::Text(t) if t.galley.text().starts_with(button) => {
                    let r = t.galley.rect.translate(t.pos.to_vec2());
                    (r.center().x > SIDEBAR_W + 1.0).then_some(r.center())
                }
                _ => None,
            });
        first.textures_delta.clear();
        let Some(at) = at else { panic!("筛选条上没有「{button}」这枚按钮") };
        click_at(&ctx, app, at);
        // **只认菜单里那一块**，光按「按钮下方第一块同名文字」筛不够：侧栏本来就把每条分支
        // 画在按钮下面那片区域里，于是这一下点到的是侧栏的分支行，菜单开开关关、
        // 范围一个字没改，判据照样能绿（本批实测红过一次，红的是另一处）。
        // 弹出层和按钮同在日志面板里，所以中央必须落在侧栏**右边**；同名候选取最上面那块。
        let below = |app: &mut Gitx| {
            let mut out = ctx.run_ui(raw_input(Vec::new()), |ui| app.shell(ui));
            let mut hits: Vec<(f32, Pos2)> = out
                .shapes
                .iter()
                .filter_map(|c| match &c.shape {
                    egui::Shape::Text(t) if t.galley.text() == item => {
                        let r = t.galley.rect.translate(t.pos.to_vec2());
                        (r.center().y > at.y + 4.0 && r.center().x > SIDEBAR_W + 1.0)
                            .then_some((r.center().y, r.center()))
                    }
                    _ => None,
                })
                .collect();
            hits.sort_by(|a, b| a.0.total_cmp(&b.0));
            out.textures_delta.clear();
            hits.into_iter().next().map(|(_, p)| p)
        };
        below(app);
        let Some(on) = below(app) else {
            panic!("「{button}」的菜单里没有「{item}」这一项");
        };
        click_at(&ctx, app, on);
    }

    /// 日志当前列出的**主题**。范围、排序这俩开关改的都是这份列表，判据比的是内容不是行数
    /// （两条分支各 2 个提交时，行数一模一样）。
    fn line_of(app: &Gitx) -> Vec<String> {
        app.snap.as_ref().map(|s| s.commits.iter().map(|c| c.subject.clone()).collect()).unwrap_or_default()
    }

    /// 筛选条上以 `prefix` 起笔的那块文字，连箭头一起取回来——要看的是「当前哪一档」
    /// 和「第二层在不在」。
    fn filter_text(app: &mut Gitx, prefix: &str) -> Option<String> {
        let out = frame(app);
        texts(&out).into_iter().find(|(t, _)| t.starts_with(prefix)).map(|(t, _)| t)
    }

    /// 日志**数据区**那一格里画了哪些文字。表头以上、暂存带以下都筛掉：
    /// 侧栏和筛选条也有同名文字，整屏去数会把「行上的药丸」和「别处的字符串」混成一件事。
    fn row_texts(app: &mut Gitx) -> Vec<String> {
        let out = frame(app);
        let band = rows_band(&out);
        texts(&out)
            .into_iter()
            .filter(|(_, p)| band.contains(&p.y))
            .map(|(t, _)| t)
            .collect()
    }

    /// 工具条「分支」→ 卡 → 敲名字 → 回车：分支真长出来了，卡也跟着关掉。
    #[test]
    fn the_branch_card_creates_a_real_branch() {
        let (mut app, dir) = open_repo("card-new-branch");
        let before = app.snap.as_ref().unwrap().branches.len();
        click_tool(&mut app, 4);
        assert!(app.modal.is_some(), "点工具条「分支」没开出卡");
        assert!(type_into(&mut app, "分支名", "卡片长出来的"), "卡里那格输入框没找到");
        press(&mut app, egui::Key::Enter);
        pump(&mut app, |a| {
            a.snap.as_ref().map(|s| s.branches.len()).unwrap_or(0) > before
        });
        assert!(app.modal.is_none(), "回车之后卡没关");
        assert!(
            git_in(&dir, &["branch", "--format=%(refname:short)"]).contains("卡片长出来的"),
            "app 说有这条分支，仓库里没有"
        );
    }

    /// 回车是**主按钮**那条路；空名字不许关卡（git 会拒，但先把该填什么留在那儿）。
    /// 这一条钉的是 `primary_action` 里那句「名字空着返回 None」。
    #[test]
    fn an_empty_name_keeps_the_card_open() {
        let (mut app, dir) = open_repo("card-empty-name");
        let before = git_in(&dir, &["branch", "--format=%(refname:short)"]);
        click_tool(&mut app, 4);
        press(&mut app, egui::Key::Enter);
        frame(&mut app);
        assert!(app.modal.is_some(), "名字还没填就把卡关了");
        assert_eq!(
            git_in(&dir, &["branch", "--format=%(refname:short)"]),
            before,
            "名字空着也把分支建出来了"
        );
        // 关卡与建分支都会改 `note`/快照；这两样都没动才说明那一下真的什么都没做。
        assert!(app.note.is_none(), "空名字那一下报了错：{}", app.note.clone().unwrap_or_default());
        assert_eq!(app.snap.as_ref().unwrap().branches.len(), before.lines().count());
    }

    /// Esc 只关卡，不动 git。少了这条，「先关卡再执行」那种写法也能混过去。
    #[test]
    fn escape_closes_the_card_without_doing_the_thing() {
        let (mut app, dir) = open_repo("card-esc");
        click_tool(&mut app, 6);
        assert!(app.modal.is_some(), "点「贮藏」没开出卡");
        assert!(type_into(&mut app, "贮藏说明", "这条不该存在"));
        press(&mut app, egui::Key::Escape);
        assert!(app.modal.is_none(), "Esc 没关卡");
        assert!(app.snap.as_ref().unwrap().stashes.is_empty(), "Esc 把贮藏也办掉了");
        assert_eq!(git_in(&dir, &["stash", "list"]), "", "仓库里真的多出一条贮藏");
    }

    /// 卡开着的时候后面那一层点不着：点「历史」不会改变选中项，只会把卡关掉
    /// （遮罩那一下就是「点外面」）。这条钉的是那格铺满整屏的遮罩矩形——**形状和后果都要问**：
    /// 只问后果，「遮罩缩小了但那一行恰好没被点到」能绿；只问形状，「遮罩画了但没接点击」也能绿。
    /// 所以再加一遍**没卡的时候同坐标点得到**的对照，少了它测的就是空气。
    #[test]
    fn a_card_swallows_everything_behind_it() {
        let (mut app, _) = open_repo("card-mask");
        app.sel = Sel::Uncommitted;
        assert!(click_warm(&mut app, "历史"), "窗口里没有侧栏「历史」那一行");
        assert!(matches!(app.sel, Sel::Commit(_)), "没卡的时候这一下都点不着，那遮罩测的是空气");
        app.sel = Sel::Uncommitted;
        click_tool(&mut app, 4);
        assert!(app.modal.is_some(), "卡没开起来，那后面测的就是空气");
        let out = settled_frame(&mut app, 0.4);
        let want = Rect::from_min_size(pos2(0.0, 0.0), vec2(WIN_W, WIN_H));
        // 遮罩认「铺满整屏 + §5.1 那枚**带色**的半透明」。旧实现是 `from_black_alpha(120)`：
        // 纯黑（r=g=b=0），spec 要的是 `rgba(31,35,40,.48)` —— 0.48×255 四舍五入 = 122。
        // **只在淡完那一格量**：egui 把注册过一遍的 `Area` 整层压暗（`area.rs:706` 那句
        // `multiply_opacity`，实测淡入中 122 出来只剩 29），钉本色数值就必须先让钟走过
        // `animation_time`——`settled_frame` 干的就是这件事。
        // 未预乘那一档由 `to_srgba_unmultiplied` 给；容差 ±1 是**预乘存储**的舍入
        // （35 实测读回 36），不是给颜色留的余量。
        let probe = |out: &egui::FullOutput| -> Vec<[u8; 4]> {
            rects(out)
                .into_iter()
                .filter(|(_, r)| *r == want)
                .map(|(c, _)| c.to_srgba_unmultiplied())
                .collect()
        };
        let on_spec = probe(&out)
            .into_iter()
            .filter(|[r, g, b, a]| {
                *a == 122
                    && [(*r as i16 - 31).abs(), (*g as i16 - 35).abs(), (*b as i16 - 40).abs()]
                        .iter()
                        .all(|d| *d <= 1)
            })
            .count();
        assert!(
            on_spec > 0,
            "遮罩不是 §5.1 的 rgba(31,35,40,.48)：{want:?} 那一格实测 {:?}",
            probe(&out)
        );
        assert!(click_warm(&mut app, "历史"), "卡开着的时候侧栏「历史」那一行找不到了");
        assert!(matches!(app.sel, Sel::Uncommitted), "隔着卡片点到后面那一行了");
        assert!(app.modal.is_none(), "点卡片外面应该关卡");
    }

    /// 破坏性动作的闸在**出口**那一处，不在每一张菜单里：右键「删除这个分支」之后
    /// 分支必须还在、卡必须已经摊开，按「确定」才真删。
    #[test]
    fn deleting_a_branch_asks_first_then_actually_deletes() {
        let dir = scratch_repo("menu-delete");
        git_in(&dir, &["branch", "可以删的那条"]);
        let mut app = blank();
        app.open(dir.to_str().unwrap());
        pump(&mut app, |a| {
            a.snap.as_ref().map(|s| s.branches.len()).unwrap_or(0) >= 2
        });
        menu_pick(&mut app, "可以删的那条", "删除这个分支");
        assert!(app.modal.is_some(), "删分支没先问一句");
        assert!(
            app.snap.as_ref().unwrap().branches.iter().any(|b| b.name == "可以删的那条"),
            "问都没问就删了"
        );
        assert!(click_warm(&mut app, "确定"), "确认卡上没有「确定」");
        pump(&mut app, |a| {
            !a.snap.as_ref().unwrap().branches.iter().any(|b| b.name == "可以删的那条")
        });
        assert!(
            !git_in(&dir, &["branch", "--format=%(refname:short)"]).contains("可以删的那条"),
            "点了确定，仓库里那条分支还在"
        );
    }

    /// 重命名分支：右键 → 卡 → 输入新名字 → 「重命名」，ref 真的换了名字，
    /// 旧名字从 `git branch` 里消失。
    #[test]
    fn renaming_a_branch_lands_a_real_rename() {
        let dir = scratch_repo("menu-rename");
        git_in(&dir, &["branch", "旧名字"]);
        let mut app = blank();
        app.open(dir.to_str().unwrap());
        pump(&mut app, |a| {
            a.snap.as_ref().map(|s| s.branches.len()).unwrap_or(0) >= 2
        });
        menu_pick(&mut app, "旧名字", "重命名分支…");
        assert!(app.modal.is_some(), "点了重命名，卡没摊开");
        assert!(type_into(&mut app, "新分支名", "新名字"), "卡里没有「新分支名」那一格");
        // 主按钮文案「重命名」和卡标题「重命名分支」同前缀，按字定位会先撞上标题，
        // 所以这里走 Enter —— 它和点主按钮是同一条 `primary_action` 出口。
        press(&mut app, egui::Key::Enter);
        pump(&mut app, |a| {
            a.snap.as_ref().unwrap().branches.iter().any(|b| b.name == "新名字")
        });
        let names = git_in(&dir, &["branch", "--format=%(refname:short)"]);
        assert!(names.contains("新名字"), "仓库里没有新名字：{names:?}");
        assert!(!names.contains("旧名字"), "旧名字还在：{names:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// 「在这条提交上打标签」：标签落点必须是**打开那一刻**那条提交，不是 HEAD。
    /// 所以夹具里补了第二条提交，打在最早那条上，再用 `rev-parse` 比出高低。
    #[test]
    fn a_tag_lands_on_the_commit_the_menu_was_opened_on() {
        let (mut app, dir) = open_repo("menu-tag");
        std::fs::write(dir.join("a.txt"), "一行\n第二行\n第三行\n").unwrap();
        git_in(&dir, &["commit", "-aqm", "第二条"]);
        app.open(dir.to_str().unwrap());
        pump(&mut app, |a| a.snap.as_ref().map(|s| s.commits.len()).unwrap_or(0) >= 2);
        menu_pick(&mut app, "起点", "在这条提交上打标签");
        assert!(app.modal.is_some(), "日志行右键没开出打标签的卡");
        assert!(type_into(&mut app, "标签名", "v0.1"));
        press(&mut app, egui::Key::Enter);
        pump(&mut app, |a| a.snap.as_ref().map(|s| !s.tags.is_empty()).unwrap_or(false));
        let tagged = git_in(&dir, &["rev-parse", "v0.1"]);
        assert_eq!(tagged, git_in(&dir, &["rev-parse", "HEAD~1"]), "标签打错了提交");
        assert_ne!(tagged, git_in(&dir, &["rev-parse", "HEAD"]), "标签打到了 HEAD 上");
    }

    /// 用界面存一条贮藏（工具条「贮藏」→ 卡 → 敲说明 → 回车），等它进侧栏。
    /// 三条贮藏判据共用这一段前戏，不在每一条里各抄一遍。
    fn stash_one(tag: &str, message: &str) -> (Gitx, std::path::PathBuf) {
        let (mut app, dir) = open_repo(tag);
        click_tool(&mut app, 6);
        assert!(type_into(&mut app, "贮藏说明", message), "贮藏卡里那格输入框没找到");
        press(&mut app, egui::Key::Enter);
        pump(&mut app, |a| a.snap.as_ref().map(|s| s.stashes.len()).unwrap_or(0) == 1);
        (app, dir)
    }

    /// 贮藏的来回：卡里存进去 → 侧栏那一栏右键丢出来。顺手钉确认闸对贮藏也生效。
    /// 菜单挂在**说明**那一行上：`stash@{0}:` 这层包装已经从名字里拿掉了。
    #[test]
    fn a_stash_round_trips_through_the_sidebar() {
        let (mut app, dir) = stash_one("card-stash", "先收起来");
        assert!(git_in(&dir, &["stash", "list"]).contains("先收起来"));
        menu_pick(&mut app, "先收起来", "丢弃这条贮藏");
        assert!(app.modal.is_some(), "丢弃贮藏没先问一句");
        assert!(click_warm(&mut app, "确定"));
        pump(&mut app, |a| a.snap.as_ref().map(|s| s.stashes.is_empty()).unwrap_or(false));
        assert_eq!(git_in(&dir, &["stash", "list"]), "");
    }

    /// 连着存两条：新那条顶上来当 `stash@{0}`，早那条退成 `stash@{1}`。
    /// 只有这种情形测得出「下标会挪」——只存一条时列表会清空，`Msg::Loaded` 的越界回退
    /// 抢先把选中改回工作区，那条判据对真正的 bug 是假绿。
    fn stash_two(tag: &str, first: &str, second: &str) -> (Gitx, std::path::PathBuf) {
        let (mut app, dir) = stash_one(tag, first);
        std::fs::write(dir.join("a.txt"), "第二版内容\n").unwrap();
        click_tool(&mut app, 6);
        assert!(type_into(&mut app, "贮藏说明", second), "贮藏卡里那格输入框没找到");
        press(&mut app, egui::Key::Enter);
        pump(&mut app, |a| a.snap.as_ref().map(|s| s.stashes.len()).unwrap_or(0) == 2);
        (app, dir)
    }

    /// 侧栏那一行**只写用户自己那句说明**：`stash@{0}: ` 是列表的包装、
    /// `On <分支>: ` 是 git 的包装，两截都不该出现在名字里
    /// （用户 2026-10-23：「stash名字去掉前缀'stash@{0}: On'」）。
    #[test]
    fn a_stash_row_is_named_by_its_own_message() {
        let (mut app, _) = stash_one("stash-label", "先看名字");
        let out = frame(&mut app);
        let t = texts(&out);
        assert!(t.iter().any(|(s, _)| s == "先看名字"), "侧栏那一行不是光秃秃的说明：{t:?}");
        let junk: Vec<&String> = t
            .iter()
            .map(|(s, _)| s)
            .filter(|s| s.contains("stash@{") || s.contains("On "))
            .collect();
        assert!(junk.is_empty(), "贮藏名字里还带着包装：{junk:?}");
    }

    /// 「点开看内容」：侧栏那一行一按，左边换出这条贮藏改了哪些文件、右边换出它的补丁。
    /// 全程走**真通路**（真仓库、真 git、后台线程），不是往字段里塞假数据。
    #[test]
    fn clicking_a_stash_row_opens_its_changes() {
        let (mut app, _) = stash_one("stash-open", "点开看内容");
        assert!(click_text(&mut app, "点开看内容"), "侧栏没有那条贮藏");
        pump(&mut app, |a| {
            matches!(a.sel, Sel::Stash(0)) && !a.commit_files.is_empty() && !a.diff.is_empty()
        });
        assert!(
            app.commit_files.iter().any(|f| f.path == "a.txt"),
            "这条贮藏的改动列表里没有 a.txt：{:?}",
            app.commit_files.iter().map(|f| f.path.clone()).collect::<Vec<_>>()
        );
        assert!(app.patch_label.contains("贮藏的全部改动"), "右侧那格的标题不是贮藏：{}", app.patch_label);
        assert!(
            app.diff.iter().any(|l| l.text.contains("第二行")),
            "补丁里没有这条贮藏收起来的那一行：{:?}",
            app.diff.iter().map(|l| l.text.clone()).collect::<Vec<_>>()
        );
        let t = texts(&frame(&mut app));
        assert!(
            t.iter().any(|(s, _)| s.contains("这条贮藏改了 1 个文件")),
            "文件表那格的说明还在按提交说话：{t:?}"
        );
        assert!(!t.iter().any(|(s, _)| s.contains("这个提交改了")), "贮藏那一栏套了提交的文案：{t:?}");
    }

    /// 弹出/丢弃之后那条贮藏没了，`stash@{n}` 的后一位会顶上来。继续按旧下标看
    /// 就会静默换成**另一条**贮藏，所以选中项必须回工作区。
    #[test]
    fn dropping_a_stash_does_not_leave_the_next_one_selected() {
        let (mut app, _) = stash_one("stash-drop-sel", "丢掉看选中");
        assert!(click_text(&mut app, "丢掉看选中"), "侧栏没有那条贮藏");
        pump(&mut app, |a| matches!(a.sel, Sel::Stash(0)));
        menu_pick(&mut app, "丢掉看选中", "丢弃这条贮藏");
        assert!(click_warm(&mut app, "确定"));
        pump(&mut app, |a| a.snap.as_ref().map(|s| s.stashes.is_empty()).unwrap_or(false));
        assert!(matches!(app.sel, Sel::Uncommitted), "丢完之后还停在贮藏那一档：{:?}", app.sel);
    }

    /// 丢掉的**正是当前选中那一条**时，选中必须回工作区：剩下那条会挪进 `stash@{0}`，
    /// 下标没变、内容换了人，差异区于是静默展示另一条贮藏。两条才测得出挪位
    /// （一条时列表清空，回退替我把选中改掉了——那是假绿，见 `stash_two`）。
    #[test]
    fn dropping_the_selected_stash_does_not_shift_another_one_under_it() {
        let (mut app, dir) = stash_two("stash-drop-shift", "头一条", "第二条");
        assert_eq!(app.snap.as_ref().unwrap().stashes[0].message, "第二条");
        assert!(click_text(&mut app, "第二条"), "侧栏没有那条贮藏");
        pump(&mut app, |a| matches!(a.sel, Sel::Stash(0)));
        menu_pick(&mut app, "第二条", "丢弃这条贮藏");
        assert!(click_warm(&mut app, "确定"));
        pump(&mut app, |a| a.snap.as_ref().map(|s| s.stashes.len()).unwrap_or(9) == 1);
        assert_eq!(git_in(&dir, &["stash", "list"]).lines().count(), 1, "丢的不是「第二条」");
        assert_eq!(app.snap.as_ref().unwrap().stashes[0].message, "头一条");
        assert!(
            matches!(app.sel, Sel::Uncommitted),
            "丢完还停在旧下标：{} 挪到了 stash@{{0}} 顶上，看着像同一条、其实换了人",
            app.snap.as_ref().unwrap().stashes[0].message
        );
    }

    /// 文件行的右键菜单只动那一个文件。
    #[test]
    fn the_file_row_menu_stages_only_that_file() {
        let (mut app, dir) = two_dirty_files("menu-stage");
        menu_pick(&mut app, "b.txt", "暂存这个文件");
        pump(&mut app, |a| staged_in_app(a) == vec!["b.txt".to_owned()]);
        assert_eq!(git_in(&dir, &["diff", "--name-only"]), "c.txt", "把 c.txt 也一起暂存了");
    }

    /// 「忽略这个文件」只改 .gitignore；未跟踪那一行点「放弃」是**删文件**，文案得说实话。
    /// 两条都拿 `git status` 复核：只看 app 的快照等于让被测对象自己出证词。
    #[test]
    fn the_file_row_menu_ignores_and_deletes() {
        let (mut app, dir) = two_dirty_files("menu-ignore");
        std::fs::write(dir.join("d.txt"), "丁\n").unwrap();
        app.open(dir.to_str().unwrap());
        pump(&mut app, |a| {
            a.snap.as_ref().map(|s| s.status.files.len()).unwrap_or(0) >= 3
        });
        menu_pick(&mut app, "d.txt", "忽略这个文件（写进 .gitignore）");
        pump(&mut app, |a| !a.snap.as_ref().unwrap().status.files.iter().any(|f| f.path == "d.txt"));
        let ignore = std::fs::read_to_string(dir.join(".gitignore")).unwrap_or_default();
        assert!(ignore.lines().any(|l| l.trim() == "d.txt"), ".gitignore 里没写上：{ignore:?}");
        assert!(dir.join("d.txt").exists(), "忽略只该改 .gitignore，不该删文件");
        assert!(
            !git_in(&dir, &["status", "--porcelain"]).contains("d.txt"),
            "git 眼里 d.txt 还没被忽略"
        );
        menu_pick(&mut app, "c.txt", "放弃这个文件的改动");
        pump(&mut app, |a| !a.snap.as_ref().unwrap().status.files.iter().any(|f| f.path == "c.txt"));
        assert!(
            !git_in(&dir, &["status", "--porcelain"]).contains("c.txt"),
            "c.txt 的改动还在"
        );
        assert_eq!(std::fs::read_to_string(dir.join("c.txt")).unwrap(), "丙\n", "放弃没把文件放回原样");
    }

    // ------------------------------------------------------------------- 克隆
    //
    // 源用**本机路径**当远端：门禁不许连真远端，也不许假设这台机器上有某个仓库。
    // `git clone /路径 /另一个路径` 走的是同一条代码通路（同一份 `git::clone_repo`），
    // 换 https 只是换个字符串。

    /// 「添加仓库」卡 →「克隆到本地」那一档 → 两格都填 → 真 `git clone`：
    /// 书签里多一条、tab 开到它上面、HEAD 与 `origin` 都对得上源。
    /// 这一条按**鼠标那一下**（「克隆」）发动，另一条（`a_clone_needs_both_fields`）按 Enter，
    /// 两条合起来才把「主按钮和 Enter 是同一个出口」钉住。
    #[test]
    fn the_clone_card_makes_a_working_copy() {
        let src = scratch_repo("clone-src");
        let dst = std::env::temp_dir().join(format!("gitx-clone-dst-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dst);
        let mut app = blank();
        open_add_card(&mut app);
        assert!(click_card(&mut app, "克隆到本地"), "卡上没有「克隆到本地」那一档");
        assert!(type_into_card(&mut app, "源仓库地址", src.to_str().unwrap()), "卡里第一格没找到");
        assert!(type_into_card(&mut app, "目标目录", dst.to_str().unwrap()), "卡里第二格没找到");
        assert!(click_card_button(&mut app, "克隆"), "主按钮不是「克隆」");
        pump(&mut app, |a| !a.repos.is_empty());
        assert_eq!(app.repos[0].path, dst.to_str().unwrap(), "书签加错了目录");
        assert_eq!(app.repo.as_deref(), Some(dst.to_str().unwrap()), "克隆完没把新仓库打开");
        assert_eq!(
            git_in(&dst, &["rev-parse", "HEAD"]),
            git_in(&src, &["rev-parse", "HEAD"]),
            "克隆出来的 HEAD 跟源对不上"
        );
        assert_eq!(git_in(&dst, &["remote", "get-url", "origin"]), src.to_str().unwrap());
        pump(&mut app, |a| a.snap.is_some());
        let _ = std::fs::remove_dir_all(&dst);
        let _ = std::fs::remove_dir_all(&src);
    }

    /// 起点仓库 + 一条真正改过 `a.txt` 的提交，再在工作区留一处未暂存改动：
    /// 文件列表里有 `a.txt` 可右键，历史里有两条可挑。
    /// `tag` 规矩同 `scratch_repo`：每条判据一个。
    fn history_repo(tag: &str) -> (Gitx, std::path::PathBuf) {
        let (mut app, dir) = open_repo(tag);
        std::fs::write(dir.join("a.txt"), "一行\n第二行\n第三行\n").unwrap();
        git_in(&dir, &["commit", "-aqm", "第二条改 a.txt"]);
        std::fs::write(dir.join("a.txt"), "一行\n第二行\n第三行\n第四行\n").unwrap();
        app.open(dir.to_str().unwrap());
        pump(&mut app, |a| a.snap.as_ref().map(|s| s.commits.len()).unwrap_or(0) == 2);
        (app, dir)
    }

    /// 从 `a.txt` 的右键菜单打开历史，等到列表与第一条补丁都落地。
    fn open_history_for_test(app: &mut Gitx) {
        menu_pick(app, "a.txt", "查看文件历史");
        pump(app, |a| a.history.as_ref().is_some_and(|h| !h.log_loading && h.entries.len() == 2));
        pump(app, |a| a.history.as_ref().is_some_and(|h| !h.diff.is_empty()));
    }

    /// 面板里的提交说明和日志里的**同一串字**都用同一份字体档？不是：日志行 12.5，
    /// 面板行 11.5。按文字找会先撞上遮罩后面的日志行——点它等于点了遮罩，把面板关掉。
    fn history_click(app: &mut Gitx, subject: &str) {
        let ctx = warm(app);
        let mut out = ctx.run_ui(raw_input(Vec::new()), |ui| app.shell(ui));
        let at = out.shapes.iter().find_map(|c| match &c.shape {
            egui::Shape::Text(t)
                if t.galley.text() == subject
                    && t.galley
                        .job
                        .sections
                        .iter()
                        .any(|s| (s.format.font_id.size - 11.5).abs() < 0.01) =>
            {
                Some(t.galley.rect.translate(t.pos.to_vec2()).center())
            }
            _ => None,
        });
        out.textures_delta.clear();
        let at = at.unwrap_or_else(|| panic!("历史面板里没有「{subject}」这一行"));
        click_at(&ctx, app, at);
    }

    /// 右键「查看文件历史」→ `git log --follow` 的列表真的落到面板上，
    /// 并且默认选中最新那条、右侧是那条提交对这个文件的补丁。
    #[test]
    fn the_file_history_lists_the_commits_that_touched_the_file() {
        let (mut app, dir) = history_repo("hist-list");
        open_history_for_test(&mut app);
        {
            let h = app.history.as_ref().unwrap();
            assert_eq!(h.path, "a.txt");
            assert_eq!(h.entries[0].commit.subject, "第二条改 a.txt");
            assert_eq!(h.entries[1].commit.subject, "起点");
            assert_eq!(h.sel, 0);
            assert!(
                h.diff.iter().any(|l| l.text.contains("第三行")),
                "选中最新那条，右侧却不是它加的第三行：{:?}",
                h.diff.iter().map(|l| &l.text).collect::<Vec<_>>()
            );
        }
        // 用 `settled_frame` 而不是 `warm_frame`：这一层是 `Area`（`Order::Foreground`），
        // 默认带 0.2s 淡入，`warm_frame` 的钟停在第一格——底色被 `multiply_opacity` 就地乘成预乘色
        // （实测 `ADD_BG` 的 `#E6F4EA` 在这帧里是 `#3639373C`），颜色判据全废。
        // 文字却不受影响（淡入改的是 `Shape` 上的色，`Galley` 的 section 色原样留着），
        // 所以「只问字色」的判据在 `warm_frame` 下照样绿——这条差点就是这么漏掉的。
        let out = settled_frame(&mut app, 0.5);
        let all: Vec<String> = texts(&out).into_iter().map(|(t, _)| t).collect();
        assert!(all.iter().any(|t| t.starts_with("文件历史 · a.txt")), "面板标题没画出来");
        assert!(all.iter().any(|t| t == "逐行归属"), "页签没画出来");
        assert!(all.iter().any(|t| t == "第二条改 a.txt"), "历史行没画出来");
        // §3.1 那对「底 + 字」在**这个**画字入口也要落地。补丁同一套规则有两处画：
        // 差异面板（`show_diff_pane`）和历史面板右侧（`history_diff_row`）。
        // `added_and_deleted_lines_carry_their_own_text_colour` 只走到第一处——反向变异实测：
        // 把 `history_diff_row` 里 `BG_INSET`/`ADD_FG` 两枚摘掉，全量照样全绿，
        // 等于一个值两条出口只验了一半。
        //
        // 定位靠**文字**，不靠「差异区里第一条某色矩形」：遮罩底下主差异面板照样在画，
        // 那儿既有 `@@ -` 也有增行底色，按底色找第一条会摸到遮罩后面那一格。
        let add = all_text_rects(&out, 0.0..=WIN_H, &["+第三行"]);
        assert_eq!(add.len(), 1, "「+第三行」只该在历史面板右侧出现一次：{add:?}");
        let y = add[0].1.center().y;
        let row = |cy: f32| (cy - DIFF_ROW_H / 2.0 + 1.0)..=(cy + DIFF_ROW_H / 2.0 - 1.0);
        let band_at = |cy: f32, want: Color32| {
            let hits: Vec<(f32, Rect)> = rects(&out)
                .into_iter()
                .filter(|(c, rc)| (rc.center().y - cy).abs() < 3.0 && *c == want)
                .map(|(_, rc)| (rc.center().y, rc))
                .collect();
            hits
        };
        assert_eq!(
            text_color(&out, "+第三行", row(y)),
            Color32::from_rgb(0x1A, 0x7F, 0x37),
            "历史面板那行增行的字色（§3.1 ADD_FG）"
        );
        assert_eq!(
            band_at(y, Color32::from_rgb(0xE6, 0xF4, 0xEA)).len(),
            1,
            "那行增行没铺 §3.1 的增行底色（文字中心 y={y}，附近的增行底色带={:?}）",
            band_at(y, Color32::from_rgb(0xE6, 0xF4, 0xEA))
        );
        // hunk 头在增行上面（这格补丁是「块 1」+ 两行 + 第三行），四行以内取那一条。
        // 注意 `layout` 把补丁头**人话化**了：画出来的不是 `@@ -1,1 +1,3 @@` 而是「块 1： 行 1-1（新 1-3）」，
        // 所以前缀问的是「块 」。
        let above: Vec<f32> = all_text_rects(&out, (y - 4.0 * DIFF_ROW_H)..=(y - 1.0), &["块 "])
            .into_iter()
            .map(|(_, rc)| rc.center().y)
            .collect();
        assert_eq!(above.len(), 1, "增行上面四行里该只有一条 hunk 头：{above:?}");
        assert_eq!(
            text_color(&out, "块 ", row(above[0])),
            Color32::from_rgb(0x8B, 0x94, 0x9E),
            "hunk 头文字走 §3.1 辅助档 TEXT_MUTED"
        );
        assert_eq!(
            band_at(above[0], Color32::from_rgb(0xF0, 0xF1, 0xF3)).len(),
            1,
            "hunk 头没铺 §3.1 的 BG_INSET（hunk 中心 y={}，附近的 BG_INSET 带={:?}）",
            above[0],
            band_at(above[0], Color32::from_rgb(0xF0, 0xF1, 0xF3))
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// 挑更早的一条，右侧补丁跟着换。钉的是「选中项 → 新请求 → 同序号同路径才落地」
    /// 这条链，而不是补丁内容本身。
    #[test]
    fn picking_an_older_entry_swaps_the_patch() {
        let (mut app, dir) = history_repo("hist-pick");
        open_history_for_test(&mut app);
        history_click(&mut app, "起点");
        pump(&mut app, |a| {
            a.history
                .as_ref()
                .is_some_and(|h| h.sel == 1 && !h.patch_loading && !h.diff.is_empty())
        });
        {
            let h = app.history.as_ref().unwrap();
            assert!(h.diff.iter().any(|l| l.text.contains("一行")), "旧版补丁里没有它新增的那行");
            assert!(!h.diff.iter().any(|l| l.text.contains("第三行")), "旧版补丁里混进了新版的行");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// 逐行归属页签走真 `git blame`：工作区那份四行，第二行必须是 tester 写的。
    #[test]
    fn the_blame_tab_attributes_each_line_to_a_commit() {
        let (mut app, dir) = history_repo("hist-blame");
        open_history_for_test(&mut app);
        assert!(click_warm(&mut app, "逐行归属"), "页签没找到");
        pump(&mut app, |a| {
            a.history
                .as_ref()
                .is_some_and(|h| h.tab == HistTab::Blame && !h.blame_loading && !h.blame.is_empty())
        });
        {
            let h = app.history.as_ref().unwrap();
            assert_eq!(h.blame.len(), 4, "工作区那份是四行");
            assert_eq!(h.blame[1].content, "第二行");
            assert_eq!(h.blame[1].author, "tester");
            assert!(
                h.blame[1].short_id.starts_with(&h.entries[0].commit.short_id),
                "第二行应该归最新那条提交：blame {} vs 历史 {}",
                h.blame[1].short_id,
                h.entries[0].commit.short_id
            );
        }
        let out = warm_frame(&mut app);
        let all: Vec<String> = texts(&out).into_iter().map(|(t, _)| t).collect();
        assert!(all.iter().any(|t| t == "第二行"), "blame 内容没画出来");
        assert!(all.iter().any(|t| t == "tester"), "blame 作者没画出来");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// 「全文」看的是那个版本的原文件，不是补丁。换选中项之后全文也要跟着换。
    #[test]
    fn the_full_text_view_shows_the_file_at_that_version() {
        let (mut app, dir) = history_repo("hist-full");
        open_history_for_test(&mut app);
        assert!(click_warm(&mut app, "全文"), "「全文」按钮没找到");
        pump(&mut app, |a| {
            a.history
                .as_ref()
                .is_some_and(|h| h.full_for == Some(0) && !h.full_loading && !h.full.is_empty())
        });
        assert_eq!(app.history.as_ref().unwrap().full.join("\n"), "一行\n第二行\n第三行");
        history_click(&mut app, "起点");
        pump(&mut app, |a| {
            a.history
                .as_ref()
                .is_some_and(|h| h.sel == 1 && h.full_for == Some(1) && !h.full_loading)
        });
        assert_eq!(app.history.as_ref().unwrap().full.join("\n"), "一行");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// 覆盖工作区必须先问一句；问完点「确定」才真的把旧版拉回来。
    #[test]
    fn restoring_an_old_version_asks_before_it_overwrites_the_worktree() {
        let (mut app, dir) = history_repo("hist-restore");
        open_history_for_test(&mut app);
        history_click(&mut app, "起点");
        pump(&mut app, |a| {
            a.history.as_ref().is_some_and(|h| h.sel == 1 && !h.patch_loading)
        });
        assert!(click_warm(&mut app, "恢复到这一版"), "恢复按钮没找到");
        assert!(app.modal.is_some(), "没问一句就动手了");
        assert_eq!(
            std::fs::read_to_string(dir.join("a.txt")).unwrap(),
            "一行\n第二行\n第三行\n第四行\n",
            "确认之前工作区就被改了"
        );
        assert!(click_warm(&mut app, "确定"), "确认卡上没有「确定」");
        pump(&mut app, |_| {
            std::fs::read_to_string(dir.join("a.txt")).map(|s| s == "一行\n").unwrap_or(false)
        });
        assert!(app.history.is_some(), "恢复完把历史面板一起关了");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Esc 和点遮罩都能关面板。后者钉的是「整屏那一格可点矩形真的在面板外面」。
    #[test]
    fn the_file_history_layer_closes_on_escape_and_outside_click() {
        let (mut app, dir) = history_repo("hist-close");
        open_history_for_test(&mut app);
        press(&mut app, egui::Key::Escape);
        frame(&mut app);
        assert!(app.history.is_none(), "Esc 没关掉面板");

        open_history_for_test(&mut app);
        // 按/松必须在**同一个 Context** 里：`frame_events` 每调一次都是新 Context，
        // egui 的点击判定记在上一次 memory 里，分开发永远是「没点过」。
        let ctx = warm(&mut app);
        let at = pos2(12.0, 12.0);
        let btn = |pressed: bool| egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        for events in [
            vec![egui::Event::PointerMoved(at)],
            vec![egui::Event::PointerMoved(at), btn(true)],
            vec![egui::Event::PointerMoved(at), btn(false)],
            vec![],
        ] {
            ctx.run_ui(raw_input(events), |ui| app.shell(ui)).textures_delta.clear();
        }
        assert!(app.history.is_none(), "点面板外面没关掉");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// 只填地址、目标目录还空着：卡不许关，而且**不许留下半个目录**——`git clone` 一旦开跑
    /// 就先把目录建出来，所以这一条钉的是主按钮压根没点下去。
    /// 这一条按 Enter 发动（和上面按鼠标那条合起来覆盖同一个出口）。
    #[test]
    fn a_clone_needs_both_fields() {
        let src = scratch_repo("clone-half");
        let dst = std::env::temp_dir().join(format!("gitx-clone-half-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dst);
        let mut app = blank();
        open_add_card(&mut app);
        assert!(click_card(&mut app, "克隆到本地"));
        assert!(type_into_card(&mut app, "源仓库地址", src.to_str().unwrap()));
        press(&mut app, egui::Key::Enter);
        frame(&mut app);
        let m = app.modal.as_ref().expect("目标目录还空着就把卡关了");
        assert!(matches!(m.form, Form::AddRepo { tab: AddTab::Clone, .. }), "卡留下了，但换成了另一张");
        assert_eq!(m.text.as_deref(), Some(src.to_str().unwrap()), "Enter 被吞了，第一格的字也跟着没了");
        assert!(!dst.exists(), "主按钮按下去了：{dst:?} 被建出来");
        assert!(app.repos.is_empty(), "书签里冒出了一条不该有的仓库");
        let _ = std::fs::remove_dir_all(&src);
    }

    // ------------------------------------------------------------------- 冲突解决与继续/中止

    /// 打开一个真停在 merge 冲突里的仓库。`a.txt` 在 `side` 上是「他们的」，
    /// 在当前分支上是「我的」，工作区那份带冲突标记。
    fn conflict_repo(tag: &str) -> (Gitx, std::path::PathBuf) {
        let dir = scratch_repo(tag);
        // `scratch_repo` 留了一处已暂存改动，先落一条提交把工作区弄干净。
        git_in(&dir, &["commit", "-qm", "当前分支"]);
        let base = git_in(&dir, &["rev-parse", "--abbrev-ref", "HEAD"]);
        git_in(&dir, &["checkout", "-q", "-b", "side"]);
        std::fs::write(dir.join("a.txt"), "他们的\n").unwrap();
        git_in(&dir, &["commit", "-aqm", "他们改"]);
        git_in(&dir, &["checkout", "-q", &base]);
        std::fs::write(dir.join("a.txt"), "我的\n").unwrap();
        git_in(&dir, &["commit", "-aqm", "我改"]);
        let out = std::process::Command::new("git")
            .args(["merge", "side"])
            .current_dir(&dir)
            .output()
            .expect("跑 git merge");
        assert!(!out.status.success(), "夹具的 merge 没冲突");

        let path = dir.to_str().expect("utf-8 路径").to_owned();
        let mut app = blank();
        app.open(&path);
        pump(&mut app, |a| a.snap.is_some());
        (app, dir)
    }

    /// 横幅和分组：停在合并里的仓库，文件表上方写着「未解决的合并：冲突：1」，
    /// 下面单独一组「冲突的文件（1）」，而**不再**混进「已暂存文件」。
    #[test]
    fn a_half_finished_merge_gets_its_own_banner_and_conflict_group() {
        let (mut app, dir) = conflict_repo("conflict-group");
        let snap = app.snap.as_ref().unwrap();
        assert_eq!(snap.status.repo_state, "merge");
        assert_eq!(snap.status.files.len(), 1, "冲突夹具里应该只有一个文件");
        assert!(snap.status.files[0].staged, "`u` 行在 core 里是 staged");

        let out = warm_frame(&mut app);
        let all: Vec<String> = texts(&out).into_iter().map(|(t, _)| t).collect();
        assert!(
            all.iter().any(|t| t == "未解决的合并：冲突：1"),
            "横幅没画出来：{all:?}"
        );
        assert!(all.iter().any(|t| t == "冲突的文件（1）"), "冲突分组没画出来：{all:?}");
        assert!(
            !all.iter().any(|t| t.starts_with("已暂存文件（")),
            "冲突文件混进了已暂存那一组：{all:?}"
        );
        assert!(all.iter().any(|t| t == "继续"), "横幅上没有「继续」");
        assert!(all.iter().any(|t| t == "终止"), "横幅上没有「终止」");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// 端到端：右键「使用我的版本解决」→ 确认卡 → 真 git 解决 → 冲突分组消失、
    /// 横幅还在 →「继续」→ 确认 → merge 提交落地。
    #[test]
    fn resolving_with_ours_and_continuing_finishes_the_merge() {
        let (mut app, dir) = conflict_repo("conflict-ours");
        menu_pick(&mut app, "a.txt", "使用「我的」版本解决");
        assert!(app.modal.is_some(), "覆盖工作区之前没先问一句");
        assert!(click_warm(&mut app, "确定"), "确认卡上没有「确定」");
        pump(&mut app, |a| {
            a.snap
                .as_ref()
                .is_some_and(|s| !s.status.files.iter().any(is_conflict))
        });
        // 「我的」那一侧就是 HEAD 里的内容，暂存之后索引和 HEAD 一致，porcelain 是空的；
        // 但 merge 还在进行中（MERGE_HEAD 还在），下面那条横幅判据才是关键。
        assert_eq!(git_in(&dir, &["status", "--porcelain"]), "");
        let out = warm_frame(&mut app);
        let all: Vec<String> = texts(&out).into_iter().map(|(t, _)| t).collect();
        assert!(!all.iter().any(|t| t.starts_with("冲突的文件（")), "解决了还挂着冲突分组");
        assert!(all.iter().any(|t| t == "未解决的合并："), "横幅跟着冲突一起消失了");

        assert!(click_text(&mut app, "继续"), "横幅上没有「继续」");
        assert!(app.modal.is_some(), "继续之前没先问一句");
        assert!(click_warm(&mut app, "确定"), "确认卡上没有「确定」");
        pump(&mut app, |a| {
            a.snap.as_ref().is_some_and(|s| s.status.repo_state == "none")
        });
        assert_eq!(
            git_in(&dir, &["rev-list", "--parents", "-1", "HEAD"])
                .split_whitespace()
                .count(),
            3,
            "继续之后 HEAD 不是一条合并提交"
        );
        assert_eq!(std::fs::read_to_string(dir.join("a.txt")).unwrap(), "我的\n");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// 「终止」必须先过确认卡，而且卡上按「取消」一个字节都不许动。
    #[test]
    fn aborting_a_merge_asks_before_it_rolls_back() {
        let (mut app, dir) = conflict_repo("conflict-abort");
        assert!(click_text(&mut app, "终止"), "横幅上没有「终止」");
        assert!(app.modal.is_some(), "终止没先问一句");
        assert!(click_warm(&mut app, "取消"), "确认卡上没有「取消」");
        frame(&mut app);
        assert_eq!(
            app.snap.as_ref().unwrap().status.repo_state,
            "merge",
            "点了取消，操作还是被终止了"
        );
        assert!(dir.join("a.txt").exists(), "取消之后工作区文件没了");

        assert!(click_text(&mut app, "终止"), "横幅上没有「终止」");
        assert!(click_warm(&mut app, "确定"), "确认卡上没有「确定」");
        pump(&mut app, |a| {
            a.snap.as_ref().is_some_and(|s| s.status.repo_state == "none")
        });
        assert_eq!(std::fs::read_to_string(dir.join("a.txt")).unwrap(), "我的\n");
        let _ = std::fs::remove_dir_all(&dir);
    }


    // -------------------------------------------- 弹窗批次：提交卡、设置卡（#47）
    //
    // 这一批的产品说法只有一句：「添加仓库/提交太简陋了，要弹窗，设置都没有」。
    // 所以判据一律从**入口那一枚**起：工具条/tab 条上点一下 → 卡真端出来 → 卡上填/勾 →
    // 复核问的是仓库、库文件和帧里的形状，不问 app 自己怎么说。

    /// 一份**只属于这条判据**的临时库。旧那几条共用 `gitx-db-{pid}`，写偏好键不能再用它：
    /// 几条判据并行，读回来的会是隔壁刚写进去的那份开关。
    fn temp_db(tag: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("gitx-prefs-{}-{tag}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("造临时库目录");
        let _ = std::fs::remove_file(dir.join("gate.db"));
        dir.join("gate.db")
    }

    /// 工具条那枚 ⊕ 端出来的是一张**卡**，不是「把光标丢进内联那一格」：得写明提交到哪个分支、
    /// 已暂存几个文件，得有摘要、三行描述、两枚勾和最右那枚「提交」。
    /// 说明行按**整串**认：内联那一格也报暂存数，但它的说法是另一套字。
    #[test]
    fn the_commit_button_in_the_toolbar_opens_a_commit_card() {
        let (mut app, dir) = open_repo("commit-card-shell");
        let branch = git_in(&dir, &["rev-parse", "--abbrev-ref", "HEAD"]);
        assert!(click_tool(&mut app, 0), "工具条第一枚（⊕）没点到");
        assert!(app.modal.is_some(), "按 ⊕ 没端出卡");
        let painted: Vec<String> = texts(&warm_frame(&mut app)).into_iter().map(|(s, _)| s).collect();
        let want = format!("提交到 {branch} · 已暂存 1 个文件");
        assert!(painted.iter().any(|s| *s == want), "说明行不是那一句：{painted:?}");
        for label in ["提交摘要", "扩展描述", "修正上一条提交", "提交之后立刻推送"] {
            assert!(card_has(&mut app, label), "卡上少了「{label}」那一格");
        }
        assert!(card_has_button(&mut app, "提交"), "主按钮不是「提交」");
        assert!(!card_has_button(&mut app, "修正并提交"), "没勾修正，主按钮不该是修正那一句");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// 端到端：卡里敲字 → 点「提交」→ core 真提交 → 日志多一条。
    /// 复核问的是 `git log -1`，不是快照自己报的数。
    #[test]
    fn a_commit_typed_in_the_card_lands_in_the_repo() {
        let (mut app, dir) = open_repo("commit-card");
        let before = app.snap.as_ref().unwrap().commits.len();
        assert!(click_tool(&mut app, 0));
        assert!(type_into_card(&mut app, "提交摘要", "弹窗里补的一条"));
        assert!(click_card_button(&mut app, "提交"), "「提交」那枚没点到");
        assert!(app.modal.is_none(), "动作都发出去了，卡还盖在界面上");
        pump(&mut app, |a| a.snap.as_ref().map(|s| s.commits.len()) == Some(before + 1));
        assert_eq!(git_in(&dir, &["log", "-1", "--format=%s"]), "弹窗里补的一条");
        assert_eq!(git_in(&dir, &["show", "HEAD:a.txt"]).lines().count(), 2, "已暂存那行没进提交");
        assert!(app.note.is_none(), "路上报了 note：{}", app.note.clone().unwrap_or_default());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// 摘要空着：主按钮按下去一个 git 都不许发，卡留着。
    /// 只填描述、摘要还空着，也算「没信息」——`commit_text` 会把空摘要和描述拼成
    /// 「\n\n描述」，那串非空、git 还真会收，落下来的是一条没有标题的提交，所以关卡看的是**摘要**。
    #[test]
    fn an_empty_message_keeps_the_commit_card_open() {
        let (mut app, dir) = open_repo("commit-card-empty");
        let head = git_in(&dir, &["rev-parse", "HEAD"]);
        assert!(click_tool(&mut app, 0));
        assert!(click_card_button(&mut app, "提交"));
        frame(&mut app);
        assert!(!app.busy, "信息还空着就发了一次 git（busy 拧上了）");
        let m = app.modal.as_ref().expect("摘要空着就把卡关了");
        assert!(matches!(m.form, Form::Commit { .. }), "卡留下了，但换成了另一张");
        assert_eq!(git_in(&dir, &["rev-parse", "HEAD"]), head, "空信息也落了一条提交");
        assert!(type_into_card(&mut app, "扩展描述", "只有正文没有标题"));
        assert!(click_card_button(&mut app, "提交"));
        frame(&mut app);
        assert!(app.modal.is_some(), "只填了描述也把卡关了，落的是没有标题的提交");
        assert!(!app.busy, "只填了描述也发了 git");
        assert_eq!(git_in(&dir, &["rev-parse", "HEAD"]), head, "没有标题的那条落进仓库了");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// 卡里那枚「修正上一条提交」：勾上之后主按钮跟着换名，按下去先问一句（确认卡），
    /// 确定之后**条数不变**、上一条换成新信息、已暂存那行并进同一条。
    #[test]
    fn the_commit_card_amend_goes_through_the_confirm_card() {
        let (mut app, dir) = open_repo("commit-card-amend");
        let before = app.snap.as_ref().unwrap().commits.len();
        let head = git_in(&dir, &["rev-parse", "HEAD"]);
        assert!(click_tool(&mut app, 0));
        assert!(click_card(&mut app, "修正上一条提交"), "那枚勾没点到");
        assert!(card_has_button(&mut app, "修正并提交"), "勾上之后主按钮没换名");
        assert!(type_into_card(&mut app, "提交摘要", "弹窗里改写的"));
        assert!(click_card_button(&mut app, "修正并提交"));
        let m = app.modal.as_ref().expect("amend 没先问一句就落地了");
        assert!(matches!(m.form, Form::Confirm { .. }), "问那一句的不是确认卡");
        assert!(click_card_button(&mut app, "确定"), "确认卡上没有「确定」");
        pump(&mut app, |a| {
            a.snap.as_ref().and_then(|s| s.commits.first()).map(|c| c.subject.clone())
                == Some("弹窗里改写的".to_owned())
        });
        assert_eq!(app.snap.as_ref().unwrap().commits.len(), before, "amend 多出了一条提交");
        assert!(app.modal.is_none(), "落地之后卡还挂着：确认卡把自己又问了一遍");
        assert_ne!(git_in(&dir, &["rev-parse", "HEAD"]), head, "HEAD 还指着原来那条：改写的不是上一条");
        assert!(
            git_in(&dir, &["show", "HEAD:a.txt"]).contains("第二行"),
            "已暂存的内容没并进 amend 后的 HEAD"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// 「提交之后立刻推送」：一条 job 里先落提交、再推。远端用**本机的一份裸仓库**——
    /// 门禁不许连真远端，而 `git push` 走的正是同一条 `git::push`。
    /// 复核问的是裸仓库那头的 HEAD：推送真到了那边才算这条接通。
    #[test]
    fn ticking_push_after_commit_lands_on_the_remote() {
        let dir = scratch_repo("commit-card-push");
        let bare = std::env::temp_dir().join(format!("gitx-bare-{}.git", std::process::id()));
        let _ = std::fs::remove_dir_all(&bare);
        std::fs::create_dir_all(&bare).expect("造裸仓库目录");
        git_in(&bare, &["init", "-q", "--bare", "."]);
        // 裸仓库的 HEAD 也随本机默认分支起（CI 上是 `master`），而推上来的是 `main`：
        // 不把它拧过去，下面 `git log -1` 读的就是那条还没有提交的 `master`。
        git_in(&bare, &["symbolic-ref", "HEAD", "refs/heads/main"]);
        git_in(&dir, &["remote", "add", "origin", bare.to_str().unwrap()]);
        let branch = git_in(&dir, &["rev-parse", "--abbrev-ref", "HEAD"]);
        git_in(&dir, &["push", "-q", "-u", "origin", &branch]);
        assert_eq!(git_in(&bare, &["log", "-1", "--format=%s"]), "起点", "起点那条没推上去");
        let mut app = blank();
        app.open(dir.to_str().unwrap());
        pump(&mut app, |a| a.snap.is_some());
        let before = app.snap.as_ref().unwrap().commits.len();
        assert!(click_tool(&mut app, 0));
        assert!(click_card(&mut app, "提交之后立刻推送"), "那枚勾没点到");
        assert!(type_into_card(&mut app, "提交摘要", "带着推送的一条"));
        assert!(click_card_button(&mut app, "提交"));
        pump(&mut app, |a| a.snap.as_ref().map(|s| s.commits.len()) == Some(before + 1));
        assert!(app.note.is_none(), "推送路上报了 note：{}", app.note.clone().unwrap_or_default());
        assert_eq!(
            git_in(&bare, &["log", "-1", "--format=%s"]),
            "带着推送的一条",
            "提交落了、推送没到远端"
        );
        let _ = std::fs::remove_dir_all(&bare);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// 卡脚那条分隔线到**卡自己正文最后一格文字下沿**之间的空白（pt）。
    /// 这条数是目视那一轮（2026-10-24，用户：「提交、推送、设置窗口都好丑」）抓出来的毛病：
    /// 三张卡各自钉死在 SourceTree 那三张 nib 的窗口尺寸上，正文只有三五行，剩下的全是空白。
    /// 判据按「看得见的空白」问，不按常量问——拿常量量常量就是让被测对象自己出尺子。
    ///
    /// **只数卡底那一笔之后的文字**：模态那一层画在所有面板之后，卡自己的文字都在它后面。
    /// 不这么裁会被遮罩底下那层蒙过去——反向变异跑出来的第一条假绿：把推送卡改回 nib 那张
    /// 空窗口的尺寸，卡这一格里落着的状态条、暂存带那些文字比卡自己的正文低，空白读起来还是老样子。
    fn body_void(out: &egui::FullOutput, card: Rect) -> f32 {
        let foot = card.max.y - MODAL_FOOT_H;
        let from = out
            .shapes
            .iter()
            .position(|c| {
                matches!(&c.shape, egui::Shape::Rect(r) if r.rect == card && r.fill != Color32::TRANSPARENT)
            })
            .expect("帧里没有卡底那一笔，正文文字无从定位");
        let lowest = out.shapes[from..]
            .iter()
            .filter_map(|c| match &c.shape {
                egui::Shape::Text(t) => {
                    let r = t.galley.rect.translate(t.pos.to_vec2());
                    (card.contains(r.center()) && r.max.y <= foot + 0.5).then_some(r.max.y)
                }
                _ => None,
            })
            .fold(0.0, f32::max);
        foot - lowest
    }

    /// 偏好卡的高度**按页里最多那一页算**（四行），不是照 `PreferencesWindow.nib` 那张
    /// 855×441 的窗口摆。老尺寸在这一条下会直接红：正文只有三行，脚前面是一整片空白。
    /// 「换页不跳」这条取舍留给 `SETTINGS_ROWS`，所以空白的一档预算是「一行 + 一道缝」。
    #[test]
    fn the_settings_card_is_as_tall_as_its_rows() {
        let mut app = filled(3, &layout(PATCH, false));
        assert!(click_tool(&mut app, 10), "工具条上没有 ⊙ 那枚");
        let out = settled_frame(&mut app, 0.4);
        let (_, card) = card_back(&out).expect("卡底那块圆角矩形没画出来");
        let computed = card_rect(
            app.modal.as_ref().expect("卡没打开"),
            Rect::from_min_size(pos2(0.0, 0.0), vec2(WIN_W, WIN_H)),
        );
        assert_eq!(card, computed, "帧里那块白底和布局算出来的那一格不一致");
        assert!(
            card.width() < WIN_W && card.max.x <= WIN_W && card.max.y <= WIN_H,
            "卡溢出默认窗口了：{card:?}，窗口 {WIN_W}×{WIN_H}"
        );
        let void = body_void(&out, card);
        assert!(
            void <= MODAL_ROW_H + MODAL_GAP + 1.0,
            "卡脚前面空了 {void} pt：正文只有三行，卡却按一张空窗口的尺寸摆着"
        );
    }

    /// 淡入要**淡得完**。egui 的 `Area` 把整层颜色乘上一个按时间涨到 1 的不透明度，那个时间差
    /// 记在 Context 里、按 Area 的 id 存。所以这条问两头：钟停在 0 那一格还发灰（淡入确实在跑，
    /// 也正因为跑，量尺寸的判据非用 `settled_frame` 不可），拨过 `animation_time`（默认 0.2s）
    /// 之后回到本色。
    /// 会红的样子：Area 的 id 每帧算重一次 → 每帧都是「第一次出现」→ 卡在真窗口里永远半透明。
    #[test]
    fn the_modal_card_fades_in_and_settles_at_full_opacity() {
        let mut app = filled(3, &layout(PATCH, false));
        assert!(click_tool(&mut app, 10));
        let (mid, _) = card_back(&warm_frame(&mut app)).expect("淡入中的卡底没画出来");
        assert_ne!(mid, Color32::WHITE, "头一帧就全白：淡入没在跑，那头一个 `settled_frame` 是白写的");
        let mut app2 = filled(3, &layout(PATCH, false));
        assert!(click_tool(&mut app2, 10));
        let (done, _) = card_back(&settled_frame(&mut app2, 0.4)).expect("淡完那格的卡底没画出来");
        assert_eq!(done, Color32::WHITE, "淡入走不完，卡停在 {done:?}");
    }

    /// 窗口收到地板尺寸时，卡不能再比屏幕大：`card_rect` 那头留了 40pt 收边。
    /// 这条钉的是「量来的尺寸」和「窗口地板」打架时谁让位。
    #[test]
    fn the_settings_card_fits_the_window_floor() {
        let mut app = filled(3, &layout(PATCH, false));
        assert!(click_tool(&mut app, 10));
        let m = app.modal.take().expect("卡没打开");
        let floor = Rect::from_min_size(pos2(0.0, 0.0), vec2(MIN_W, MIN_H));
        let card = card_rect(&m, floor);
        app.modal = Some(m);
        assert!(card.width() < MIN_W && card.height() < MIN_H, "地板窗口里卡没收边：{card:?}");
        assert!(floor.contains(card.min) && floor.contains(card.max), "卡片角跑到屏幕外：{card:?}");
    }

    /// 「通用」那一页只有三条**真的接得通**的开关。SourceTree 的偏好窗有八页，这里只摆接得通的
    /// 两页：摆一条点了没反应的开关、或一页空的壳，都比没有更糟。
    #[test]
    fn the_settings_card_lists_the_wired_switches() {
        let mut app = filled(3, &layout(PATCH, false));
        assert!(click_tool(&mut app, 10));
        assert!(card_has(&mut app, "通用"), "页签里没有「通用」");
        assert!(card_has(&mut app, "关于"), "页签里没有「关于」");
        for label in ["启动时重新打开上一次的仓库", "日志默认按层级顺序", "描述列显示远程分支那枚药丸"] {
            assert!(card_has(&mut app, label), "通用那一页少了「{label}」");
        }
        assert!(!card_has(&mut app, "账户"), "摆了一条没接的页签进来");
        assert!(!card_has(&mut app, "差异视图"), "摆了一条没接的页签进来");
    }

    /// §3.4「强调走字重，不走更深的灰」也管模态卡标题：14pt + Inter SemiBold + `TEXT_PRIMARY`。
    /// 反向变异实测：把 `src/ui/app.rs` 那句的 `.color(TEXT_PRIMARY)` 换成 `TEXT_SECONDARY`、
    /// 或把 `.family(semibold_family())` 摘掉，全量 155 条全绿——标题这一档以前只有代码、没有判据。
    /// 颜色与字面**各问一次**：只动其一也要红。
    #[test]
    fn the_modal_title_is_semibold_primary_ink() {
        let mut app = filled(3, &layout(PATCH, false));
        assert!(click_tool(&mut app, 10), "设置那一枚按钮没点到");
        let out = warm_frame(&mut app);
        // 带子按卡底那一格取，不整帧按前缀找：卡标题和别处同名文字（以后溢出菜单里的
        // 「设置」那一档）得分开。顶栏那 11 枚现在**只有图标**（§4.1），所以这一帧里
        // 「设置」只出现在卡上——但判据不该靠这个巧合活着。
        let card = card_back(&out).expect("模态卡底没画出来").1;
        let band = card.min.y..=(card.min.y + MODAL_TITLE_H);
        assert_eq!(
            text_color(&out, "设置", band.clone()),
            Color32::from_rgb(0x1F, 0x23, 0x28),
            "模态卡标题的字色（§3.1 TEXT_PRIMARY）"
        );
        assert_eq!(text_family(&out, "设置", band), "inter-semibold", "模态卡标题没走真字重（§3.4）");
    }

    /// §5.1 把弹窗宽度收成**三档**并且逐张点名：确认卡 380；提交 / 拉取 / 推送 / 偏好 / 添加仓库
    /// 走 560；其余（新建分支、贮藏、新建标签、重命名、合并、重置）走 440。
    /// 换锚前这里是 `MODAL_W = 420` 通吃，外加推送 600、拉取 520、偏好 520 三张各自为政——
    /// 五个数字里**没有一个**在 spec 里。
    /// 两头各问一次：常量字面钉「档位怎么定义的」，**帧里那块白底的宽度**钉「`card_w` 真接上了」。
    /// 反过来只问白底也能过，但档位一改（比如 560 被写成别的）白底那条跟着绿、没人报错，
    /// 所以字面这条不是冗余。一律 `settled_frame`：淡入中的白底被乘成灰，`card_back`
    /// 按面积取最大就会被别处抢走（见那儿那段实测）。
    #[test]
    fn the_modal_cards_are_the_three_spec_widths() {
        assert_eq!(
            (CARD_W_CONFIRM, CARD_W_STD, CARD_W_WIDE),
            (380.0, 440.0, 560.0),
            "§5.1 那三档宽度本身"
        );

        /// 开一张卡，量**帧里画出来**的卡底宽度。`add = false` 走顶栏那枚「＋ 添加仓库」，
        /// 它在 `TOOLS` 表之外（§2 把它并进了顶栏那 46pt）。
        fn drawn(add: bool, i: usize) -> f32 {
            let mut app = with_remotes();
            if add {
                open_add_card(&mut app);
            } else {
                click_tool(&mut app, i);
            }
            assert!(app.modal.is_some(), "那张卡根本没开出来");
            let (_, card) = card_back(&settled_frame(&mut app, 0.4)).expect("卡底那块圆角矩形没画出来");
            card.width()
        }
        for (name, add, i, want) in [
            ("提交卡", false, 0, 560.0),
            ("拉取卡", false, 1, 560.0),
            ("推送卡", false, 2, 560.0),
            ("新建分支卡", false, 4, 440.0),
            ("贮藏卡", false, 6, 440.0),
            ("偏好卡", false, 10, 560.0),
            ("添加仓库卡", true, 0, 560.0),
        ] {
            let got = drawn(add, i);
            assert!((got - want).abs() < 0.01, "「{name}」画出来 {got}，不是 §5.1 点名的那一档 {want}");
        }
        // 确认卡那条走不了 `click_tool`：它挂在 amend 之后，要一本真仓库。
        // 「按下去确实先问这一句」由 `the_commit_card_amend_goes_through_the_confirm_card` 守着，
        // 这里只把一张确认卡摆上去量它的宽。
        let mut app = with_remotes();
        app.modal = Some(Modal::confirm(
            "确定要重置吗",
            "这一步会丢掉未提交的改动".to_owned(),
            Action::Stage(vec!["a.txt".to_owned()]),
        ));
        let (_, card) = card_back(&settled_frame(&mut app, 0.4)).expect("确认卡的卡底没画出来");
        assert!(
            (card.width() - 380.0).abs() < 0.01,
            "确认卡画出来 {}，不是 §5.1 最窄那一档 380",
            card.width()
        );
    }

    /// §5.1 那张卡的四件事：圆角 12、白底、1px `BORDER_SUBTLE`、**真阴影**
    /// （offset 0/8、blur 24、黑 40%）。换锚前画的是「遮罩 + 两圈越来越淡的空心描边**冒充**投影」，
    /// 所以这里第二条判据专门让它死：卡的外缘**不该再有比卡更大的空心圆角矩形**。
    /// 阴影问的是帧里那条 `blur_width != 0` 的 `RectShape`（`Shadow::as_shape` 就产出这个，
    /// epaint-0.37 shadow.rs:48）；尺寸、模糊、颜色三条全是 §5.1 的字面数，不引用 `CARD_SHADOW`
    /// ——引用常量等于让被测对象自己出尺子。
    /// 「模糊那一笔不算表面」这件事在 `rounded()` / `rects()` 里筛掉了：以前没筛，
    /// 投影和卡底面积相同，`card_back` 取最大全靠图层顺序运气。
    #[test]
    fn the_card_is_a_round_twelve_surface_with_a_real_shadow() {
        let mut app = filled(3, &layout(PATCH, false));
        assert!(click_tool(&mut app, 10), "偏好卡没开出来");
        let out = settled_frame(&mut app, 0.4);
        let (fill, card) = card_back(&out).expect("卡底那块圆角矩形没画出来");
        assert_eq!(fill, Color32::WHITE, "§5.1 卡底是白的");
        let radius = rounded(&out)
            .into_iter()
            .find(|(_, r, _)| *r == card)
            .map(|(_, _, c)| c)
            .expect("卡底不在圆角矩形那一堆里");
        assert_eq!(radius, egui::CornerRadius::same(12), "卡片圆角不是 §3.5/§5.1 那 12");

        let shadows: Vec<&egui::epaint::RectShape> = out
            .shapes
            .iter()
            .filter_map(|c| match &c.shape {
                egui::Shape::Rect(r) if r.blur_width != 0.0 => Some(r),
                _ => None,
            })
            .collect();
        assert_eq!(shadows.len(), 1, "整帧只该有投影那一笔模糊矩形：{shadows:?}");
        let sh = shadows[0];
        assert_eq!(sh.rect, card.translate(vec2(0.0, 8.0)), "投影的落点不是「卡下移 8pt」（§5.1）");
        assert_eq!(sh.blur_width, 24.0, "投影的模糊不是 §5.1 那 24");
        assert_eq!(sh.fill, Color32::from_black_alpha(102), "投影不是黑 40%（255×0.4≈102）");
        assert_eq!(sh.corner_radius, egui::CornerRadius::same(12), "投影没收成 12 的圆角");

        for (color, r) in stroked(&out) {
            assert!(
                r.width() <= card.width() + 0.5 && r.height() <= card.height() + 0.5,
                "卡外面套了一圈空心圆角矩形（{r:?} vs {card:?}，描边 {color:?}）——那是假的投影"
            );
        }
    }

    /// §5.2 那句「标题 / 正文 / 按钮区之间**只靠间距分组，不画分隔线**」点名废掉两条线：
    /// 标题带下面那条下划线、卡脚上面那条上划线（两条换锚前都在）。
    /// 阈值取 `card.width() - 1.0` 而不是「任何横线」：卡**里面**的线是表自己的线——
    /// 推送那张表的框线横贯表宽 528（= 560 − 两道 16 内边距），它该活得好好的。
    /// 所以这条同时是校准：跑一遍推送卡，若把阈值降到 520 以下它就该红。
    #[test]
    fn the_card_groups_by_space_alone() {
        let no_full_width_line = |name: &str, out: &egui::FullOutput| {
            let card = card_back(out).expect("卡底没画出来").1;
            let full = card.width() - 1.0;
            for c in &out.shapes {
                if let egui::Shape::LineSegment { points, stroke } = &c.shape {
                    let (a, b) = (points[0], points[1]);
                    let spans = (b.x - a.x).abs() >= full;
                    let horizontal = (a.y - b.y).abs() < 0.01;
                    let inside = card.contains(a) && card.contains(b);
                    assert!(
                        !(horizontal && inside && spans),
                        "{name} 里那条横跨整张卡的分隔线没删掉（§5.2）：{a:?}→{b:?}，笔色 {:?}，卡 {card:?}",
                        stroke.color
                    );
                }
            }
        };
        for (name, i) in [("偏好卡", 10usize), ("提交卡", 0), ("新建分支卡", 4)] {
            let mut app = filled(3, &layout(PATCH, false));
            assert!(click_tool(&mut app, i), "「{name}」没开出来");
            no_full_width_line(name, &settled_frame(&mut app, 0.4));
        }
        let mut app = with_remotes();
        assert!(click_tool(&mut app, 2), "推送卡没开出来");
        no_full_width_line("推送卡", &settled_frame(&mut app, 0.4));
    }

    /// §5.2 卡片右上那枚 ×（幽灵图标按钮：不画底，hover 才出底）。
    /// 它是偏好卡**唯一**的退路——那张卡故意没有「取消」（开关当场就落，说「取消」是谎报），
    /// 所以这里按它一下必须**只关卡、不落地**。
    /// 字形先对着字体表查一次：卡打开着的那些帧不在 `every_rune_the_shell_paints_has_a_glyph`
    /// 的取景范围里（那条跑常态壳），不查就是没人管——`ARROW` 那个 `▾` 就是这么死的。
    /// 查的是 **`CLOSE_GLYPH` 自己第一个字**，不是判据里抄的那个 `×`：反向变异把常量换成
    /// `✕`（U+2715，实测这份字体链里**没有**）时，抄字面的那一版照样绿——这就是
    /// 「判据钉自己的字面、不钉被测那枚」那一类假绿（PROCESS 反向变异表 M11）。
    #[test]
    fn the_card_closes_from_the_x_in_its_title() {
        let ctx = egui::Context::default();
        style(&ctx);
        let mut app = filled(3, &layout(PATCH, false));
        assert!(click_tool(&mut app, 10), "偏好卡没开出来");
        // 字体表要到**第一遍 `run()` 之后**才装得上（context.rs:1387 那句 panic 就是这儿来的）；
        // 而字形要等**画过它的那一笔**跑过才进得了那本字体图集，所以这一帧必须开着卡。
        let mut probe = ctx.run_ui(raw_input(Vec::new()), |ui| app.shell(ui));
        let glyph = CLOSE_GLYPH.chars().next().expect("关闭那一枚的字面是空的");
        let has = ctx.fonts_mut(|f| f.has_glyph(&FontId::proportional(14.0), glyph));
        probe.textures_delta.clear();
        assert!(
            has,
            "字体链里没有「{CLOSE_GLYPH}」的字形 U+{:04X}",
            glyph as u32
        );
        assert!(
            !card_has_button(&mut app, "取消"),
            "偏好卡摆了一枚「取消」：开关是当场落的，那两个字谎报了能回退的部分"
        );
        assert!(card_has(&mut app, CLOSE_GLYPH), "标题带右端那枚 × 没画出来");
        let before = app.prefs();
        assert!(click_card(&mut app, CLOSE_GLYPH), "× 点不到");
        assert!(app.modal.is_none(), "按 × 卡没关");
        assert_eq!(app.prefs(), before, "按 × 顺带把某枚开关拨了：它应该只关卡");
        assert!(!app.busy, "按 × 起了一条动作");
    }

    /// §5.2 + §4.1 + §4.2 那三个数字**画出来**的样子：卡脚那条 52pt 带子、带子里两枚 28pt
    /// 高、圆角 6 的按钮（右对齐、间距 8），和正文里那格 30pt 高、圆角 6 的输入框。
    /// 一张新建分支卡同时有主输入格和两枚按钮，所以三档在一帧里问完。
    /// 顺带把**提交卡**的卡脚缝量一遍：那一格描述框高 = `MODAL_ROW_H × DESC_ROWS`（= 3 行），
    /// 加两枚勾、再加说明和主输入各一行 = 6 行。行距从 28 改成 32 时**只有比例没变**，
    /// `rows()` 记的那本账要是少算一行，卡就短一截、末行被卡脚压住；多算一行就空一截。
    /// 408 = 440 − 16 × 2（§5.1 标准档 + §5.2 内边距），不是抄 `card_rect` 的算式。
    #[test]
    fn the_card_footer_is_52pt_with_28pt_buttons() {
        assert_eq!(MODAL_FOOT_H, 52.0, "§5.2 底部按钮区高 52");
        assert_eq!((BTN_H, BTN_R), (28.0, 6.0), "§4.1 主按钮高 28、圆角 6");
        assert_eq!((FIELD_H, FIELD_R), (30.0, 6.0), "§4.2 输入框高 30、圆角 6");

        let mut app = filled(3, &layout(PATCH, false));
        assert!(click_tool(&mut app, 4), "新建分支卡没开出来");
        let out = settled_frame(&mut app, 0.4);
        let (_, card) = card_back(&out).expect("卡底没画出来");
        let (fill, _, btn) = foot_button(&out, card, "创建并切换").expect("卡脚上没有主按钮");
        assert!((btn.height() - 28.0).abs() < 0.01, "主按钮画出来不是 28pt 高（§4.1）");
        assert!(
            (btn.center().y - (card.max.y - 26.0)).abs() < 0.01,
            "主按钮不住在卡脚那条 52pt 带子的正中（§5.2：26 = 52 / 2）"
        );
        assert!(
            (btn.max.x - (card.max.x - 16.0)).abs() < 0.01,
            "主按钮没右对齐到 16pt 内边距（§5.2）"
        );
        let primary_r = rounded(&out)
            .into_iter()
            .find(|(_, r, _)| *r == btn)
            .map(|(_, _, c)| c)
            .expect("主按钮那格不在圆角矩形那一堆里");
        assert_eq!(primary_r, egui::CornerRadius::same(6), "主按钮圆角不是 6（§4.1）");
        assert_eq!(fill, Color32::from_rgb(0x09, 0x69, 0xDA), "主按钮不是实心蓝（§4.1）");
        let (_, _, cancel) = foot_button(&out, card, "取消").expect("卡脚上没有「取消」");
        assert!(
            ((btn.min.x - cancel.max.x).abs() - 8.0).abs() < 0.01,
            "两枚按钮之间的缝不是 §5.2 那 8pt：{}",
            btn.min.x - cancel.max.x
        );

        let fields = rounded(&out)
            .into_iter()
            .filter(|(_, r, _)| (r.height() - 30.0).abs() < 0.01 && r.width() > 100.0)
            .collect::<Vec<_>>();
        assert_eq!(fields.len(), 1, "卡里那一格 30pt 高的输入框画不出唯一一块：{fields:?}");
        let (fill, rect, radius) = &fields[0];
        assert_eq!(*fill, Color32::WHITE, "输入框底色不是白的（§4.2）");
        assert_eq!(*radius, egui::CornerRadius::same(6), "输入框圆角不是 6（§4.2）");
        assert!(
            (rect.width() - 408.0).abs() < 0.01,
            "输入框没铺满 440 档卡去掉两道 16 内边距的那一格：{}",
            rect.width()
        );

        // 提交卡那一摞最高的正文（说明 + 摘要 + 三行描述 + 两枚勾）也量一道卡脚缝。
        let mut app2 = filled(3, &layout(PATCH, false));
        assert!(click_tool(&mut app2, 0), "提交卡没开出来");
        let out2 = settled_frame(&mut app2, 0.4);
        let card2 = card_back(&out2).expect("提交卡底没画出来").1;
        let void = body_void(&out2, card2);
        assert!(
            void <= MODAL_GAP + 1.0,
            "提交卡卡脚前面空了 {void} pt：`Modal::rows` 那本账多算了。这道缝实测本来 9pt（末行下沿到\
             卡脚带子之间那道 `MODAL_GAP`），阈值因此取 13 而不是三条兄弟判据用的 `行距 + 缝 + 1 = 45`：\
             `rows()` 里凭空多算一行（+32）在 45 那一档照样绿，是反向变异实测出来的。\
             少算一行不在这儿拦：那一格描述框会被卡脚裁掉，本批没目视（见 PROCESS 同日「仍然没看到过的」）"
        );
    }

    /// §4.4 那排页签：容器 `BG_INSET`、圆角 **8**、高 **30**。
    /// 换锚前这里是裸色 `SEG_BG`（#f1f2f5，不在 §3.1 那张表里）配圆角 7、再被
    /// `shrink(1.0)` 收成 24——三处都没对着 spec。高 30 这一档现在由 `SEG_H` 传给三张卡。
    /// 用**添加仓库**那张问：它是 §4.4 点名的两处之一（另一处是偏好页签，同一枚 `seg_tabs`），
    /// 而且它的容器宽是 560 档的 528，和顶栏那排（内容宽 172）不会混。
    #[test]
    fn the_segmented_control_is_the_spec_inset_box() {
        assert_eq!(BG_INSET, Color32::from_rgb(0xF0, 0xF1, 0xF3), "§3.1 BG_INSET 那枚灰");
        let mut app = with_remotes();
        open_add_card(&mut app);
        let out = settled_frame(&mut app, 0.4);
        let card = card_back(&out).expect("卡底没画出来").1;
        let boxes = rounded(&out)
            .into_iter()
            .filter(|(_, r, _)| r.width() > 300.0 && r.height() >= 20.0 && r.height() <= 32.0)
            .filter(|(c, _, _)| *c == Color32::from_rgb(0xF0, 0xF1, 0xF3))
            .collect::<Vec<_>>();
        assert_eq!(boxes.len(), 1, "卡里那一排页签的灰槽画不出唯一一块：{boxes:?}");
        let (_, rect, radius) = &boxes[0];
        assert_eq!(*radius, egui::CornerRadius::same(8), "分段选择容器圆角不是 8（§4.4）");
        assert!((rect.height() - 30.0).abs() < 0.01, "分段选择容器不是 §4.4 那 30 高：{}", rect.height());
        assert!(
            (rect.width() - 528.0).abs() < 0.01,
            "容器没铺满 560 档去掉两道 16 内边距的那一格：{}",
            rect.width()
        );
        assert!(card.contains(rect.min) && card.contains(rect.max), "容器跑到卡外面了：{rect:?}");
    }

    /// 「关于」那一页念两条**事实**：书签里几本仓库、库文件在哪儿。数字按整串认，
    /// 少写一本多写本都会红；地址只认它真是个路径（尾巴上那个文件名）。
    #[test]
    fn the_about_page_states_two_facts() {
        let mut app = blank();
        assert!(click_tool(&mut app, 10));
        assert!(click_card(&mut app, "关于"), "页签里没有「关于」");
        let painted: Vec<String> = texts(&warm_frame(&mut app)).into_iter().map(|(s, _)| s).collect();
        // 一本书签都没有的壳，卡上就得写「0 本」——写成别的数（或者干脆漏掉这一行）都算这条红。
        assert!(painted.iter().any(|s| s == "书签里的仓库：0 本"), "书签数不是那一句：{painted:?}");
        assert!(
            painted.iter().any(|s| s.starts_with('/') && s.ends_with("gitx.db")),
            "关于那一页没念出库文件的路径：{painted:?}"
        );
    }

    /// 关掉「描述列显示远程分支那枚药丸」：这一帧里 `⤴origin/main` 就该没了（屏上真变了），
    /// 库里写的是字面 `"false"`（不是内存里改一改），而 `Prefs::load` 读回来要和屏上那份
    /// 一模一样（下次启动读得到同一个开关）。三段各管一种改坏。
    #[test]
    fn the_pill_switch_takes_the_pills_off_and_persists() {
        let db_file = temp_db("pill");
        let mut app = filled(3, &layout(PATCH, false));
        app.conn = Some(db::open(db_file.to_str().unwrap()).expect("临时库"));
        assert!(app.show_remote, "夹具默认就该是开着药丸的");
        assert!(click_tool(&mut app, 10));
        assert!(click_card(&mut app, "描述列显示远程分支那枚药丸"), "那枚开关没点到");
        frame(&mut app);
        let out = frame(&mut app);
        assert!(
            !texts(&out).iter().any(|(s, _)| s.contains("⤴origin/main")),
            "关掉之后药丸还画在描述列上"
        );
        assert!(!app.show_remote, "屏上没了但开关没拧");
        assert_eq!(
            db::get_setting(app.conn.as_ref().unwrap(), Prefs::KEY_REMOTE)
                .ok()
                .flatten()
                .as_deref(),
            Some("false"),
            "开关没落库"
        );
        assert_eq!(Prefs::load(app.conn.as_ref()), app.prefs(), "读回来的和屏上的不是同一份");
        let _ = std::fs::remove_file(&db_file);
    }

    /// 「界面语言」那一格是整个 i18n 唯一的入口，而文案表那两条判据（`the_english_shell_*`）
    /// 只证明**英文档画得出来**，不证明**拧得动**。这条管开关本身，五问：
    /// 点 English 档位变了 / 下一帧整屏换成英文（侧栏组标题、卡标题、那一格自己的标签），
    /// 旧的中文一个不剩 / **取数线程按当时语言烤好的那句 hunk 头也跟着换成英文**（换档要重取
    /// 一次快照，只重画外壳留下的是半截翻译）/ 库里落 `"en"` 且 `Prefs::load` 读回同一份 /
    /// 点「中文」换得回去。
    /// 用真仓库而不是夹具：夹具那一帧没有可重取的东西，而「重取」正是这条判据里唯一盯不住
    /// 「重画」的那一腿。差异区指到**已暂存**那一格：临时仓库在那儿有一条真改动，
    /// hunk 头由 `request` 的线程拼好端上来（`layout`），是这屏上唯一一处缓存下来的文案。
    #[test]
    fn the_language_segment_switches_the_whole_shell_and_persists() {
        let db_file = temp_db("lang");
        let (mut app, dir) = open_repo("lang-switch");
        app.conn = Some(db::open(db_file.to_str().unwrap()).expect("临时库"));
        assert_eq!(app.lang, gitx::lang::Lang::Zh, "夹具默认该是中文档");
        app.request(Target::Working { staged: true, path: None, untracked: false });
        pump(&mut app, |a| !a.diff.is_empty());
        let zh: Vec<String> = texts(&frame(&mut app)).into_iter().map(|(s, _)| s).collect();
        assert!(
            zh.iter().any(|s| s.starts_with("块 ")),
            "换档前差异区没有那句中文 hunk 头，后面「换成英文」那条就成了无本之木：{zh:?}"
        );
        assert!(click_tool(&mut app, 10), "设置那枚工具按钮没点到");
        assert!(click_card(&mut app, "English"), "「English」那一格没点到");
        assert_eq!(app.lang, gitx::lang::Lang::En, "点了 English 档位没拧");
        // 换语言会重开仓库（后台文案按新档重拼），等快照和差异都回来再量屏。
        pump(&mut app, |a| a.snap.is_some() && !a.busy);
        // 量屏必须走 `warm_frame`：卡画在 `Order::Foreground` 那层，全新 Context 的**第一遍**
        // 不画它（见 `warm` 那段），用 `frame()` 问会得到「卡上一个字都没有」这种假红。
        let out = warm_frame(&mut app);
        let ts: Vec<String> = texts(&out).into_iter().map(|(s, _)| s).collect();
        assert!(ts.iter().any(|s| s.contains("Working tree")), "侧栏还是中文：{ts:?}");
        assert!(ts.iter().any(|s| s.contains("Settings")), "卡标题没跟着重拼：{ts:?}");
        assert!(ts.iter().any(|s| s.contains("Language:")), "那一格自己的标签还是中文：{ts:?}");
        assert!(
            ts.iter().any(|s| s.starts_with("Hunk ")),
            "差异区那句 hunk 头还是中文——换档没重取，屏上留下一半英文一半中文：{ts:?}"
        );
        for zh in ["工作区", "设置", "界面语言", "块 "] {
            assert!(!ts.iter().any(|s| s.contains(zh)), "切完英文屏上还挂着「{zh}」：{ts:?}");
        }
        assert_eq!(
            db::get_setting(app.conn.as_ref().unwrap(), Prefs::KEY_LANG)
                .ok()
                .flatten()
                .as_deref(),
            Some("en"),
            "档位没落库"
        );
        assert_eq!(Prefs::load(app.conn.as_ref()), app.prefs(), "读回来的和屏上的不是同一份");
        // 换回中文：同一个入口必须双向，否则英文档是个只进不出的坑。
        assert!(click_card(&mut app, "中文"), "「中文」那一格没点到");
        assert_eq!(app.lang, gitx::lang::Lang::Zh, "点了中文档位没回来");
        pump(&mut app, |a| a.snap.is_some() && !a.busy);
        let back: Vec<String> = texts(&warm_frame(&mut app)).into_iter().map(|(s, _)| s).collect();
        assert!(back.iter().any(|s| s.contains("工作区")), "换回中文侧栏还是英文：{back:?}");
        assert!(!back.iter().any(|s| s.contains("Working tree")), "换回中文了，英文组标题还挂着");
        assert!(back.iter().any(|s| s.starts_with("块 ")), "换回中文，hunk 头却还是英文：{back:?}");
        let _ = std::fs::remove_file(&db_file);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// 「日志默认按层级顺序（而不是日期）」这条改的是**同一个** `topo`：屏上重排、筛选条那枚
    /// 按钮跟着换文案、库里落 `"true"`。它和弹出菜单那条路共用一份状态，不是第二套开关。
    #[test]
    fn the_topo_switch_resorts_and_persists() {
        let db_file = temp_db("topo");
        let (mut app, dir) = open_repo("topo-switch");
        app.conn = Some(db::open(db_file.to_str().unwrap()).expect("临时库"));
        assert!(!app.topo, "夹具默认该是日期序");
        assert!(filter_text(&mut app, date_order()).is_some(), "按钮上写的不是默认那一档");
        assert!(click_tool(&mut app, 10));
        assert!(click_card(&mut app, "日志默认按层级顺序"), "那枚开关没点到");
        assert!(app.topo, "点了开关没换排序");
        pump(&mut app, |a| a.snap.is_some());
        assert!(filter_text(&mut app, topo_order()).is_some(), "换了排序，按钮上还是旧那一项");
        assert_eq!(
            db::get_setting(app.conn.as_ref().unwrap(), Prefs::KEY_TOPO).ok().flatten().as_deref(),
            Some("true"),
            "开关没落库"
        );
        assert_eq!(Prefs::load(app.conn.as_ref()), app.prefs(), "读回来的和屏上的不是同一份");
        let _ = std::fs::remove_file(&db_file);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// 「启动时重新打开上一次的仓库」这条改的是**下一次**启动读不读那格 `gitx_last_repo`：
    /// 屏上这一帧看不见变化，所以判据问到两头 —— 拧完 `app.restore_last` 是新的，
    /// `Prefs::load` 读回来也是新的（`Gitx::new` 走的就是这一个函数）。
    #[test]
    fn the_restore_last_switch_is_read_back_at_startup() {
        let db_file = temp_db("restore");
        let mut app = filled(3, &layout(PATCH, false));
        app.conn = Some(db::open(db_file.to_str().unwrap()).expect("临时库"));
        assert!(app.restore_last, "夹具默认该是开着「重新打开上一次」的");
        assert!(click_tool(&mut app, 10));
        assert!(click_card(&mut app, "启动时重新打开上一次的仓库"), "那枚开关没点到");
        assert!(!app.restore_last, "点了开关没拧");
        assert_eq!(Prefs::load(app.conn.as_ref()).restore_last, false, "下次启动读回来还是开的");
        assert_eq!(Prefs::load(app.conn.as_ref()), app.prefs(), "三份开关没一起落库");
        let _ = std::fs::remove_file(&db_file);
    }

    /// 「完成」和 Enter 都只干一件事：**关卡**，不发任何动作（偏好卡的开关当场就落了，
    /// 没有「主动作」这回事）。两条各测一次，因为这条通路真的有两个入口。
    #[test]
    fn the_settings_card_closes_without_firing_anything() {
        let mut app = filled(3, &layout(PATCH, false));
        assert!(click_tool(&mut app, 10));
        assert!(card_has_button(&mut app, "完成"), "偏好卡的主按钮不是「完成」");
        assert!(!card_has_button(&mut app, "取消"), "开关当场就落了，不该谎称能取消");
        assert!(click_card_button(&mut app, "完成"));
        assert!(app.modal.is_none(), "按「完成」没关卡");
        assert!(!app.busy, "「完成」发了一条 git 动作");
        assert!(app.note.is_none(), "「完成」报了 note：{:?}", app.note);

        assert!(click_tool(&mut app, 10));
        press(&mut app, egui::Key::Enter);
        assert!(app.modal.is_none(), "Enter 没关卡");
        assert!(!app.busy, "Enter 发了一条 git 动作");
    }

    // ------------------------------------------------------- 推送卡 / 拉取卡（#38 #43）
    //
    // 这两张卡上每一格的坐标都是从本机 nib 实例化后读 frame 量出来的（常量在 theme.rs，
    // 方法见 docs/PROCESS.md）。所以下面量尺寸的几条钉的是**字面数字**，不引用那两个常量——
    // 引用常量等于让被测对象自己出尺子（反向变异表里记了这一条）。

    /// 推送/拉取两张卡要的夹具：两条本地分支（`main` 有上游、`feature/x` 没有）、
    /// 两条远端（`origin` 上两个跟踪指针、`fork` 上一个只在它那儿存在的分支）。
    /// `filled` 那一份没有远端，两张卡根本开不出来。
    fn with_remotes() -> Gitx {
        let mut app = filled(3, &layout(PATCH, false));
        let (oid0, oid1) = {
            let s = app.snap.as_ref().unwrap();
            (s.commits[0].id.clone(), s.commits[1].id.clone())
        };
        let s = app.snap.as_mut().unwrap();
        s.remotes = vec![
            Remote {
                name: "origin".to_owned(),
                url: "/tmp/gate-upstream.git".to_owned(),
                push_url: None,
            },
            Remote {
                name: "fork".to_owned(),
                url: "/tmp/gate-fork.git".to_owned(),
                push_url: Some("/tmp/gate-fork-push.git".to_owned()),
            },
        ];
        s.branches.push(Branch {
            name: "feature/x".to_owned(),
            is_current: false,
            upstream: None,
            ahead: 0,
            behind: 1,
            target: oid1.clone(),
        });
        // 这两条专为一件事：让五档「推送行为」**两两不同**。只有 `main`（上游同名）
        // 和 `feature/x`（没上游）的话，上流/简单/当前三档算出来的勾选一模一样，
        // 判据就杀不死「把简单写成 upstream.is_some()」这一类变异。
        s.branches.push(Branch {
            name: "tricky".to_owned(),
            is_current: false,
            upstream: Some("origin/other".to_owned()),
            ahead: 0,
            behind: 0,
            target: oid1.clone(),
        });
        s.branches.push(Branch {
            name: "docs".to_owned(),
            is_current: false,
            upstream: Some("origin/docs".to_owned()),
            ahead: 0,
            behind: 0,
            target: oid1.clone(),
        });
        s.remote_refs.extend([
            RemoteRef { name: "origin/feature/x".to_owned(), target: oid1 },
            RemoteRef { name: "fork/only-on-fork".to_owned(), target: oid0 },
        ]);
        app
    }

    /// 卡上那张表现在的样子：`(本地分支, 勾了没, 跟踪勾了没, 远端那一侧叫什么)`。
    /// 读的是**卡自己那份数据**（不是 `PushBehavior::picks`）——判据里再调一次 `picks`
    /// 就成了用被测对象量被测对象。
    fn push_rows(app: &Gitx) -> Vec<(String, bool, bool, String)> {
        let m = app.modal.as_ref().expect("判据要在卡上读表，可这会儿没有打开的卡");
        match &m.form {
            Form::Push { rows, .. } => rows
                .iter()
                .map(|r| (r.local.clone(), r.picked, r.track, r.remote_name.clone()))
                .collect(),
            _ => panic!("打开的不是推送卡"),
        }
    }

    /// 推送卡表格第 `i` 行**最左那一格方框**的落点。坐标按 `push_card` 那一套常量算，
    /// 用途只有一个：端到端那条判据要真的用鼠标点掉某一行，而不是直接改字段。
    fn push_row_box(card: Rect, i: usize) -> Pos2 {
        let top = pos2(card.min.x, card.min.y + MODAL_TITLE_H);
        let x = top.x + PUSH_TABLE_X + PUSH_COL_PICK / 2.0;
        let y = top.y + PUSH_TABLE_TOP + PUSH_HEAD_H + PUSH_ROW_H * i as f32 + PUSH_ROW_H / 2.0;
        pos2(x, y)
    }

    /// 在卡上某个坐标按一次（按下+松手）。和 `click_card` 同一条通路，只是这一格没有文字可找。
    fn click_card_at(app: &mut Gitx, at: Pos2) {
        let ctx = warm(app);
        click_at(&ctx, app, at);
    }

    /// 这一帧画出来的、整串等于 `word` 的文字单元有几个。
    fn word_count(out: &egui::FullOutput, word: &str) -> usize {
        out.shapes
            .iter()
            .filter(|c| matches!(&c.shape, egui::Shape::Text(t) if t.galley.text() == word))
            .count()
    }

    /// 卡上那枚弹出按钮点开之后，菜单里**有没有** `item` 这一项。
    /// 只能问增量：分支名在侧栏和日志行上也画（「origin 那一列里有没有 feature/x」光看
    /// 「这一帧有没有这个字」永远是真，白测）。所以数两次——没点开时几个、点开之后几个，
    /// 变多了才算菜单里有。
    fn menu_shows(app: &mut Gitx, trigger: &str, item: &str) -> bool {
        let before = warm_frame(app);
        let n0 = word_count(&before, item);
        let ctx = warm(app);
        let Some(at) = locate_card(&ctx, app, trigger, false, false) else {
            panic!("卡上没有那枚弹出按钮：{trigger}");
        };
        click_at(&ctx, app, at);
        let mut out = ctx.run_ui(raw_input(Vec::new()), |ui| app.shell(ui));
        let n1 = word_count(&out, item);
        out.textures_delta.clear();
        n1 > n0
    }

    /// 点开弹出按钮再点菜单里那一项（真鼠标两下，不是直接改表单字段）。
    /// 菜单画在最上层，同名的那一项在 shapes 里排在最后，所以从**后**往前找。
    fn click_menu_item(app: &mut Gitx, trigger: &str, item: &str) {
        let ctx = warm(app);
        let at = locate_card(&ctx, app, trigger, false, false)
            .unwrap_or_else(|| panic!("卡上没有那枚弹出按钮：{trigger}"));
        click_at(&ctx, app, at);
        let mut out = ctx.run_ui(raw_input(Vec::new()), |ui| app.shell(ui));
        let spot = out
            .shapes
            .iter()
            .rev()
            .find_map(|c| match &c.shape {
                egui::Shape::Text(t) if t.galley.text() == item => {
                    Some(t.galley.rect.translate(t.pos.to_vec2()).center())
                }
                _ => None,
            });
        out.textures_delta.clear();
        let Some(spot) = spot else { panic!("菜单里没有那一项：{item}") };
        click_at(&ctx, app, spot);
    }

    /// 推送卡的高**跟着分支那几行走**，不是照 `GitPushSheet.nib` 那张 650×271 的空窗口摆
    /// （那套坐标是给一张空窗口排的，行少的时候底下全是空白——2026-10-24 目视那一轮报的就是它）。
    /// 三段各挡一种回退：
    ///  · 帧里那块白底 == `card_rect` 算出来的那一格 → 挡「画的一方和量的一方分家」；
    ///  · 表里少两行，卡恰好矮两行的距离 → 挡「高不看行数」（写成常量、或 `push_body_h` 里漏了 `n`）；
    ///  · 卡脚前面那道空白 ≤ 一行 + 一道缝 → 挡「按空窗口的尺寸摆着」。
    #[test]
    fn the_push_card_is_as_tall_as_its_branches() {
        let mut app = with_remotes();
        assert!(click_tool(&mut app, 2), "工具条上没有「推送」那枚");
        let out = settled_frame(&mut app, 0.4);
        let (fill, card) = card_back(&out).expect("推送卡的卡底没画出来");
        assert_eq!(fill, Color32::WHITE, "卡底不是白的：{fill:?}");
        let computed = card_rect(
            app.modal.as_ref().expect("卡没打开"),
            Rect::from_min_size(pos2(0.0, 0.0), vec2(WIN_W, WIN_H)),
        );
        assert_eq!(card, computed, "帧里那块白底和布局算出来的那一格不一致");
        assert!(
            card.min.x >= 0.0 && card.min.y >= 0.0 && card.max.x <= WIN_W && card.max.y <= WIN_H,
            "推送卡溢出默认窗口了：{card:?}，窗口 {WIN_W}×{WIN_H}"
        );
        let void = body_void(&out, card);
        assert!(
            void <= MODAL_ROW_H + MODAL_GAP + 1.0,
            "卡脚前面空了 {void} pt：分支只有四行，卡却按一张空窗口的尺寸摆着"
        );
        // 夹具是四条分支，砍掉两条 → 卡应当恰好矮 `2 * PUSH_ROW_H`。
        let four = card.height();
        if let Some(m) = app.modal.as_mut() {
            if let Form::Push { rows, .. } = &mut m.form {
                rows.truncate(2);
            }
        }
        let two = card_back(&settled_frame(&mut app, 0.4))
            .expect("改成两行之后卡底没了")
            .1
            .height();
        assert_eq!(
            four - two,
            2.0 * PUSH_ROW_H,
            "卡的高和分支那几行不搭：少两行只矮了 {:.1} pt",
            four - two
        );
    }

    /// 表里每一条本地分支都得有一行，且**远端那一侧预先填的是同名**——不同名就得由人改，
    /// 预先替你改成一个猜的名字等于替你决定远端上多出一条分支。
    /// URL 那一格念的是 `push_url`（没有才退回 `url`）：推和拉走的可能不是同一个地址，
    /// 卡上要说的是「推到哪儿」。
    #[test]
    fn the_push_card_shows_every_local_branch_and_where_it_would_land() {
        let mut app = with_remotes();
        assert!(click_tool(&mut app, 2));
        for word in [
            "推送到仓库：",
            "要推送的分支",
            "本地分支",
            "远程分支",
            "跟踪？",
            "全选",
            "推送所有标签",
            "强制推送",
            "main",
            "feature/x",
            "tricky",
            "docs",
        ] {
            assert!(card_has(&mut app, word), "推送卡上少了这一格：{word}");
        }
        let rows = push_rows(&app);
        assert_eq!(
            rows.iter().map(|(l, _, _, r)| (l.as_str(), r.as_str())).collect::<Vec<_>>(),
            vec![("main", "main"), ("feature/x", "feature/x"), ("tricky", "tricky"), ("docs", "docs")],
            "表里每一行的远端那一侧不是预先同名"
        );
        // 「跟踪？」= 这条**还没有**上游。已有上游的三条不该带着勾开出来。
        assert_eq!(
            rows.iter().map(|(_, _, t, _)| *t).collect::<Vec<bool>>(),
            vec![false, true, false, false],
            "「跟踪？」那一列的初值不是「这条还没有上游」"
        );
        // 夹具里 `origin` 没有 push_url、`fork` 有：卡片跟着远端那一格换 URL。
        assert!(card_has(&mut app, "/tmp/gate-upstream.git"), "选 origin 时 URL 那格没念对");
        assert!(!card_has(&mut app, "/tmp/gate-fork-push.git"), "没选 fork 却画了它的 push_url");
        app.allow_force = false;
        assert!(
            !card_has(&mut app, "强制推送"),
            "偏好里关了「允许强制推送」，卡上那枚勾还摆着"
        );
    }

    /// 五档预先勾哪几条。这一档**不改 git 的实参**（卡上的推送一律带明确 refspec，
    /// 而带 refspec 的 `git push` 完全无视 `push.default`），它唯一的可见后果就在这儿。
    /// 四条分支（`main` 上游同名 / `feature/x` 没上游 / `tricky` 上游不同名 / `docs` 上游同名
    /// 但不是当前那条）是特意凑的：五档的勾选结果**两两不同**，少一条就有两档互相顶包。
    #[test]
    fn the_push_behavior_pref_picks_which_rows_start_checked() {
        for (behavior, expect) in [
            (PushBehavior::Nothing, vec![false, false, false, false]),
            (PushBehavior::Matching, vec![true, true, true, true]),
            (PushBehavior::Upstream, vec![true, false, true, true]),
            (PushBehavior::Simple, vec![true, false, false, true]),
            (PushBehavior::Current, vec![true, false, false, false]),
        ] {
            let mut app = with_remotes();
            app.push_behavior = behavior;
            assert!(click_tool(&mut app, 2), "{behavior:?} 那档开不出推送卡");
            let got: Vec<bool> = push_rows(&app).into_iter().map(|(_, p, _, _)| p).collect();
            assert_eq!(got, expect, "{behavior:?} 那档预先勾错了");
        }
    }

    /// 一条都没勾、也没勾标签 → 主按钮按下去**什么都没发生**（卡留着、不起线程）；
    /// 「全选」勾满之后同一次按才把卡交出去。两半都要：只有前半会放行「永远按不动」，
    /// 只有后半会放行「一条没勾也去跑 git」。
    #[test]
    fn the_push_card_only_fires_when_something_is_picked() {
        let mut app = with_remotes();
        app.push_behavior = PushBehavior::Nothing;
        assert!(click_tool(&mut app, 2));
        assert!(click_card_button(&mut app, "推送"), "卡脚上没有「推送」那枚");
        assert!(app.modal.is_some(), "一条都没勾还是把卡关掉了");
        assert!(!app.busy, "一条都没勾却起了 git 线程");
        assert!(click_card(&mut app, "全选"), "「全选」没点到");
        assert!(push_rows(&app).iter().all(|(_, p, _, _)| *p), "「全选」之后还有行没勾上");
        assert!(click_card_button(&mut app, "推送"));
        assert!(app.modal.is_none(), "勾满了按「推送」没把卡交出去");
        assert!(app.busy, "卡交出去了但没有动作在路上");
    }

    /// 表格第 0 行那一格方框点一下就把那一条取消——这是「只推勾着的那几条」唯一的手工入口。
    /// 用坐标而不是文字：方框没有文字可找（和文件表那几条同一套）。
    #[test]
    fn clicking_a_push_row_box_unchecks_only_that_row() {
        let mut app = with_remotes();
        assert!(click_tool(&mut app, 2));
        let card = card_now(&app);
        click_card_at(&mut app, push_row_box(card, 0));
        let rows = push_rows(&app);
        assert_eq!(rows[0].1, false, "点掉第 0 行的方框没生效");
        assert_eq!(rows[1].1, true, "把没点的那一行也一起取消了");
        assert!(
            rows[2..].iter().all(|(_, p, _, _)| *p),
            "点一行却把后面的行一起带走了"
        );
    }

    /// 卡脚那一条带子里，**包住**「{label}」那块文字的最小圆角矩形：底色、描边色、那一格。
    /// 问帧里的形状而不是问常量，是因为「主按钮和取消一眼分不分得开」只有画出来才算数。
    /// 底色取**有底的那一笔**（`rect_filled`），描边再按同一格去别处找（`rect_stroke` 是单独一笔，
    /// 空心那枚的 `fill` 是透明的）——不按两笔分开问，「取消」那圈灰边就永远读不到。
    /// 找不到返回 `None`：偏好卡**故意没有**「取消」那一枚（开关当场就落了，说「取消」是谎报）。
    fn foot_button(out: &egui::FullOutput, card: Rect, label: &str) -> Option<(Color32, Color32, Rect)> {
        let band = (card.max.y - MODAL_FOOT_H)..=card.max.y;
        let g = out
            .shapes
            .iter()
            .filter_map(|c| match &c.shape {
                egui::Shape::Text(t) => {
                    Some((t.galley.text().to_owned(), t.galley.rect.translate(t.pos.to_vec2())))
                }
                _ => None,
            })
            .find(|(text, r)| text == label && band.contains(&r.center().y))
            .map(|(_, r)| r)?;
        let mut found: Vec<&egui::epaint::RectShape> = Vec::new();
        for c in &out.shapes {
            let mut leg = Vec::new();
            collect_rects(&c.shape, c.clip_rect, &mut leg);
            found.extend(leg.into_iter().map(|(r, _)| r));
        }
        let inside = found
            .iter()
            .filter(|r| r.corner_radius != egui::CornerRadius::ZERO && r.rect.contains(g.center()))
            .collect::<Vec<_>>();
        let btn = *inside
            .iter()
            .filter(|r| r.fill != Color32::TRANSPARENT)
            .min_by_key(|r| (r.rect.width() * r.rect.height()) as i64)?;
        let edge = inside
            .iter()
            .filter(|r| r.rect == btn.rect && r.stroke.color != Color32::TRANSPARENT)
            .map(|r| r.stroke.color)
            .next()
            .unwrap_or(Color32::TRANSPARENT);
        Some((btn.fill, edge, btn.rect))
    }

    /// 主按钮和「取消」得**一眼分得开**。目视那一轮（2026-10-24，用户：「提交、推送、设置窗口都好丑」）
    /// 里两张卡脚都是两枚白底灰边的按钮，最右边那枚一点就动 git，看着和「取消」一模一样。
    /// 三档各挡一种回退：主按钮填主题蓝（都退回白底就红这儿）、取消是白底 + 灰边、
    /// 主按钮上的字是白的（填了蓝却忘了改字色，那四个字就读不出来）。
    /// 偏好卡故意没有「取消」，所以那一枚只在前两张卡上问。
    #[test]
    fn the_primary_button_is_the_filled_one() {
        for (tool, word, has_cancel) in [(1usize, "拉取", true), (2, "推送", true), (10, "完成", false)] {
            let mut app = with_remotes();
            assert!(click_tool(&mut app, tool), "工具条上没有第 {tool} 枚");
            let out = settled_frame(&mut app, 0.4);
            let card = card_back(&out).expect("卡底没画出来").1;
            let (fill, edge, btn) =
                foot_button(&out, card, word).unwrap_or_else(|| panic!("卡脚上没有「{word}」那枚实心按钮"));
            assert_eq!(fill, ACCENT, "{word} 卡的主按钮没填成主题蓝：{fill:?}");
            assert_eq!(
                edge,
                Color32::TRANSPARENT,
                "{word} 卡的主按钮是实心一块，不该再描一圈：{edge:?}"
            );
            assert!(
                card.contains(btn.min) && card.contains(btn.max),
                "{word} 卡的主按钮跑到卡外了：{btn:?}，卡 {card:?}"
            );
            let band = (card.max.y - MODAL_FOOT_H)..=card.max.y;
            assert_eq!(
                text_color(&out, word, band),
                Color32::WHITE,
                "{word} 那枚填了蓝、字却还是深色"
            );
            if !has_cancel {
                continue;
            }
            let (cfill, cedge, cancel) = foot_button(&out, card, "取消").expect("卡脚上没有「取消」那枚");
            assert_eq!(cfill, Color32::WHITE, "「取消」不是白底：{cfill:?}");
            assert_eq!(cedge, BORDER_STRONG, "「取消」那圈灰边没画上：{cedge:?}");
            assert!(
                cancel.max.x < btn.min.x,
                "「取消」跑到主按钮右边去了：{cancel:?} vs {btn:?}"
            );
        }
    }

    /// 卡上那几枚勾的**格子**是方的、边长就是 `CHK_CARD`。
    /// 这条钉的是目视那一轮里最难看的一处：全局 `spacing.interact_size.y` 是日志行高 26，
    /// egui 的 checkbox 把格子的高度取 `max(icon_width, interact_size.y)`，于是卡上每一枚
    /// 都是一块 18×26 的竖长条（用户原话「好丑」的那一档）。`check_row` 在**卡那一层**的
    /// scope 里把这三档都压回 18，主窗口的行高一处都不碰。
    /// 两张卡各量一枚：`pref_switch` 和 `modal_switch` 是两条出口，只验一半就放行另一半。
    #[test]
    fn the_card_checkboxes_are_small_squares() {
        for (tool, label) in [(10usize, "启动时重新打开上一次的仓库"), (2, "推送所有标签")] {
            let mut app = with_remotes();
            assert!(click_tool(&mut app, tool), "工具条上没有第 {tool} 枚");
            let out = settled_frame(&mut app, 0.4);
            let card = card_back(&out).expect("卡底没画出来").1;
            let band = card.min.y..=card.max.y;
            let text = text_rect(&out, label, band.clone());
            let mut found: Vec<(&egui::epaint::RectShape, Rect)> = Vec::new();
            for c in &out.shapes {
                collect_rects(&c.shape, c.clip_rect, &mut found);
            }
            let box_rect = found
                .into_iter()
                .map(|(r, _)| r.rect)
                // 贴着那行文字左缘的那一枚小方块（`icon_spacing` 是 6pt 的缝）。
                .find(|q| {
                    q.width() < 30.0
                        && q.max.x <= text.min.x
                        && text.min.x - q.max.x < 12.0
                        && (q.center().y - text.center().y).abs() < q.height()
                })
                .unwrap_or_else(|| panic!("「{label}」左边那一格勾没画出来"));
            assert!(
                (box_rect.width() - CHK_CARD).abs() <= 1.0 && (box_rect.height() - CHK_CARD).abs() <= 1.0,
                "「{label}」那枚勾是 {:?}，不是 {CHK_CARD} 见方",
                (box_rect.width(), box_rect.height())
            );
        }
    }

    /// 拉取卡同一条规矩：高按「四行 + 选项那只框」算，不照 `GitPullSheet.nib` 那张 614×299 摆。
    /// 这张卡的行数是定的，所以挡「按空窗口摆」的正是最后那道空白：老尺寸底下会多出 58 pt，
    /// 一档预算（一行 + 一道缝）拦得住。
    #[test]
    fn the_pull_card_is_as_tall_as_its_rows() {
        let mut app = with_remotes();
        assert!(click_tool(&mut app, 1), "工具条上没有「拉取」那枚");
        let out = settled_frame(&mut app, 0.4);
        let (fill, card) = card_back(&out).expect("拉取卡的卡底没画出来");
        assert_eq!(fill, Color32::WHITE, "卡底不是白的：{fill:?}");
        let computed = card_rect(
            app.modal.as_ref().expect("卡没打开"),
            Rect::from_min_size(pos2(0.0, 0.0), vec2(WIN_W, WIN_H)),
        );
        assert_eq!(card, computed, "帧里那块白底和布局算出来的那一格不一致");
        assert!(
            card.min.x >= 0.0 && card.min.y >= 0.0 && card.max.x <= WIN_W && card.max.y <= WIN_H,
            "拉取卡溢出默认窗口了：{card:?}，窗口 {WIN_W}×{WIN_H}"
        );
        let void = body_void(&out, card);
        assert!(
            void <= MODAL_ROW_H + MODAL_GAP + 1.0,
            "卡脚前面空了 {void} pt：选项只有三行，卡却按一张空窗口的尺寸摆着"
        );
    }

    /// 「选项」那只框里三枚勾**逐字**取自 nib（第四句「立即提交合并的改动」是 git 的默认行为，
    /// 摆了看不出区别，所以那一格留空 —— 位置留着，控件不摆）。
    #[test]
    fn the_pull_card_shows_the_three_rows_and_the_options() {
        let mut app = with_remotes();
        assert!(click_tool(&mut app, 1));
        for word in [
            "从仓库拉取：",
            "要拉取的远程分支：",
            "拉取到本地分支：",
            "刷新",
            "选项",
            "包括被合并提交的信息内容",
            "无论是否可以快进更新都创建新的提交",
            "用变基代替合并 (警告：请确保您还没有推送您的变更)",
        ] {
            assert!(card_has(&mut app, word), "拉取卡上少了这一格：{word}");
        }
        // 当前分支 `main` 的上游是 `origin/main` → 远端那格念 origin，远程分支那格念 main，
        // 本地那格就是当前分支。这三格是卡的初值，不是 git 的参数。
        assert!(card_has(&mut app, "origin ▼"), "远端那一格没落在当前分支的上游上");
        assert!(card_has(&mut app, "/tmp/gate-upstream.git"), "URL 那格没念所选远端");
    }

    /// 拉取卡上那三格此刻写着什么：`(远端, 远程分支, 拉到哪条本地分支)`。
    fn pull_fields(app: &Gitx) -> (String, String, String) {
        let m = app.modal.as_ref().expect("判据要读拉取卡，可这会儿没有打开的卡");
        match &m.form {
            Form::Pull { remote, branch, into, .. } => {
                (remote.clone(), branch.clone(), into.clone())
            }
            _ => panic!("打开的不是拉取卡"),
        }
    }

    /// 远程分支那一列**只列所选远端**：`fork/only-on-fork` 在选 origin 时不许出现，
    /// 把远端换成 fork 之后它才出现、origin 那两条反而没了。
    /// 换远端走的是**真鼠标**（点开那枚弹出按钮、点菜单里那一项），不是直接改表单字段——
    /// 直接改字段就测不到 `cell_popup` 那一层，而那正是这一格唯一的手。
    #[test]
    fn the_pull_card_lists_only_the_selected_remote() {
        let mut app = with_remotes();
        assert!(click_tool(&mut app, 1));
        assert!(menu_shows(&mut app, "main ▼", "feature/x"), "选了 origin，那一列里却没有 origin/feature/x");
        assert!(!menu_shows(&mut app, "main ▼", "only-on-fork"), "origin 那一列里混进了 fork 的分支");

        click_menu_item(&mut app, "origin ▼", "fork");
        assert_eq!(pull_fields(&app).0, "fork", "点了菜单里的 fork，卡上远端那一格没换");
        assert!(menu_shows(&mut app, "main ▼", "only-on-fork"), "换成 fork 后那一列没跟上");
        assert!(!menu_shows(&mut app, "main ▼", "feature/x"), "fork 那一列里还留着 origin 的分支");
        // 拉取念的是 `url`，推送才念 `push_url`——夹具里 fork 这两条不一样，正好分得开。
        assert!(card_has(&mut app, "/tmp/gate-fork.git"), "换成 fork 后 URL 那格没跟着换");
    }

    /// 推送卡那三格旗标：`(远端, 强制, 推送所有标签)`。
    fn push_flags(app: &Gitx) -> (String, bool, bool) {
        let m = app.modal.as_ref().expect("判据要读推送卡，可这会儿没有打开的卡");
        match &m.form {
            Form::Push { remote, force, tags, .. } => (remote.clone(), *force, *tags),
            _ => panic!("打开的不是推送卡"),
        }
    }

    /// 往卡上某个坐标那一格**重写**（先点它拿焦点、⌘A 全选，再喂 `Event::Text`）。
    /// 全选那一步不能省：真用户改一个已有的名字就是先选中再打，光点一下是接在后面追加。
    fn retype_at_card(app: &mut Gitx, at: Pos2, text: &str) {
        let ctx = warm(app);
        click_at(&ctx, app, at);
        let a = |pressed: bool| egui::Event::Key {
            key: egui::Key::A,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: egui::Modifiers::COMMAND,
        };
        let mods = |m: egui::Modifiers| egui::Event::ModifiersChanged(m);
        for events in [
            vec![egui::Event::PointerMoved(at), mods(egui::Modifiers::COMMAND), a(true)],
            vec![a(false), mods(egui::Modifiers::NONE)],
            vec![egui::Event::PointerMoved(at), egui::Event::Text(text.to_owned())],
        ] {
            ctx.run_ui(raw_input(events), |ui| app.shell(ui)).textures_delta.clear();
        }
    }

    /// 表格第 `i` 行**「远程分支」那一格**的中心——那一格是可编辑的 `TextEdit`。
    fn push_remote_cell(card: Rect, i: usize) -> Pos2 {
        let top = pos2(card.min.x, card.min.y + MODAL_TITLE_H);
        let x = top.x + PUSH_TABLE_X + PUSH_COL_PICK + PUSH_COL_LOCAL + PUSH_COL_REMOTE / 2.0;
        let y = top.y + PUSH_TABLE_TOP + PUSH_HEAD_H + PUSH_ROW_H * i as f32 + PUSH_ROW_H / 2.0;
        pos2(x, y)
    }

    /// 偏好卡「推送与拉取」那一页改的五条，推送卡**当场**就该读得到；闸关掉之后那枚勾
    /// 摆都不摆。远端那一格的落点也在这条里问：当前分支没有上游时它读偏好，
    /// 偏好也没设就**留空、主按钮按不动**——宁可让人挑，不替他猜 `origin`。
    #[test]
    fn the_push_preferences_change_what_the_push_card_starts_with() {
        let db_file = temp_db("push-prefs");
        let mut app = with_remotes();
        app.conn = Some(db::open(db_file.to_str().unwrap()).expect("临时库"));
        // 把「当前分支」换成 `feature/x`——它没有上游，这时「默认远端」才说了算。
        {
            let s = app.snap.as_mut().unwrap();
            s.branches[0].is_current = false;
            s.branches[1].is_current = true;
        }
        assert!(click_tool(&mut app, 2), "没有上游也该开得出推送卡");
        assert_eq!(push_flags(&app).0, "", "当前分支没上游、偏好也没设默认远端时，那一格该留空");
        assert!(click_card_button(&mut app, "推送"));
        assert!(app.modal.is_some(), "远端那一格空着还把卡交出去了（等于替你猜远端）");
        press(&mut app, egui::Key::Escape);

        assert!(click_tool(&mut app, 10));
        assert!(click_card(&mut app, "推送与拉取"), "偏好卡上没有「推送与拉取」那一页");
        click_menu_item(&mut app, "（没有） ▼", "fork");
        assert!(click_card(&mut app, "允许强制推送"), "那枚闸没点到");
        assert!(click_card(&mut app, "推送所有标签"), "那枚勾没点到");
        assert!(!app.allow_force, "点了闸但 app.allow_force 没拧");
        assert!(app.push_tags, "点了「推送所有标签」但没拧");
        assert_eq!(app.default_remote, "fork", "默认远端没落到界面上");
        // 「推送时」那一档换的是表里预先勾上哪几条（不是 git 的实参，见 `PushBehavior` 那段），
        // 所以这一条必须在**重开的卡**上问，光读 `app.push_behavior` 只验到弹出一半。
        click_menu_item(&mut app, "匹配 ▼", "当前");
        assert_eq!(app.push_behavior, PushBehavior::Current, "点了「当前」那一档，app 没跟上");
        // 那一格得把选中的这一档**念回来**：`label()` 走的是 `index()`，落库走的是 `key()`，
        // 两条路各写各的，只读字段的话「显示成简单、存成 current」这种错看不出来。
        assert!(card_has(&mut app, "当前 ▼"), "选了「当前」，那一格没念回这一档");
        assert_eq!(Prefs::load(app.conn.as_ref()), app.prefs(), "五条没一起落库");
        assert!(click_card_button(&mut app, "完成"));

        assert!(click_tool(&mut app, 2));
        let (remote, force, tags) = push_flags(&app);
        assert_eq!(remote, "fork", "默认远端没成为卡上那一格的初值");
        assert!(!force, "「强制推送」不该带着勾开出来");
        assert!(tags, "「推送所有标签」那枚初值没读到偏好");
        assert_eq!(
            push_rows(&app).iter().map(|(_, p, _, _)| *p).collect::<Vec<bool>>(),
            vec![false, true, false, false],
            "偏好选了「当前」，重开的推送卡却勾了别的几条（这会儿当前是 feature/x）"
        );
        assert!(!card_has(&mut app, "强制推送"), "闸关了，卡上那枚勾还摆着");
        assert!(card_has(&mut app, "/tmp/gate-fork-push.git"), "推送卡该念 fork 的 push_url");
        let _ = std::fs::remove_file(&db_file);
    }

    /// 端到端：真仓库 + 真裸仓库当远端。表里**取消勾选**的那条不许推上去，勾着的按
    /// 卡上「远程分支」那一格的名字推上去（refspec），没上游的那条推完把上游记下来。
    /// 这三件事全在远端那头的 ref 上验，不看 app 自己的说法。
    #[test]
    fn the_push_card_sends_only_the_checked_rows_under_the_names_it_shows() {
        let dir = scratch_repo("card-push");
        let bare = std::env::temp_dir().join(format!("gitx-bare-push-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&bare);
        std::fs::create_dir_all(&bare).expect("造裸仓库目录");
        git_in(&bare, &["init", "-q", "--bare", "."]);
        git_in(&dir, &["remote", "add", "origin", bare.to_str().unwrap()]);
        git_in(&dir, &["push", "-q", "-u", "origin", "main"]);
        // 本地再多一条（不推）、再长一条没有上游的分支：卡上那两条正是「勾掉的」和「要推的」。
        git_in(&dir, &["commit", "-q", "--allow-empty", "-m", "这条不该推上去"]);
        git_in(&dir, &["branch", "feature/x"]);
        let mut app = blank();
        app.open(dir.to_str().unwrap());
        pump(&mut app, |a| a.snap.is_some());

        assert!(click_tool(&mut app, 2), "真仓库开不出推送卡");
        let card = card_now(&app);
        let i = push_rows(&app)
            .iter()
            .position(|(l, _, _, _)| l == "main")
            .expect("表里没有 main 那一行");
        click_card_at(&mut app, push_row_box(card, i));
        let j = push_rows(&app)
            .iter()
            .position(|(l, _, _, _)| l == "feature/x")
            .expect("表里没有 feature/x 那一行");
        retype_at_card(&mut app, push_remote_cell(card, j), "renamed");
        assert_eq!(
            push_rows(&app).remove(j).3,
            "renamed",
            "「远程分支」那一格敲的字没落到绑定上"
        );
        assert!(click_card_button(&mut app, "推送"));
        pump(&mut app, |a| !a.busy);

        let heads = git_in(&bare, &["for-each-ref", "--format=%(refname:short)", "refs/heads/"]);
        assert_eq!(heads, "main\nrenamed", "远端上落下来的 ref 不对：{heads:?}");
        assert_eq!(
            git_in(&bare, &["log", "-1", "--format=%s", "main"]),
            "起点",
            "取消勾选的那条也被推上去了（而且带的还是旧的 main）"
        );
        assert_eq!(
            git_in(&dir, &["config", "--get", "branch.feature/x.remote"]),
            "origin",
            "「跟踪？」勾着却没记上游"
        );
        assert!(app.note.is_none(), "推送路上报了 note：{}", app.note.clone().unwrap_or_default());
        let _ = std::fs::remove_dir_all(&bare);
        let _ = std::fs::remove_dir_all(&dir);
    }

    // --------------------------------------------------------------- 拉取端到端
    //
    // 和推送那条同一套规矩：真仓库 + 真裸仓库当远端，断言问的全是磁盘上的事实。

    /// 一个空裸仓库当远端。
    fn bare_remote(tag: &str) -> std::path::PathBuf {
        let bare = std::env::temp_dir().join(format!("gitx-bare-{}-{}", tag, std::process::id()));
        let _ = std::fs::remove_dir_all(&bare);
        std::fs::create_dir_all(&bare).expect("造裸仓库目录");
        git_in(&bare, &["init", "-q", "--bare", "."]);
        bare
    }

    /// 拉取端到端夹具：本地 main 和远端 main 从「起点」分岔——本地多了「我的」
    /// （动的就是 a.txt），远端多了「他们的」。工作区是干净的：变基不许带着未提交改动跑。
    fn divergent_repo(tag: &str) -> (std::path::PathBuf, std::path::PathBuf) {
        let dir = scratch_repo(tag);
        // 夹具里那条已暂存的改动就是「我的」这一步：commit 掉，工作区也跟着干净了。
        let bare = bare_remote(tag);
        git_in(&dir, &["remote", "add", "origin", bare.to_str().unwrap()]);
        git_in(&dir, &["push", "-q", "-u", "origin", "main"]);
        git_in(&dir, &["commit", "-q", "-m", "我的"]);
        git_in(&dir, &["checkout", "-q", "-b", "theirs", "HEAD~1"]);
        git_in(&dir, &["commit", "-q", "--allow-empty", "-m", "他们的"]);
        git_in(&dir, &["push", "-q", "origin", "theirs:main"]);
        git_in(&dir, &["checkout", "-q", "main"]);
        git_in(&dir, &["branch", "-q", "-D", "theirs"]);
        (dir, bare)
    }

    /// 拉取卡某一行弹出按钮的中心。「拉到哪条」那行初值多半也写着 main，两行按文字
    /// 找分不出彼此——所以这枚按量来的行坐标点，不按字找。x 只敢往**左**偏：那枚按钮
    /// 实际只有文字那么宽，单元格正中早出了它的命中矩形、点到的就是遮罩。
    fn pull_cell(card: Rect, y: f32) -> Pos2 {
        let top = pos2(card.min.x, card.min.y + MODAL_TITLE_H);
        pos2(top.x + PULL_FIELD_X + 28.0, top.y + y + 12.5)
    }

    /// `menu_shows` 的按行版：数两次（没点开时几个、点开之后几个），变多了才算菜单里有。
    fn pull_menu_shows(app: &mut Gitx, y: f32, item: &str) -> bool {
        let before = warm_frame(app);
        let n0 = word_count(&before, item);
        let ctx = warm(app);
        click_at(&ctx, app, pull_cell(card_now(app), y));
        let mut out = ctx.run_ui(raw_input(Vec::new()), |ui| app.shell(ui));
        let n1 = word_count(&out, item);
        out.textures_delta.clear();
        n1 > n0
    }

    /// `click_menu_item` 的按行版：点开那行弹出按钮、再点菜单里那一项。
    fn pull_pick(app: &mut Gitx, y: f32, item: &str) {
        let ctx = warm(app);
        click_at(&ctx, app, pull_cell(card_now(app), y));
        let mut out = ctx.run_ui(raw_input(Vec::new()), |ui| app.shell(ui));
        let spot = out
            .shapes
            .iter()
            .rev()
            .find_map(|c| match &c.shape {
                egui::Shape::Text(t) if t.galley.text() == item => {
                    Some(t.galley.rect.translate(t.pos.to_vec2()).center())
                }
                _ => None,
            });
        out.textures_delta.clear();
        let Some(spot) = spot else { panic!("菜单里没有那一项：{item}") };
        click_at(&ctx, app, spot);
    }

    /// 「拉取到本地分支」选的不是当前那条：壳里得先切过去再拉（`git pull` 只会拉进
    /// 当前分支）。拉完目标那条到了「那边的」、HEAD 停在那条上，main 一个字没动。
    #[test]
    fn pulling_lands_on_the_local_branch_the_card_names() {
        let dir = scratch_repo("pull-into");
        git_in(&dir, &["reset", "-q", "--hard", "HEAD"]);
        let bare = bare_remote("pull-into");
        git_in(&dir, &["remote", "add", "origin", bare.to_str().unwrap()]);
        git_in(&dir, &["push", "-q", "-u", "origin", "main"]);
        git_in(&dir, &["branch", "side"]);
        git_in(&dir, &["push", "-q", "origin", "side"]);
        git_in(&dir, &["checkout", "-q", "-b", "tmp", "side"]);
        git_in(&dir, &["commit", "-q", "--allow-empty", "-m", "那边的"]);
        git_in(&dir, &["push", "-q", "origin", "HEAD:side"]);
        git_in(&dir, &["checkout", "-q", "main"]);
        git_in(&dir, &["branch", "-q", "-D", "tmp"]);

        let mut app = blank();
        app.open(dir.to_str().unwrap());
        pump(&mut app, |a| a.snap.is_some());
        assert!(click_tool(&mut app, 1));
        pull_pick(&mut app, PULL_BRANCH_Y, "side");
        pull_pick(&mut app, PULL_INTO_Y, "side");
        let (remote, branch, into) = pull_fields(&app);
        assert_eq!(
            (remote.as_str(), branch.as_str(), into.as_str()),
            ("origin", "side", "side"),
            "两格没选上"
        );
        assert!(click_card_button(&mut app, "拉取"), "卡脚上没有「拉取」那枚");
        pump(&mut app, |a| !a.busy);
        assert!(app.note.is_none(), "拉取路上报了 note：{}", app.note.clone().unwrap_or_default());
        assert_eq!(
            git_in(&dir, &["rev-parse", "--abbrev-ref", "HEAD"]),
            "side",
            "没切到要拉进的那条上"
        );
        assert_eq!(git_in(&dir, &["log", "-1", "--format=%s", "side"]), "那边的", "side 没被拉上去");
        assert_eq!(git_in(&dir, &["log", "-1", "--format=%s", "main"]), "起点", "main 被顺手动了");
        let _ = std::fs::remove_dir_all(&bare);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// 分岔之后拉取：不勾变基就是一次合并（HEAD 两个爹），勾了变基就是把「我的」
    /// 挪到「他们的」后面（HEAD 一个爹、还是「我的」）。两条都在磁盘上的历史上验，
    /// 且本地那步的工作（a.txt 的第二行）必须保住。
    #[test]
    fn pulling_a_diverged_remote_merges_or_rebases_as_the_switch_says() {
        for (rebase, parents, why) in
            [(false, 2usize, "没勾变基却没走合并"), (true, 1, "勾了变基却没走变基")]
        {
            let (dir, bare) =
                divergent_repo(&format!("pull-{}", if rebase { "rebase" } else { "merge" }));
            let mut app = blank();
            app.open(dir.to_str().unwrap());
            pump(&mut app, |a| a.snap.is_some());
            assert!(click_tool(&mut app, 1));
            let was = match &app.modal.as_ref().unwrap().form {
                Form::Pull { opts, .. } => opts.rebase,
                _ => panic!("打开的不是拉取卡"),
            };
            assert!(!was, "重开一张卡，那枚勾得是空的");
            if rebase {
                assert!(click_card(&mut app, "用变基代替合并"), "变基那枚勾没点到");
                let now = match &app.modal.as_ref().unwrap().form {
                    Form::Pull { opts, .. } => opts.rebase,
                    _ => panic!("打开的不是拉取卡"),
                };
                assert!(now, "点了那枚勾，表单里没变");
            }
            let head_before = git_in(&dir, &["rev-parse", "HEAD"]);
            assert!(click_card_button(&mut app, "拉取"), "卡脚上没有「拉取」那枚");
            // 等**动作本身**落地，别等 `busy`：它不是「这一次动作完了」的令牌，差异请求的回复
            // 也会把它清掉（实测拉取还在路上，`!busy` 已经成立）。也别等列表或 `ahead/behind`：
            // `pull` 先 fetch 再合并，fetch 完那一眼远端那条已经在列表里、两边也可能已经齐平。
            // 只有 HEAD 挪了位，才说明合并/变基这一步真的落地了。
            pump(&mut app, |_a| git_in(&dir, &["rev-parse", "HEAD"]) != head_before);
            pump(&mut app, |a| !a.busy);
            assert!(
                app.note.is_none(),
                "拉取路上报了 note：{}",
                app.note.clone().unwrap_or_default()
            );
            let n = git_in(&dir, &["log", "-1", "--format=%P"]).split_whitespace().count();
            assert_eq!(n, parents, "{why}：HEAD 的爹有 {n} 个");
            if rebase {
                assert_eq!(
                    git_in(&dir, &["log", "-1", "--format=%s"]),
                    "我的",
                    "变基完 HEAD 不是挪过去的那条"
                );
            }
            assert!(git_in(&dir, &["log", "--format=%s"]).contains("他们的"), "远端那一步没进来");
            assert_eq!(
                std::fs::read_to_string(dir.join("a.txt")).unwrap(),
                "一行\n第二行\n",
                "本地那一步的工作没保住"
            );
            let _ = std::fs::remove_dir_all(&bare);
            let _ = std::fs::remove_dir_all(&dir);
        }
    }

    /// 「刷新」那枚：外面再克隆一本、推一条卡上还没有的新分支，点完刷新之后那一列
    /// 才出现它。负半截先证它**不在**——不然门禁放行的是「本来就有」。
    #[test]
    fn the_refresh_button_brings_the_remote_branch_column_up_to_date() {
        let dir = scratch_repo("pull-refresh");
        git_in(&dir, &["reset", "-q", "--hard", "HEAD"]);
        let bare = bare_remote("pull-refresh");
        git_in(&dir, &["remote", "add", "origin", bare.to_str().unwrap()]);
        git_in(&dir, &["push", "-q", "-u", "origin", "main"]);

        let mut app = blank();
        app.open(dir.to_str().unwrap());
        pump(&mut app, |a| a.snap.is_some());
        assert!(click_tool(&mut app, 1));

        // 第二个克隆在外面推：本仓库的 refs/remotes/origin 只能靠 fetch 才看得见它。
        let other = std::env::temp_dir().join(format!("gitx-other-{}-pull-refresh", std::process::id()));
        let _ = std::fs::remove_dir_all(&other);
        git_in(
            &std::env::temp_dir(),
            &["clone", "-q", bare.to_str().unwrap(), other.to_str().unwrap()],
        );
        git_in(&other, &["config", "user.email", "t@t.com"]);
        git_in(&other, &["config", "user.name", "tester"]);
        git_in(&other, &["commit", "-q", "--allow-empty", "-m", "别人推的"]);
        git_in(&other, &["push", "-q", "origin", "HEAD:refs/heads/from-afar"]);

        assert!(
            !pull_menu_shows(&mut app, PULL_BRANCH_Y, "from-afar"),
            "还没刷新那一列就有它了"
        );
        // 「刷新」按 nib 量在**正文右上**（`PULL_REFRESH`），不是卡脚那两枚，
        // 所以走 `click_card`（整张卡里按文字找）而不是只看脚部的 `click_card_button`。
        assert!(click_card(&mut app, "刷新"), "卡上没有「刷新」那枚");
        pump(&mut app, |a| {
            a.snap.as_ref().is_some_and(|s| {
                s.remote_refs.iter().any(|r| r.name == "origin/from-afar")
            })
        });
        assert!(
            pull_menu_shows(&mut app, PULL_BRANCH_Y, "from-afar"),
            "刷新完了那一列还是旧的"
        );
        assert!(
            app.note.is_none(),
            "刷新路上报了 note：{}",
            app.note.clone().unwrap_or_default()
        );
        let _ = std::fs::remove_dir_all(&bare);
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::remove_dir_all(&other);
    }

    // ---------------------------------------------------- 归档成 zip / 原生选目录面板
    //
    // 这两条是同一类接线：点一下**不当场跑**，只立一块 `pending_dialog`，面板在 `ui()` 里、
    // egui 那一帧之外才跑（`rfd` 的原生存盘/选目录面板是嵌套事件循环）。于是判据分成三段，
    // 每段都得能单独红掉：菜单/按钮 → 牌子；牌子 → 面板之后那段；那段 → 真 git。

    /// 卡上那几枚「浏览…」的中心，按 y 从上往下。克隆那一档有**两枚**（主输入一枚、目标目录
    /// 一枚），按字定位只会撞上第一枚，所以先数出来再挑。
    fn browse_spots(ctx: &egui::Context, app: &mut Gitx) -> Vec<Pos2> {
        let card = card_now(app);
        let mut out = ctx.run_ui(raw_input(Vec::new()), |ui| app.shell(ui));
        let mut hits: Vec<(f32, Pos2)> = out
            .shapes
            .iter()
            .filter_map(|c| match &c.shape {
                egui::Shape::Text(t) if t.galley.text() == "浏览…" => {
                    let r = t.galley.rect.translate(t.pos.to_vec2());
                    card.contains(r.center()).then_some((r.center().y, r.center()))
                }
                _ => None,
            })
            .collect();
        out.textures_delta.clear();
        hits.sort_by(|a, b| a.0.total_cmp(&b.0));
        hits.into_iter().map(|(_, p)| p).collect()
    }

    /// 日志一行的右键菜单里有「归档成 zip」，点它只立一块牌子，牌子带的是**打开菜单那一行**
    /// 那条提交的完整号，不是 HEAD。建议文件名钉字面量（`fixture-00000000.zip`）：拿
    /// `repo_name()` 现算一遍再和它自己比，函数写坏了两边一起坏。
    #[test]
    fn the_history_menu_arms_an_archive_for_the_row_it_was_opened_on() {
        let mut app = loaded();
        let want = app.snap.as_ref().unwrap().commits[1].id.clone();
        menu_pick(&mut app, "主题1", "归档成 zip");
        assert_eq!(
            app.pending_dialog,
            Some(Dialog::Archive {
                repo: "/fixture".to_owned(),
                oid: want,
                name: "fixture-00000000.zip".to_owned(),
            }),
            "右键第二行点「归档成 zip」，立起来的牌子不是那一条提交"
        );
        assert!(app.modal.is_none(), "归档只读对象库、不动工作区，不该先问一句确认卡");
        assert!(!app.busy, "面板还没落地就把 busy 立起来：用户在面板里按取消，就再没人把它落回去");
        assert_eq!(app.sel, Sel::Uncommitted, "点归档顺带把选中的那行挪了");
        assert!(app.note.is_none(), "点归档当场就报了 note：{:?}", app.note);
    }

    /// 「跑测试不会弹真面板」那道边界：牌子**不在** `shell()` 里消费。无头判据一律直接调
    /// `shell()`，所以这一位不动面板，测试就一辈子碰不到 `rfd`。
    #[test]
    fn a_headless_frame_never_consumes_the_pending_dialog() {
        let mut app = loaded();
        let want = Some(Dialog::PickFolder { field: FolderField::Main });
        app.pending_dialog = want.clone();
        for _ in 0..3 {
            frame(&mut app);
        }
        assert_eq!(app.pending_dialog, want, "无头帧把牌子消费掉了：判据会替真窗口去跑原生面板");
        assert!(!app.busy, "帧里消费牌子还顺手立了 busy");
    }

    /// 「添加仓库」三档都有「浏览…」（三档填的全是磁盘路径）。枚数按两枚/一枚分档钉：
    /// 只数得出某一档有，就测不出克隆那档的第二枚被删掉。
    #[test]
    fn every_add_repo_tab_has_a_browse_button() {
        let mut app = blank();
        open_add_card(&mut app);
        for (tab, want) in [("打开已有", 1), ("克隆到本地", 2), ("新建仓库", 1)] {
            assert!(click_card(&mut app, tab), "卡上没有「{tab}」那一档");
            let ctx = warm(&mut app);
            let n = browse_spots(&ctx, &mut app).len();
            assert_eq!(n, want, "「{tab}」那档的「浏览…」枚数不对（克隆档主输入 + 目标目录各一枚）");
        }
    }

    /// 两枚「浏览…」交回的是**两个不同的格子**——合成一个枚举值就会把源地址填成目标目录。
    /// 上面那枚 = 主输入，下面那枚 = 目标目录；点完卡不许关（面板回来要往它里面填）。
    #[test]
    fn the_browse_button_arms_the_picker_for_the_field_it_sits_next_to() {
        let mut app = blank();
        open_add_card(&mut app);
        let ctx = warm(&mut app);
        let spots = browse_spots(&ctx, &mut app);
        assert_eq!(spots.len(), 1, "「打开已有」那档该只有一枚「浏览…」");
        click_at(&ctx, &mut app, spots[0]);
        assert_eq!(
            app.pending_dialog,
            Some(Dialog::PickFolder { field: FolderField::Main }),
            "主输入旁边那枚「浏览…」交的不是主输入"
        );
        assert!(app.modal.is_some(), "点「浏览…」把卡关了：面板回来没格子可填");
        assert!(!app.busy, "选目录只是填一个字，不该把界面冻成在跑 git");

        let mut app = blank();
        open_add_card(&mut app);
        assert!(click_card(&mut app, "克隆到本地"), "切不到克隆那一档");
        let ctx = warm(&mut app);
        let spots = browse_spots(&ctx, &mut app);
        assert_eq!(spots.len(), 2, "克隆档该有两枚「浏览…」，点不到第二枚");
        click_at(&ctx, &mut app, spots[1]);
        assert_eq!(
            app.pending_dialog,
            Some(Dialog::PickFolder { field: FolderField::CloneDest }),
            "目标目录旁边那枚「浏览…」交的不是目标目录（两枚交同一格就是填错格子）"
        );
    }

    /// 面板选回来的目录落到**哪一格**。`rfd` 那一层无头跑不到，所以判据直接问它后面那一步。
    #[test]
    fn a_picked_folder_lands_in_the_field_the_button_belongs_to() {
        let mut app = blank();
        open_add_card(&mut app);
        app.fill_folder(FolderField::Main, "/选里的目录");
        assert_eq!(
            app.modal.as_ref().unwrap().text.as_deref(),
            Some("/选里的目录"),
            "主输入那一格没收到面板选回来的目录"
        );

        let mut app = blank();
        open_add_card(&mut app);
        assert!(click_card(&mut app, "克隆到本地"), "切不到克隆那一档");
        app.fill_folder(FolderField::CloneDest, "/目标目录");
        let m = app.modal.as_ref().unwrap();
        let Form::AddRepo { dest, .. } = &m.form else { panic!("卡不是「添加仓库」了") };
        assert_eq!(dest, "/目标目录", "目标目录那一格没收到面板选回来的目录");
        assert!(m.text.as_deref().unwrap_or_default().is_empty(), "填错了：目标目录跑到主输入（源地址）那一格");

        // 牌子立起来之后用户可能把档切走：那一格已经从卡上消失，就不该往它里面写字。
        let mut app = blank();
        open_add_card(&mut app);
        click_card(&mut app, "克隆到本地");
        assert!(click_card(&mut app, "打开已有"), "切不回「打开已有」");
        app.fill_folder(FolderField::CloneDest, "/不该出现");
        let m = app.modal.as_ref().unwrap();
        let Form::AddRepo { dest, .. } = &m.form else { panic!("卡不是「添加仓库」了") };
        assert!(dest.is_empty(), "都切出克隆那一档了，还往目标目录里写字");
    }

    /// 面板之后那一步交给 core 的三个参数。`git::archive` 在 core 侧自有三条判据，这一条钉的是
    /// **UI 交的是哪一条提交**：反向变异把 `archive_to` 里的 `&oid` 换成 `"HEAD"`，第一条断言就红
    /// ——那正是用户右键旧提交、拿回最新代码的那种错。
    /// 第二遍导 HEAD 是给这条判据自己出夹具：文件名压根不出现在 zip 里时 `!contains` 会假绿。
    #[test]
    fn archiving_a_row_hands_core_that_rows_oid_not_head() {
        let (mut app, dir) = open_repo("archive-ui");
        let path = dir.to_str().unwrap().to_owned();
        std::fs::write(dir.join("new.txt"), "第二条才有的文件\n").unwrap();
        git_in(&dir, &["add", "new.txt"]);
        git_in(&dir, &["commit", "-q", "-m", "第二条"]);
        app.open(&path);
        pump(&mut app, |a| a.snap.as_ref().map(|s| s.commits.len()).unwrap_or(0) == 2);
        let snaps = app.snap.as_ref().unwrap();
        let (head, first) = (snaps.commits[0].id.clone(), snaps.commits[1].id.clone());
        let tmp = std::env::temp_dir().join(format!("gitx-archive-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        let at_first = tmp.join("first.zip");
        let at_head = tmp.join("head.zip");

        app.archive_to(&path, &first, at_first.to_str().unwrap());
        assert!(app.busy, "归档发出去了但 busy 没立起来");
        let want = format!("已导出 {}", at_first.display());
        pump(&mut app, |a| a.note.as_deref() == Some(want.as_str()));
        let bytes = String::from_utf8_lossy(&std::fs::read(&at_first).unwrap()).into_owned();
        assert!(bytes.contains("PK"), "导出来的不是 zip：{bytes:?}");
        assert!(bytes.contains("a.txt"), "第一条提交里就有的文件没进快照");
        assert!(!bytes.contains("new.txt"), "右键旧提交拿回了最新那一版：快照里有第二条才有的文件");

        app.archive_to(&path, &head, at_head.to_str().unwrap());
        let want = format!("已导出 {}", at_head.display());
        pump(&mut app, |a| a.note.as_deref() == Some(want.as_str()));
        let bytes = String::from_utf8_lossy(&std::fs::read(&at_head).unwrap()).into_owned();
        assert!(bytes.contains("new.txt"), "夹具自己没生效：连 HEAD 的快照都读不出 new.txt，上一条 !contains 是假绿");
        assert!(!app.busy, "归档回来 busy 没落下：进度条会一直转");
        let _ = std::fs::remove_dir_all(&tmp);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// 归档成功的回复：落下 `busy`、报一句落在哪儿。
    #[test]
    fn the_archive_reply_clears_busy_and_names_the_file() {
        let mut app = loaded();
        app.busy = true;
        let tx = app.tx.clone();
        let _ = tx.send(Msg::Archived("/tmp/gitx-00000000.zip".to_owned()));
        frame(&mut app);
        assert!(!app.busy, "归档回复没落下 busy");
        assert_eq!(app.note.as_deref(), Some("已导出 /tmp/gitx-00000000.zip"), "回复没报落在哪儿");
    }

    /// 「分离时日志走宽口径」这一条规则的**四条出口**都得钉，只钉一条等于没钉：
    /// ① 分离 + 「当前分支」→ 换成「所有引用」，否则上面那些提交直接从日志里消失
    ///    （这就是用户报的那件事）；② 在分支上 → 不许偷偷把别人的分支也拉进来；
    ///    ③ 已经是「所有引用」→ 保持；④ 用户在日志栏点了某条分支的历史（`Rev`）→
    ///    **必须**保持，那是他明确挑的口径，分离不分离都不能替他改回去。
    ///
    /// 翻页那一处（`ask_for_more`）也过这一位，但无头里没有 500+ 提交的夹具，
    /// 「那里直接传 `self.scope`」这种改坏杀不掉 —— 已记进台账，不当作业已做完。
    #[test]
    fn a_detached_repo_widens_the_log_scope_and_a_wider_one_never_narrows() {
        use git::Scope;
        assert_eq!(
            eff_scope(&Scope::Current, true),
            Scope::All,
            "分离时按 HEAD 的可达链取数 = 检出的那条提交之上的历史全没了"
        );
        assert_eq!(
            eff_scope(&Scope::Current, false),
            Scope::Current,
            "在分支上时不许顺手把整个仓库的历史倒进日志"
        );
        assert_eq!(eff_scope(&Scope::All, true), Scope::All, "已经是最宽口径，别再收窄");
        assert_eq!(
            eff_scope(&Scope::Rev("side".to_owned()), true),
            Scope::Rev("side".to_owned()),
            "用户点了「只看 side 的历史」，分离不许把这一格改成全仓库"
        );
    }

    /// 上面那一条修的是**取数**口径，这一条修的是**字**：分离 HEAD 时筛选条那枚 chip 还写着
    /// 「当前分支」，实参却是 `--all` —— 那是 §7 里登记过的「代价没结清」。
    /// chip 说的话必须就是查的东西，否则用户读到的是「软件把我的提交筛掉了」。
    ///
    /// 反向变异记在这里：把 `scope_label_for` 的 detached 那一格删掉（永远回 `scope_label`），
    /// 红的只有这一条，取数那几条一个字都不动 —— 字与实参是两件事，各要一条判据。
    #[test]
    fn the_scope_chip_says_what_a_detached_log_actually_queries() {
        use git::Scope;
        assert_eq!(
            scope_label_for(&Scope::Current, true),
            "分离 HEAD · 全部引用",
            "分离时那一档查的是全部引用，chip 不许再写「当前分支」"
        );
        // 另外三档本来就没说假话：分离不许改它们的字。
        assert_eq!(scope_label_for(&Scope::Current, false), current_branch());
        assert_eq!(scope_label_for(&Scope::All, true), all_branches());
        assert_eq!(scope_label_for(&Scope::Rev("side".to_owned()), true), "side");
        // 而且筛选条那枚真的走这个函数（只测纯函数杀不掉「画的是另一份」）。
        let mut app = loaded();
        app.snap.as_mut().unwrap().status.detached_at = Some("a0001".to_owned());
        app.scope = Scope::Current;
        let out = frame(&mut app);
        let painted: Vec<String> = texts(&out).into_iter().map(|(s, _)| s).collect();
        assert!(
            painted.iter().any(|s| s.starts_with("分离 HEAD · 全部引用")),
            "分离那一帧的筛选条没换成实话：{painted:?}"
        );
        let lying = format!("{} {ARROW}", current_branch());
        assert!(
            !painted.iter().any(|s| *s == lying),
            "chip 还挂着「{lying}」：字和实参（`--all`）又对不上了"
        );
    }

    /// 端到端：真仓库、真检出到**上一条**提交，然后回答用户那句「后面的历史都看不到了」。
    /// 日志必须还认得出上面那条更新的提交。杀伤路径是把 `snapshot_of` 里那句
    /// `eff_scope` 撤掉 —— 那样取回来的就是 `HEAD~1` 的可达链，只剩一条。
    #[test]
    fn a_detached_checkout_still_shows_the_commits_above() {
        // 提交**先**造好再开仓库：`open_repo` 之后没人会自己去重读磁盘，
        // 往临时仓库里再 commit 一条，快照里那条永远等不来（pump 只会白跑 600 帧）。
        let dir = scratch_repo("detached-log");
        // 夹具带着一处**已暂存**的改动；带着它 checkout 会被 git 拒（would be overwritten），
        // 报出来的就是 checkout 的错，而不是我要问的那件事。
        git_in(&dir, &["reset", "-q", "--hard", "HEAD"]);
        std::fs::write(dir.join("b.txt"), "b\n").unwrap();
        git_in(&dir, &["add", "b.txt"]);
        git_in(&dir, &["commit", "-q", "-m", "后一条"]);
        let head = git_in(&dir, &["rev-parse", "HEAD"]);
        let first = git_in(&dir, &["rev-parse", "HEAD~1"]);
        let path = dir.to_str().expect("utf-8 路径").to_owned();
        let mut app = blank();
        app.open(&path);
        pump(&mut app, |a| a.snap.as_ref().map(|s| s.commits.len()) == Some(2));
        let snap = app.snap.as_ref().unwrap();
        assert_eq!(snap.commits[0].id, head, "夹具自己没生效：日志顶上就不是最新那条");
        assert!(snap.status.detached_at.is_none(), "夹具自己得先在分支上");
        let before = snap.taken_at;
        assert!(app.act(Action::Checkout(first.clone())), "检出没被接住");
        // 等的是「**新的一份快照**落地」，不是 `!busy`：`busy` 是一面共用的旗子，
        // `Msg::Patch`（开仓库时那一格差异的回复）也在落它 —— 检出还在路上，差异先回来，
        // 旗子就落了，`!busy` 那一刻读到的仍是**检出之前**那份快照。
        // （这本身是个界面缺陷，已记台账；这里先把判据的等待条件写对。）
        pump(&mut app, |a| a.snap.as_ref().is_some_and(|s| s.taken_at > before));
        let snap = app.snap.as_ref().unwrap();
        assert_eq!(snap.commits.len(), 2, "检出上一条之后，上面那条从日志里消失了");
        assert_eq!(snap.commits[0].id, head, "日志最上面还得是那条更新的提交");
        assert_eq!(
            snap.status.detached_at.as_deref(),
            Some(first.as_str()),
            "core 认不出分离，界面就没有「分离 HEAD」那一格可写"
        );
        // 只信快照等于让被测对象自己出证词。
        assert_eq!(git_in(&dir, &["rev-parse", "HEAD"]), first, "仓库里其实没分离");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// 端到端，走用户那句原话的路径：在 gitx 里点「合并」→ 撞出冲突 → 历史列表里必须
    /// 看得见**正被合进来**的那几条提交。
    ///
    /// 那几条只从 `MERGE_HEAD` 可达，而日志平时只走 HEAD，所以冲突那一场用户在列表里
    /// 找不到该点开的提交（报症状的原话：「看不到冲突的提交」）。
    /// 杀伤路径：把 `snapshot_of` 里传给 `commits_page` 的那条 rev 改回 `None` ——
    /// 横幅、冲突文件、解决入口全都在，红的只有这一条。
    #[test]
    fn a_conflicted_merge_in_gitx_shows_the_incoming_commits_in_the_history() {
        let dir = scratch_repo("merge-conflict-log");
        // 夹具留了一处**已暂存**的改动；带着它切分支会被 git 拦下来，
        // 报出来的就是 checkout 的错，而不是我要问的那件事。
        git_in(&dir, &["reset", "-q", "--hard", "HEAD"]);
        git_in(&dir, &["checkout", "-q", "-b", "side"]);
        std::fs::write(dir.join("a.txt"), "那边的改法\n").unwrap();
        git_in(&dir, &["commit", "-q", "-am", "那边的提交"]);
        git_in(&dir, &["checkout", "-q", "main"]);
        std::fs::write(dir.join("a.txt"), "这边的改法\n").unwrap();
        git_in(&dir, &["commit", "-q", "-am", "这边的提交"]);

        let path = dir.to_str().expect("utf-8 路径").to_owned();
        let mut app = blank();
        app.open(&path);
        pump(&mut app, |a| a.snap.as_ref().is_some_and(|s| s.commits.len() == 2));
        // 夹具自己得先在**没有**正在进行操作的那一侧，否则下面测的是别的东西。
        assert_eq!(app.snap.as_ref().unwrap().status.repo_state, "none");
        let before = app.snap.as_ref().unwrap().taken_at;
        assert!(app.act(Action::Merge("side".to_owned())), "「合并」没被接住");
        pump(&mut app, |a| a.snap.as_ref().is_some_and(|s| s.taken_at > before));
        let snap = app.snap.as_ref().unwrap();
        assert_eq!(snap.status.repo_state, "merge", "gitx 里点出来的冲突没被认成进行中的合并");
        let subs: Vec<String> = snap.commits.iter().map(|c| c.subject.clone()).collect();
        assert!(
            subs.contains(&"那边的提交".to_owned()),
            "冲突的历史列表里没有正被合进来的提交：{subs:?}"
        );
        // 补第二条 rev 不能反过来把 HEAD 那一侧挤掉：`git log <sha>` 单看一条就是
        // 「只看这条的祖先」，一进合并我的提交全没了，比原来那个 bug 更响。
        for want in ["这边的提交", "起点"] {
            assert!(subs.contains(&want.to_owned()), "HEAD 那一侧少了「{want}」：{subs:?}");
        }
        // 新加进来的那几条也得**排进图序列**，否则行号对不上、那一列会画歪。
        assert_eq!(snap.graph.len(), snap.commits.len(), "图序列和提交列表对不上行号");
        // 只信快照等于让被测对象自己出证词：仓库里那条哨兵得真的指向列表里那条提交。
        assert_eq!(
            git_in(&dir, &["rev-parse", "MERGE_HEAD"]),
            snap.status.op_rev.as_deref().unwrap(),
            "op_rev 和仓库里那条哨兵对不上"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// 状态栏在分离时说的两句话：HEAD 现在**在哪条提交**上，以及**怎么回去**。
    /// 完整号只印前 8 位（那一排还要放 ↑2 和右边的路径）；两条出口都要钉——
    /// 记得住分支名就给「回到 main」，一开始就没在分支上（空仓库、或刚 clone 就检出）
    /// 就不许给一条点了没反应的假链接。
    #[test]
    fn the_detached_status_bar_names_the_commit_and_offers_a_way_back() {
        let oid = "b43eb9bcd42c1ec86b17875fbea452a0ce0683f9";
        let band = (WIN_H - STATUS_H)..=WIN_H;
        let mut app = loaded();
        let snap = app.snap.as_mut().unwrap();
        snap.status.branch = String::new();
        snap.status.detached_at = Some(oid.to_owned());
        let out = frame(&mut app);
        let det = text_rect(&out, "分离 HEAD · b43eb9bc", band.clone());
        assert!(det.min.x < SIDEBAR_W + 20.0, "分离那一段没贴左：{}", det.min.x);
        let back = text_rect(&out, "回到 main", band.clone());
        assert!(back.min.x > det.max.x, "「回到 main」没接在分离那一段后面");
        // 按**包含**问，不按前缀：那一格的文字是「分离 HEAD · b43eb9bc」，就算把完整号
        // 印进去，整串也不是以号开头的 —— 前缀匹配杀不掉「多印了 32 位」这种改坏。
        assert!(
            texts(&out).into_iter().all(|(s, _)| !s.contains(oid)),
            "不许把 40 位完整号印进状态栏"
        );
        assert!(
            texts(&out).into_iter().all(|(s, _)| !s.contains("(detached)")),
            "git 的内部词汇 `(detached)` 漏进了界面"
        );

        // 第二条出口：没有「最后一次在分支上」那条名字时，那一格整段不画。
        let mut app = loaded();
        app.last_branch = String::new();
        let snap = app.snap.as_mut().unwrap();
        snap.status.branch = String::new();
        snap.status.detached_at = Some(oid.to_owned());
        let out = frame(&mut app);
        assert!(
            text_rect_or_none(&out, "回到", band.clone()).is_none(),
            "认不出该回哪条分支，就别画一条点了没反应的回链"
        );

        // 第三条出口：正常在分支上时也不许出现「回到」——那一格只属于分离。
        let out = frame(&mut loaded());
        assert!(
            text_rect_or_none(&out, "回到", band).is_none(),
            "在分支上却挂着「回到」，用户会以为走错了地方"
        );
    }

    /// 端到端把那一格点掉：真分离 → 帧里出现「回到 main」→ 真点 → 仓库回到分支上、
    /// 快照不再是分离、状态栏那一帧也不再写「分离 HEAD」。少了最后那半截，
    /// 「数据回来了但界面还挂着旧说法」这种改坏杀不掉。
    #[test]
    fn going_back_from_a_detached_head_reattaches_to_the_branch() {
        let dir = scratch_repo("detached-back");
        git_in(&dir, &["reset", "-q", "--hard", "HEAD"]);
        std::fs::write(dir.join("b.txt"), "b\n").unwrap();
        git_in(&dir, &["add", "b.txt"]);
        git_in(&dir, &["commit", "-q", "-m", "后一条"]);
        let first = git_in(&dir, &["rev-parse", "HEAD~1"]);
        let path = dir.to_str().expect("utf-8 路径").to_owned();
        let mut app = blank();
        app.open(&path);
        pump(&mut app, |a| a.snap.as_ref().map(|s| s.commits.len()) == Some(2));
        // 分支名按快照里的来，不写死 `main`：不同机器上 `git init` 的默认分支名不一样。
        let branch = app.snap.as_ref().unwrap().status.branch.clone();
        assert!(!branch.is_empty(), "夹具自己得在一条分支上");
        let before = app.snap.as_ref().unwrap().taken_at;
        assert!(app.act(Action::Checkout(first.clone())), "检出没被接住");
        // 等「新快照落地」而不是 `!busy`：同一个理由，见上一条判据里那段注释。
        pump(&mut app, |a| a.snap.as_ref().is_some_and(|s| s.taken_at > before));
        assert!(
            app.snap.as_ref().unwrap().status.detached_at.is_some(),
            "没先分离，下面点的那一格就不存在"
        );

        let label = format!("回到 {branch}");
        let before = app.snap.as_ref().unwrap().taken_at;
        assert!(click_text(&mut app, &label), "状态栏里点不到「{label}」");
        pump(&mut app, |a| a.snap.as_ref().is_some_and(|s| s.taken_at > before));
        let snap = app.snap.as_ref().unwrap();
        assert!(snap.status.detached_at.is_none(), "点了回去，快照还挂着那条号");
        assert_eq!(snap.status.branch, branch, "回去之后分支名要还是原来那条");
        assert_eq!(
            git_in(&dir, &["symbolic-ref", "--short", "-q", "HEAD"]),
            branch,
            "仓库里 HEAD 并没有挂回分支"
        );
        let out = frame(&mut app);
        assert!(
            text_rect_or_none(&out, "分离 HEAD", (WIN_H - STATUS_H)..=WIN_H).is_none(),
            "界面还写着分离 HEAD"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// 日志一行的右键菜单把那一步的**代价**写在字里：「检出这条提交（分离 HEAD）」。
    /// 只写「检出这个提交」的话，用户点完发现上面那截没了，只会以为是软件吞了他的历史 ——
    /// 这一格是唯一一处**事前**说清的地方（状态栏那句「回到 main」是事后的）。
    ///
    /// 走一次真点击（不是 `app.act`）：挑菜单里那一项本身就把文案钉住了（换了写法就 panic
    /// 「菜单里没有这项」），而 `intent.run` 那一位要是把 `full` 换成 `HEAD`，这里落下去
    /// 的就还是最新那条 —— 只断「菜单里有没有这行字」杀不掉它。
    #[test]
    fn the_history_menu_says_what_checking_out_a_commit_costs() {
        let dir = scratch_repo("menu-detach");
        git_in(&dir, &["reset", "-q", "--hard", "HEAD"]);
        std::fs::write(dir.join("b.txt"), "b\n").unwrap();
        git_in(&dir, &["add", "b.txt"]);
        git_in(&dir, &["commit", "-q", "-m", "上面那条"]);
        let first = git_in(&dir, &["rev-parse", "HEAD~1"]);
        let path = dir.to_str().expect("utf-8 路径").to_owned();
        let mut app = blank();
        app.open(&path);
        pump(&mut app, |a| a.snap.as_ref().map(|s| s.commits.len()) == Some(2));
        assert!(
            app.snap.as_ref().unwrap().status.detached_at.is_none(),
            "夹具自己得先在分支上"
        );
        let before = app.snap.as_ref().unwrap().taken_at;
        menu_pick(&mut app, "起点", "检出这条提交（分离 HEAD）");
        pump(&mut app, |a| a.snap.as_ref().is_some_and(|s| s.taken_at > before));
        let snap = app.snap.as_ref().unwrap();
        assert_eq!(
            snap.status.detached_at.as_deref(),
            Some(first.as_str()),
            "点的是最下面那一行，落下来的却不是那一条提交"
        );
        assert_eq!(snap.commits.len(), 2, "从菜单检出，上面那条一样会消失");
        assert_eq!(git_in(&dir, &["rev-parse", "HEAD"]), first, "仓库里没换过去");
        let _ = std::fs::remove_dir_all(&dir);
    }

    // ================================================================= 历史页搜索增强
    //
    // 2026-10-26：用户明确说「不需要 SourceTree 那个搜索面板，建议增强提交历史页的搜索，
    // 可以搜文件名」。所以这一批的每一条都写着「这是我们的增强」，不写「补 SourceTree 有的」
    // （PROCESS 2026-10-21 规则②）。SourceTree 那块面板本机没有 app、也没参考图，控件一个数
    // 都没量到 —— 这句在侧栏那段注释里已经写过一次，判据这层再钉一次：文案与档位全是自定。

    /// 侧栏那一行「搜索」点得动，而且点下去换的是**日志条右边那一格**：跳框让位给搜索框。
    ///
    /// 这一行以前是个死桩（点下去只写一句「还没接」的 note）。桩改成真的唯一证据是
    /// note 不再被写、那一格换了人，两个方向都得断：少了「note 没变」，把桩留着也算接上；
    /// 少了「跳框消失」，两格并排画也算接上。入口 2026-10-26 从侧栏挪到了日志条右端。
    #[test]
    fn the_log_bar_search_button_swaps_the_jump_box_for_the_search_field() {
        let mut app = loaded();
        let out = frame(&mut app);
        assert!(
            texts(&out).iter().any(|(s, _)| s == jump_to_sha()),
            "开搜之前那格该是跳框「{}」",
            jump_to_sha()
        );
        assert!(
            !texts(&out).iter().any(|(s, _)| s == search_hint()),
            "还没点就已经画出搜索框"
        );
        // 侧栏那一行 2026-10-26 去掉了，日志条右端这枚是**唯一**入口。判据挑整串「搜索」：
        // 占位词与「搜索中…」都以它开头，前缀匹配在这里不算证据。
        assert!(
            click_text_exact(&mut app, "搜索"),
            "日志条右端没有整串写着「搜索」的那一枚"
        );
        assert!(app.search_open, "点了「搜索」，搜索那一档却没开");
        assert!(
            app.note.is_none(),
            "点下去只写了一句 note：那一枚还是个桩 —— {}",
            app.note.clone().unwrap_or_default()
        );
        let out = frame(&mut app);
        assert!(
            texts(&out).iter().any(|(s, _)| s == search_hint()),
            "开着却没画出搜索框（占位词「{}」）",
            search_hint()
        );
        assert!(
            !texts(&out).iter().any(|(s, _)| s == jump_to_sha()),
            "跳框没让位：两格同时挂在日志条右边"
        );
    }

    /// 按**改过的文件名**搜到那条提交：整条通路走真的（真敲字 → 真回车 → 真 git → 结果换掉日志）。
    ///
    /// 核心层那四条（`src/git.rs`）杀不掉「壳把结果画错了地方」：比如命中画进了日志那一档，
    /// 于是分页、虚拟行、图序列全跟着来。这一条断的正是画面 —— 命中的在、没命中的不在、
    /// 而且**图序列整个空掉**（结果行与行之间断开了，竖线会连到一条没显示的提交上）。
    #[test]
    fn a_history_search_finds_the_commit_by_the_file_it_touched() {
        let (mut app, dir) = open_repo("search-file");
        // 加一条**只碰 deploy.yaml**、说明里一个「deploy」都没有的提交。
        // 少了这个设计，「搜到了」可能只是拿说明搜到的，文件名那一路根本没生效。
        // `-- deploy.yaml`：夹具里还挂着一条已暂存的 `a.txt` 改动，普通 `git commit` 会把它
        // 一起带走，「只碰 deploy.yaml」就成了假话（同 `clicking_a_search_hit…` 那段）。
        std::fs::write(dir.join("deploy.yaml"), "image: v2\n").unwrap();
        git_in(&dir, &["add", "deploy.yaml"]);
        git_in(&dir, &["commit", "-q", "-m", "改配置", "--", "deploy.yaml"]);
        // `open_repo` 取快照在提交之前，重开一次让夹具自己先有两条（不然「没命中的那条不在」
        // 是空话：日志里本来就没有它）。
        let path = dir.to_str().expect("utf-8 路径").to_owned();
        app.open(&path);
        pump(&mut app, |a| a.snap.as_ref().map(|s| s.commits.len()) == Some(2));
        assert_eq!(app.snap.as_ref().unwrap().commits[0].subject, "改配置");
        // 夹具生效的最后一眼：说明不含这个词。
        assert!(
            !app.snap.as_ref().unwrap().commits[0]
                .subject
                .to_lowercase()
                .contains("deploy"),
            "夹具自己漏了：说明里就含着搜索词"
        );
        assert!(
            click_text_exact(&mut app, "搜索"),
            "侧栏没有「搜索」那一行，搜索档开不了"
        );
        assert!(
            type_into_and_enter(&mut app, search_hint(), "deploy"),
            "搜索框没画出来（占位词「{}」）",
            search_hint()
        );
        assert_eq!(app.search_q, "deploy", "敲的字没落到绑定上");
        assert!(app.search_open, "回车把搜索档关了");
        pump(&mut app, |a| !a.search_busy && !a.search_hits.is_empty());
        let ids: Vec<String> = app.search_hits.iter().map(|h| h.commit.subject.clone()).collect();
        assert_eq!(ids, vec!["改配置".to_owned()], "命中的不是那条只改了文件的提交：{ids:?}");
        assert!(app.note.is_none(), "搜索路上报了 note：{}", app.note.clone().unwrap_or_default());
        let out = frame(&mut app);
        let painted: Vec<String> = texts(&out).iter().map(|(s, _)| s.clone()).collect();
        assert!(
            painted.iter().any(|s| s.contains("改配置")),
            "命中没画进列表：{painted:?}"
        );
        assert!(
            !painted.iter().any(|s| s.starts_with("起点")),
            "没命中的那条（「起点」）还留在列表里：日志没被命中列表换掉"
        );
        assert!(
            !painted.iter().any(|s| s.starts_with("Uncommitted changes")),
            "搜索开着还画虚拟行：那些改动没进任何提交，按文件名搜出来是骗人的"
        );
        assert!(painted.iter().any(|s| s == "1 条命中"), "状态那一格没报命中数：{painted:?}");
        // 命中行**带着药丸**：分支「main」就停在那条提交上。这一位是在落地那一刻算的账
        // （`Msg::Search` 那一档现算 = 拿「命中数 × 引用数」遍字符串换一次滚动），
        // 画面能问的只有「算出来的药丸有没有跟着画出来」。
        // 只看**日志那一块**：顶栏那枚分支名、侧栏的分支列表、暂存带的「提交到 main」都写着
        // 「main」，光按 x 筛等于没筛（第一版按整帧问、第二版只按 x 问，两版都被 M5 反证是假绿）。
        // 而且药丸的 galley 是「⤴main」——图标和名字在同一块字里，按 `starts_with("main")`
        // 找永远找不到（M5 第一轮就是被这一条糊过去的）。和 3720 行那条判据同一个写法。
        let branch_pill = format!("{}main", pill_glyph(RefKind::Branch));
        let pills: Vec<String> = visible_texts(&out)
            .into_iter()
            .filter(|(_, r)| {
                r.min.x >= SIDEBAR_W + 1.0
                    && r.min.y >= HEADER_H
                    && r.max.y <= WIN_H - STATUS_H - STAGING_H
            })
            .map(|(s, _)| s)
            .filter(|s| s == &branch_pill)
            .collect();
        assert!(
            !pills.is_empty(),
            "命中行没画出引用药丸（落地那一刻没算 `ref_badges`，或药丸没进 `Cells`）"
        );
        let (dots, lines, arms) = graph_marks(&out);
        assert!(
            dots.is_empty() && lines.is_empty() && arms.is_empty(),
            "搜索结果里还画图序列：点 {} 条 / 线 {} 条 / 分叉 {} 条",
            dots.len(),
            lines.len(),
            arms.len()
        );
        // 环单独问一次。第一版只问了 `graph_marks`，反向变异 M3（命中行 `ring: Some(0)`）
        // **照样绿** —— 那枚环是白底 `RING_GREY` 灰边，不在车道色里，`graph_marks` 不收它。
        assert!(rings(&out).is_empty(), "搜索结果里画了虚拟行那枚环：{} 枚", rings(&out).len());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// 零命中要说出口，而且那一格不许自己关掉。
    ///
    /// 为什么单独一条：列表空了之后 `show_rows` 一个字都不画，画面看着和「搜索坏了」一模一样。
    /// 空态那句写明搜的是**说明和文件名**两路，不然人会怀疑自己敲错了地方。
    /// 「不许自己关」是另一回事：命中为空 ≠ 用户不再想搜了，自动关掉等于把他的词吞了。
    #[test]
    fn a_history_search_with_no_hits_says_so_and_stays_open() {
        let (mut app, dir) = open_repo("search-none");
        assert!(
            click_text_exact(&mut app, "搜索"),
            "侧栏没有「搜索」那一行"
        );
        assert!(
            type_into_and_enter(&mut app, search_hint(), "这个词一定不存在"),
            "搜索框没画出来"
        );
        pump(&mut app, |a| !a.search_busy);
        assert!(
            app.search_hits.is_empty(),
            "零命中却有了结果：{:?}",
            app.search_hits.iter().map(|h| h.commit.subject.clone()).collect::<Vec<_>>()
        );
        assert!(app.search_open, "零命中把搜索档自动关了");
        assert_eq!(app.search_q, "这个词一定不存在", "零命中把框里的词吞了");
        let out = frame(&mut app);
        assert!(
            texts(&out)
                .iter()
                .any(|(s, _)| s.contains("没有提交命中") && s.contains("这个词一定不存在")),
            "没画出空态那句：{:?}",
            texts(&out).iter().map(|(s, _)| s.clone()).take(40).collect::<Vec<_>>()
        );
        // ✕ 是这一档唯一的出口：点下去搜索整个收回去，跳框回到原位。
        assert!(
            click_text_exact(&mut app, CLOSE_GLYPH),
            "搜索框旁边没有 ✕ 那个出口"
        );
        assert!(!app.search_open, "点了 ✕ 没关");
        assert!(app.search_q.is_empty(), "点了 ✕ 框里的词没清：{}", app.search_q);
        assert!(!app.search_busy, "点了 ✕ 还挂着在途");
        let out = frame(&mut app);
        let painted: Vec<String> = texts(&out).iter().map(|(s, _)| s.clone()).collect();
        assert!(
            painted.iter().any(|s| s == jump_to_sha()),
            "关掉搜索后跳框没回到原位"
        );
        assert!(!painted.iter().any(|s| s == search_hint()), "搜索框没跟着收回去");
        assert!(!painted.iter().any(|s| s.contains("没有提交命中")), "空态那句还留在画面里");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// 点一条命中，打开的是**那条命中**，不是日志里同下标的那一行。
    ///
    /// 两份列表共用一个数字空间（`Sel::Commit(i)` 与 `Sel::Search(i)`、`push_id(r)`），
    /// 撞上时的表现是「点了最下面那行，右边却是最新那条的补丁」—— 一个字都不报错，
    /// 只有人对得上内容才发现。所以这条把下标**故意岔开**：命中第 0 格 = 「起点」，
    /// 日志第 0 格 = 「改配置」。取文件的通路要是指望 `Sel` 那一档，就得靠
    /// `Msg::CommitFiles.search` 那一位带回原样，这里验的就是它。
    #[test]
    fn clicking_a_search_hit_opens_that_commit_not_the_log_row_with_the_same_index() {
        let (mut app, dir) = open_repo("search-index");
        // 那条提交**只碰 deploy.yaml**：`-- deploy.yaml` 是必须的，夹具里还留着一条已暂存的
        // `a.txt` 改动，普通 `git commit` 会把它一起带走，于是「a.txt 只有最旧那条碰过」
        // 这个前提就没了（实测过：命中变成两条）。路径得先 `add`，否则 pathspec 都不认识它。
        std::fs::write(dir.join("deploy.yaml"), "image: v2\n").unwrap();
        git_in(&dir, &["add", "deploy.yaml"]);
        git_in(&dir, &["commit", "-q", "-m", "改配置", "--", "deploy.yaml"]);
        let path = dir.to_str().expect("utf-8 路径").to_owned();
        app.open(&path);
        pump(&mut app, |a| a.snap.as_ref().map(|s| s.commits.len()) == Some(2));
        assert_eq!(
            app.snap.as_ref().unwrap().commits[0].subject, "改配置",
            "夹具：日志第 0 格得是「改配置」"
        );
        // 「a.txt」只有最旧那条（起点）碰过 —— 命中列表第 0 格因此是它。
        assert!(
            click_text_exact(&mut app, "搜索"),
            "侧栏没有「搜索」那一行，搜索档开不了"
        );
        assert!(
            type_into_and_enter(&mut app, search_hint(), "a.txt"),
            "搜索框没画出来"
        );
        pump(&mut app, |a| !a.search_busy && !a.search_hits.is_empty());
        assert_eq!(app.search_hits.len(), 1, "文件名那一路该只命中「起点」");
        assert_eq!(app.search_hits[0].commit.subject, "起点");
        assert_eq!(
            app.sel,
            Sel::Uncommitted,
            "回车之前选中行是虚拟行，这一步是岔开下标的前提"
        );
        assert!(
            click_text(&mut app, "起点"),
            "命中列表里点不到「起点」那一行"
        );
        assert_eq!(app.sel, Sel::Search(0), "点命中行没落到搜索那一档");
        pump(&mut app, |a| !a.commit_files.is_empty());
        let files: Vec<String> = a_paths(&app);
        assert_eq!(
            files,
            vec!["a.txt".to_owned()],
            "右边文件表不是那条命中的（拿到的是日志第 0 格「改配置」的）：{files:?}"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// `commit_files` 里的路径，按原序。判据里到处要「右边那格到底是哪些文件」，
    /// 直接写 `app.commit_files.iter().map(|f| f.path.clone()).collect()` 一行放不下。
    fn a_paths(app: &Gitx) -> Vec<String> {
        app.commit_files.iter().map(|f| f.path.clone()).collect()
    }

    /// 搜索回复那三条闸各钉一次：**号不对 / 仓库不对 / 词改了** 必须丢，三位都对必须落。
    /// 少了任何一条的表现都是「搜 A 出 B」：上一次那一下回车的结果画成这一次的答案，
    /// 或者上一本的命中盖到这一本上。
    ///
    /// 为什么直接往 `tx` 里塞回复而不是真跑两次 git：在途竞态无头钉不住（谁先落地不由人），
    /// 但闸读的就是回复自带的那三位 —— 塞进去和 worker 发回来走的是同一条 `land` 码路。
    #[test]
    fn a_stale_search_reply_is_dropped_and_a_matching_one_lands() {
        let (mut app, dir) = open_repo("search-stale");
        app.search_q = "配置".to_owned();
        // 「在途」这块牌子上一次是 `run_search` 立的，这里手动摆上（`open_repo` 没搜过东西）。
        // 摆它是因为**丢掉**的回复不许把牌子摘掉 —— 那会让状态格在真正的回复落地之前
        // 就从「搜索中…」跳到「没搜到」。
        app.search_busy = true;
        let ok = app.snap.as_ref().unwrap().commits[0].clone();
        let here = app.repo.clone().unwrap();
        let reply = |seq: u64, repo: &str, query: &str| Msg::Search {
            repo: repo.to_owned(),
            seq,
            query: query.to_owned(),
            commits: vec![ok.clone()],
        };
        app.tx.send(reply(app.search_seq + 1, &here, "配置")).unwrap();
        frame(&mut app);
        assert!(app.search_hits.is_empty(), "对不上号的回复被采纳了（又回车一次就该丢旧的）");
        app.tx.send(reply(app.search_seq, "/另一本仓库", "配置")).unwrap();
        frame(&mut app);
        assert!(app.search_hits.is_empty(), "别的仓库的在途回复盖到了这一本上");
        app.tx.send(reply(app.search_seq, &here, "配置改")).unwrap();
        frame(&mut app);
        assert!(app.search_hits.is_empty(), "框里词已经改了，旧词的回复还被当成答案画出来");
        assert!(app.search_busy, "丢掉的回复把「在途」那一位解了：状态格会提前不转");
        app.tx.send(reply(app.search_seq, &here, "配置")).unwrap();
        frame(&mut app);
        assert_eq!(app.search_hits.len(), 1, "三位都对的那一条反而被丢了");
        assert!(!app.search_busy, "落地了却还挂在在途");
        let _ = std::fs::remove_dir_all(&dir);
    }

    // ------------------------------------------------------------------ 看板（§2.2）

    /// 一条够用的假 PR：十二个字段全填（少一个就编译不过，这正是想要的——加了字段
    /// 判据得跟着想清楚它算哪一档），`mergeable_state` 由判据自己挑。
    /// `ci` 一律给 `NotFetched`：那是**列表端点给的真实样子**（检查要按 sha 再取一次），
    /// 要看 CI 那一档的判据自己改这一格——不然「列表落地时状态列该说什么」就没人钉了。
    /// `head_sha` 给一条真的像样的：补充请求按 `(号, sha)` 记账，空串在 `enrich_rows`
    /// 那一处是「拼不出 URL，跳过」，夹具里全都填上才量得到「哪几行起了请求」。
    fn pr(number: u32, title: &str, mergeable: &str) -> PullRequest {
        PullRequest {
            number,
            title: title.to_owned(),
            state: "open".to_owned(),
            author: "lisa".to_owned(),
            head: format!("acme:feat-{number}"),
            base: "acme:main".to_owned(),
            head_sha: format!("{number:0>7}"),
            draft: false,
            url: format!("https://github.com/acme/app/pull/{number}"),
            updated: "2026-10-20T01:00:00Z".to_owned(),
            mergeable_state: mergeable.to_owned(),
            ci: Ci::NotFetched,
        }
    }

    /// 看板夹具：GitHub 远端 + 现成的列表，**不走 `show_board()`**。
    /// 理由和 `commit_list()` 那句一样：那条通路末尾的 `fetch_board()` 会起线程真的发一次
    /// HTTP，而无头门禁不许连网（`/fixture` 也不是真仓库，回来的 `Failed` 会污染别的断言）。
    /// 但 provider 那两步（`detect` / `repo_ref_for`）是纯字符串解析，所以这里**真调用**它们，
    /// 不手填 `host`——那样「远端换成 Gitee 之后看板跟着换」这一条才量得到。
    /// `fetching` 摆成 true：那正是 `fetch_board` 出门时的样子（列表是上一轮的、这一轮在飞）。
    fn board_fix(prs: Vec<PullRequest>) -> Gitx {
        board_from(true, prs)
    }

    /// 英文档的看板夹具：同 `board_fix`，只有快照里那三份数据换成 ASCII
    /// （理由见 `filled_en`），PR 标题由判据自己给。
    fn board_fix_en(prs: Vec<PullRequest>) -> Gitx {
        board_from(false, prs)
    }

    fn board_from(chinese_data: bool, prs: Vec<PullRequest>) -> Gitx {
        let mut app = remote_branches_from(chinese_data, 0);
        let urls: Vec<String> = app
            .snap
            .as_ref()
            .expect("remote_branches 造好了快照")
            .remotes
            .iter()
            .map(|r| r.url.clone())
            .collect();
        let host = gitx::provider::detect(&urls).expect("夹具那条远端是 GitHub 形式");
        // 令牌**故意不给**：`fetch_board` 和 `enrich_rows` 都在「拼请求」那一步之前先看这一格，
        // 空着就当场把原因写在栏上、不起线程。给了令牌（哪怕是个假的）这些判据就会真的
        // 连一次 api.github.com —— 无头门禁不许连网（理由见上面那段）。
        // 要量「哪几行进过补取名单」的判据自带一个假 provider（见 `NoUrl`）。
        app.board_open = true;
        app.board.host = Some(host);
        app.board.repo_ref = gitx::provider::repo_ref_for(host, &urls);
        app.board.prs = prs;
        app.board.loaded = true;
        app.board.fetching = true;
        app
    }

    /// 侧栏那一栏里的文字块（按 x 筛在 `SIDEBAR_W` 左边、y 在顶栏和状态栏之间）。
    /// 「整栏换成看板」要问的是**大纲那几行不见了**，用全窗口的 `texts` 会被顶栏、
    /// 日志、差异区里的同名词顶掉——那种假绿正好是这一条要防的事。
    fn side_texts(out: &egui::FullOutput) -> Vec<(String, Rect)> {
        out.shapes
            .iter()
            .filter_map(|c| match &c.shape {
                egui::Shape::Text(t) => {
                    let r = t.galley.rect.translate(t.pos.to_vec2());
                    let hit =
                        r.min.x < SIDEBAR_W && r.center().y > HEADER_H && r.center().y < WIN_H - STATUS_H;
                    hit.then(|| (t.galley.text().to_owned(), r))
                }
                _ => None,
            })
            .collect()
    }

    /// §2.2 第一档：点侧栏「看板」= **整栏**换掉，底置筛选框之外那套大纲一行都不许还在。
    /// 走的是真通路（`click_text_exact` → `land` → `show_board` → `fetch_board`），
    /// 夹具是 `remote_branches(0)`：认得出 GitHub、但**没绑令牌**——`fetch_board` 在那一格
    /// 是提前 return，不起线程，所以无头里敢真点。
    /// 没令牌时栏上写的是原因，不是转圈：这是它自己的判据，见下面那句注释。
    #[test]
    fn clicking_the_board_replaces_the_whole_sidebar() {
        let mut app = remote_branches(0);
        assert!(click_text_exact(&mut app, "看板"), "侧栏里没有「看板」那一行");
        assert!(app.board_open, "点了「看板」但栏没换过去");
        let out = frame(&mut app);
        let shown = side_texts(&out);
        for gone in ["工作区", "文件状态", "历史", "分支", "标签", "远端", "已贮藏"] {
            assert!(
                !shown.iter().any(|(s, _)| s.starts_with(gone)),
                "换成看板之后，大纲那一行「{gone}」还留在栏里"
            );
        }
        let words: Vec<&str> = shown.iter().map(|(s, _)| s.as_str()).collect();
        assert!(
            words.iter().any(|s| *s == "‹ 仓库"),
            "看板栏里没有退回仓库的那一行：{words:?}"
        );
        assert!(words.iter().any(|s| s.starts_with("代码托管")), "看板栏里没写这是「代码托管」：{words:?}");
        // 反向变异的另一半：只验「看板的东西在」不验「大纲的东西没」是假绿，所以两边都问。
        assert!(
            words.iter().any(|s| s.contains("未绑定 GitHub token")),
            "没绑令牌时栏上没写出原因（那就是「转圈到超时」那条路）：{words:?}"
        );
        assert!(!app.board.fetching, "没令牌也照样把在途旗子立起来了：请求根本不该发出去");

        assert!(click_text_exact(&mut app, "‹ 仓库"), "看板栏里点不动「‹ 仓库」");
        assert!(!app.board_open, "点「‹ 仓库」没换回大纲");
        let back = side_texts(&frame(&mut app));
        assert!(
            back.iter().any(|(s, _)| s.starts_with("文件状态")),
            "换回大纲之后「文件状态」那一行反而没了"
        );
    }

    /// 「没有行」的三种原因各说各的。这一条钉的是**认不出托管**那一档：夹具 `loaded()`
    /// 的 `remotes` 是空的，`detect` 回 `None`。写成「没有开放的 PR」是骗人——那句的意思是
    /// 「取过了、真的没有」。
    #[test]
    fn a_repo_no_host_can_work_out_says_so_instead_of_an_empty_list() {
        let mut app = loaded();
        assert!(click_text_exact(&mut app, "看板"), "侧栏里没有「看板」那一行");
        let out = frame(&mut app);
        let words: Vec<String> = side_texts(&out).into_iter().map(|(s, _)| s).collect();
        assert!(
            words.iter().any(|s| s.contains("不是认得出的代码托管")),
            "认不出托管却没写出原因：{words:?}"
        );
        assert!(
            !words.iter().any(|s| s.contains("没有开放的 PR")),
            "认不出托管却写成「没有开放的 PR」（那是「取过了、真的没有」的意思）"
        );
        assert!(!app.board.fetching, "认不出托管还去发请求");
    }

    /// §2.2 那一行是**两行字**：`#号 + 标题` 在上、状态一句话紧贴在下、同一列起笔。
    /// 状态文案本身由 `provider::pr_status` 的表驱动判据管；这里管的是它**落在行上**。
    #[test]
    fn every_pr_row_carries_its_own_one_line_status() {
        let mut app = board_fix(vec![pr(12, "有冲突那条", "dirty"), pr(13, "可以合那条", "clean")]);
        let out = frame(&mut app);
        let rows = side_texts(&out);
        for (number, title, status) in [
            (12, "有冲突那条", "有冲突 · 需要作者处理"),
            (13, "可以合那条", "可以合并"),
        ] {
            let head = format!("#{number} {title}");
            let (_, t) = rows
                .iter()
                .find(|(s, _)| *s == head)
                .unwrap_or_else(|| panic!("看板里没有「{head}」这一行"));
            let (_, s) = rows
                .iter()
                .find(|(x, _)| x.starts_with(status))
                .unwrap_or_else(|| panic!("「{head}」下面没有状态那句「{status}」"));
            assert!(s.center().y > t.center().y, "状态写在标题上面了");
            assert!(
                (s.center().y - t.center().y) < BOARD_LINE_H + 1.0,
                "状态不是紧贴标题下面那一行，差了 {}pt",
                s.center().y - t.center().y
            );
            assert!(
                (s.min.x - t.min.x).abs() < 0.01,
                "状态那一句没和标题对齐在同一列：{} vs {}",
                s.min.x,
                t.min.x
            );
        }
    }

    /// 蓝点 = 「你上次看过之后它又动了」。两个出口各验一半：新动静的**有**、看过没动的**没有**。
    /// 点按行取中点（标题中心在上半格、状态中心在下半格，各自的中心都不是行中心）。
    /// 账本里那一份是**签名**（`state | head sha | CI 档 | 合并格`）而不是 `updated_at`：
    /// 见 `PullRequest::signature` 那句 —— 检查跑完不改 `updated_at`，只看它就等于
    /// 「CI 从在跑到全绿」这次用户亲眼看见的变化不亮点。
    #[test]
    fn the_board_dot_marks_only_the_pr_that_moved_since_you_last_saw_it() {
        let mut app = board_fix(vec![pr(12, "看过那条", "clean"), pr(13, "新动那条", "blocked")]);
        let seen = app.board.prs[0].signature();
        app.board.seen.insert(12, seen);
        let out = frame(&mut app);
        let dots = board_dots(&out);
        let row_y = |label: &str| {
            // 标题那一半格以行中心为界（`put_left` 的 `Align::Center` 把字居中在 20pt 的上半格），
            // 所以行中心 = 标题中心 + 半格。
            let t = side_texts(&out)
                .into_iter()
                .find(|(s, _)| s.starts_with(label))
                .unwrap_or_else(|| panic!("看板里没有「{label}」那一行"))
                .1;
            t.center().y + BOARD_LINE_H / 2.0
        };
        let y12 = row_y("#12");
        let y13 = row_y("#13");
        assert!(
            dots.iter().any(|p| (p.x - SIDE_DOT_X).abs() < 0.01 && (p.y - y13).abs() < 2.0),
            "有新旧事的 #13 那一行左缘没有落在 x={SIDE_DOT_X} 的蓝点：{dots:?}"
        );
        assert!(!dots.iter().any(|p| (p.y - y12).abs() < 2.0), "看过、且没新动静的 #12 也亮了蓝点");
        assert_eq!(dots.len(), 1, "看板栏里画了 {} 枚蓝点，只该有那一条新动静的", dots.len());
    }

    /// 点开一条 PR 办两件事：把「看到这儿了」记进 `seen`（夹具 `conn: None`，落库那一步
    /// 自然跳过），并把地址**交给 egui 的命令队列**——不是起进程 `open`，后者跑测试会真弹浏览器。
    #[test]
    fn clicking_a_board_row_remembers_it_and_asks_egui_to_open_the_pr() {
        let mut app = board_fix(vec![pr(12, "打开那条", "clean")]);
        let ctx = egui::Context::default();
        style(&ctx);
        let at = locate(&ctx, &mut app, "#12 打开那条").expect("看板栏里没有那条 PR");
        click_at(&ctx, &mut app, at);
        // 那一击攒下的地址要等**下一帧**的 `poll` 才交给 egui：`land` 手上没有 `Context`。
        let mut out = ctx.run_ui(raw_input(Vec::new()), |ui| app.shell(ui));
        out.textures_delta.clear();
        let urls: Vec<String> = out
            .platform_output
            .commands
            .iter()
            .filter_map(|c| match c {
                egui::OutputCommand::OpenUrl(u) => Some(u.url.clone()),
                _ => None,
            })
            .collect();
        assert_eq!(
            urls,
            vec!["https://github.com/acme/app/pull/12".to_owned()],
            "点了一条 PR 但交给 egui 的不是那一条的地址"
        );
        assert_eq!(
            app.board.seen.get(&12).map(String::as_str),
            Some(pr(12, "打开那条", "clean").signature().as_str()),
            "点过之后没记下「看到这儿了」（下次进来它还会亮着蓝点）"
        );
    }

    /// 看板回复的三位认领号（同 `Msg::Search` 那条教训）：对不上号的一律丢，
    /// 而且**丢掉的那条不许把在途旗子摘掉**——不然真正的回复还没落地，栏上就已经不转了。
    fn board_reply(seq: u64, prs: Vec<PullRequest>) -> Msg {
        Msg::PullRequests { seq, prs: Ok(prs) }
    }

    #[test]
    fn a_stale_board_reply_is_dropped_and_a_matching_one_lands() {
        let mut app = board_fix(Vec::new());
        app.board_seq = 7;
        app.tx.send(board_reply(6, vec![pr(9, "上一本的列表", "dirty")])).unwrap();
        frame(&mut app);
        assert!(app.board.prs.is_empty(), "对不上号的旧回复被采纳了：换仓库会把 A 的列表挂到 B 名下");
        assert!(app.board.fetching, "丢掉旧回复却把「在途」解了：新回复回来之前栏上不转了");
        app.tx.send(board_reply(7, vec![pr(21, "这一本的", "clean")])).unwrap();
        frame(&mut app);
        assert_eq!(app.board.prs.len(), 1, "三位都对的那一条反而被丢了");
        assert!(!app.board.fetching, "落地了却还挂在在途");
        assert!(app.board.loaded);
    }

    /// 取数失败不许把上一轮的列表留着装作没事：栏上要写清是哪一次失败了。
    #[test]
    fn a_failed_board_reply_clears_the_rows_and_shows_the_reason() {
        let mut app = board_fix(vec![pr(12, "上一轮的列表", "clean")]);
        app.board_seq = 3;
        app.tx
            .send(Msg::PullRequests { seq: 3, prs: Err("GitHub：401 Bad credentials".to_owned()) })
            .unwrap();
        frame(&mut app);
        assert!(app.board.prs.is_empty(), "取数失败却还画着上一轮的列表");
        let words: Vec<String> = side_texts(&frame(&mut app)).into_iter().map(|(s, _)| s).collect();
        assert!(
            words.iter().any(|s| s.contains("401 Bad credentials")),
            "失败原因没落在栏上：{words:?}"
        );
        assert!(!app.board.fetching);
    }

    // ---------------------------------------------------------- 补取（每行的两格）
    //
    // 列表端点不给 `mergeable_state`，也不给检查（2026-10-31 实测），所以每一行还要
    // 再问两次。这两次是**外壳**的决定（哪几行问、回来的那一笔涂给谁、什么时候作废），
    // 不是任何一家的解析 —— 因此这一组判据用一个假 provider，不连网。

    /// 一个「两格都声明、但一格请求都拼不出来」的假 provider。
    /// 为什么要有它：补取只在**有令牌**时才真的起线程发 HTTP，而无头门禁不许连网
    /// （理由见 `board_from` 那一段）。声明了能力、请求拼不出来（`Host` 的默认实现
    /// 就是「这家没接」）→ 进过补取名单的行会在 `facts` 上留一格「问过、没有」，
    /// 于是「哪几行进过名单」这件事量得到，而一个字节都没出这台机器。
    struct NoUrl;
    impl gitx::provider::Host for NoUrl {
        fn id(&self) -> &'static str {
            "nounrl"
        }
        fn label(&self) -> &'static str {
            "夹具"
        }
        fn handles(&self, _url: &str) -> bool {
            true
        }
        fn capabilities(&self) -> Vec<gitx::provider::Capability> {
            use gitx::provider::Capability as C;
            vec![C::PullRequests, C::PullRequestDetail, C::CiStatus]
        }
        fn token_hint(&self) -> &'static str {
            "夹具不给"
        }
        fn pull_requests_request(
            &self,
            _repo: &gitx::provider::RepoRef,
            _token: &str,
        ) -> gitx::provider::Result<gitx::provider::ApiRequest> {
            Err(gitx::GitxError::Other("夹具不给列表请求".to_owned()))
        }
        fn parse_pull_requests(&self, _body: &str) -> gitx::provider::Result<Vec<PullRequest>> {
            Err(gitx::GitxError::Other("夹具不给列表解析".to_owned()))
        }
        fn pull_request_web_url(&self, _repo: &gitx::provider::RepoRef, number: u32) -> String {
            format!("https://example.test/pr/{number}")
        }
    }
    static NO_URL: NoUrl = NoUrl;

    /// 把夹具那一栏换成 `NoUrl`，并给它绑上令牌（id 对得上才会走到拼请求那一步）。
    fn with_no_url(app: &mut Gitx) {
        app.board.host = Some(&NO_URL);
        app.provider_tokens = vec![("nounrl".to_owned(), "tok".to_owned())];
    }

    /// 看板里画出来的蓝点（左缘那一列）。
    fn board_dots(out: &egui::FullOutput) -> Vec<Pos2> {
        out.shapes
            .iter()
            .filter_map(|c| match &c.shape {
                egui::Shape::Circle(d) if d.fill == ACCENT && d.center.x < SIDEBAR_W => Some(d.center),
                _ => None,
            })
            .collect()
    }

    /// 补取只给**画得进来的**那几行：`WIN_H 545` 那一栏放得下十行 `BOARD_ROW_H 40`
    /// （第十行只有半格在窗口里，矩形相交就算看得见 —— 用户滚动半格就该看到它的状态）。
    /// 两头都要问：把相交判据写反（只补看不见的）或写成恒假（一行都不补）都会红；
    /// 「干脆不做可见性判据、整屏一起补」也红：50 条 PR 就是 100 个请求，
    /// 而这一栏的第一承诺是「快」，不是「把速率预算一次打爆」。
    #[test]
    fn only_the_rows_inside_the_viewport_enter_the_extra_fetch() {
        let rows: Vec<PullRequest> = (1..=12).map(|n| pr(n, &format!("行{n}"), "")).collect();
        let mut app = board_fix(rows);
        with_no_url(&mut app);
        frame(&mut app);
        let mut asked: Vec<u32> = app.board.facts.keys().map(|(n, _)| *n).collect();
        asked.sort_unstable();
        assert_eq!(
            asked,
            (1..=10).collect::<Vec<u32>>(),
            "进补取名单的不是「窗口里那十行」：头顶的行没被补 / 窗口外的行也起了请求"
        );
    }

    /// 落回的那一笔要**同时**对上号和 sha 才涂得进去。
    /// 号对不上 = 这一笔属于上一代列表（换仓库/按刷新重编过号）；
    /// sha 对不上 = 作者在这一趟在飞时推了新提交，旧那一版的「可以合并」挂在新提交上
    /// 是这一栏最要命的那种谎。
    #[test]
    fn an_enrich_reply_paints_only_the_row_and_the_version_it_answers() {
        let mut app = board_fix(vec![pr(12, "那一版", "blocked")]);
        app.board_seq = 4;
        let sha = app.board.prs[0].head_sha.clone();
        app.board.asked.insert(((12u32, sha.clone()), Ask::Detail));
        app.board.asked.insert(((12u32, sha.clone()), Ask::Checks));
        app.tx
            .send(Msg::PrDetail {
                seq: 4,
                number: 12,
                sha: "旧那一版".to_owned(),
                r: Ok("clean".to_owned()),
            })
            .unwrap();
        frame(&mut app);
        assert_eq!(
            app.board.prs[0].mergeable_state, "blocked",
            "sha 对不上的旧回复被涂上了：新提交会挂着上一版的「可以合并」"
        );
        assert!(
            app.board.facts.get(&(12, "旧那一版".to_owned())).is_none(),
            "sha 不对的那一笔还进了缓存"
        );
        assert_eq!(app.board.outstanding(), 2, "sha 对不上的那一笔把自己解了：在途账跟着旧提交一起没了");
        // 检查那一格同一道闸：旧那一版的绿不许涂到新提交上。
        app.tx
            .send(Msg::PrChecks {
                seq: 4,
                number: 12,
                sha: "旧那一版".to_owned(),
                r: Ok(Ci::Passed { total: 9 }),
            })
            .unwrap();
        frame(&mut app);
        assert!(
            matches!(app.board.prs[0].ci, Ci::NotFetched),
            "sha 对不上的检查汇总被涂上了：{:?}",
            app.board.prs[0].ci
        );
        assert_eq!(app.board.outstanding(), 2, "sha 对不上的检查那一笔把自己解了");
        // 对上的那一笔才落地：行上和缓存各一份（缓存是「按刷新」之后不必再问的依据）。
        app.tx
            .send(Msg::PrDetail { seq: 4, number: 12, sha: sha.clone(), r: Ok("clean".to_owned()) })
            .unwrap();
        app.tx
            .send(Msg::PrChecks {
                seq: 4,
                number: 12,
                sha: sha.clone(),
                r: Ok(Ci::Passed { total: 2 }),
            })
            .unwrap();
        frame(&mut app);
        assert_eq!(app.board.prs[0].mergeable_state, "clean", "对得上 sha 的那一笔反而没涂进去");
        assert!(matches!(app.board.prs[0].ci, Ci::Passed { total: 2 }), "检查汇总没落到行上");
        assert_eq!(app.board.outstanding(), 0, "两笔都落地了还占着并发额度");
        let f = app.board.facts.get(&(12, sha)).expect("落地的结果要进缓存");
        assert_eq!(f.detail.as_deref(), Some("clean"));
        assert!(matches!(f.checks, Some(Ci::Passed { total: 2 })));
    }

    /// 号对不上的补充回复：丢，而且**不许把那一行的「在途」摘掉**
    /// （和列表那一条同规矩，见 `a_stale_board_reply_is_dropped_and_a_matching_one_lands`：
    /// 提前摘 = 真回复还没落地，栏上就不转了，用户以为这一行没什么可等的）。
    /// 详情与检查各问一遍：那两道 `seq` 闸是分开写在两个分支里的，只验一边等于另一边没闸。
    #[test]
    fn a_stale_enrich_reply_is_dropped_without_ending_the_wait() {
        let mut app = board_fix(vec![pr(12, "那一版", "blocked")]);
        app.board_seq = 9;
        let sha = app.board.prs[0].head_sha.clone();
        app.board.asked.insert(((12u32, sha.clone()), Ask::Detail));
        app.board.asked.insert(((12u32, sha.clone()), Ask::Checks));
        let one = app.board.prs[0].clone();
        assert!(app.board.row_fetching(&one), "夹具摆的在途账没生效");
        app.tx
            .send(Msg::PrDetail { seq: 8, number: 12, sha: sha.clone(), r: Ok("clean".to_owned()) })
            .unwrap();
        frame(&mut app);
        assert_eq!(app.board.prs[0].mergeable_state, "blocked", "旧号的回复被采纳了");
        assert!(app.board.row_fetching(&one), "丢掉的旧回复把「在途」摘了：真回复回来之前栏上不转了");
        // 逐笔的账：一行两个请求，`row_fetching` 只看「有没有在转」分不出哪一格被提前解了，
        // 所以这里按笔数问（那个数同时是并发上限的依据，见 `the_extra_fetch_caps_…`）。
        assert_eq!(app.board.outstanding(), 2, "丢掉的那一笔把自己的在途解了：剩 1 笔");
        app.tx
            .send(Msg::PrDetail { seq: 9, number: 12, sha: sha.clone(), r: Ok("clean".to_owned()) })
            .unwrap();
        frame(&mut app);
        assert_eq!(app.board.prs[0].mergeable_state, "clean", "对得上号的回复反而被丢了");
        assert_eq!(app.board.outstanding(), 1, "详情落地却没解它那笔在途");
        assert!(
            app.board.row_fetching(&one),
            "详情落地了，检查那笔还在飞，这一行却不转了：一行有两个请求，账不能并成一笔"
        );
        // 检查那一格同一道 `seq` 闸：旧号的绿不许涂进来，也不许替这一行解在途。
        app.tx
            .send(Msg::PrChecks { seq: 8, number: 12, sha: sha.clone(), r: Ok(Ci::Passed { total: 3 }) })
            .unwrap();
        frame(&mut app);
        assert!(
            matches!(app.board.prs[0].ci, Ci::NotFetched),
            "旧号的检查汇总被采纳了：{:?}",
            app.board.prs[0].ci
        );
        assert!(app.board.row_fetching(&one), "丢掉的旧检查回复把「在途」摘了");
        assert_eq!(app.board.outstanding(), 1, "丢掉的那笔检查把自己解了");
        app.tx
            .send(Msg::PrChecks { seq: 9, number: 12, sha, r: Ok(Ci::Passed { total: 3 }) })
            .unwrap();
        frame(&mut app);
        assert!(matches!(app.board.prs[0].ci, Ci::Passed { total: 3 }), "对得上号的检查汇总反而被丢了");
        assert!(!app.board.row_fetching(&one), "两个请求都落地了却还挂在在途");
        assert_eq!(app.board.outstanding(), 0, "两笔都落地了还在占着并发额度");
    }

    /// 第一次打开这一栏（库里那本账是空的）不该满屏蓝点：这一趟里落下来的结论只进账。
    /// 三个时刻各问一遍：①结论还在飞（账本空着，靠 `seeding` 那一挡，不是靠巧）；
    /// ②结论落齐了才建账；③之后真的动一次（这里让 CI 换个汇总）才点亮，
    /// 否则这一枚点在第二代用户那里就成了永远不亮的装饰。
    #[test]
    fn the_first_visit_seeds_the_ledger_instead_of_lighting_every_dot() {
        let mut app = board_fix(Vec::new());
        app.board_seq = 2;
        app.board.seen.clear();
        // ① 列表落地时那两格还在飞：`outstanding() > 0` → 这一趟还没走完，不建账。
        // 账本此刻是空的，没有 `is_new` 里 `seeding` 那一挡，每行都会读成「没看过 = 有新动静」。
        for n in [12u32, 13] {
            let sha = format!("{n:0>7}");
            app.board.asked.insert(((n, sha.clone()), Ask::Detail));
            app.board.asked.insert(((n, sha), Ask::Checks));
        }
        app.tx
            .send(board_reply(2, vec![pr(12, "甲", "clean"), pr(13, "乙", "blocked")]))
            .unwrap();
        let out = frame(&mut app);
        assert_eq!(app.board.outstanding(), 4, "夹具摆的在途没生效");
        assert!(app.board.seen.is_empty(), "两格还在飞就建账：会把「还没结论」那一版签进账本");
        assert_eq!(board_dots(&out).len(), 0, "首访、结论还在飞的时候就把每条都标成「有新动静」");
        // ② 四笔结论落齐 → 这一趟走完，才建账。
        for n in [12u32, 13] {
            let sha = format!("{n:0>7}");
            let ms = if n == 12 { "clean" } else { "blocked" };
            app.tx
                .send(Msg::PrDetail { seq: 2, number: n, sha: sha.clone(), r: Ok(ms.to_owned()) })
                .unwrap();
            app.tx
                .send(Msg::PrChecks { seq: 2, number: n, sha, r: Ok(Ci::Passed { total: 3 }) })
                .unwrap();
        }
        let out = frame(&mut app);
        assert_eq!(app.board.outstanding(), 0, "结论都落地了还占着在途，建账永远等不到");
        assert_eq!(app.board.seen.len(), 2, "首次打开没把这两行进账（下次进来会整栏都亮）");
        assert!(app.board.seeding, "进账之后这一趟还该标记成「第一次看」，直到关栏");
        assert_eq!(board_dots(&out).len(), 0, "第一次看就把每条都标成「有新动静」");
        // 关掉再打开 = `seeding` 结束（见 `land` 里那一支）：账本对得上，还是不该有蓝点。
        app.board.seeding = false;
        let out = frame(&mut app);
        assert_eq!(board_dots(&out).len(), 0, "切走再回来，看过的那两条又亮了");
        // ③ 真的动一次：签名换了才亮。
        let sha = app.board.prs[0].head_sha.clone();
        app.tx
            .send(Msg::PrChecks { seq: 2, number: 12, sha, r: Ok(Ci::Passed { total: 7 }) })
            .unwrap();
        let out = frame(&mut app);
        assert_eq!(board_dots(&out).len(), 1, "CI 换了汇总没点亮蓝点（签名白换了）");
    }

    /// 详情回 `unknown`（GitHub 那一格是后台补的，实测第一次常常就是它）不当结论落地：
    /// 排一次到点重问，**试够两次**才认下来。
    /// 少了这一条，那一行会挂着「还没算出来」直到用户手动刷新；上限是为了 CI 永远在跑的
    /// 仓库不会把这一格变成无休止的重发。
    #[test]
    fn an_unknown_mergeable_state_is_asked_again_before_it_becomes_the_answer() {
        let mut app = board_fix(vec![pr(12, "那一版", "")]);
        app.board_seq = 5;
        let sha = app.board.prs[0].head_sha.clone();
        let key = (12u32, sha.clone());
        app.board.asked.insert((key.clone(), Ask::Detail));
        let send = |app: &mut Gitx, ms: &str| {
            app.tx
                .send(Msg::PrDetail { seq: 5, number: 12, sha: sha.clone(), r: Ok(ms.to_owned()) })
                .unwrap();
        };
        send(&mut app, "unknown");
        // 把 egui 时钟拨到 100s：排的那一时刻该是「这一帧 + `DETAIL_RETRY_SECS`」。
        // 写成当帧（`Some(now)`）的话下一帧就重发，这一格变成每帧一次的循环。
        frame_at_time(&mut app, 100.0);
        let f = app.board.facts.get(&key).expect("这一笔该进缓存");
        assert!(f.detail.is_none(), "`unknown` 被当成结论落地了：这一行再也不会被看一眼");
        assert!(f.retry_at.is_some(), "没排到点重问");
        assert_eq!(f.detail_tries, 0, "一笔都还没重问，计数就动了");
        let at = f.retry_at.unwrap();
        assert!(
            (at - (100.0 + DETAIL_RETRY_SECS)).abs() < 0.001,
            "重问排在 {at}，不是「这帧的 100 + 间隔 {DETAIL_RETRY_SECS}」"
        );
        // 没到点：不许偷跑。
        assert_eq!(app.retry_unknown_details(at - 0.1), Some(at), "没到点却没给出下一次到点");
        assert!(app.board.asked.contains(&(key.clone(), Ask::Detail)), "没到点就把这一格放开重发了");
        // 到点：摘账 + 记一次，重发交给 `enrich_rows`（它只补看得见的行）。
        assert_eq!(app.retry_unknown_details(at + 0.1), None, "到点之后还挂着一个待排的重问");
        assert_eq!(app.board.facts[&key].detail_tries, 1, "重问没记账");
        assert!(!app.board.asked.contains(&(key.clone(), Ask::Detail)), "到点重问却没摘在途账，enrich 不会重发");
        // 第二笔还是 `unknown`：还能再排一次（上限 2）。
        app.board.asked.insert((key.clone(), Ask::Detail));
        send(&mut app, "unknown");
        frame(&mut app);
        assert!(app.board.facts[&key].retry_at.is_some(), "第二次 `unknown` 就该放弃重问了（上限是两次）");
        let at = app.board.facts[&key].retry_at.unwrap();
        app.retry_unknown_details(at + 0.1);
        app.board.asked.insert((key.clone(), Ask::Detail));
        send(&mut app, "unknown");
        frame(&mut app);
        let f = &app.board.facts[&key];
        assert_eq!(f.detail.as_deref(), Some("unknown"), "试够两次之后要把 `unknown` 认下来，让状态那句老实说「还没算出来」");
        assert_eq!(app.retry_unknown_details(at + 1.0), None, "认下来之后还排着第三次重问");
        // 上限那一挡自己也要问得出：账上同时挂着「到点时刻」和「已经试够」时，
        // 既不摘账（= 不会再发一次），也不把这一格排进下一次重绘（否则静止的窗口每 4 秒醒一次，永远不停）。
        let spent = (13u32, "0000013".to_owned());
        app.board.prs.push(pr(13, "另一条", ""));
        let f = app.board.facts.entry(spent.clone()).or_default();
        f.detail_tries = DETAIL_RETRY_MAX;
        f.retry_at = Some(7.0);
        app.board.asked.insert((spent.clone(), Ask::Detail));
        assert_eq!(app.retry_unknown_details(8.0), None, "试够的那一笔还排着下一次重绘");
        assert_eq!(app.board.facts[&spent].detail_tries, DETAIL_RETRY_MAX, "试够的那一笔又被记了一次");
        assert!(
            app.board.asked.contains(&(spent.clone(), Ask::Detail)),
            "试够的那一笔被摘了账：下一帧 `enrich_rows` 会再发一次，无休止"
        );
    }

    /// 「等 4 秒再问」得真的有人上闹钟：没有那句 `request_repaint_after`，静止的窗口不会
    /// 自己醒来，用户不动鼠标这一行就永远停在「还没算出来」。egui 的 repaint observer
    /// 量得到这条命令，无头门禁不必真等 4 秒（也不会真的弹浏览器那一类副作用）。
    #[test]
    fn the_scheduled_reask_arms_a_wakeup() {
        let mut app = board_fix(vec![pr(12, "那一版", "")]);
        app.board_seq = 5;
        let sha = app.board.prs[0].head_sha.clone();
        app.board.asked.insert(((12u32, sha.clone()), Ask::Detail));
        let ctx = egui::Context::default();
        style(&ctx);
        let delays: std::sync::Arc<std::sync::Mutex<Vec<f64>>> = std::sync::Arc::default();
        {
            let d = delays.clone();
            ctx.set_repaint_observer(move |info| d.lock().unwrap().push(info.delay.as_secs_f64()));
        }
        let mut input = raw_input(Vec::new());
        input.time = Some(100.0);
        app.tx
            .send(Msg::PrDetail { seq: 5, number: 12, sha, r: Ok("unknown".to_owned()) })
            .unwrap();
        let mut out = ctx.run_ui(input, |ui| app.shell(ui));
        out.textures_delta.clear();
        let ds = delays.lock().unwrap().clone();
        assert!(
            ds.iter().any(|s| (s - DETAIL_RETRY_SECS).abs() < 0.01),
            "重问没上闹钟（看到的重绘延迟：{ds:?}）——静止的窗口不会自己醒来"
        );
    }

    /// 「按刷新」之后列表是新的（那两格空着），但 `(号, sha)` 的缓存还有效 → 落地那一刻
    /// 就涂回去（`Msg::PullRequests` 那一段调的 `apply_facts`）：同一版提交不该被再问第二遍。
    /// 反半边：sha 变了就不涂 —— 那是另一版提交，旧结论对它没有任何意义。
    /// 走的是**真回复**而不是直接叫 `apply_facts`，否则「列表落地忘了涂」这一变异没人红。
    #[test]
    fn the_facts_cache_is_repainted_on_a_refresh_and_dropped_when_the_sha_moves() {
        let mut app = board_fix(Vec::new());
        app.board_seq = 6;
        let mut one = pr(12, "同一版", "");
        one.head_sha = "aaaaaaaa".to_owned();
        let mut two = pr(13, "换了版", "");
        two.head_sha = "bbbbbbbb".to_owned();
        app.board.facts.insert(
            (12, "aaaaaaaa".to_owned()),
            RowFacts {
                detail: Some("clean".to_owned()),
                checks: Some(Ci::Passed { total: 2 }),
                ..Default::default()
            },
        );
        // 上一版提交的那条缓存：号一样、sha 不一样 → 谁都不许涂。
        app.board.facts.insert(
            (13, "上一版".to_owned()),
            RowFacts { detail: Some("dirty".to_owned()), ..Default::default() },
        );
        app.tx.send(board_reply(6, vec![one, two])).unwrap();
        frame(&mut app);
        assert_eq!(app.board.prs[0].mergeable_state, "clean", "刷新之后缓存没涂回同一版那一行");
        assert!(matches!(app.board.prs[0].ci, Ci::Passed { total: 2 }), "缓存里的检查汇总没涂回去");
        assert_eq!(app.board.prs[1].mergeable_state, "", "sha 不同的那一行被同一本缓存串到了");
    }

    /// 声明了这两格、却**拼不出请求**的一家（`NoUrl` 就是它）：状态列不许因此卡在
    /// 「正在看它卡在哪」—— 没有东西在飞，那句就是骗人。
    /// 这条同时钉住「拼不出请求 = 这一行永远不会有结果，记成已经回过了」那一段。
    #[test]
    fn a_provider_that_cannot_build_the_request_says_not_computed_instead_of_waiting() {
        let mut app = board_fix(vec![pr(12, "那一版", "blocked")]);
        with_no_url(&mut app);
        let out = frame(&mut app);
        let f = app.board.facts.get(&(12, app.board.prs[0].head_sha.clone())).expect("问过的行要留痕");
        assert_eq!(f.detail.as_deref(), Some(""), "拼不出请求却没记成「回过了」：下一帧又拼一次");
        assert!(matches!(f.checks, Some(Ci::Unknown)), "检查那一格也一样");
        assert!(!app.board.row_fetching(&app.board.prs[0].clone()), "压根没在飞却说「正在看它卡在哪」");
        let words: Vec<String> = side_texts(&out).into_iter().map(|(s, _)| s).collect();
        assert!(
            words.iter().any(|s| s.contains("状态还没算出来")),
            "这一行该老实说「还没算出来」：{words:?}"
        );
    }

    /// 没绑令牌 = 一行都不问，而且**不许**把「拼不出请求」记成「这一行取过了」：
    /// 用户回头绑上令牌、按一下刷新，那些行还得能被补。
    /// 和 `fetch_board` 同一条规矩（原因当场写在栏上、不转圈到超时）。
    /// 这一条问的是记在 `board.error` 上那句 —— 有行的时候栏上画的是行，不是这行原因，
    /// 而「有行又没令牌」只在令牌被撤掉之后出现，那一句该去的是提示带。
    #[test]
    fn without_a_token_not_a_single_row_is_asked() {
        let mut app = board_fix(vec![pr(12, "那一版", "blocked")]);
        frame(&mut app);
        assert!(
            app.board.facts.is_empty(),
            "没令牌也把行进过补取账（绑上之后那些行永久 blank）"
        );
        assert!(app.board.asked.is_empty(), "没令牌也把在途账占了：那一行会一直说「正在看」");
        let why = app.board.error.clone().unwrap_or_default();
        assert!(why.contains("未绑定"), "没令牌这件事没被记下来：{why:?}");
    }

    /// 一次刷屏最多补 `ENRICH_IN_FLIGHT` 行，剩下的等下一帧。
    /// 不限并发 = 用户滚一下就把带宽和平台的速率预算一次打爆，而这一栏的第一承诺是「快」。
    #[test]
    fn the_extra_fetch_caps_how_many_rows_are_in_flight_at_once() {
        let rows: Vec<PullRequest> = (1..=12).map(|n| pr(n, &format!("行{n}"), "")).collect();
        let mut app = board_fix(rows);
        with_no_url(&mut app);
        // 先把额度占满：六格「发出去了、还没回来」（sha 就是夹具给那一行的，键对得上）。
        for n in 1..=6u32 {
            app.board.asked.insert(((n, format!("{n:0>7}")), Ask::Detail));
        }
        frame(&mut app);
        assert!(app.board.facts.is_empty(), "额度还满着就继续补下一行：一次刷屏把并发打满");
        // 腾出额度（这一帧起它就该往下补）。
        app.board.asked.clear();
        frame(&mut app);
        assert!(!app.board.facts.is_empty(), "腾出额度之后一行都没补");
    }

    /// 状态那一句的**颜色**按挡路的事走（§原则①「颜色只给状态和层级，不装饰」）：
    /// 冲突=红、可以合=绿、被拦=墨蓝、真挂了的检查=黄、不挡路的/不急着办的=更灰、认不出=次要灰。
    /// 这几档是自拍（spec 没给哪档配哪枚色），登记在 DESIGN §7；判据按**每一档各一**问，
    /// 只验「红的那条是红」会被「所有状态都染红」这种变异放过。
    ///
    /// 状态现在由**两轴**拼出来（检查 × 平台的合并格），所以这里每一行都要把 `ci`
    /// 摆成那一档要求的形状：只改 `mergeable_state` 已经点不到 CI 那几档了。
    /// 九行是这块画布量得到的上限：`WIN_H 545` 扣掉顶栏、状态带和筛选框，第十行的那半格
    /// 已经出界（它进了补取名单，见 `only_the_rows_inside_the_viewport_enter_the_extra_fetch`，
    /// 但那一句字没画在窗口里，`side_galley` 就找不到它）。
    /// 剩下四档（`已合并 / 已关闭 / 还没有检查 / 正在看`）在
    /// `the_quiet_statuses_are_all_secondary_grey`，旁证那一句在
    /// `a_failure_sharing_its_job_name_with_another_row_says_so`。
    #[test]
    fn the_status_line_is_coloured_by_what_blocks_it() {
        let mut draft = pr(6, "己己", "clean");
        draft.draft = true;
        let mut ready = pr(2, "乙乙", "clean");
        ready.ci = Ci::Passed { total: 3 };
        let mut review = pr(3, "丙丙", "blocked");
        review.ci = Ci::Passed { total: 2 };
        let mut broke = pr(4, "丁丁", "");
        broke.ci = Ci::Failed { failed: vec!["cargo test".to_owned(), "clippy".to_owned()] };
        let mut behind = pr(8, "辛辛", "behind");
        behind.ci = Ci::Passed { total: 1 };
        let mut running = pr(10, "癸癸", "");
        running.ci = Ci::Running { passed: 1, failed: 0, pending: 2 };
        let mut warned = pr(11, "甲一", "unstable");
        warned.ci = Ci::Failed { failed: vec!["e2e".to_owned()] };
        let mut app = board_fix(vec![
            pr(1, "甲甲", "dirty"),
            ready,
            review,
            broke,
            pr(5, "戊戊", ""),
            draft,
            behind,
            running,
            warned,
        ]);
        let out = frame(&mut app);
        for (status, want) in [
            ("有冲突 · 需要作者处理", DANGER),
            ("可以合并", ADD_FG),
            ("等待评审", ACCENT_INK),
            ("2 个检查没通过", WARN_FG),
            ("状态还没算出来", TEXT_SECONDARY),
            ("草稿 · 作者还没准备好", TEXT_MUTED),
            ("落后于目标分支 · 先更新", ACCENT_INK),
            ("CI 正在跑", TEXT_SECONDARY),
            ("1 个检查没过 · 但不挡合并", TEXT_MUTED),
        ] {
            let (got, ..) = side_galley(&out, status);
            assert_eq!(got, want, "状态那句「{status}」的颜色没按挡路的事走");
        }
    }

    /// 剩下四档都是**不挡路**的事 → 一律次要灰：`已合并`、`已关闭`、
    /// 「最新提交上还没有检查」，还有「正在看它卡在哪」—— 最后那一档额外要一枚
    /// **真的在飞**的补充请求（`asked` 里有、`facts` 里还没结出结果）。
    /// 不这么摆就会把「压根没去取」画成「正在取」：那一句是给 Gitee 那种不给
    /// 详情端点的一家准备的，对它说「正在看」是骗人。
    #[test]
    fn the_quiet_statuses_are_all_secondary_grey() {
        let mut merged = pr(2, "乙乙", "clean");
        merged.state = "merged".to_owned();
        let mut closed = pr(3, "丙丙", "dirty");
        closed.state = "closed".to_owned();
        let mut bare = pr(9, "壬壬", "");
        bare.ci = Ci::NoChecks;
        let waiting = pr(12, "甲二", "blocked");
        let mut app = board_fix(vec![merged, closed, bare, waiting.clone()]);
        app.board.asked.insert(((12, waiting.head_sha.clone()), Ask::Detail));
        let out = frame(&mut app);
        for status in ["已合并", "已关闭", "最新提交上还没有检查", "正在看它卡在哪"] {
            let (got, ..) = side_galley(&out, status);
            assert_eq!(got, TEXT_SECONDARY, "不挡路的那句被染成了要办的事：{status}");
        }
        // 「blocked」在没有检查时**不许**说成「等待评审」：万一是检查挡着呢，
        // 这句把活派给了错的人。上面那一行画的是「正在看」，不是这一句。
        let words: Vec<String> = side_texts(&out).into_iter().map(|(s, _)| s).collect();
        assert!(!words.iter().any(|s| s.contains("等待评审")), "{words:?}");
    }

    /// 旁证：同一个 job 在**别条 PR** 上也挂着 → 那句改口成「在别的 PR 上也挂」，
    /// 颜色从黄退成更灰（一件不必急着办的事不该报警）。
    /// 反半边问两次：①别行**还没取到检查**（沉默不是绿）；②别行红着但挂的是**另一个 job**
    /// （名字对不上不算同一件事）。②是这一批补的：只摆「别行也红」的话，
    /// 把名字比对删掉判据照样全绿。
    #[test]
    fn a_failure_sharing_its_job_name_with_another_row_says_so() {
        let mut one = pr(1, "甲甲", "");
        one.ci = Ci::Failed { failed: vec!["cargo test".to_owned()] };
        let mut two = pr(2, "乙乙", "");
        two.ci = Ci::Failed { failed: vec!["cargo test".to_owned(), "clippy".to_owned()] };
        let mut app = board_fix(vec![one, two]);
        assert!(app.board.failing_elsewhere(1), "同名的失败在别条 PR 上挂着却没算成旁证");
        assert!(app.board.failing_elsewhere(2), "反方向也一样，旁证不该只朝一条数");
        let out = frame(&mut app);
        let (shared, ..) = side_galley(&out, "1 个失败 · 在别的 PR 上也挂");
        assert_eq!(shared, TEXT_MUTED, "「大概与本次改动无关」那句还在报警");

        let mut lone = pr(3, "丙丙", "");
        lone.ci = Ci::Failed { failed: vec!["只有它有".to_owned()] };
        let mut quiet = pr(4, "丁丁", "");
        quiet.ci = Ci::NotFetched;
        let mut solo = board_fix(vec![lone, quiet]);
        assert!(!solo.board.failing_elsewhere(3), "别条 PR 压根没挂这个 job，旁证却成了");
        let words: Vec<String> = side_texts(&frame(&mut solo)).into_iter().map(|(s, _)| s).collect();
        assert!(
            words.iter().any(|s| s.starts_with("1 个检查没通过")),
            "没有旁证时该只报几个没过：{words:?}"
        );
        assert!(
            !words.iter().any(|s| s.contains("在别的 PR 上也挂")),
            "没有旁证却说了「在别的 PR 上也挂」"
        );

        // 反半边二：别行也红着，但挂的是**另一个 job** → 不算旁证。
        // 少了这一段，「同名才算」那半其实被「别行也是红的」顶替了
        // ——把名字比对删掉，上面那些判据照样全绿（这一批实测到的假绿）。
        let mut ours = pr(5, "戊戊", "");
        ours.ci = Ci::Failed { failed: vec!["cargo test".to_owned()] };
        let mut other_job = pr(6, "己己", "");
        other_job.ci = Ci::Failed { failed: vec!["clippy".to_owned()] };
        let mut unlike = board_fix(vec![ours, other_job]);
        assert!(
            !unlike.board.failing_elsewhere(5),
            "别行挂的是另一个 job，名字都对不上就算成了旁证"
        );
        let words: Vec<String> = side_texts(&frame(&mut unlike)).into_iter().map(|(s, _)| s).collect();
        assert!(
            !words.iter().any(|s| s.contains("在别的 PR 上也挂")),
            "不同名的两行红着也说成了「大概无关」：{words:?}"
        );
    }

    /// 「这一栏一行都没有」是四件不同的事，各说各的一句。摆那三位旗子就够了，
    /// 所以这里直接开板子（`host` 用真 `GitHub`，不走 `show_board` —— 那条通路会起线程）。
    fn empty_board(fetching: bool, loaded: bool, error: Option<&str>) -> Vec<String> {
        let mut app = remote_branches(0);
        app.board_open = true;
        app.board.host = Some(&gitx::provider::GitHub);
        app.board.fetching = fetching;
        app.board.loaded = loaded;
        app.board.error = error.map(str::to_owned);
        side_texts(&frame(&mut app)).into_iter().map(|(s, _)| s).collect()
    }

    #[test]
    fn an_empty_board_says_which_kind_of_empty_it_is() {
        let flying = empty_board(true, false, None);
        assert!(flying.iter().any(|s| s.contains("正在取")), "在飞的那一帧没写「正在取」：{flying:?}");
        assert!(
            !flying.iter().any(|s| s.contains("没有开放的 PR")),
            "请求还在飞就宣布「没有开放的 PR」"
        );
        let none = empty_board(false, true, None);
        assert!(none.iter().any(|s| s.contains("没有开放的 PR")), "取回来是空的却没这么写：{none:?}");
        let not_yet = empty_board(false, false, None);
        assert!(not_yet.iter().any(|s| s.contains("还没有取")), "一次都没取过却写成空列表：{not_yet:?}");
        let bad = empty_board(false, true, Some("GitHub：401 Bad credentials"));
        assert!(bad.iter().any(|s| s.contains("401 Bad credentials")), "失败那一档没把原因写出来：{bad:?}");
    }

    /// 「刷新」那枚按钮得真的重跑一次取数，不能只是把上一帧的牌子按一下。
    /// 夹具**不给令牌**，于是 `fetch_board` 在拼请求那一步就提前 return（不起线程、不连网），
    /// 但它会把 `error` 换成**这一轮**的原因——上一轮那句旧错还挂在栏上就是没重跑。
    #[test]
    fn the_refresh_button_reissues_the_fetch() {
        let mut app = remote_branches(0);
        app.board_open = true;
        app.board.host = Some(&gitx::provider::GitHub);
        app.board.repo_ref = gitx::provider::parse_remote("git@github.com:acme/app.git");
        app.board.loaded = true;
        app.board.error = Some("上一次留下的旧错".to_owned());
        assert!(click_text_exact(&mut app, "刷新"), "看板栏里没有「刷新」那枚按钮");
        let words: Vec<String> = side_texts(&frame(&mut app)).into_iter().map(|(s, _)| s).collect();
        assert!(
            words.iter().any(|s| s.contains("未绑定 GitHub token")),
            "按了刷新却没换成本轮的原因：{words:?}"
        );
        assert!(
            !words.iter().any(|s| s.contains("上一次留下的旧错")),
            "栏上还挂着上一轮的旧错：这一轮根本没跑过"
        );
    }

    /// 设置卡「代码托管」那一页只给**声明了 PR 能力**的 provider 摆令牌格（Codeup 声明零能力，
    /// 给它一格输入框 = 留一格按下去没反应的空壳）。填进去的要三处都认账：屏上那句换成
    /// 「已绑定」、`app.provider_tokens` 里有、库里读得回来（下次启动还是绑着的）。
    #[test]
    fn the_hosting_page_gives_a_token_box_only_to_providers_that_can_pr() {
        let db_file = temp_db("hosting");
        let mut app = loaded();
        app.conn = Some(db::open(db_file.to_str().unwrap()).expect("临时库"));
        assert!(click_tool(&mut app, 10), "设置那一枚按钮没点到");
        assert!(click_card(&mut app, "代码托管"), "偏好卡上没有「代码托管」那一页");
        assert!(card_has(&mut app, "GitHub 访问令牌"), "GitHub 那一格没摆出来");
        assert!(card_has(&mut app, "Gitee 访问令牌"), "Gitee 那一格没摆出来");
        // 「这一格不该在」不能只按名字问：上一版断的是 `Codeup`，可它的 `label()` 写的是
        // 「阿里云 Codeup」——前缀匹配永远撞不上，删掉能力过滤这一变异照样绿（假绿）。
        // 改成数**总共有几格**：两格才是「只给能做的两家」。
        let boxes = warm_frame(&mut app);
        let boxes: Vec<String> = texts(&boxes)
            .into_iter()
            .map(|(s, _)| s)
            .filter(|s| s.contains("访问令牌"))
            .collect();
        assert_eq!(boxes.len(), 2, "令牌格不是两格（只该给声明了 PR 能力的 provider）：{boxes:?}");
        assert!(
            !boxes.iter().any(|s| s.starts_with("阿里云")),
            "声明零能力的阿里云 Codeup 也占了一格：那是个按下去没反应的壳"
        );
        assert!(card_has(&mut app, "未绑定"), "一格都没填时没写「未绑定」");
        assert!(type_into_card(&mut app, "GitHub 访问令牌", "tok-gh"), "那一格点不进去");
        frame(&mut app);
        assert_eq!(
            app.provider_tokens
                .iter()
                .find(|(id, _)| id == "github")
                .map(|(_, t)| t.as_str()),
            Some("tok-gh"),
            "屏上填了却没回到 app 上（看板那边读的就是这一份）"
        );
        assert!(card_has(&mut app, "已绑定 · 只存本机"), "填完令牌那句说明没换成「已绑定」");
        assert_eq!(
            Prefs::load(app.conn.as_ref()).token("github"),
            "tok-gh",
            "没落库：下次启动又是「未绑定」"
        );
        // 关卡再开一次：卡上那一份初值是从 `app.prefs()` 端上去的，`prefs()` 漏了 tokens 这一条
        // 的话，第二次进来写着「未绑定」——数据其实还在（上面三条全绿），屏上却在说谎。
        press(&mut app, egui::Key::Escape);
        assert!(click_tool(&mut app, 10), "第二次点设置没点到");
        assert!(click_card(&mut app, "代码托管"), "第二次进来没有「代码托管」那一页");
        assert!(
            card_has(&mut app, "已绑定 · 只存本机"),
            "重开设置卡却写着「未绑定」：`prefs()` 那份初值漏了令牌这一条"
        );
        let _ = std::fs::remove_file(&db_file);
    }

    /// 「看过」那本账落在库里的**那一本**上：换 app、同一份库，蓝点不该重新亮起来。
    /// 第二次进来走的是真通路 `show_board()`，但**不给令牌**——它在 `fetch_board` 里提前
    /// return，不起线程，于是「认 provider + 读回看过」这两步能无头跑完。
    #[test]
    fn the_board_reads_the_already_seen_marks_back_out_of_the_database() {
        let db_dir = std::env::temp_dir().join(format!("gitx-board-seen-{}", std::process::id()));
        std::fs::create_dir_all(&db_dir).expect("临时目录");
        let db_file = db_dir.join("gate.db");
        let mut app = board_fix(vec![pr(12, "看过那条", "clean")]);
        app.conn = Some(db::open(db_file.to_str().unwrap()).expect("临时库"));
        let ctx = egui::Context::default();
        style(&ctx);
        let at = locate(&ctx, &mut app, "#12 看过那条").expect("看板栏里没有那条 PR");
        click_at(&ctx, &mut app, at);
        let key = app.board.seen_key().expect("夹具认得出 GitHub");
        let saved = db::get_setting(app.conn.as_ref().unwrap(), &key)
            .expect("读库里那条记录")
            .expect("库里根本没有那个键：点一条 PR 之后没写回「看过」");
        assert!(saved.contains("\"12\""), "点过之后库里没有那条 PR 的记录：{saved}");

        let mut again = remote_branches(0);
        again.conn = Some(db::open(db_file.to_str().unwrap()).expect("临时库"));
        again.show_board();
        again.board.prs = vec![pr(12, "看过那条", "clean")];
        let fresh = again.board.prs[0].clone();
        assert!(
            !again.board.is_new(&fresh),
            "切走再回来，看过的那条又亮了蓝点：「看过」没从库里读回来"
        );
        let _ = std::fs::remove_dir_all(&db_dir);
    }

    /// 一本读不懂的「看过」记录该退成**没看过**，而不是把蓝点永久钉死（同 `flag()` 那条规矩）。
    /// 顺手钉两件和键名有关的事：
    /// - provider id 和 `owner/repo` 都得在键里，否则 fork 之间会共用同一本；
    /// - 换代：值从 `updated_at` 串换成**签名**之后前缀多了那个 2。旧账本里的每一句
    ///   都对不上任何新签名，逐条比会把每一条都判成「动过」= 一进来满屏蓝点，
    ///   而那正是「切走再回来不该满屏蓝点」要防的事。换代要的是**整本作废**，
    ///   所以这里同时塞一份**能读懂**的 v1 记录：读了它判据就红。
    #[test]
    fn a_mangled_seen_record_falls_back_to_nothing_seen() {
        let db_dir = std::env::temp_dir().join(format!("gitx-board-mangled-{}", std::process::id()));
        std::fs::create_dir_all(&db_dir).expect("临时目录");
        let db_file = db_dir.join("gate.db");
        {
            let seed = db::open(db_file.to_str().unwrap()).expect("临时库");
            // 换代前那一本：格式完全读得懂，但它是按 `updated_at` 记账的。
            db::set_setting(&seed, "pr_seen_github_acme_app", r#"{"12":"2026-10-20T01:00:00Z"}"#)
                .expect("塞一份旧账本");
            // 换代后的这一本：读不懂 → 当没看过。
            db::set_setting(&seed, "pr_seen2_github_acme_app", "{ 这不是 JSON").expect("塞一段坏记录");
        }
        let mut app = remote_branches(0);
        app.conn = Some(db::open(db_file.to_str().unwrap()).expect("临时库"));
        app.show_board();
        assert_eq!(
            app.board.seen_key(),
            Some("pr_seen2_github_acme_app".to_owned()),
            "「看过」那本账的键名不对：provider id 和 owner/repo 都得在键里（否则 fork 共用一本），\
             签名换代还得换代前缀（否则旧账本逐条误判成「动过」）"
        );
        let one = pr(12, "甲乙", "clean");
        app.board.prs = vec![one.clone()];
        assert!(app.board.is_new(&one), "读不懂的「看过」记录把蓝点钉死了（该当没看过）");
        let _ = std::fs::remove_dir_all(&db_dir);
    }

    /// 底置筛选框在看板档筛的是**这一栏**：留下的行还在、被滤掉的整行（连状态那句）都不在。
    /// 后半条问的是「筛过之后点一行，开的还是它自己那条 PR」——行上带的必须是原始下标，
    /// 按筛完的位置取就会开到别条。
    #[test]
    fn the_sidebar_filter_narrows_the_board_and_rows_keep_their_own_pr() {
        let mut app = board_fix(vec![pr(12, "冲突那条", "dirty"), pr(13, "可以合那条", "clean")]);
        app.side_filter = "可以合".to_owned();
        let words: Vec<String> = side_texts(&frame(&mut app)).into_iter().map(|(s, _)| s).collect();
        assert!(words.iter().any(|s| s.starts_with("#13")), "筛完连该留的那行都没了：{words:?}");
        assert!(!words.iter().any(|s| s.starts_with("#12")), "滤掉的 #12 还挂在栏上");
        assert!(
            !words.iter().any(|s| s.contains("有冲突 · 需要作者处理")),
            "行没了，它那句状态还在栏里"
        );

        let ctx = egui::Context::default();
        style(&ctx);
        let at = locate(&ctx, &mut app, "#13 可以合那条").expect("筛完之后那行没了");
        click_at(&ctx, &mut app, at);
        let mut out = ctx.run_ui(raw_input(Vec::new()), |ui| app.shell(ui));
        out.textures_delta.clear();
        let urls: Vec<String> = out
            .platform_output
            .commands
            .iter()
            .filter_map(|c| match c {
                egui::OutputCommand::OpenUrl(u) => Some(u.url.clone()),
                _ => None,
            })
            .collect();
        assert_eq!(
            urls,
            vec!["https://github.com/acme/app/pull/13".to_owned()],
            "筛过之后点 #13 开的却是别的 PR：行上带的不是原始下标"
        );
    }

    // ------------------------------------------------------------ 双语判据（S7-a）

    /// 一帧里画出的**每一段**文字，按 section 切。
    ///
    /// 不用现成的 `texts()`（一整块 galley）：一行里常常「外壳的文案 + 仓库的内容」排在
    /// 一起（hunk 头、带路径的按钮标题、状态那句）。整块去判「有没有汉字」就会把数据算成
    /// 漏翻——判据要么当场假红，要么被人一路加白名单加到最后什么都不红。
    fn painted_sections(out: &egui::FullOutput) -> Vec<String> {
        let mut v = Vec::new();
        for shape in &out.shapes {
            let egui::Shape::Text(t) = &shape.shape else { continue };
            for s in &t.galley.job.sections {
                let r = s.byte_range.start.0..s.byte_range.end.0;
                v.push(t.galley.job.text[r].to_owned());
            }
        }
        v
    }

    /// 英文档**允许**画出来的汉字，整段相等才算：语言选择器里那枚选项写的是它的母语名
    /// （翻成 "Chinese" 反而让不会英文的人找不到切回去的那格）。
    /// 用相等而不是包含——漏翻那句只要夹着别的字，就照样红。
    const EN_ALLOWED_HAN: [&str; 1] = ["中文"];

    fn han_hits(out: &egui::FullOutput, where_: &str) -> Vec<String> {
        painted_sections(out)
            .into_iter()
            .filter(|s| gitx::lang::has_han(s) && !EN_ALLOWED_HAN.contains(&s.trim()))
            .map(|s| format!("{where_} → {s:?}"))
            .collect()
    }

    /// 要扫的每一帧 = 人真会看到的一屏，不是为判据编出来的状态：首页、空态、日志/文件/差异、
    /// 层级序那一档、分离 HEAD + 进行中的合并 + 冲突文件、某条提交的改动列表、侧栏（远端展开
    /// + 贮藏 + 标签）、搜索、文件历史浮层、看板（十档状态 + 四种「一栏没有东西」），
    /// 以及**每一张模态卡**（设置的四个页签、添加仓库的三个档、十张确认卡各一张）。
    ///
    /// 数据一律 ASCII（`filled_en` 那段理由），所以这一批帧里落下的汉字只可能是外壳自己的话。
    /// 在 EN 档位上构建 = 快照里那些**缓存下来的文案**（药丸、日期）也是英文，正是判据要的。
    fn en_states() -> Vec<(String, Gitx)> {
        let mut v: Vec<(String, Gitx)> = Vec::new();
        let mut push = |name: &str, app: Gitx| v.push((name.to_owned(), app));

        // ---- 首页（书签列表 + 托管那几枚）与没开仓库的空态
        {
            let mut home = blank();
            home.home = true;
            home.repos = vec![Repo {
                id: None,
                path: "/fixture/alpha".to_owned(),
                name: "alpha".to_owned(),
                added_at: None,
                last_fetched_at: None,
                group_name: "work".to_owned(),
            }];
            push("首页", home);
        }
        push("空仓库视图", blank());

        // ---- 手上没有仓库时按工具条那三枚：三句「先说什么」的提示，走的是 note 那条通路
        // （不动 git、不开浏览器、不起 HTTP），文案由外壳现拼，所以扫得着。
        for i in 0..3 {
            let mut app = blank();
            click_tool(&mut app, i);
            push(&format!("没有仓库时按工具条第 {i} 枚"), app);
        }

        // ---- 主视图：日志 + 文件表 + 差异（hunk 头、行号栏、底部暂存带都在这一帧里）
        push("日志 / 文件 / 差异", loaded_en());
        {
            let mut app = loaded_en();
            app.topo = true;
            push("日志（层级序那一档）", app);
        }

        // ---- 分离 HEAD + 进行中的合并 + 一条未合并文件：状态行、横幅、冲突那一组
        {
            let mut app = loaded_en();
            let snap = app.snap.as_mut().expect("loaded_en 造好了快照");
            snap.status.detached_at = Some("a0001".to_owned());
            snap.status.repo_state = "merge".to_owned();
            snap.status.files.push(FileStatus {
                path: "src/conflict.rs".to_owned(),
                old_path: None,
                index_status: ChangeStatus::Unmerged,
                worktree_status: ChangeStatus::Unmerged,
                staged: false,
            });
            push("分离 HEAD + 合并中 + 冲突", app);
        }

        // ---- 选中某条提交：那一栏没有方框，走的是第二条画字通路
        {
            let mut app = loaded_en();
            app.sel = Sel::Commit(0);
            app.commit_files = vec![
                DiffEntry {
                    path: "src/changed.rs".to_owned(),
                    old_path: None,
                    status: ChangeStatus::Modified,
                    additions: 4,
                    deletions: 2,
                },
                DiffEntry {
                    path: "docs/added.md".to_owned(),
                    old_path: None,
                    status: ChangeStatus::Renamed,
                    additions: 1,
                    deletions: 0,
                },
            ];
            push("某条提交的改动列表", app);
        }

        // ---- 侧栏：远端那一栏点开 + 一条贮藏 + 一个标签（三组标题、计数、空那一组的话）
        {
            let mut app = remote_branches_en(4);
            let snap = app.snap.as_mut().expect("remote_branches_en 造好了快照");
            snap.stashes.push(Stash {
                index: 0,
                oid: "0".repeat(40),
                message: "keep it warm".to_owned(),
                date: "2026-10-20T11:41:07+08:00".to_owned(),
            });
            snap.tags.push(Tag { name: "v1.0".to_owned(), target: snap.commits[0].id.clone(), annotated: false });
            let origin = snap.remotes[0].name.clone();
            app.remote_open = vec![origin];
            push("侧栏（远端展开 + 贮藏 + 标签）", app);
        }

        // ---- 搜索面板：那一格输入框 + 命中行（命中是数据，面板的话是外壳的）
        {
            let mut app = loaded_en();
            let (commit, badges, date) = {
                let snap = app.snap.as_ref().expect("loaded_en 造好了快照");
                (snap.commits[0].clone(), snap.badges[0].clone(), snap.dates[0].clone())
            };
            app.search_open = true;
            app.search_q = "fix".to_owned();
            app.search_hits = vec![SearchHit { commit, badges, date }];
            app.sel = Sel::Search(0);
            push("搜索面板", app);
        }

        // ---- 文件历史浮层：三个页签 + 列表（列表里那条的说明是数据）
        {
            let mut app = loaded_en();
            let mut h = FileHistory::new("src/loose.rs".to_owned(), 1);
            h.entries.push(FileLogEntry {
                commit: app.snap.as_ref().unwrap().commits[0].clone(),
                change: ChangeStatus::Modified,
                old_path: None,
            });
            app.history = Some(h);
            push("文件历史浮层", app);
        }

        // ---- 看板：十档状态各占一行（一句状态话 + 下一步那枚按钮的有无）
        {
            let mut draft = pr(2, "Work in progress", "blocked");
            draft.draft = true;
            let mut merged = pr(8, "Already landed", "clean");
            merged.state = "merged".to_owned();
            let mut closed = pr(9, "Dropped", "clean");
            closed.state = "closed".to_owned();
            let all = vec![
                pr(1, "Fix the reader", "dirty"),
                draft,
                pr(3, "Behind the base", "behind"),
                pr(4, "Broken checks", "unstable"),
                pr(5, "Checks warn", "has_warnings"),
                pr(6, "Waiting on review", "blocked"),
                pr(7, "Ready to go", "clean"),
                merged,
                closed,
                pr(10, "State not reported", ""),
            ];
            push("看板（十档状态）", board_fix_en(all));
        }
        // ---- 看板那一格「一行都没有」的四件不同的事
        for (name, fetching, loaded, error, filter, rows) in [
            ("看板（请求还在飞）", true, false, None, "", Vec::new()),
            ("看板（没有开放的 PR）", false, true, None, "", Vec::new()),
            ("看板（被筛空）", false, true, None, "zzz", vec![pr(1, "Something", "clean")]),
            ("看板（取失败）", false, false, Some("boom"), "", Vec::new()),
        ] {
            let mut app = board_fix_en(rows);
            app.board.fetching = fetching;
            app.board.loaded = loaded;
            app.board.error = error.map(str::to_owned);
            app.side_filter = filter.to_owned();
            push(name, app);
        }

        // ---- 每一张模态卡：标题、说明行、页签、字段标签、主/次按钮、底部那句提示全在这儿。
        // 卡一律套在**有数据的壳**上画：遮罩后面那一屏也要跟着扫（卡的画字路径分不出深浅，
        // 但「半张卡翻译了、后面那排药丸没翻译」这种事故只有整屏扫得到）。
        let prefs_for_push = {
            let app = loaded_en();
            app.prefs()
        };
        for (name, card) in [
            ("新建分支卡", Modal::new_branch()),
            ("从某条提交长出去", Modal::new_branch_at(Some("a0001".to_owned()))),
            ("贮藏卡", Modal::stash_save()),
            ("打标签卡", Modal::new_tag("0".repeat(40), "Subject 0".to_owned())),
            ("重命名分支卡", Modal::rename_branch("main".to_owned())),
            ("合并卡", Modal::merge(vec!["topic-a".to_owned(), "topic-b".to_owned()])),
            ("提交卡", Modal::commit("main".to_owned(), 2)),
            (
                "推送卡",
                Modal::push(
                    vec![PushRow {
                        local: "main".to_owned(),
                        remote_name: "main".to_owned(),
                        has_upstream: true,
                        picked: true,
                        track: false,
                    }],
                    "origin".to_owned(),
                    &prefs_for_push,
                ),
            ),
            ("拉取卡", Modal::pull("origin".to_owned(), "main".to_owned(), "main".to_owned())),
            ("重置卡", Modal::reset("0".repeat(40), "Subject 0".to_owned())),
            ("添加仓库卡", Modal::add_repo()),
        ] {
            let mut app = loaded_en();
            app.modal = Some(card);
            push(name, app);
        }

        // ---- 「添加仓库」那三档各一帧：主输入格问的是三件不同的事，占位文案也就三句。
        for (i, tab) in [AddTab::Open, AddTab::Clone, AddTab::New].into_iter().enumerate() {
            let mut card = Modal::add_repo();
            if let Form::AddRepo { tab: now, .. } = &mut card.form {
                *now = tab;
            }
            let mut app = blank();
            app.modal = Some(card);
            push(&format!("添加仓库卡第 {i} 档"), app);
        }

        // ---- 设置卡四个页签各一帧（语言那一格住在第一页，「代码托管」那页有 provider 名）。
        for i in 0..4 {
            let page = [PrefPage::General, PrefPage::Push, PrefPage::Hosting, PrefPage::About][i];
            let mut card = Modal::settings(loaded_en().prefs(), 2, Some("/fixture/gitx.db".to_owned()));
            if let Form::Settings { page: now, .. } = &mut card.form {
                *now = page;
            }
            let mut app = loaded_en();
            app.modal = Some(card);
            push(&format!("设置卡第 {i} 页"), app);
        }

        // ---- 十张确认卡：`confirm_of` 那 11 对文案（会丢东西的动作各说一句）。
        for (name, action) in en_confirm_actions() {
            let (title, detail) = confirm_of(&action);
            let mut app = loaded_en();
            app.modal = Some(Modal::confirm(title, detail, action));
            push(&name, app);
        }
        v
    }

    /// `confirm_of` 管到的那十一种动作，各来一条**数据全是 ASCII** 的实例。
    /// 逐条列出来（而不是从 `Action` 里反射）是因为 git 会真的动那本仓库的名字都得写死：
    /// 这些字符串本身就该是英文档画面上唯一可能出现的内容文字。
    fn en_confirm_actions() -> Vec<(String, Action)> {
        let path = "src/loose.rs".to_owned();
        let oid = "0".repeat(40);
        let cases: Vec<(String, Action)> = vec![
            ("删除分支那张".to_owned(), Action::DeleteBranch("topic-a".to_owned())),
            ("删除标签那张".to_owned(), Action::DeleteTag("v1.0".to_owned())),
            ("弹出贮藏那张".to_owned(), Action::StashPop(1)),
            ("丢掉贮藏那张".to_owned(), Action::StashDrop(2)),
            ("修正提交那张".to_owned(), Action::Amend("Subject 0".to_owned())),
            (
                "恢复旧版本那张".to_owned(),
                Action::RestoreFile { oid: oid.clone(), path: path.clone() },
            ),
            ("用我的那一侧那张".to_owned(), Action::ResolveOurs(path.clone())),
            ("用他们的哪一侧那张".to_owned(), Action::ResolveTheirs(path.clone())),
            ("把冲突放回去那张".to_owned(), Action::MarkUnresolved(path.clone())),
            ("继续合并那张".to_owned(), Action::ContinueOp { state: "merge".to_owned() }),
            ("继续变基那张".to_owned(), Action::ContinueOp { state: "rebase".to_owned() }),
            ("终止遴选那张".to_owned(), Action::AbortOp { state: "cherry-pick".to_owned() }),
            ("终止变基那张".to_owned(), Action::AbortOp { state: "rebase".to_owned() }),
        ];
        cases
    }





    /// English 档画出来的整屏**不许还剩汉字**。
    ///
    /// 为什么扫「每一帧落下的每一个码位」而不是对一张文案表：400 多处 `tr!` 长在调用点旁边，
    /// 表和调用点迟早对不上，而漏翻恰恰是「某一处没人记得改」。这条把外壳每一种状态都画一帧
    /// （`en_states`），夹具的数据又是 ASCII，所以剩下的汉字只可能是外壳自己没翻的话。
    /// 反向变异试哪一种都跑得掉：把任一处 `tr!` 的英文半支换成中文、或整处不改，
    /// 这一条会点名是哪一帧的哪一句。
    #[test]
    fn the_english_shell_paints_no_chinese() {
        let _lang = gitx::lang::scoped(gitx::lang::Lang::En);
        let mut hits: Vec<String> = Vec::new();
        let mut states = 0;
        let mut sections = 0;
        for (name, mut app) in en_states() {
            states += 1;
            let out = frame(&mut app);
            let found = han_hits(&out, &name);
            sections += painted_sections(&out).len();
            hits.extend(found);
        }
        // 先钉「这一屏真的画了东西」：一个什么都没画的帧集会让上面那圈永远空命中。
        assert!(states >= 30, "只画了 {states} 帧，en_states 大概半路就 return 了");
        assert!(sections >= 800, "整批只认出 {sections} 段文字（{states} 帧），画字路径八成没走通");
        hits.sort();
        hits.dedup();
        assert!(hits.is_empty(), "English 档还画着中文（{} 句）：\n{}", hits.len(), hits.join("\n"));
    }

    /// 帧扫不到的那批文案：**只在按下去、菜单打开、卡刚建好那一刻才拼出来的那些**。
    /// 直接调现字的函数逐句问一遍，比在帧里想办法把每个菜单点开便宜得多，也稳得多。
    #[test]
    fn the_english_copy_functions_say_no_chinese() {
        let _lang = gitx::lang::scoped(gitx::lang::Lang::En);
        let mut hits: Vec<String> = Vec::new();
        let mut said = 0usize;
        let mut check = |what: String, s: &str| {
            said += 1;
            if gitx::lang::has_han(s) {
                hits.push(format!("{what} → {s:?}"));
            }
        };

        for i in 0..TOOLS.len() {
            check(format!("工具条第 {i} 枚的名字"), tool_label(i));
            check(format!("工具条第 {i} 枚的 tooltip"), tool_hint(i));
        }
        for (what, s) in [
            ("筛选条「所有分支」", all_branches()),
            ("筛选条「当前分支」", current_branch()),
            ("偏好那枚「显示远程药丸」", show_remote()),
            ("偏好那枚的相反档", hide_remote()),
            ("筛选条「日期序」", date_order()),
            ("筛选条「层级序」", topo_order()),
            ("待处理那一组的组头", pending_sorted_by_path()),
            ("跳到某条提交的菜单项", jump_to_sha()),
            ("搜索框的占位", search_hint()),
            ("首页那一档的名字", home_tab()),
            ("重置卡上那句「谁的东西怎么办」", reset_shares()),
        ] {
            check(what.to_owned(), s);
        }
        for scope in [git::Scope::All, git::Scope::Current, git::Scope::Rev("topic-a".to_owned())] {
            check("日志范围那一格".to_owned(), &scope_label(&scope));
        }
        for (i, b) in PushBehavior::labels().into_iter().enumerate() {
            check(format!("push.default 第 {i} 档"), b);
        }
        for mode in git::ResetMode::ALL {
            let (tab, shares) = reset_words(mode);
            check("重置那一档的页签".to_owned(), tab);
            check("重置那一档的说明".to_owned(), shares);
        }
        for state in ["merge", "cherry-pick", "rebase", "revert", ""] {
            check(format!("{state} 那个操作的短名"), op_noun(state));
            if let Some(t) = op_title(state) {
                check(format!("{state} 的横幅标题"), t);
            }
            check(format!("{state} 的「继续」按钮"), &continue_label(state));
            check(format!("{state} 的「终止」按钮"), &abort_label(state));
        }
        for (name, action) in en_confirm_actions() {
            let (title, detail) = confirm_of(&action);
            check(format!("{name}的标题"), title);
            check(format!("{name}那句说明"), &detail);
        }
        // 状态那半套：文件表色块、历史行上的整词、以及路径上那半个标记。
        for st in [
            ChangeStatus::Added,
            ChangeStatus::Modified,
            ChangeStatus::Deleted,
            ChangeStatus::Renamed,
            ChangeStatus::Copied,
            ChangeStatus::Untracked,
            ChangeStatus::Unmerged,
            ChangeStatus::Unknown,
        ] {
            check("文件状态那个字母".to_owned(), mark(&st));
            check("文件状态的整词".to_owned(), change_label(&st));
        }
        // 差异顶上那句「这一格是什么」：六个 Target 形状各一句。
        let oid = "0".repeat(40);
        for t in [
            Target::Working { staged: false, path: None, untracked: false },
            Target::Working { staged: true, path: None, untracked: false },
            Target::Working { staged: false, path: Some("src/a.rs".to_owned()), untracked: true },
            Target::Commit { oid: oid.clone(), path: None },
            Target::Commit { oid: oid.clone(), path: Some("src/a.rs".to_owned()) },
            Target::Stash { oid: oid.clone(), path: None },
            Target::Stash { oid: oid.clone(), path: Some("src/a.rs".to_owned()) },
        ] {
            check("差异区顶上那一格".to_owned(), &patch_label(&t));
        }
        // 每一张卡：标题、说明行、输入框占位、主/次按钮。`Modal` 建出来就冻住的那些，
        // 只有在这儿叫一遍才量得到英文档。
        let prefs = loaded_en().prefs();
        let cards: Vec<(String, Modal)> = vec![
            ("新建分支".to_owned(), Modal::new_branch()),
            ("贮藏".to_owned(), Modal::stash_save()),
            ("打标签".to_owned(), Modal::new_tag(oid.clone(), "Subject 0".to_owned())),
            ("重命名".to_owned(), Modal::rename_branch("main".to_owned())),
            ("合并".to_owned(), Modal::merge(vec!["topic-a".to_owned()])),
            ("提交".to_owned(), Modal::commit("main".to_owned(), 2)),
            ("推送".to_owned(), Modal::push(Vec::new(), "origin".to_owned(), &prefs)),
            ("拉取".to_owned(), Modal::pull("origin".to_owned(), "main".to_owned(), "main".to_owned())),
            ("重置".to_owned(), Modal::reset(oid.clone(), "Subject 0".to_owned())),
            ("添加仓库".to_owned(), Modal::add_repo()),
            ("设置".to_owned(), Modal::settings(prefs.clone(), 1, None)),
            ("确认".to_owned(), Modal::confirm(confirm_of(&Action::DeleteTag("v1".to_owned())).0, String::new(), Action::DeleteTag("v1".to_owned()))),
        ];
        for (name, card) in cards {
            check(format!("{name}卡的标题"), card.title);
            if let Some(d) = &card.detail {
                check(format!("{name}卡的说明行"), d);
            }
            check(format!("{name}卡的输入框占位"), card.hint());
            check(format!("{name}卡的主按钮"), card.primary());
        }
        // 看板上那十四句状态：核心层把语言当**参数**收，所以两档在同一条判据里各自问一遍。
        // 带数字的那几档各给两种（0 和 2）：0 那一档若漏了专门文案，这里就会吐出「0 个」。
        use gitx::provider::PrStatus as S;
        for status in [
            S::Conflicts,
            S::Draft,
            S::Behind,
            S::CiRunning { failed: 0 },
            S::CiRunning { failed: 2 },
            S::CiFailed { n: 0 },
            S::CiFailed { n: 3 },
            S::CiFailedShared { n: 1 },
            S::CiWarned { n: 0 },
            S::CiWarned { n: 4 },
            S::CiNone,
            S::Fetching,
            S::AwaitingReview,
            S::MergeReady,
            S::Closed,
            S::Merged,
            S::Unknown,
        ] {
            let s = status.label(gitx::lang::Lang::En);
            said += 1;
            if gitx::lang::has_han(&s) {
                hits.push(format!("看板状态 {status:?} → {s:?}"));
            }
        }
        assert!(said >= 90, "只问到 {said} 句文案，这一条大概什么都没测");
        hits.sort();
        hits.dedup();
        assert!(hits.is_empty(), "English 档的文案函数还吐出中文（{} 句）：\n{}", hits.len(), hits.join("\n"));
    }

    /// 两个档位画出的**文字段数**必须一样多。
    ///
    /// 漏翻归前两条，这一条抓的是另一种塌法：某个页签、某一行、某枚按钮只在一种语言里
    /// 存在（写成 `if en { … } else { … }` 时把整块 UI 关掉了），或者某一句在容器里排掉、
    /// 少画一段。同一批帧两档各画一遍、逐帧比段数——差一段就点名是哪一帧。
    #[test]
    fn both_languages_paint_the_same_number_of_labels() {
        // 同一个构建器跑两遍，只换档位：造出来的是**同一批帧**，数据两边都是 ASCII。
        let en = {
            let _g = gitx::lang::scoped(gitx::lang::Lang::En);
            en_states()
        };
        let zh = {
            let _g = gitx::lang::scoped(gitx::lang::Lang::Zh);
            en_states()
        };
        assert_eq!(
            en.len(),
            zh.len(),
            "同一个构建器在两档造出不同数目的帧——en_states 里有按语言分支的东西"
        );
        let mut diff: Vec<String> = Vec::new();
        for ((name, mut a), (_, mut b)) in en.into_iter().zip(zh.into_iter()) {
            let n_en = painted_sections(&frame(&mut a)).len();
            let n_zh = painted_sections(&frame(&mut b)).len();
            if n_en != n_zh {
                diff.push(format!("「{name}」中文 {n_zh} 段 / 英文 {n_en} 段"));
            }
        }
        assert!(diff.is_empty(), "两个档位画出的文字段数不一样：\n{}", diff.join("\n"));
    }

    // ------------------------------------------------------- 右键重置当前分支（#c-1）
    //
    // 产品说法：日志一行的右键里那一项**只端卡**，卡上三档页签选「你的改动怎么办」，
    // 按下去才动 git。卡本身就是那道闸（不再叠一张确认卡），因为三档的差别必须用整句说清，
    // 一句话的确认框装不下。判据因此全从「按下去之前 git 没动」这一头起。

    /// 两份提交 + 一处未提交改动：重置的三条端到端共用。
    /// 工作区那一行是**未暂存**的（`reset --mixed` 和 `--hard` 的差别只在它还在不在，
    /// 用已暂存的改动反而分不清两档）。
    fn reset_repo(tag: &str) -> (Gitx, std::path::PathBuf) {
        let dir = scratch_repo(tag);
        git_in(&dir, &["commit", "-q", "-m", "第二条"]);
        std::fs::write(dir.join("a.txt"), "一行\n第二行\n第三行\n").unwrap();
        let mut app = blank();
        app.open(dir.to_str().unwrap());
        pump(&mut app, |a| a.snap.as_ref().map(|s| s.commits.len()).unwrap_or(0) >= 2);
        (app, dir)
    }

    /// 右键那一项端出来的是**一张卡**，git 一个字没动。
    /// 反向变异两头都红：把那行 `menu_card` 换成 `menu_item`（点下去直接发 Action），
    /// 最后那条断言红；把菜单项整行删掉，`menu_pick` 自己 panic。
    #[test]
    fn resetting_from_a_log_row_opens_a_card_and_touches_nothing() {
        let (mut app, dir) = reset_repo("reset-entry");
        let head = git_in(&dir, &["rev-parse", "HEAD"]);
        let work = std::fs::read_to_string(dir.join("a.txt")).unwrap();
        menu_pick(&mut app, "起点", "把当前分支重置到这条提交…");
        assert!(app.modal.is_some(), "右键重置没端出卡");
        assert!(!app.busy, "卡还没确认就发了动作（busy 已经抢起来了）");
        assert_eq!(git_in(&dir, &["rev-parse", "HEAD"]), head, "只是打开卡，分支指针已经挪了");
        assert_eq!(std::fs::read_to_string(dir.join("a.txt")).unwrap(), work, "只是打开卡，工作区被写了");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// 卡上那四件东西：说明行（挪到**哪条**提交）、三档页签、共同那句、当前档那句。
    /// 只有 `Mixed` 的说明在，另外两句不许同时出现——三句都摆出来等于没在回答「你选的这档怎么办」。
    #[test]
    fn the_reset_card_shows_the_target_and_three_modes_with_one_explanation() {
        let mut app = blank();
        app.modal = Some(Modal::reset("0".repeat(40), "起点".to_owned()));
        let t: Vec<String> = texts(&warm_frame(&mut app)).into_iter().map(|(s, _)| s).collect();
        assert!(t.iter().any(|s| s == "把当前分支挪到：起点"), "说明行不是那一句：{t:?}");
        for label in ["重置当前分支", "那之后的提交会离开这条分支，但对象还在，用 reflog 找得回来。"] {
            assert!(card_has(&mut app, label), "卡上少了「{label}」");
        }
        for mode in git::ResetMode::ALL {
            assert!(card_has(&mut app, reset_words(mode).0), "页签里没有「{}」", reset_words(mode).0);
        }
        assert!(card_has(&mut app, reset_words(git::ResetMode::Mixed).1), "默认那档（混合）的说明没画出来");
        assert!(!card_has(&mut app, reset_words(git::ResetMode::Hard).1), "没选硬，卡上就摆着硬那句警告");
        assert!(card_has_button(&mut app, "重置分支"), "主按钮不是「重置分支」");
    }

    /// 换页签只换**那一句**：共同那句、说明行、三枚页签都得留下，卡高也不许跟着跳
    /// （一翻页卡就上下抖一下，是 §5.1 那一档高度归属没算稳的信号）。
    #[test]
    fn switching_the_reset_mode_swaps_only_that_one_sentence() {
        let mut app = with_remotes();
        app.modal = Some(Modal::reset("0".repeat(40), "起点".to_owned()));
        let h0 = card_back(&settled_frame(&mut app, 0.4)).expect("重置卡的卡底没画出来").1.height();
        assert!(click_card(&mut app, reset_words(git::ResetMode::Hard).0), "点不到「硬」那一档页签");
        let m = app.modal.as_ref().unwrap();
        let got = matches!(&m.form, Form::Reset { mode, .. } if *mode == git::ResetMode::Hard);
        assert!(got, "点了「硬」页签，卡里那一档还是别的");
        assert!(card_has(&mut app, reset_words(git::ResetMode::Hard).1), "换成硬，硬那句警告没跟上");
        assert!(!card_has(&mut app, reset_words(git::ResetMode::Mixed).1), "换成硬，混合那句还留着");
        assert!(card_has(&mut app, "那之后的提交会离开这条分支"), "换档把三档共同那句一起换掉了");
        assert!(card_has(&mut app, "把当前分支挪到"), "换档把「挪到哪条」那行一起换掉了");
        let h1 = card_back(&settled_frame(&mut app, 0.4)).expect("换成硬之后卡底没了").1.height();
        assert_eq!(h0, h1, "换一档把卡撑高了：{h0} → {h1}");
    }

    /// 端到端（混合，默认那一档）：分支挪回「起点」，改动**留在工作区**、暂存区清空。
    /// 顺闭上「卡就是那道闸」——按主按钮之后不许再压一张确认卡。
    #[test]
    fn a_mixed_reset_from_the_card_keeps_the_work_tree_dirty() {
        let (mut app, dir) = reset_repo("reset-mixed");
        let base = git_in(&dir, &["rev-parse", "HEAD~1"]);
        menu_pick(&mut app, "起点", "把当前分支重置到这条提交…");
        press(&mut app, egui::Key::Enter);
        assert!(app.modal.is_none(), "按了主按钮还压着一张卡（重置该由卡自己确认，不再叠确认卡）");
        pump(&mut app, |a| a.snap.as_ref().map(|s| s.commits.len()).unwrap_or(0) == 1);
        assert_eq!(git_in(&dir, &["rev-parse", "HEAD"]), base, "分支指针没挪到那条提交");
        assert_eq!(std::fs::read_to_string(dir.join("a.txt")).unwrap(), "一行\n第二行\n第三行\n", "混合档把工作区改动弄没了");
        assert_eq!(git_in(&dir, &["diff", "--cached"]), "", "混合档清掉暂存区没有：索引里还有东西");
        // `git_in` 把回显 trim 过，所以未暂存那一格的行首空格只剩在中间：`"M a.txt"` 而不是 `"MM a.txt"`。
        // 「索引是空的」上面那条 `diff --cached` 已经单独钉过，这里钉的是文件还在改动那一格里。
        assert_eq!(git_in(&dir, &["status", "--porcelain"]), "M a.txt", "改动没回到未暂存那一格");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// 端到端（硬）：这一档**就是要**丢东西——工作区被那条提交覆盖，未提交的那一行没了。
    /// 与混合那条成对：只验一边等于「两档跑同一条命令」照样绿（假绿一族「一个值两条出口只验一半」）。
    #[test]
    fn a_hard_reset_from_the_card_throws_away_the_work_tree() {
        let (mut app, dir) = reset_repo("reset-hard");
        let base = git_in(&dir, &["rev-parse", "HEAD~1"]);
        menu_pick(&mut app, "起点", "把当前分支重置到这条提交…");
        assert!(click_card(&mut app, reset_words(git::ResetMode::Hard).0), "点不到「硬」那一档页签");
        press(&mut app, egui::Key::Enter);
        pump(&mut app, |a| a.snap.as_ref().map(|s| s.commits.len()).unwrap_or(0) == 1);
        assert_eq!(git_in(&dir, &["rev-parse", "HEAD"]), base);
        assert_eq!(std::fs::read_to_string(dir.join("a.txt")).unwrap(), "一行\n", "硬档没把覆盖做完");
        assert_eq!(git_in(&dir, &["status", "--porcelain"]), "", "硬档之后工作区还不干净");
        let _ = std::fs::remove_dir_all(&dir);
    }

    // ------------------------------------------------------- 右键回滚一条提交（#C-2）
    //
    // 产品说法：日志一行的右键里加一项「回滚这条提交」，点一下就走——它不落卡、不过确认框，
    // 因为它**什么都不删**：在那条提交上面补一条反向提交，已经推出去的历史不用强推。
    // 拦人的那一层留给 core：冲突时 git 自己停在 `REVERT_HEAD` 上，横幅与「继续回滚 / 终止回滚」
    // 接着说话（这一族在合并那边已经有判据，回滚这一档是新的 kind）。
    // 判据两头：干净那一头证明**点下去真的动了 git**，冲突那一头证明**没静默吞掉半截操作**。

    /// 两条提交的干净夹具：`起点` → `第二条`（a.txt 多出「第二行」），工作区干净。
    fn revert_repo(tag: &str) -> (Gitx, std::path::PathBuf) {
        let dir = scratch_repo(tag);
        git_in(&dir, &["commit", "-q", "-m", "第二条"]);
        assert_eq!(git_in(&dir, &["status", "--porcelain"]), "", "夹具没把暂存那笔改动提交掉");
        let mut app = blank();
        app.open(dir.to_str().unwrap());
        pump(&mut app, |a| a.snap.as_ref().map(|s| s.commits.len()).unwrap_or(0) >= 2);
        (app, dir)
    }

    /// 右键「回滚这条提交」：当场落一条反向提交，工作区回到上一版，**而历史一条没少**。
    /// 走真点击而不是 `app.act`：菜单项换成别的行、`full` 写成 `HEAD`、或者点下去只画了
    /// 一条 toast，这一条都会红。
    #[test]
    fn reverting_from_a_log_row_lands_an_inverse_commit_without_a_confirm_card() {
        let (mut app, dir) = revert_repo("revert-clean");
        let second = git_in(&dir, &["rev-parse", "HEAD"]);
        menu_pick(&mut app, "第二条", "回滚这条提交");
        assert!(app.modal.is_none(), "回滚不该压一张确认卡（它不删东西，历史也不用改写）");
        pump(&mut app, |a| a.snap.as_ref().map(|s| s.commits.len()).unwrap_or(0) == 3);
        assert_eq!(
            std::fs::read_to_string(dir.join("a.txt")).unwrap(),
            "一行\n",
            "回滚没把那条提交加的行撤掉"
        );
        assert_eq!(git_in(&dir, &["log", "-1", "--format=%s"]), "Revert \"第二条\"", "顶上那条不是回滚提交");
        assert_eq!(git_in(&dir, &["rev-list", "--count", "HEAD"]), "3", "回滚不该改写历史");
        assert_eq!(git_in(&dir, &["cat-file", "-t", &second]), "commit", "被回滚的那条提交本身没了");
        assert_eq!(app.snap.as_ref().unwrap().status.repo_state, "none", "干净的回滚之后不该挂着进行中的操作");
        // 新落那条得在**日志里看得见**：快照重取只换数据不画字的话，用户看到的是「点了没反应」。
        let out = warm_frame(&mut app);
        let all: Vec<String> = texts(&out).into_iter().map(|(t, _)| t).collect();
        assert!(
            all.iter().any(|t| t.starts_with("Revert \"第二条\"")),
            "回滚提交落了库却没出现在历史列表里：{all:?}"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// 回滚撞上冲突时**不许静默**：横幅换成「未解决的回滚」、正卡住的那条提交还在历史里、
    /// 继续 / 终止两枚都带操作名，而终止把仓库放回原样。
    /// 这一条同时钉住 batch A 那套 sentinel 机制对新 kind 是**通的**——`op_at` 少一条
    /// `REVERT_HEAD` 分支的话，横幅、冲突分组、那两枚按钮会一起消失，用户只剩一条 toast。
    #[test]
    fn a_revert_that_conflicts_stops_under_a_revert_banner() {
        let dir = scratch_repo("revert-conflict");
        git_in(&dir, &["commit", "-q", "-m", "第二条"]);
        // 后来把「第二行」改成别的话：回滚「第二条」时那一处正撞上，git 停在半路上。
        std::fs::write(dir.join("a.txt"), "一行\n改过的\n").unwrap();
        // `-a` 而不是裸 `commit -m`：上面那笔改动没 `add`，裸提交只会报
        // 「no changes added to commit」——夹具的这一步不该看本机的脸色。
        git_in(&dir, &["commit", "-q", "-a", "-m", "第三条"]);
        let head = git_in(&dir, &["rev-parse", "HEAD"]);
        let mut app = blank();
        app.open(dir.to_str().unwrap());
        pump(&mut app, |a| a.snap.as_ref().map(|s| s.commits.len()).unwrap_or(0) >= 3);

        menu_pick(&mut app, "第二条", "回滚这条提交");
        pump(&mut app, |a| a.snap.as_ref().is_some_and(|s| s.status.repo_state == "revert"));
        let snap = app.snap.as_ref().unwrap();
        assert_eq!(
            snap.status.op_rev.as_deref(),
            Some(git_in(&dir, &["rev-parse", "HEAD~1"]).as_str()),
            "横幅底下那条「正卡住的提交」不是被回滚的那一条"
        );
        let out = warm_frame(&mut app);
        let all: Vec<String> = texts(&out).into_iter().map(|(t, _)| t).collect();
        assert!(
            all.iter().any(|t| t == "未解决的回滚：冲突：1"),
            "停在冲突上的回滚没有自己的横幅（合并那套没跟着管 revert）：{all:?}"
        );
        assert!(all.iter().any(|t| t == "冲突的文件（1）"), "冲突文件没进那一组：{all:?}");
        assert!(all.iter().any(|t| t == "继续回滚"), "横幅上没有「继续回滚」：{all:?}");
        assert!(all.iter().any(|t| t == "终止回滚"), "横幅上没有「终止回滚」：{all:?}");
        // 「看不到冲突的提交」那一族的老账：被回滚的那条只从 REVERT_HEAD 可达，
        // 日志按 HEAD 走的话它一条都不出现。
        assert!(
            all.iter().any(|t| t == "第二条"),
            "正卡住的那条提交没出现在历史列表里：{all:?}"
        );
        // 这一条真正要钉的东西：失败提示（toast）从底部往上长，一条带「git 原文」的有 12 行，
        // 没有限制时实测卡片上沿爬到 y 330，把横幅那两枚按钮整个压在底下——点「终止回滚」只
        // 关掉提示，仓库还停在半路上（用户说的「不能处理冲突合并」就是这个）。
        let btn = all_text_rects(&out, 0.0..=WIN_H, &["终止回滚"])
            .into_iter()
            .next()
            .expect("横幅上没有「终止回滚」")
            .1;
        let want_bottom = WIN_H - STATUS_H - 8.0;
        let card = rounded(&out)
            .into_iter()
            .filter(|(_, r, _)| (r.max.y - want_bottom).abs() < 1.5 && r.width() > 100.0)
            .map(|(_, r, _)| r)
            .next()
            .expect("状态栏上方没有 toast 卡片");
        assert!(card.min.y > btn.max.y, "失败提示压住了横幅按钮：卡片 {card:?}，按钮 {btn:?}");

        // 终止：过一张确认卡（`needs_confirm`），按下去把仓库放回原样。
        assert!(click_text_exact(&mut app, "终止回滚"), "点不到横幅上的「终止回滚」");
        assert!(app.modal.is_some(), "终止回滚之前没先问一句");
        assert!(click_warm(&mut app, "确定"), "确认卡上没有「确定」");
        pump(&mut app, |a| a.snap.as_ref().is_some_and(|s| s.status.repo_state == "none"));
        assert_eq!(git_in(&dir, &["rev-parse", "HEAD"]), head, "终止把 HEAD 弄走了");
        assert_eq!(
            std::fs::read_to_string(dir.join("a.txt")).unwrap(),
            "一行\n改过的\n",
            "终止之后冲突标记还留在工作区里"
        );
        assert_eq!(git_in(&dir, &["status", "--porcelain"]), "", "终止回滚之后工作区不干净");
        let _ = std::fs::remove_dir_all(&dir);
    }

    // -------------------------------------------------- 侧栏「远端」点开第三级（#c-2）
    //
    // 产品说法：点开一条远端 = 看它下面的分支，点一条分支 = 切过去（本地没有就以 `--track` 建一条）。
    // 展开靠的是**子项往右缩一档**，不是箭头字符（§2 明写侧栏不画折叠三角），所以那一档的
    // 起笔位、以及「点这一行只展开、不发动作」两件事都得钉住；切分支那半条走真仓库端到端。

    /// 第三级起在 `24 + 12 = 36`（§7 登记这一档是自测的第三级缩进），行高还是 26。
    /// 反向变异：把 `SIDE_SUB_X` 改成 0（第三级和二级齐平，看不出是展开）或把缩进改成
    /// 用 `▼` 之类的字符前缀顶着，这一条都会红。
    #[test]
    fn the_branch_rows_under_an_expanded_remote_indent_one_level_right() {
        let mut app = remote_branches(3);
        app.remote_open = crate::ui::app::default_remote_open();
        let out = frame(&mut app);
        let x = |l: &str| side_galley(&out, l).3.min.x;
        let y = |l: &str| side_galley(&out, l).3.center().y;
        assert_eq!(x("origin"), 24.0, "远端那一行是第二级，该起在 24");
        assert_eq!(x("topic-1"), 36.0, "展开后的分支行是第三级，该比第二级再缩 12");
        assert!((y("topic-1") - y("origin") - 26.0).abs() < 0.6, "第三级没紧跟在远端那一行下面（差 26）：实际 {}", y("topic-1") - y("origin"));
        assert!((y("topic-2") - y("topic-1") - 26.0).abs() < 0.6, "第三级的行高不是 26：{}", y("topic-2") - y("topic-1"));
    }

    /// 点远端那一行**只开合**：不发 git 动作、不动计数。
    /// 计数那一条是关键——把分支摊进 `items` 里能让「展开看得见」这件事照过，
    /// 但「远端 1」会跟着变成「远端 4」。
    #[test]
    fn clicking_a_remote_row_collapses_its_branches_without_running_anything() {
        let mut app = remote_branches(3);
        app.remote_open = crate::ui::app::default_remote_open();
        let out = frame(&mut app);
        let row = side_galley(&out, "远端").3;
        assert_eq!(side_count(&out, row.center().y).2.trim(), "1", "展开时把分支也数进「远端」那一组的计数里");
        let has = |vis: &Vec<(String, Rect)>, l: &str| vis.iter().any(|(s, _)| s == l);
        assert!(has(&visible_texts(&out), "topic-1"), "夹具没把 origin 展开，后面的开合没法验");

        assert!(click_text(&mut app, "origin"), "侧栏没有「origin」那一行");
        assert!(app.remote_open.is_empty(), "点一下远端没收起");
        assert!(!app.busy, "点展开/收起这一步把动作发出去了（busy 抢起来了）");
        let out = frame(&mut app);
        let vis = visible_texts(&out);
        for i in 1..=3 {
            assert!(!has(&vis, &format!("topic-{i}")), "收起之后还画着 topic-{i}");
        }
        assert_eq!(side_count(&out, side_galley(&out, "远端").3.center().y).2.trim(), "1", "收起之后的计数不再是 1");

        assert!(click_text(&mut app, "origin"), "收起之后点不到那一行");
        assert_eq!(app.remote_open, vec!["origin".to_owned()], "再点一下没展开回来");
    }

    /// 端到端：点展开后的那条分支，本地以 `--track` 建出同名分支并且站上去。
    /// 复核全问磁盘——`branch -D side` 先把本地那条删了，所以「本地已经有了、只是切过去」
    /// 这一路在这条判据里走不通，两条出口各一条判据。
    #[test]
    fn clicking_a_remote_branch_row_checks_out_a_local_branch_that_tracks_it() {
        let dir = scratch_repo("remote-checkout");
        git_in(&dir, &["commit", "-q", "-m", "第二条"]);
        // 把 git 自己的「从远程分支长出来就顺手建追踪」那档关掉：不关的话，代码里的
        // `--track` 是一枚杀不掉的旗子（2026-10-30 实测：摘掉 `--track` 两条判据照绿，
        // 因为本机 `branch.autoSetupMerge` 的默认值替它把事做了）。关掉之后上游**只可能**
        // 是那一枚旗子建的，判据钉的才是代码里写的那件事，而不是某台机器的默认配置。
        git_in(&dir, &["config", "branch.autoSetupMerge", "false"]);
        let bare = bare_remote("remote-checkout");
        git_in(&dir, &["remote", "add", "origin", bare.to_str().unwrap()]);
        git_in(&dir, &["push", "-q", "origin", "main"]);
        git_in(&dir, &["branch", "side"]);
        git_in(&dir, &["push", "-q", "origin", "side"]);
        git_in(&dir, &["branch", "-q", "-D", "side"]);
        let mut app = blank();
        app.open(dir.to_str().unwrap());
        app.remote_open = crate::ui::app::default_remote_open();
        pump(&mut app, |a| {
            a.snap.as_ref().map(|s| s.remote_refs.iter().any(|r| r.name == "origin/side")).unwrap_or(false)
        });
        assert!(click_text(&mut app, "side"), "展开的 origin 下面没有「side」那一行");
        pump(&mut app, |a| {
            a.snap.as_ref().map(|s| s.branches.iter().any(|b| b.name == "side")).unwrap_or(false)
        });
        assert_eq!(app.note, None, "切过去的路上报了话：{}", app.note.clone().unwrap_or_default());
        assert_eq!(git_in(&dir, &["rev-parse", "--abbrev-ref", "HEAD"]), "side", "HEAD 没站到新分支上");
        assert_eq!(
            git_in(&dir, &["rev-parse", "side"]),
            git_in(&dir, &["rev-parse", "origin/side"]),
            "新分支不是从点的那条远程分支长出来的"
        );
        // 上游没建时 `git config` 直接退出码 1，`git_in` 带着那条 git 命令 panic——
        // 「键不存在」在这里就是要的证据，不是判据写错了。
        assert_eq!(git_in(&dir, &["config", "branch.side.remote"]), "origin", "新分支没跟 origin 建立追踪");
        assert_eq!(git_in(&dir, &["config", "branch.side.merge"]), "refs/heads/side", "追踪的不是同名那条");
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::remove_dir_all(&bare);
    }

    /// 重置卡的高度**按它画的那几行算**：标题带 42 + 正文四行（页签 / 共同那句 / 当前档那句 /
    /// 说明行）× 32 + 卡脚 52 = 222。这一条钉的是 `Modal::rows()` 给重置记的那个数——
    /// 上一批的六条重置判据全杀不掉「行数少记一行」（实测：`n += 3` 改成 `n += 2` 六条照绿），
    /// 因为短掉的那 32pt 正好被卡脚那 52 吃进去，按「文字在不在卡矩形里」找一律找得着。
    /// 所以这里问两件卡矩形问不出的事：**卡高的字面数**，和最下面那句正文**不许压进卡脚那一条带子**
    /// （两枚按钮住在里面，压上就是字叠字）。
    #[test]
    fn the_reset_card_is_tall_enough_for_the_four_lines_it_paints() {
        let mut app = with_remotes();
        app.modal = Some(Modal::reset("0".repeat(40), "起点".to_owned()));
        let out = settled_frame(&mut app, 0.4);
        let card = card_back(&out).expect("重置卡的卡底没画出来").1;
        assert_eq!(card.height(), 222.0, "重置卡高不是「标题 42 + 四行 128 + 卡脚 52」那一档");
        let line = all_text_rects(&out, 0.0..=WIN_H, &[reset_words(git::ResetMode::Mixed).1])
            .into_iter()
            .find(|(_, r)| card.contains(r.center()))
            .map(|(_, r)| r)
            .expect("卡里没画出当前档那句说明");
        assert!(
            line.max.y <= card.max.y - MODAL_FOOT_H,
            "最下面那句正文压进卡脚那一条带子（里住着两枚按钮）：句子底 {:+.1} > 带上沿 {:+.1}",
            line.max.y,
            card.max.y - MODAL_FOOT_H
        );
    }
    /// 关窗那一下**必须在 drop 窗口之前结束进程**（见 `ui/app.rs` 里 `on_exit` 上面那段 winit 崩溃说明）。
    /// 崩溃本身在无头判据里量不到——它要一台带 Touch Bar 的真 Mac、真窗口、真显示周期，
    /// 所以这里钉的是**结构**：`on_exit` 那一格真的写着 `std::process::exit(0)`。
    /// 反向变异（把那一行摘掉、让它落回 eframe 自己的收尾）红的是判据自己那一句，不是编译器。
    #[cfg(target_os = "macos")]
    #[test]
    fn quitting_exits_before_the_window_is_dropped() {
        let src = include_str!("ui/app.rs");
        let rest = &src[src.find("fn on_exit(&mut self) {").expect("macOS 档里没有 `on_exit`")..];
        let body = &rest[..rest.find("\n    }").expect("`on_exit` 的函数体收在哪儿")];
        assert!(
            body.contains("std::process::exit(0)"),
            "关窗没有提前结束进程，而是交回 eframe 去 drop 窗口——带 Touch Bar 的 Mac 上那一下会 SIGABRT"
        );
    }

    // ================================================================ 内存这一批（2026-11-17）
    // 三条判据钉的都是**结构**，不钉字节数：占用多少由分配器和机器说了算，
    // 「正文是不是一块、图标挂在不挂、stdout 有没有被复制」才是我们改得动的东西。

    /// 差异正文**不许一行复制一块**。2026-11-17 在同一台机器上实测的两档：
    ///
    /// | 形状 | 常驻 | 分配次数 | 峰值 |
    /// |---|---|---|---|
    /// | 一行一个 `String`（改造前） | 3.49 MB | 30 001 | 4.99 MB |
    /// | 整份补丁一块 `Arc<str>` + 每行记区间 | 2.06 MB | 2 | 3.54 MB |
    ///
    /// 那是 30 002 行的工作区差异（1.43 MB 正文）。真正的代价不在那 3.5 MB，而在
    /// **30 001 次小块分配**：`vmmap` 的活动分配数从 38 400 跳到 68 688，
    /// `phys_footprint` 跟着 +15.8 MB（73 → 88.8），也就是说 1.4 MB 的正文付出了
    /// 大约 12 MB 脏页——每块按 64 字节取整、摸过的页再不还给系统。
    /// 反向变异（把 `layout` 改回逐行 `DiffText::owned(line.to_owned())`）红的是
    /// 第一句：两行不再同一块里，第二句连长度都对不上。
    #[test]
    fn the_diff_body_shares_one_text_block() {
        let d = layout(PATCH, true);
        let body: Vec<&DiffLine> = d
            .iter()
            .filter(|l| matches!(l.kind, Kind::Add | Kind::Del | Kind::Ctx))
            .collect();
        assert!(body.len() >= 3, "夹具补丁里正文行太少，量不出「共一块」：{}", body.len());
        for (i, w) in body.windows(2).enumerate() {
            assert!(
                w[0].text.shares_arena(&w[1].text),
                "第 {i} 条正文行和下一条不在同一块文本里：差异正文又被逐行复制了"
            );
            assert_eq!(
                w[0].text.arena_len(),
                PATCH.len(),
                "正文那块文本不是整份补丁：{} vs {}",
                w[0].text.arena_len(),
                PATCH.len()
            );
        }
        // 区间指着哪一段，必须还是那一行本身（游标算错一格，画出来的就是半个词）。
        let texts: Vec<&str> = body.iter().map(|l| l.text.as_str()).collect();
        assert_eq!(
            texts,
            vec![" 上下文甲", "-删掉的一行", "+加上的一行", "+又加一行", " 上下文乙"],
            "正文行和补丁原文对不上"
        );
        // 块头那句「块 1： 行 8-11」是现写的文案，不许冒充补丁里的一段。
        let head = d.iter().find(|l| l.kind == Kind::Hunk).expect("夹具补丁里该有一块");
        assert!(
            !head.text.shares_arena(&body[0].text),
            "块头和正文共用了同一块文本：那句翻译被指回补丁里了"
        );
        assert!(head.text.arena_len() < PATCH.len(), "块头那块文本比整份补丁还长？");
    }

    /// 上面那条判据的游标是按字节走的，而 `str::lines()` 只砍 `\n` 与 `\r\n`
    /// （单独的 `\r` 留在正文里）——CRLF 的补丁（Windows 上 `core.autocrlf` working）
    /// 跨错一格，每一行就都多带一个 `\r`：画出来是行的尾巴，搜索时是「搜不到」，
    /// 复制出去是坏文件。这一条把两种行尾摆在一起逐行对，`layout` 里的区间算术才有闸。
    #[test]
    fn a_crlf_patch_lays_out_the_same_lines_as_an_lf_one() {
        let lf = "diff --git a/x b/x\n+++ b/x\n@@ -1,2 +1,2 @@\n-老的一行\n+新的一行\n";
        let crlf = lf.replace('\n', "\r\n");
        let (a, b) = (layout(lf, true), layout(crlf.clone(), true));
        assert_eq!(a.len(), b.len(), "行尾换成 \\r\\n，排出来的行数就变了");
        for (i, (x, y)) in a.iter().zip(&b).enumerate() {
            assert_eq!(x.kind, y.kind, "第 {i} 行的类型变了");
            assert_eq!(x.file, y.file, "第 {i} 行的户口变了");
            assert_eq!(x.hunk, y.hunk, "第 {i} 行的块号变了");
            assert_eq!(
                x.text.as_str(),
                y.text.as_str(),
                "第 {i} 行在 \\r\\n 那一档里多带/少带了什么"
            );
            assert!(!y.text.as_str().contains('\r'), "第 {i} 行正文里还留着 \\r");
        }
        assert_eq!(
            b.iter().filter(|l| l.kind == Kind::Ctx || l.kind == Kind::Add).count(),
            1,
            "夹具该只有一条新增落进正文"
        );
        // 共一块那条在 CRLF 档同样成立：那块文本就是 `crlf` 本身（两字节行尾也在里面）。
        let add = b.iter().find(|l| l.kind == Kind::Add).expect("没有新增行");
        assert_eq!(add.text.arena_len(), crlf.len(), "CRLF 档的正文块不是整份补丁");
    }

    /// 窗口图标只挂在**真会读它**的那一档。winit 0.30 在 macOS 上的 `set_window_icon`
    /// 是空函数，源码注释写明「macOS doesn't have window icons」
    /// （`winit-0.30.13/src/platform_impl/macos/window_delegate.rs:1541`），
    /// 而我们为这张屏幕上不存在的图付的是：解一次 1024² 的 PNG（4 MB RGBA）+ 把它
    /// 常驻在 viewport 属性里。macOS 的 Dock 那张另有来源（`.app` 里的 `.icns`，
    /// `scripts/bundle-macos.sh` 用同一张 PNG 切），所以这一省什么都不丢。
    /// 反向变异：把那条 `#[cfg]` 摘掉 → macOS 档红。
    #[test]
    fn the_window_icon_is_only_paid_for_where_the_os_reads_it() {
        let v = crate::viewport();
        if cfg!(target_os = "macos") {
            assert!(
                v.icon.is_none(),
                "macOS 的窗口图标根本不被读，却把一张 1024² 的 RGBA 常驻在 viewport 属性里"
            );
        } else {
            let icon = v.icon.expect("这一档的窗口管理器/任务栏靠窗口图标认应用，不能省");
            assert!(icon.width >= 128, "窗口图标只有 {}，任务栏里会糊", icon.width);
        }
        // 省掉图标不许顺手把标题也省了：`cmd+tab` 之外，判据 `the_window_itself_is_floored_at_the_measured_size`
        // 量的那四格都还在这儿。
        assert!(v.title.as_deref().unwrap_or("").starts_with("GitX "), "窗口标题没了：{:?}", v.title);
    }


