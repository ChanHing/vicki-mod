# vicki-mod-opt

针对 [Sweet-Victory/vicki-mod](https://github.com/Sweet-Victory/vicki-mod) 的优化项目，
优化思路对照 [larpcity/larp](https://github.com/larpcity/larp/releases) 最新稳定版 **v1.3.0** 的工程实践。

## 当前版本：0.9.0（基于上游 Alpha 5.0 + 三项移植优化）

发行文件：`VickyMod-0.9.0-windows.zip`（for-Darner/vicki-mod.dll、for-CNF/winmm.dll、README.txt）

### 基础：上游 Alpha 5.0（2026-12-10）

上游 5.0 是方案级重构：基于角色（lead）管理换装、roster 全角色列表、Swap places、
游戏 wardrobe 守卫根治透明 bug、watch.rs 服装注册表观测、素皮改由游戏 composer 合成
（废除 datapatch 内存补丁方案与 lipstick 规则）。

### 移植到我们 0.9.0 的三项优化

| 项 | 内容 |
|---|---|
| **Pre-load** | `take()` 换角色时一次性预加载该角色全部 look 的文件；`put_on()` 切 outfit 时用预加载指针，跳过 `load_look()` 磁盘读——切换从数百 ms 降到几 ms。 |
| **F5 fix** | UI 线程检测到 F5 时设 300ms 抑制窗口，游戏在那期间读不到 F5——修复"按 F5 概率切第一人称"的竞态（该冲突源于 WorldSmith 修改器绑定了 F5 摄像机切换键）。 |
| **A3 日志** | 常驻句柄 + 批量写；文件头带机器信息（host/pid/CPU/RAM）；2 MiB 滚动为 vicki-mod.log.1。 |

未移植：A1 datapatch 加速（上游已弃用内存补丁方案）、看门狗（上游用 wardrobe 守卫根治）。

### 构建

```sh
scripts/build.sh    # 需要 cargo-zigbuild + zig（zig 充当交叉链接器，windows-gnu target）
```

源码在 `source/`（上游 Alpha 5.0 + 上述修改）。

## 许可

GPL-3.0-or-later（见 LICENSE，与上游一致）。本构建基于上游
[Sweet-Victory/vicki-mod](https://github.com/Sweet-Victory/vicki-mod) Alpha 5.0，
其含来自 Darner 的移植代码（hook 机制、callhook，作者 TrustNo1 及 Darner 贡献者）。
我们的修改（Pre-load / F5 fix / A3 日志）同样以 GPL-3.0-or-later 发布。

## 文档

- [docs/optimization-directions.md](docs/optimization-directions.md) —— 优化方向清单（性能 / 稳定性 / 兼容性 / 功能 / 工程五大类，含优先级总表）
