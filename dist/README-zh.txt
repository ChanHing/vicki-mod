Vicki Mod 0.10.11 使用说明（中文）
================================

以 Vicki 替代 Lucia 玩整个游戏：她的脸、雀斑、纹身、发型和服装，
Lucia 的动作、语音、手机、剧情和过场动画保持不变。Jason 保持原样。

本版本基于上游 Alpha 5.1，另含以下优化：

  Kerosene 服装更换兼容 + 透明修复（0.10.0 新增，方向 A+D）
      0.9.9 曾为避开 Kerosene 冲突关闭全部换装 hook，导致载入带损坏 look
      的存档时人物透明（只剩衣服/武器）。0.10.0 回到 0.9.8 的换装 hook 并
      让 Kerosene 的换装结果能落到 Vicki 身上：
        - 恢复 0.9.8 的 dress / build / repeat filter / session / every frame
          hook；损坏 look 会被 Vicki 完整 look
          替换/兜底，透明问题随之修复。
        - 衣帽间为“自动”（默认）时，Kerosene 的 Wardrobe / Clothing、游戏
          衣帽间、商店、剧情服装送来的带 Lucia 身体部件的整套服装，不再整锅
          替换成固定 look，而是把其中的服装部件合并到 Vicki 的 base skin 上
          （保留 Vicki 的脸、身体、雀斑、皮肤层和头发）。
        - 体型/身高/肌肉归 Kerosene 的 Body Shape；不要在 Kerosene 的
          Wear Their Look 或 Model Changer 里再选 Vicki（会和本 mod 争
          Lucia 的外观）。

  预加载（性能）
      Alpha 5.1 每次切换服装都在游戏主线程从磁盘读取外观文件（卡顿）。
      本版本在换角色时一次性预加载该角色的全部服装，切换时只换指针——
      瞬时完成，无卡顿。

  F5 修复（稳定性）
      按 F5 有时会切到第一人称——这是与 WorldSmith 修改器的冲突
      （它把 F5 绑定为摄像机切换键）。本版本在菜单线程检测到 F5 后，
      给游戏 300ms 的抑制窗口，让游戏在那期间读不到 F5。

  日志（A3）
      常驻文件句柄 + 批量写入；文件头带机器信息（host/pid/CPU/内存）；
      超过 2 MiB 自动滚动为 vicki-mod.log.1。

  剧情服装（来自 Alpha 5.1）
      剧情动画（坐姿、手部动作）是按剧情服装的鞋高调校的。穿上玩家自己
      的 look（11-14，高跟鞋）后强制生效，坐姿臀部悬空、手部够不到物品。
      0.9.2 只是让游戏自组的服装给她穿，连脸和身体也变回原版 Lucia。
      0.9.3 采用 Alpha 5.1 的部件清单（wear-pieces.txt / dress-pieces.txt）：
      过场时保留 Vicki 的脸、身体和发型，只把该场景的服装（含鞋子）合并
      进来——动画对齐，而且她仍是 Vicki。默认开启（vicki-mod.ini 中
      story_garments = on）。

  体型、身高和肌肉：已移除（0.9.16 新增）
      0.9.14 曾加入身高 / 肌肉 / 身材 / 大腿滑块，但它们与 Kerosene 自带的
      Body Shape 完全重复（同一批脂肪和肌肉控制项、同一组实体矩阵尺寸槽）。
      与 Kerosene 同时安装时两边会反复互相覆盖，因此这些滑块已全部删除；
      体型调节请直接使用 Kerosene 的 Body Shape 面板。本 mod 的脸、身体、
      发型和服装功能不受影响。旧 ini 里的 slim / thigh / muscle / height
      键会被忽略并在重写文件时移除。

  皮肤模块：已移除（0.10.4）
      整个皮肤模块已删除：compose_skin / collect_decals / apply_decor 三个 hook、
      mandy / filter / auto 三条去纹身路线、F5 的"皮肤"项，以及每帧遍历本地角色
      部件的 MetaPed 诊断。原因：Vicki 的纹身在游戏的 native 皮肤层里（她的模型
      只合成两层 native 层、零叠加层，其他角色是 9–19 层），Mandy 的图层注入和
      decal 过滤都去不掉；每帧遍历又只产生日志行。调研过程记录在
      docs/skin-routes.md。旧 ini 里的 skin / tattoo_keys / skin_model 键会被
      忽略并在重写文件时移除。

  与 Kerosene 一起用
      0.10.0 起换装 hook 已全部恢复，Kerosene 的服装改动会合并到 Vicki 的
      base skin 上（脸、身体、雀斑、皮肤层和头发都保留），两个 mod 不再争抢
      穿衣函数。体型、肌肉和身高交给 Kerosene 自己的 Body Shape 面板
      （0.9.16 已删除我们重复的滑块）。
      vicki-mod.ini 记录 "ini_version = 4"；旧文件会被重写一次，去掉已移除的键
      （0.9.16 去体型键，0.10.4 去皮肤键）。

  游戏运行中改 ini（0.9.11 新增）
      文件每半秒重新读一次，保存后约一秒生效——不用退出游戏，也不用重装。
      数值真的变了，日志会写一行 "settings: ..."，看到这行就说明已经吃进去了。
      衣帽间与剧情服装开关、research、Mod 开关都是实时生效；例外是
      "lucia = 某角色" 和 "lucia_body = theirs"——它们要重建角色模型，
      切一次场景或读档后才看得到。
      本版另加两处保护：编辑器"先清空再写入"时被抓到的半截文件会直接跳过
      （以前会被当成旧版 ini，把滑块重置回默认并覆盖你正在写的内容）；
      带 BOM 保存的文件也不再丢掉第一行（mod = ...）。
      一次只在一个地方改：F5 菜单改动任何一项都会重写整份文件，记事本里
      没保存的改动会立刻被它覆盖。

  菜单键：F5，或自己指定一个键（0.9.12 新增，移植自 protagonist-swap 2.2）
      菜单最下面新增"菜单键"一行。按回车（或 A），再按你想要的键；Esc（或 B）
      保留原来的。也可以直接写 ini：menu_key = F8，或一个字母、数字、
      Numpad0-9、Insert、Delete、Home、End、PageUp、PageDown、Tab，
      或虚拟键码如 0x77。默认仍是 F5。
      原因：F5 同时是 WorldSmith 修改器的摄像机切换键。0.9.x 只能在菜单读到
      F5 后给游戏 300ms 的抑制窗口——那是个绕法。换成自己的键就从根上去掉
      冲突（300ms 抑制现在只在菜单键仍是 F5 时启用）。如果你选的键正好是
      角色列表用来打字的键，列表打开时它会输入进搜索，不会关掉菜单。

  衣帽间三态，默认 Auto（0.9.4 新增）
      F5 菜单里的衣帽间现在明确显示三个状态（左右方向键切换），不再把
      Auto 伪装成"开"：
        关（Off）：Vicki 一直穿 F5 选的那套，游戏服装被替换。
        自动（Auto，默认）：衣帽间、理发店和商店照常给她换装，剧情自带
          的服装（如第一章游艇的裙子）还会合并到她自己的脸、头发和身体
          上——沉浸感与剧情换装两全。ini 里写作 wardrobe = auto。
        开（On）：游戏服装原样放行，过场会变回原版 Lucia（0.9.2 的行为），
          不推荐。
      旧的 ini 里若写着 wardrobe = on，仍按 Auto 读取，升级不会让剧情
      换装突然失效。

  剧情换装不生效（第一章游艇）
      旧版 0.5.0 在游艇剧情给 Lucia 换裙子时裙子不生效，根因是这类剧情
      服装带 Lucia 自己的身体，被换装逻辑判为"替换"，于是套上了 F5 选的
      固定外观。0.9.3 默认把剧情服装合并到 Vicki 身上，已消除该根因。
      若某套剧情服装仍未生效，请发送 vicki-mod.log：日志里的 story
      garments 行会写出它的 id、哈希和部件，把它补进 STORY_OUTFITS 或
      dress-pieces.txt 清单即可。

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

