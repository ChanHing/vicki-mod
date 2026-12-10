Vicki Mod 0.9.0 使用说明（中文）
================================

以 Vicki 替代 Lucia 玩整个游戏：她的脸、雀斑、纹身、发型和服装，
Lucia 的动作、语音、手机、剧情和过场动画保持不变。Jason 保持原样。

本版本基于上游 Alpha 5.0，另含三项优化：

  预加载（性能）
      Alpha 5.0 每次切换服装都在游戏主线程从磁盘读取外观文件（卡顿）。
      本版本在换角色时一次性预加载该角色的全部服装，切换时只换指针——
      瞬时完成，无卡顿。

  F5 修复（稳定性）
      按 F5 有时会切到第一人称——这是与 WorldSmith 修改器的冲突
      （它把 F5 绑定为摄像机切换键）。本版本在菜单线程检测到 F5 后，
      给游戏 300ms 的抑制窗口，让游戏在那期间读不到 F5。

  日志（A3）
      常驻文件句柄 + 批量写入；文件头带机器信息（host/pid/CPU/内存）；
      超过 2 MiB 自动滚动为 vicki-mod.log.1。

安装
----

CNF（larp）：
  1. 把 for-CNF\winmm.dll 复制到 CNF 的 bin 文件夹，larp.exe 旁边。
  2. 按平时方式启动 CNF（series-x.cmd 或 series-s.cmd）。

Darner（官方 darner.exe）：
  1. 打开 %LOCALAPPDATA%\darner（或你自己的 DARNER_HOME）。
  2. 没有 mods 文件夹就新建一个。
  3. 把 for-Darner\vicki-mod.dll 复制进 mods 文件夹。
  4. 按平时方式启动 Darner。

两个文件是同一个 mod；CNF 上必须命名为 winmm.dll。

从 alpha 4.x 升级：替换旧文件即可。旧的 vicky-swap.ini 不再读取，
配置文件现在是 vicki-mod.ini。

使用方法
--------

1. 启动游戏并载入存档。Vicki 立即出现。
2. 存档，然后再载入一次存档。游戏的衣帽间只有在一次载入后才完全生效。
3. 给她换装，两种方式任选：
   - 衣帽间开（F5）：照常用游戏内的衣帽间和商店。
   - 服装（F5）：选一套 Vicki 的自带服装。选它时衣帽间自动关闭。
4. 想保留某套服装：在游戏衣帽间里保存，然后存档。

F5 菜单
-------

F5 打开菜单（Xbox 手柄：RB + 右十字键）。上下选行，左右或回车/A 修改，F5 关闭。

  服装      Vicki 的自带服装（本版本切换瞬时完成）。
  衣帽间    开：游戏衣帽间和商店给她换装；关：保持上面的服装。
  互换位置  开：过场动画里真 Vicki 显示为 Lucia，避免角色重复。
  Mod      开，或关（恢复 Lucia 原样）。

你的选择保存在 mod 文件旁边的 vicki-mod.ini。

移除 mod
--------

以 Vicki 存的档会把她外观作为玩家服装保留。移除 mod 前：
打开 F5，把 Mod 设为关，存档，再载入一次该存档，存档，退出。
然后删除 mod 文件。

报告问题
--------

发送 mod 文件旁边的 vicki-mod.log。日志开头带机器信息，会说明 mod 是否
找到游戏、装好 hook、预加载了服装，以及每次给她换装的情况。

许可
----

GPL-3.0-or-later（见 LICENSE，与上游一致）。本构建基于上游
Sweet-Victory/vicki-mod（Alpha 5.0），含来自 Darner 的移植代码
（hook 机制、callhook，作者 TrustNo1 及 Darner 贡献者）。
我们的修改（预加载 / F5 修复 / 日志）同样以 GPL-3.0-or-later 发布。
