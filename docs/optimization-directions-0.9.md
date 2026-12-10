# vicki-mod 0.9.0 优化方向清单

> 基准：Sweet-Victory/vicki-mod **Alpha 5.0** + 我们的 0.9.0 三项优化（Pre-load / F5 fix / A3 日志）
> 对照：larpcity/larp **v1.3.0** 的工程实践

---

## 0. 现状速览（0.9.0 基线）

| 模块 | 现状 | 问题 |
|---|---|---|
| `find_game()` | 每 250ms 轮询 VirtualQuery 扫全内存，最多 5 分钟 | 启动空转 |
| `take()` 预加载 | 换角色时在游戏线程枚举最多 128 套 look + 逐套 `load_look()` | 首次换角色有一次卡顿（可接受，但无度量） |
| `tick()` 每帧 | 每帧对 2 个 lead 各取一次 `seen` Mutex | 每帧两次锁，可省 |
| 菜单循环 | 打开时每 16ms `EnumWindows` 找游戏窗口 | 窗口句柄基本不变，可缓存 |
| `watch.rs` | 每秒读整个 lead 服装注册表写日志 | 固定成本，可增量 |
| 崩溃处理 | 无 dump | 出问题只能靠日志猜 |
| F5 抑制 | 只拦 `GetAsyncKeyState` 路径 | WorldSmith 若走别的读键路径可能漏拦 |
| 编译 | 123 条 warning；datapatch 已禁用但仍编译 | 死代码噪音 |
| DLL 体积 | 509 KB（上游 MSVC 版约 227 KB） | GNU 链接器差距 |

---

## A. 性能（P1）

### A1. 启动检测事件化
- `find_game()` 轮询 → 遍历 PEB 的 `Ldr` 加载模块链直接定位 `game_scarlett_master.exe`，命中即得基址；失败才回退轮询。
- **预期**：进入游戏时间缩短数十秒。

### A2. 菜单循环瘦身
- 打开时每 16ms `EnumWindows` 找游戏窗口 → 缓存句柄，仅在窗口创建/销毁/前置变化时刷新。
- **预期**：菜单打开时 CPU 占用下降。

### A3. 每帧锁改原子
- `tick()` 每帧 `lead.seen.lock()` 两次 → 改原子比较（或每 N 帧一次）。
- **预期**：每帧开销再降一档（tick 本已很轻，属于余量优化）。

### A4. 预加载耗时度量
- `take()` 首次换角色在游戏线程做 N 次 `look_of()` + N 次 `ask_files()`——加计时日志（同 A3 日志体系），>100ms 时告警。
- **预期**：首次换角色卡顿可观测、可回归。

### A5. watch 增量化
- 每秒全读注册表 → 只读两个 lead 的当前槽（其余 F6 dump 时才全读）。
- **预期**：watch 的固定成本降一个量级。

### A6. DLL 体积
- 509 KB vs 上游 227 KB：GNU 链接器不做 MSVC 的 COMDAT 折叠。已做 LTO+codegen-units=1；可再试 `zig objcopy --strip-all`（之前 strip 命令不存在，objcopy 路径待验证）或 `-Wl,--icf=all`。
- **预期**：体积减半，功能不变。

---

## B. 稳定性（P0）

### B1. 崩溃 dump（larp 同款）
- 装 VEH：access violation 时记录 faulting 指令 + 寄存器附近内存 + 当前 hook 状态（BASE、已装补丁、lead 状态），写日志。0.9.0 是 alpha 5.0 大重构后的首个构建，没有这个等于裸奔。

### B2. F5 抑制覆盖验证
- 现状：只拦 `GetAsyncKeyState`。WorldSmith 若经 raw input、直接输入或其他路径读键，300ms 窗口拦不住。
- 方向：验证训练器实际读键路径，必要时把抑制扩到 raw input 之外（低层 hook），或至少在日志里记录"抑制窗口内是否仍有 F5 到达游戏"以便确认修复有效。

### B3. 已知兼容问题（上游遗留）
- 独占全屏菜单不显示 → 改叠加层或自动切无边框。
- CNL 上 PS 手柄方向键穿透 → 吞键或 hook CNL 手柄读取路径。

### B4. 预加载内存上界
- 每个 look 的 16 字节缓冲 + `ask_files` 的 0x40 缓冲全部 `Box::leak`，角色数 × look 数无上界（roster 128 套上限）。
- 方向：换角色时清空旧角色的预加载条目（roster 切换频率低，泄漏有界但应显式管理）。

### B5. 任务/过场中切装保护
- README 明示"free roam 里换装"——可在 mission/cutscene 检测里自动延迟切换，而不是靠玩家自觉。

---

## C. 兼容性（P1）

### C1. 游戏版本检测矩阵
- PE 头不匹配仍静默 5 分钟 → "已测试版本 → hook 偏移表" + 明确报错（哪个字段不匹配）。

### C2. Linux / Proton 验证
- winmm.dll 代理方式在 Wine 下理论可用（larp 有 Linux 构建），值得作为 P2 验证项。

### C3. 冲突 mod 检测（WorldSmith！）
- 启动时扫描进程模块/特征，检测已知冲突训练器（WorldSmith 等），日志告警——README 口头警告升级为运行时检测。

### C4. Darner 测试矩阵
- 上游明示"Darner 上玩得少"。0.9.0 换了我们自己的构建产物（gnu target），两个 runtime × 两种注入方式需要回归表。

---

## D. 功能（P2）

- **D1. 预加载跨会话缓存**：首次会话后 look 文件已在 RPF 页缓存，但 `ask_files` 仍每会话重调——可探测跳过（风险：与游戏状态耦合，谨慎）。
- **D2. 换装历史/收藏**：roster 每角色记住上次 outfit（settings 已按角色存，可加"收藏"快捷键）。
- **D3. watch 数据可视化**：F6 dump 已有，可加"最近变化"行内显示（菜单第 4 行）。

---

## E. 工程（P2）

### E1. CI 构建矩阵
- GitHub Actions：macOS 交叉（zigbuild）+ 原生 Windows 双通道，Release 自动出包 + SHA-256。

### E2. 死代码清理
- datapatch.rs 上游已弃用（composer 合成素皮）但仍编译——保留（alpha 4 兼容）或移除待定；123 条 warning 清理。

### E3. 上游同步脚本
- `scripts/sync-upstream.sh`：拉 Alpha 6 + 重放我们的 patch（preload/F5/log 三处），让上游更新不再手工移植。

### E4. 发行资产校验
- Release notes 附 SHA-256（本次手动做了，固化为 CI 步骤）。

---

## 优先级总表

| 优先级 | 项 | 收益 |
|---|---|---|
| **P0** | B1 崩溃 dump | alpha 5.0 重构后首个构建的调试地基 |
| **P0** | B2 F5 抑制验证 | 确认 WorldSmith 冲突真的修掉了 |
| **P1** | A1 启动事件化 | 进入游戏更快 |
| **P1** | B3/B4/B5 稳定性小项 | 已知坑收口 |
| **P1** | C1 版本矩阵 / C3 冲突检测 | 兼容性 |
| **P1** | A2/A3/A4/A5 性能余量 | 低风险提速 |
| **P2** | A6 体积 / D 功能 / E 工程 | 长期 |
