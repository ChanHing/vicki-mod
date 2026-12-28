Vicki Mod Native 0.1.3-native 使用说明（中文，LarpSandwich Native / Anachronic，Hustler 版）
========================================================================================

以 Vicki 替代 Lucia 玩整个游戏：她的脸、雀斑、纹身、发型和服装，Lucia 的动作、
语音、手机、剧情和过场动画保持不变。Jason 保持原样。核心功能与 VODKA/lmb 0.10.32
一致：人物修正、三态衣帽间（关 / 自动 / 开，默认自动）、预加载外观、有上限的
模型/ped 等待、4 个“全有或全无”钩子、配置热重载、local_player 缓存过期兜底。

本版本是独立于 VODKA / larp-more-better 的构建线，文件命名区分如下：
  DLL       for-LarpSandwichNative\vicki-mod-native.dll
  配置      vicki-mod-native.ini   （与 DLL 同目录）
  日志      vicki-mod-native.log   （与 DLL 同目录）
  压缩包    VickyMod-Native-0.1.3-windows.zip

安装（LarpSandwich Native v0.1.3-beta – v0.1.9-beta，或 Anachronic v1.0.1 / v1.0.2；
Hustler 引擎，游戏版本 1.0.2.1；v0.1.9-beta 为源码核对，实机日志来自 v0.1.6-beta）：
  1. 把 for-LarpSandwichNative\vicki-mod-native.dll 复制到 larp.exe 旁边的
     bin\mods 文件夹（Anachronic 为 bin\larp.exe 旁边的 bin\mods），文件名保持
     vicki-mod-native.dll。不需要改名；不要设置 LARP_NO_MODS=1。
  2. 最快安装：把 LarpSandwich 或 Anachronic 文件夹（或含 larp.exe 的 bin 文件夹）
     拖到压缩包里的 “Install for LarpSandwich Native.cmd”上。安装脚本复制到 bin\mods，
     larp.exe 始终加载这里（不经启动器直接运行也有效）。LarpSandwich 的 Open Mods
     Folder 打开 LarpSandwich\mods；Anachronic 启动器的 Mods 页列出并开关 bin\mods
     里的 mod；从启动器启动时也会通过 LARP_MODS_DIR 加载。
  3. LarpSandwich 会在任何游戏代码运行前加载 mods\*.dll。它的 larp.exe 保留了游戏
     原始代码与地址，本 mod 的钩子和按模块列表找游戏的逻辑都能用。
  4. 该宿主用自己的输入层读键盘和手柄；菜单打开时本 mod 会从宿主输入层和游戏里
     隐藏菜单键，并在菜单打开或按菜单键时通过窗口消息钩子挡住发往游戏窗口的按键
     消息，避免触发宿主 F5–F10 热键。
  5. 照常启动游戏。F5 打开菜单（可在 ini 的 menu_key 或菜单“菜单键”一行改键）；
     F6 向日志写入一次只读状态快照。

其他 mod：
  - VISE 可同时安装；本 mod 只用自己的 4 个钩子，不依赖也不使用 VISE。新版启动器
    要求 VISE 以 xinput1_4.dll + vise_core.dll 放在 bin 里 larp.exe 旁（旧的
    mods\vise_loader.dll 布局会被标为 WRONG FOLDER）。经该代理加载的模块同样会被
    本 mod 的按键隐藏覆盖。
  - kerosene-protagonist-extra 的人物修正与本 mod 重叠，请二选一。
  - Modmee character editor（VISE 插件）默认也是 F5，请改其一。
  - Kerosene 可继续共存（不要在它的 Model Changer 里选 Vicki）。

0.1.3-native 相对 0.1.2-native 的变更：
  - 合并 Anachronic v1.0.1 / v1.0.2 支持到 Native 线：同一 Hustler 引擎、同一游戏
    build 与 5 个钩子位，不另设分支、DLL 或文件命名。
  - Anachronic 只在标题画面启动时才映射 hustler_game.dll，晚于本 mod 首次 IAT
    重定向。现在 iat::install() 会在首分钟内幂等重试（仅在重定向集合变化时记日志），
    确保迟到的输入层同样不会读到菜单按键。
  - 0.1.2-native 的新游戏脸部修复与加载画面超时修复不变；实机日志待验证。

0.1.2-native 相对 0.1.1-native 的变更：
  - 新游戏不再出现“脸部一直不加载、读档才恢复”。游戏重建玩家 ped 后，人物修正、
    自检和自愈改为跟随服装钩子最后实际打扮过的 ped（新玩家 ped），不再受游戏缓存
    的 local_player 指针影响（它可能仍指向旧 ped，而旧 ped 的内存仍显示为已穿好
    Vicki，导致自检误报正常、自愈不触发）。之后旧 ped 再被游戏打扮也不会把跟随
    对象抢走；只有“重建该角色模型后的那次打扮”会接管。
  - 人物修正的计时不再把加载画面/卡顿时间算进去，也不会在重建 ped 的 MetaPed
    尚不可读的第一帧就超时永久放弃，而是继续重试直到可读。
  - 读取存档不受影响（存档外观本身已带 Vicki 的整个人物件）。
  - 已对照上游 v0.1.6-beta → v0.1.9-beta 源码差异：mod 加载器与 larp.exe 镜像准备未变；
    上游新增钩子（DualSense、路灯、记录集合防护、记录池扩容）与本 mod 的 5 个钩子位无重叠，
    DLL 逻辑无需改动。

0.1.1-native 相对 0.1.0-native 的变更：
  - 已核对 LarpSandwich Native v0.1.5-beta：mod 加载器、larp.exe 布局、导入表、
    Hustler 输入层和窗口热键均未变；新增的 Hustler 补丁（0x416323B 的 FOV 宽高比、
    游戏优先级）与本 mod 钩子位无重叠。DLL 逻辑未变（仅版本号字符串不同）。
  - 文档更新：两处 mod 文件夹（bin\mods 始终加载；从启动器启动时另加载
    LarpSandwich\mods）以及 VISE 新的 bin\xinput1_4.dll 布局说明。

0.1.0-native（首个 Native 版本，基于 VODKA/lmb 0.10.32）：
  - 在 larp.exe（原始游戏字节 + 末尾追加两节）上可按模块列表 + code_ready 找到游戏。
  - 菜单键隐藏改为覆盖所有已加载模块（含 Hustler 自己的输入层，跳过本 DLL；日志
    追加“(in N modules)”）。
  - 300 ms 按键抑制跟随当前菜单键（原来只对 F5）。
  - 在宿主首线程挂 WH_GETMESSAGE 钩子：菜单打开或按菜单键时清空发往游戏窗口的
    按键消息，避免触发宿主 F5/F6/F8/F9/F10 热键。
  - 窗口类与 WH_MOUSE_LL 使用本 DLL 自己的模块句柄。
