# vicki-mod 优化方向清单

> 对照基准：larpcity/larp **v1.3.0**（2026-12 稳定版，含 NVIDIA / AMD / Linux 三平台构建）
> 优化对象：Sweet-Victory/vicki-mod **Alpha 4.0**（Rust DLL，5 个代码 hook + 内存数据补丁）
> 进度：**A1 / A3 / B1 已完成并编译为 0.5.0 发行 DLL**（见项目根 README.md）

---

## 0. 现状速览（优化前的基线）

| 模块 | 现状 | 问题 |
|---|---|---|
| `find_game()` | 每 250ms 轮询 VirtualQuery 扫全内存，最多 5 分钟 | 启动慢、CPU 空转 |
| `code_ready()` + `install()` | 稳定判定 12×250ms=3s 后装 hook | 固定等待，无事件驱动 |
| `datapatch.rs` | **已禁用**：每 pass 全内存扫描 >1 分钟 | 最大的性能黑洞 |
| `log()` | **每条日志都 open→append→close 文件** | I/O 开销大，日志无限增长 |
| `write_live()` | 挂起全部线程写补丁，最多试 50 次 | 线程多时竞争激烈 |
| `settings.reload()` | 每 1s 重读 INI | 尚可，但无变更去抖 |
| 已知 bug | lipstick 在 look 2/6/11/12/13 画坏；wardrobe 后变透明/变回 Lucia；独占全屏菜单不显示；CNL 上 PS 手柄方向键穿透 | 稳定性缺口 |

---

## A. 性能优化（P0）

### A1. datapatch 内存扫描加速 —— 最大收益点
- **现状**：`search()` 对进程全部可写私有内存做 8MB 分块线性搜索，每 pass >1 分钟，且因游戏会重新加载衣柜数据而**全程持续扫描**。
- **方向**：
  1. 换 `memchr`（SIMD）做首字节筛选，再做 32 字节锚点比对（参考 larp「归档读取提速 4×」的思路：减少逐字节比较）。
  2. **增量缓存**：记住上次找到的 list 地址，之后只对这些地址做校验+修补（larp 的「作用域着色器缓存」同思路——只重译实际变更的着色器）。
  3. 并行分块扫描（进程内多线程，VirtualQuery 区域划分后分片）。
  4. 终极方案：像 Darner 原版那样 hook 游戏的文件读取路径，在数据进内存时就地打补丁，彻底取消事后扫描。
- **预期**：单 pass 从 >60s 降到 <1s；datapatch 从「禁用」变「默认开启」。

### A2. 启动检测事件化
- **现状**：`find_game()` 轮询 + `code_ready()` 轮询，加起来启动期最多空转 8 分钟。
- **方向**：直接遍历 PEB 的加载模块链（`PEB->Ldr`）找 `game_scarlett_master.exe`，命中即得基址；hook 就绪判定改为「模块加载完成后立即校验一次 + 失败才回退轮询」。
- **预期**：启动进入游戏时间缩短数十秒。

### A3. 日志系统重写
- **现状**：`log()` 每条消息 open/append/close；无大小上限。
- **方向**（对齐 larp `play.log` 升级）：
  1. 保持文件句柄常驻 + 缓冲写入，按秒或按行 flush。
  2. 文件头写入完整系统信息（GPU/驱动/CPU/RAM/runtime 版本）——larp 正是这么做的，出问题时日志自带上下文。
  3. **合并重复无害警告**（larp 把 29 条 "no DXIL part" 合并成一行摘要）：datapatch 每 20 pass 一条的噪音日志改成「有变更才输出 + 周期性心跳」。
  4. 大小上限 + 滚动（vicky-swap.log.1）。

### A4. Hook 基础设施轻量化
- **现状**：`write_live()` 挂起全部线程（最多 50 次重试）；`alloc_near()` 现场找 64KB 空洞；thunk 保存/恢复 xmm0-5。
- **方向**：
  1. 启动时一次性预留 thunk 区域（rel32 范围内的固定保留区），避免每次装 hook 都现场搜索。
  2. 对不碰 xmm 的 hook（如 `tick`）生成精简 thunk（只保存用到的寄存器）。
  3. `write_live` 失败 50 次后不要静默放弃：降级为「仅装不冲突的补丁」并写日志（larp 的崩溃报告思路：给运维可诊断的信息，而不是黑箱失败）。

### A5. Look 文件按会话缓存
- **现状**：外观文件「每个会话都重新请求」（`+0x5bafa20`）。
- **方向**：同一 look 在同一会话内缓存已请求标记，避免重复请求（larp 缓存机制的同类应用）。

---

## B. 稳定性（P0）

### B1. 修复 README 已知 bug
- lipstick 在 look 2/6/11/12/13 画坏 → 像旧版构建那样把这些 look 的 lipstick 层关掉（datapatch 规则 2 的扩展）。
- wardrobe 之后变透明 / 变回 Lucia → 排查 `APPLY_OUTFIT` hook 与游戏 wardrobe 流程的交互（可能是 hook 的 prologue 校验在游戏热更代码时失配）。

