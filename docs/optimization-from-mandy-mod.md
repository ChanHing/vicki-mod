# 从 Mandy LarpMod 实验版（261209-3）看 Vicki mod 的可优化点

> 参考对象：实验版-曼迪身高LarpMod（Everyone Is Mandy by MandyWave 的 LARP R8 移植，
> 4 文件架构：Mandy.asi 加载器 + MandyLarpRuntime.dll 运行时 + viper_everyone_is_mandy.dll
> 核心 + bin/xinput1_4.dll 代理）
> 我们的对象：vicki-mod-opt 0.9.0（单 DLL，Alpha 5.0 架构 + Pre-load/F5 fix/A3 日志）

两个 mod 跑同一个游戏（GTA VI Xbox 1.0.2.1 via LARP），机制同源但 Mandy 版在
**体型注入、状态确认、日志结构**三方面走在前面。

---

## P0 —— 高价值移植

### 1. 身高/体型参数注入（body profile）
- **Mandy 版**：不只换脸和皮肤——把 Mandy 的 **12 项原生体型参数**（含身高）注入
  游戏的体型构建（日志 `rigControls=12/12` 表示读齐全部参数），操控 Lucia/Jason/
  剧情 Lucia 全部用 Mandy 的身材。
- **我们的现状**：README 白纸黑字承认"She is on Lucia's body, so she is Lucia's
  height"——外观描述符只换脸/皮肤/发型，身材和身高是 Lucia 的。这是最大的功能差距。
- **方向**：逆向游戏体型构建路径（参考 Mandy 的 body profile 机制），hook 注入
  Vicki 的 12 项参数。roster.rs 的模型哈希已能定位她的体型数据。

### 2. 结构化日志标记
- **Mandy 版**：`[Mandy/secondary.target] source=secondary`、`[Mandy/npc.applied]`、
  `[Mandy/body.profile] profile=be32b83a rigControls=12/12`——**机器可读标记 +
  角色句柄**，按句柄 grep 一次会话的全部绘制记录。
- **我们的现状**：A3 日志是给人读的自然语言行（"Vicki wears: ... dressed as ..."）。
- **方向**：保留人类可读行，追加结构化标记行：`[Vicki/lead.applied] handle=…`、
  `[Vicki/preload.index] n=…/…`、`[Vicki/dress.result] ok=…`。排查"某次绘制
  没生效"从人读变成 grep。

### 3. 副主角接口确认（防过场替身误判）
- **Mandy 版**：通过**游戏自己的副主角接口**确认 Lucia，避免把刚绘制的过场替身
  当成大世界同伴（修复"操控 Jason 时同场 Lucia 仍显示原外观"）。
- **我们的现状**：Swap places 用 record 比较（`body_theirs`）判断过场替身。
- **方向**：watch.rs 已读 lead 服装注册表——交叉游戏副主角接口，让 Swap places
  的替身判定从"记录比较"升级为"游戏自己的接口"，更稳。

---

## P1 —— 值得借鉴

### 4. 12 秒补刷看门狗（防御纵深）
- **Mandy 版**：即使游戏沿用同一角色句柄、静默重置外观，每 12 秒重新确认
  角色与衣柜并重应用 Mandy 外观（修复"睡醒/切场景后脸和身材回退"）。
- **我们的现状**：0.5.0 有过看门狗，0.9.0 因上游 wardrobe 守卫修复而移除。
- **方向**：作为**可选防御纵深**加回——上游守卫是第一道，Mandy 式补刷是第二道
  （游戏静默重置是真实存在的故障模式，Mandy 实测过）。

### 5. 体型构建重试 + 头部网格核对
- **Mandy 版**：构建体型时**重试缺失参数**；绘制脸部时**核对 Mandy 的头部网格
  与皮肤材质**（修复"游戏清除体型后模组仍视原状态已完成"）。
- **我们的现状**：dress_player 一次失败即放弃（token 找不到就 bail）。
- **方向**：token 找不到时按帧重试（类似 skin_retry 模式）；换装后核对头部
  网格/材质已绑定再报成功。