VODKA（vodka.exe 启动器）：
  1. 打开 VODKA 启动器，进入 Mods 页，点“打开文件夹”（Open folder），
     会打开 vodka.exe 旁边的 mods 文件夹（没有就新建）。
  2. 把 for-Darner\vicki-mod.dll 复制进去，文件名保持 vicki-mod.dll 即可
     （VODKA 直接加载 mods 里的 DLL，不需要像 CNF 那样改名 winmm.dll）。
  3. 回到启动器刷新 Mods 列表，确认 vicki-mod.dll 已启用；
     开关 mod 之前请先关闭游戏（启动器在下一次启动时应用改动）。
  4. 照常启动游戏。vicki-mod.ini 和 vicki-mod.log 会生成在 mods 文件夹里
     （DLL 旁边）。
  最快安装：把 VODKA 文件夹（里面有 vodka.exe）拖到压缩包里的
  Install for VODKA.cmd 上，它会自动复制到 mods 文件夹；也可以按上面手动装。
  与 Kerosene 共存：两者可以同时装。
  日志自动摘要（0.10.1 新增）：extract-log.bat/ps1 的报告末尾新增 == auto summary ==
      段，直接给出 hooks 是否装好、透明检查、衣帽间合并是否触发和 PASS/FAIL/WARN 结论，
      发日志前就能自查。
0.10.0 恢复了换装 hook，并把 Kerosene 的换装结果合并到 Vicki 身上（见开头
  “Kerosene 服装更换兼容”）。0.10.4 起皮肤模块和每帧 MetaPed 诊断已整体移除。

从 alpha 4.x 升级：替换旧文件即可。旧的 vicky-swap.ini 不再读取，
配置文件现在是 vicki-mod.ini。

使用方法
--------

1. 启动游戏并载入存档。Vicki 立即出现。
2. 存档，然后再载入一次存档。游戏的衣帽间只有在一次载入后才完全生效。
3. 给她换装，三种方式任选：
   - 衣帽间（F5）设为"自动"（默认）：照常用游戏内的衣帽间和商店，剧情换装也会合并。
   - Kerosene：衣帽间设为"自动"（默认），在 Kerosene 的 Wardrobe 里正常给
     Lucia 选衣服 / 换发型，选中的衣服会合并到 Vicki 身上。不要在 Kerosene 里
     开 Wear Their Look 选 Vicki。
   - 服装（F5）：选一套 Vicki 的自带服装。选它时衣帽间会切到"关"；
     之后想让剧情换装生效，记得把衣帽间切回"自动"。
