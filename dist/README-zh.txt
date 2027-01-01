Vicki Mod Tequila 0.2.1-tequila 使用说明（中文，Tequila Native PC renderer / LarpSandwich Native / Anachronic 版）
====================================================================================================

以 Vicki 替代 Lucia 玩整个游戏：她的脸、雀斑、纹身、发型和服装，Lucia 的动作、
语音、手机、剧情和过场动画保持不变。Jason 保持原样。核心功能与 VODKA/lmb 0.10.32
一致：人物修正、三态衣帽间（关 / 自动 / 开，默认自动）、预加载外观、有上限的
模型/ped 等待、4 个“全有或全无”钩子、配置热重载、local_player 缓存过期兜底。

本版本是独立于 VODKA / larp-more-better 的构建线，文件命名区分如下：
  DLL       for-Tequila\vicki-mod-tequila.dll
  配置      vicki-mod-tequila.ini   （与 DLL 同目录）
  日志      vicki-mod-tequila.log   （与 DLL 同目录）
  压缩包    VickyMod-Tequila-0.2.1-windows.zip

安装（主要适配对象：Tequila v1.0.0 的 Native PC renderer 模式；游戏版本 1.0.2.1；
同时支持 LarpSandwich Native v0.1.3-beta – v0.1.9-beta、Anachronic v1.0.1 / v1.0.2，
其中 v0.1.9-beta 为源码核对，实机日志来自 v0.1.6-beta）：

Tequila v1.0.0（Native PC renderer，主要适配对象）：
  - 把 for-Tequila\vicki-mod-tequila.dll 复制到 Tequila 根目录 tequila.exe
    旁的 mods 文件夹（也可把 Tequila 根目录或 tequila.exe 拖到压缩包里的
    “Install for Tequila.cmd”上）。启动器的 Mod Manager 也会列出并开关它；
    mods\all-off.txt 与 LARP_NO_MODS=1 可关闭全部 mod。Tequila 也会读
    native\mods，但根目录 mods 才是启动器管理的、始终有效的那一个。
  - 在 Tequila 启动器里选择 Experimental: Native PC renderer（Native）。
    Classic 模式运行的是主机版，不在支持范围：本 mod 找不到 1.0.2.1 x64 游戏镜像，
    会自动保持关闭。
  - Tequila Native 会从你的 1.0.2.1 游戏重新生成程序，但原版字节一个都不动
    （只在末尾追加两节，标记 HUSTLER2），所以全部游戏地址不变；Tequila 自己的
    钩子与本 mod 的钩子位无重叠。默认菜单键为 Home（Tequila Native 未占用），
    开菜单不会触发 Tequila 的 F5 步行模式切换；若你手动改回 F5，窗口消息钩子仍会
    拦住该键与菜单打开期间的按键消息。vicki-mod-tequila.ini / .log 写在 mods\ 里
    DLL 旁边。
  - 从旧 Native 线升级：删掉 mods\ 里的旧 vicki-mod-native.dll；旧的
    vicki-mod-native.ini 会在首次加载时自动复制为 vicki-mod-tequila.ini，
    原有设置保留。

LarpSandwich Native v0.1.3-beta – v0.1.9-beta / Anachronic v1.0.1 / v1.0.2（Hustler）：
  1. 把 for-Tequila\vicki-mod-tequila.dll 复制到 larp.exe 旁边的
     bin\mods 文件夹（Anachronic 为 bin\larp.exe 旁边的 bin\mods），文件名保持
     vicki-mod-tequila.dll。不需要改名；不要设置 LARP_NO_MODS=1。
  2. 最快安装：把 LarpSandwich 或 Anachronic 文件夹（或含 larp.exe 的 bin 文件夹）
     拖到压缩包里的 “Install for Tequila.cmd”上。安装脚本复制到 bin\mods，
     larp.exe 始终加载这里（不经启动器直接运行也有效）。LarpSandwich 的 Open Mods
     Folder 打开 LarpSandwich\mods；Anachronic 启动器的 Mods 页列出并开关 bin\mods
     里的 mod；从启动器启动时也会通过 LARP_MODS_DIR 加载。
  3. LarpSandwich 会在任何游戏代码运行前加载 mods\*.dll。它的 larp.exe 保留了游戏
     原始代码与地址，本 mod 的钩子和按模块列表找游戏的逻辑都能用。
  4. 该宿主用自己的输入层读键盘和手柄；菜单打开时本 mod 会从宿主输入层和游戏里
     隐藏菜单键，并在菜单打开或按菜单键时通过窗口消息钩子挡住发往游戏窗口的按键
     消息，避免触发宿主热键（Hustler 的 F5–F10；Tequila Native 的 F5 步行模式切换、
     F6 鼠标锁定切换、F8 镜头自动回正、F10 设置）。
  5. 照常启动游戏。Home 打开菜单（可在 ini 的 menu_key 或菜单“菜单键”一行改键）；
     菜单打开时按 F6 向日志写入一次只读状态快照。