### 6. 菜单键的另一条路：Ctrl+F5
- **Mandy 版**：菜单键是 **Ctrl+F5**，从根上避开 WorldSmith 的 F5 绑定冲突。
- **我们的现状**：F5 + 300ms 抑制窗口（能工作，但依赖抑制时机正确）。
- **方向**：保留 F5（README 已教学），**加 Ctrl+F5 作为第二开关键**——零竞态、
  零抑制，WorldSmith 在场也安全。低成本高保险。

### 7. 妆容状态机
- **Mandy 版**：区分默认妆容（夜晚）/玩家选择/剧情强制三种来源，全程单层不叠加，
  剧情强制 Lucia 妆容替换为玩家选择。
- **我们的现状**：wardrobe AUTO/ON/OFF 三态，没有妆容来源管理。
- **方向**：wardrobe 状态机扩展——游戏衣柜的妆容选择按"玩家选择 > 剧情强制 >
  模型默认"优先级应用，避免妆容叠加（参考 Alpha 4.0 的 lipstick 教训）。

---

## P2 —— 打包与工程

### 8. 已知问题随包文档
- **Mandy 版**：红裙肘部黑纹写成单独 txt 随包（成因 + 两步临时解法）。
- **我们的现状**：已知问题只在 README 一节，玩家不一定读到。
- **方向**：每个已知 bug 一个 txt 随发行包（成因 + 临时解法 + 日志线索）。

### 9. 日志文件命名与位置
- **Mandy 版**：`mods\everyone-is-mandy.log`（mods 文件夹，与核心 DLL 同名）。
- **我们的现状**：`vicki-mod.log` 与 DLL 同目录——一致，无差距。无需动。

### 10. 多模块架构
- **Mandy 版**：加载器 + 运行时 + 核心 + 代理四文件，更新时只换运行时 DLL。
- **我们的现状**：单 DLL（更新即换文件，同样简单）。
- **方向**：保持单 DLL（对用户更简单），但**更新说明**学习 Mandy 的"只替换
  MandyLarpRuntime.dll"表述——明确告诉用户哪个文件需要更新。

---

## 优先级总表

| 优先级 | 项 | 收益 |
|---|---|---|
| **P0** | 1 体型/身高注入 | 补齐最大功能差距（"她是 Lucia 的身高"） |
| **P0** | 2 结构化日志 | 排查从人读变 grep |
| **P0** | 3 副主角接口 | Swap places 更稳 |
| **P1** | 4 补刷看门狗 | 防静默重置（实测故障模式） |
| **P1** | 5 构建重试+核对 | 换装可靠性 |
| **P1** | 6 Ctrl+F5 | 零竞态保险 |
| **P1** | 7 妆容状态机 | 防妆容叠加 |
| **P2** | 8-10 打包工程 | 已知问题文档、更新表述 |

## 身高注入的实测限制（2026-12-10，暂不发布）

0.9.1 的 body scale 实现（锚点 0x20F3240/0x20F32E0，native × transform）
在剧情过场出错——**Mandy 实验版同样如此**（她的身高版过场有错）。

根因推断：0x20F3240 是**全局/表式** actor root offset scale（Mandy 探测串
"actor root offset scale" + "actor animation scene" 同现），改它影响**所有
actor**，包括过场动画里的角色——过场替身/场景角色一起被缩放，动画骨骼
与缩放不匹配就出错。

修复方向（下次做）：**按句柄过滤**——只缩放玩家 ped 的 actor root
（Mandy 日志 `[Mandy/height] handle=…` 表明她按句柄跟踪，但过场仍错，
说明过滤不完整或过场 actor 共享同一条变换路径）；或找到 **ped 结构内的
per-ped scale 字段**（ped + 偏移）只改玩家，不动全局表。

0.9.1 代码保留在 source/（默认 lucia_scale=1.0 完全关闭，零行为改变），
VickyMod-0.9.1-windows.zip 仅作实验构建，不上传 Release。