### B2. 崩溃报告（larp 同款）
- **现状**：访问违例直接 crash，无 dump。
- **方向**：装 VEH（vectored exception handler），捕获 access violation 时记录 faulting 指令 + 寄存器附近内存 + 当前 hook 状态（哪个补丁、BASE 是多少），写入日志。这是 larp v1.3.0 崩溃修复 PR 的核心做法，对 mod 调试价值极大。

### B3. datapatch 写入竞态
- **现状**：`swap_pair()` 是「读校验→写」两步，游戏线程可能插进来。
- **方向**：写入前在 `write_live` 同款线程暂停机制下做（或至少在写后回读校验、失败回滚重试）。

---

## C. 兼容性（P1）

### C1. 游戏版本检测矩阵
- **现状**：靠 PE 头三要素（Machine/Timestamp/SizeOfImage）硬校验，失败就静默关闭。
- **方向**：维护「已测试版本 → hook 偏移表」矩阵；未识别版本给出明确提示（哪个字段不匹配），而不是 5 分钟后一句 "game NOT found"。

### C2. CNL 输入穿透修复
- **现状**：CNL 上 PS 手柄方向键在菜单打开时仍传给游戏（CNL 自己读手柄的方式）。
- **方向**：菜单打开时除了 IAT 隐藏键盘扫描码，对手柄输入走「轮询时吞键」或 hook CNL 的手柄读取路径。

### C3. 独占全屏菜单
- **现状**：独占全屏下 F5 菜单可能不出来。
- **方向**：菜单改用独立叠加层绘制（或检测全屏模式自动切无边框），larp 的 F10 菜单在多显示模式下工作正常可参考。

### C4. Linux / Proton 支持
- **现状**：只测了 Windows（Darner / CNF）。
- **方向**：larp 本身有 Linux 构建——mod 以 winmm.dll 代理方式注入，在 Wine/Proton 下理论上同样工作，值得作为 P2 验证项（可复用 larp 的 Linux 发行渠道做联合测试）。

### C5. Mod 冲突检测
- **现状**：README 只口头警告「别和 Menyoo Wear Appearance Mode 同用」。
- **方向**：启动时检测已知冲突 mod（扫描进程模块名 / 特征字节），冲突时明确告警而非静默叠加出诡异效果。

---

## D. 功能完善（P1）

- **D1. Look 15（素皮）**：README 已预告，按游戏 composer 流程接入。
- **D2. 外观自定义扩展**：发型/纹身/服装组合选择（当前只有 0-14 固定 look），菜单加滑条或左右切换。
- **D3. Wardrobe ON 后的自动重应用**：修好 B1 后，让 wardrobe 流程结束后自动重套 Vicky 外观（当前 AUTO 模式的部分场景失效）。

---

## E. 工程与分发（P2）

### E1. CI + 发行矩阵（对齐 larp）
- **现状**：手动 `cargo build --release`。
- **方向**：GitHub Actions 自动构建 Release；按 runtime 分包（for-Darner / for-CNL）；每个资产附 **SHA-256 校验**（larp 的做法，防篡改+防杀软误报）；CHANGELOG 每版更新。

### E2. 配置兼容性（对齐 larp 的 options.ini 处理）
- **现状**：INI 里未知键静默忽略，非法值静默回退默认。
- **方向**：未知键/非法值 → 日志警告一次（不阻断启动），larp v1.3.0 对 AMD 旧 `wave_lanes` 就是这么处理的。

### E3. 性能监测
- **方向**：统计每个 hook 的调用频率与平均耗时（tick 每帧调用，量级必须可忽略），异常时写日志——larp 对提交路径做增量扫描的前提就是先有可观测性。

### E4. 用户反馈闭环
- **现状**：README 让人"发 vicky-swap.log"。
- **方向**：日志里加结构化错误码 + 一键复制区；issue 模板自动带版本/runtime/系统信息（配合 A3 的日志头）。

---

## 优先级总表

| 优先级 | 项 | 收益 |
|---|---|---|
| **P0** | A1 datapatch 扫描加速 | 恢复被禁用的核心功能，单 pass 60s→<1s |
| **P0** | A3 日志重写 + B2 崩溃 dump | 一切调试的地基 |
| **P0** | B1 已知 bug 修复 | 直接影响玩家体验 |
| **P1** | A2 启动事件化 | 进入游戏更快 |
| **P1** | C1 版本矩阵 / C2 输入 / C3 全屏 | 兼容性三连 |
| **P1** | A4 hook 轻量化 / A5 look 缓存 | 低风险性能余量 |
| **P2** | D1-D3 功能 | 锦上添花 |
| **P2** | E1-E4 工程 | 长期可维护性 |