4. 想保留某套服装：在游戏衣帽间里保存，然后存档。

菜单（默认 F5）
---------------

F5 打开菜单（Xbox 手柄：RB + 右十字键）。上下选行，左右或回车/A 修改，F5 关闭。
想换一个键：菜单最下面的"菜单键"一行。

  服装      Vicki 的自带服装（本版本切换瞬时完成）。
  衣帽间    关 / 自动 / 开（左右键循环）。自动（默认）：衣帽间、商店和 Kerosene
            换装给她换衣服，剧情服装合并到她身上；关：保持上面的服装；开：原样
            放行，过场变回原版 Lucia。
  互换位置  开：过场动画里真 Vicki 显示为 Lucia，避免角色重复。
  Mod      开，或关（恢复 Lucia 原样）。
  菜单键   F5，或自己指定打开菜单的键。按回车再按新键（Esc 保留 F5）；
           也可直接写 vicki-mod.ini 里的 menu_key。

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
Sweet-Victory/vicki-mod（Alpha 5.1），含来自 Darner 的移植代码
（hook 机制、callhook，作者 TrustNo1 及 Darner 贡献者）。
我们的修改（预加载 / F5 修复 / 日志）同样以 GPL-3.0-or-later 发布。

0.10.6（参考 beautyLu 分析后取舍合并，非照搬）：模型或 ped 尚未流式载入时在帧钩子上限时等待（model_wait_ms，默认 3000，0 关闭），不再一次找不到就永久放弃；重定向规则带代号可撤销（换 look/角色、关闭 mod、新会话都会丢弃旧等待并清除剧情合成 look，随后恢复本体默认 look）；日志每行带 [tag] 分区（如 [wear]/[story]/[wait]/[redirect]/[debug]）；F6 写入只读状态快照。
0.10.7（面具修复）：游戏/Kerosene 衣柜给出的、本身已经包含 Vicki 基础身体的服装（例如在她外观上加戴面具）即使只有 1–2 件目录服装且没有连体/连衣裙也会合并，因此面具及其他部件会显示；3 件下限只用于基于 Lucia 自身身体的服装。
0.10.8（安装加固）：钩子安装改为“全有或全无”。任何一个补丁中途失败，会把已写入的钩子按逆序写回并在游戏线程恢复前逐字节核对，因此安装失败不会留下半套钩子，游戏保持原样；日志会写明“已回滚并核对”，若回滚本身失败则明确提示“ROLLBACK FAILED … 重启游戏”。安装被拒绝后不会启动菜单（F5）和每帧逻辑。
0.10.9（重构，无行为变化）：剧情服装合并的纯规则（sort_story、full_body、has_vicki_body、carries_vicki_body、story_gate、compose_story）移入新 crate vicki-logic（source/logic），可在本机直接 `cargo test -p vicki-logic` 跑 11 个单元测试，固定 0.10.2 的额外部件保留、0.10.5 的三件门槛拒绝与 0.10.7 的 Vicki 身体例外；DLL 调用同一套规则，行为、日志与导出表均不变。两份清单移至 source/logic/data/。
0.10.10（新方向，Kerosene 式）：离线合成剧情服装的旧路线整体退役。游戏的服装（剧情服装、衣柜、商店、Kerosene）原样放行，由每帧的“人物修正”在活体 ped 上修好 Vicki 的人物类别：从她活体 ped 捕获的 30 个人物类别（身体、头部、面部、头发、眉毛、睫毛、发色……），每类一件；错件用游戏的 RemoveMetaPedItem 脱下，缺件用 BuildItemKey + DirectEquipItem 穿上，先加后删，头发永远不会掉光；alt/proxy 头发与胡须等额外发层只脱不补。玩家选的单件（理发发型、发色、妆容）会被保留而不再被回滚。纯规则在 vicki-logic（11 个主机测试）。旧合并代码、白名单与两份清单已删除。
0.10.11（兼容性更新）：已验证 VODKA 0.8.1 与 Kerosene 0.13.5（两者均为当前版本，均运行 GTA VI 1.0.2.1——本 mod 挂钩的游戏可执行文件未变，MetaPed 地址全部有效）。说明：Kerosene 0.13.x 换装时会通过游戏自身的服装构建器重建整个 look；人物修正会等逐件应用安静 350ms 后再补回 Vicki 的人物件，两 mod 不再打架。Kerosene 0.13.1+ 的 Wear Their Look 会保留 look 的脸与身体，现在可与本 mod 同用（人物修正会把 Vicki 的脸、发、身体补回）；Model Changer 仍不建议（换模型会替换 look 所基于的身体）。VODKA 0.8.x 的启动器不再加载 vodka.exe 旁的代理 DLL（0.8.1 修复了启动崩溃）；mod 保持在 mods 文件夹内。