其他 mod：
  - VISE 可同时安装；本 mod 只用自己的 4 个钩子，不依赖也不使用 VISE。新版启动器
    要求 VISE 以 xinput1_4.dll + vise_core.dll 放在 bin 里 larp.exe 旁（旧的
    mods\vise_loader.dll 布局会被标为 WRONG FOLDER）。经该代理加载的模块同样会被
    本 mod 的按键隐藏覆盖。
  - kerosene-protagonist-extra 的人物修正与本 mod 重叠，请二选一。
  - Modmee character editor（VISE 插件）也占用 F5 并修改主角脸/身体：默认菜单键
    Home 已避开 F5 冲突；0.2.0-tequila 会检测 modmee.asi 并在日志写一行提示。
    同一时间只用一个 Vicki 提供者（不要同时保留 Modmee 的整套造型和本 mod）。
  - Kerosene 可继续共存（不要在它的 Model Changer 里选 Vicki）。
    0.2.0-tequila 会自动检测 Kerosene / ViceHook，让人物修正避让它的重建过程；
    可在 vicki-mod-tequila.ini 里用 kerosene_compat = auto / on / off 调整（默认 auto）。
    注意改的是 vicki-mod-tequila.ini，不是 vicki-mod.ini（后者属于 VODKA 线）。

0.2.1-tequila 相对 0.2.0-tequila 的变更：
  - 修复 Kerosene 整身重建后 Vicki 皮肤变马赛克的问题（0.2.0 实机日志 17:58:38–
    18:01:15，服装 filed 0x7901081f；此前只能保存读档恢复）。当 ≥8 个分类的重建
    落在已穿 Vicki 脸的 ped 上时，她的 28 个脸/身体件可能仍挂着另一套衣帽间的
    12 字节 MetaPed key，或贴图已不在常驻内存；人物修正只比较 (分类, 件)，误判为
    “已经在位”，于是画面显示马赛克。现在 ped 安静后会用快照里正确的 key 重新穿上
    （未常驻时先请求加载），最多持续 12 秒、每次间隔 400 ms，不与 Kerosene 打架；
    keep_fitness 也不再用同件的实时 key 覆盖快照 key。日志关键字：
    "Kerosene rebuilt the look under Vicki's face; ... putting Vicki's own keys
    back"、"Vicki's face/body keys are back in place"。

0.2.0-tequila 相对 0.1.3-native 的变更：
  - 更名为 Tequila 线（Tequila 成为主要适配对象）：压缩包
    VickyMod-Tequila-0.2.0-windows.zip、文件夹 for-Tequila\、DLL
    vicki-mod-tequila.dll、配置 vicki-mod-tequila.ini、日志
    vicki-mod-tequila.log、安装脚本 “Install for Tequila.cmd”、窗口标题
    “Vicki Mod Tequila”；LarpSandwich Native / Anachronic 用同一个 DLL 继续支持。
    升级请删掉旧的 vicki-mod-native.dll；旧的 vicki-mod-native.ini 首次加载时会
    自动复制为 vicki-mod-tequila.ini（设置保留）。
  - Kerosene 防冲突适配。头发、发色、发丝层、头饰和骨骼本来就完全交给
    Kerosene / 游戏；真正重叠的是 Vicki 的 28 个脸/身体 MetaPed 分类，以及
    双方共用的游戏异步 DirectEquipItem 队列。检测到 Kerosene 后：单次外部
    改动 ≥8 个分类（Restore Character / 自动修复 / Wear Their Look / 衣帽间）
    让人物修正避让 3 秒；外部改动后 350 ms 内不写 ped；稳定等待从 250 ms
    提到 1.2 秒（自愈 1.5 秒、冷却 8 秒），重试预算放宽到 45 秒 / 150 次。
    ped 安静后 Vicki 的脸仍会自动恢复；kerosene_compat = off 可恢复旧时序。
  - 新增 Tequila v1.0.0（Native PC renderer）支持：识别 tequila_native.dll，日志写明
    “Tequila Native PC renderer”；Tequila 自己的钩子不受影响（RVA 无重叠，job 钩子
    保持开启）。Tequila 的 F5 步行模式切换 / F6 鼠标锁定 / F8 镜头自动回正读自游戏
    窗口按键消息；窗口消息钩子仍会在菜单打开或按菜单键时挡住它们。安装见上文
    Tequila 一节；Classic 模式不支持。
  - 默认菜单键从 F5 改为 Home：F5 在 Hustler 宿主（F5–F10）、Tequila Native
    （F5 步行模式切换）和 WorldSmith 修改器上都已被占用，Home 两边都未绑定。
    旧 ini（包括从 vicki-mod-native.ini 复制来的旧 Native 0.1.x 配置）里仍是
    menu_key = F5 的文件首次加载时会自动迁到 Home（ini_version 11）；
    想保留 F5 可在菜单或 ini 里改回。
  - 修复锻炼/体型不生效：力量/体重锻炼后身体不再没有任何变化。游戏把锻炼结果放在
    实时 MetaPed 体型槽 1e047664 里，并在重建身体时把身体层 bodyuppers/bodylowers
    换成健身版；此前人物修正会用快照里的 Vicki 身体层覆盖回去，服装重新套用又会把
    服装表里的默认体型件（Vicki 60b2aa8f / Lucia 9d40f390）盖在健身体型上。现在：
    实时 ped 上非 Lucia/Jason 原版的身体层会采纳进快照；实时 1e047664 件会被记住，
    游戏给出新的非默认体型（锻炼重建）就采纳，若被服装重置回默认件则把记住的健身
    体型重新穿回（DirectEquipItem）。1e047664 不属于 28 件人物表，永不强塞、永不
    移除；每次新会话从重建后的 ped 重新采纳体型。日志关键字："body shape
    1e047664:..."、"the game changed the body shape (fitness)"、"the outfit
    reset the body shape"。
  - 实机日志待验证。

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
