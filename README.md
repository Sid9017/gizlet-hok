# Riftwatch · 裂隙守望

为运行 Gizlet OS 的 R36S 做的原创 3D 掌机 MOBA。快速开局后选翎岚（Kite）或烈铸（Anvil），和一名 AI 队友对战两名 AI 敌手。双方各有三座防御塔、一座核心和一处泉水。每 12 秒上、中、下三路各出三名小兵，防御塔优先攻击小兵。护送小兵拆掉任一路敌塔即可攻击核心。对局上限 7 分钟，超时按核心血量、塔血量和击杀结算。全程离线。

翎岚是能边退边施放直线技能的远程游击手。烈铸是能向指定方向冲刺的近战先锋。两个英雄都能锁定单个敌方单位并减速。回到己方莲花泉水可恢复生命，阵亡后在泉水复活。可从基地、中央桥及两座侧桥换线。小地图的白色标记代表玩家。

## 星渡河谷 · 2v2 试玩版

在 `examples/ford/` 中单独提供一个 90 秒河道战场。春季版的地形、河床、水面、树木、花草、石灯、山墙和建筑都使用独立网格。草丛会被英雄和小兵压低并回弹，靠近树冠时枝叶会摇摆，进入浅滩后脚步会留下水花和波纹。启动后自动播放 15 秒演示。按 `A` 或空格开始对战，操控星弦与朔风合作，迎战烬锋和青羽。双方各有一座塔，护送小兵进塔能提升拆塔伤害。先拆掉对方的塔即可获胜。时间耗尽时比较己方剩余塔血量与击杀奖励之和，每次击杀计 30 分。

| 操作 | R36S | 默认键盘 |
| --- | --- | --- |
| 移动 | 左摇杆或方向键 | WASD 或方向键 |
| 确认、普攻 | A | 空格 |
| 回月刃、星潮阵、掠影、双星螺旋 | L1、L2、R1、R2 | Q、Z、E、C |
| 手动瞄准 | 右摇杆 | R、F 上下，可同时按 A、D 斜瞄 |
| 切换敌方英雄、取消施法 | X、B | I、J |
| 图鉴、暂停、重播 | Y、Start、Select | U、P、O |

图鉴中四位英雄分别使用月杖、鼓槌、瓷壶和叶扇。按住技能键看地面范围，松开释放。默认瞄准最近的敌方英雄，掠影默认沿朝向闪身。手动瞄准后松杆会保留方向，星潮阵还可以按摇杆幅度控制距离。闪身遇到山墙或塔基会提前停下。图鉴里可用方向键左右切换四位英雄，右摇杆旋转模型，确认键预览攻击，返回键退出。

```sh
./scripts/dev.sh ford run
./scripts/dev.sh ford test
./scripts/dev.sh ford web
GIZLET_RAYLIB_LIB=/path/to/raylib ./scripts/dev.sh ford package
```

构建依赖见下方。网页试玩版还需在 PATH 中提供 esbuild，或设置 `ESBUILD` 指向其可执行文件。双击 `dist/moonford.html` 可离线试玩。两个打包目标在 `dist/` 生成以 `io.github.sid9017.moonford` 开头的独立安装包。掌机版以 30 帧为目标，需在实机验证。进入对战后启用合成音效，重击会带来短暂停顿、受击位移和命中火花。

macOS 上运行 `./scripts/dev.sh ford run --review /path/to/output`，可检查四位英雄各个动作的碰撞范围，导出地形、四向贴墙、图鉴、过河、四名角色的动作和 450 张战斗画面。

战斗音轨保存为 `ford.pcm`，格式为 24 kHz 的单声道有符号 16 位小端 PCM。战斗逐帧按固定 1/30 秒步长推进，不能用于测量硬件帧率。

## 裂隙守望按键

| 操作 | R36S | Gizlet 默认键盘 |
| --- | --- | --- |
| 移动 / 选英雄 | 左摇杆、方向键 | WASD 或方向键 |
| 选人页切换立绘和模型 | `X` | `I` |
| 查看模型 | 右摇杆左右旋转、上下缩放 | `R` / `F` 缩放 |
| 技能瞄准 | 右摇杆 | `R` / `F` 向上 / 下，可同时按 `A` / `D` 斜向瞄准，水平靠朝向 |
| 普攻 | `R1`（可长按） | `E` |
| 技能一 / 二 / 大招 | `L1` / `L2` / `R2` | `Q` / `Z` / `C` |
| 锁定瞄准时循环选敌 | `Y` / `X` | `U` / `I` |
| 确认 / 返回、取消瞄准 | `A` / `B` | `Enter` / `Backspace` |
| 暂停 | `Start` | `P` |

按住技能肩键进入瞄准，沿地面轨迹发射，或用右摇杆选中范围内的目标。松开肩键施放，按 `B` 撤销。目标失效时本次锁定不会改打其他单位，也不消耗冷却。`R1` 会攻击右摇杆所指方向内的目标，摇杆归中时自动选取范围内的目标。输入经过 `gizlet/device-input`，继承系统映射和 A/B 交换。

## 构建与测试

项目使用 Rust、raylib 6.0 和 Gizlet Runtime 1。桌面需要 Rust、CMake 和 Clang。打包需要 Python 3.11 或以上。

```sh
./scripts/dev.sh run
./scripts/dev.sh test
```

在装有目标 `aarch64-unknown-linux-gnu` 和 Zig 的电脑上，从 Gizlet OS 源码构建 Runtime 1 的 `//runtime:raylib`，或使用同版本官方 Runtime 中的 `libraylib.so.600`，以 `libraylib.so` 作为链接入口。运行 `GIZLET_RAYLIB_LIB=/path/to/raylib ./scripts/dev.sh package` 在 `dist/` 生成 R36S `.gzl`。将包传到设备后运行 `gizlet install /path/to/file.gzl`，从 Launcher 启动。

网页构建需要 Rust 的 `wasm32-unknown-emscripten` 目标和 Emscripten 7.0.1。启用 EMSDK 后执行 `./scripts/dev.sh web` 或 `./scripts/dev.sh package wasm32-unknown-emscripten`。从 HTTP 服务打开 `dist/web/index.html`，并由同源的 `/sdk/input/1.js` 提供 Gizlet 输入。网页包也接受 gizlet.io 播放器的沙箱输入。独立 HTTP 预览可在构建时设置 `GIZLET_INPUT_URL=https://gizlet.io/sdk/input/1.js`。

`art/` 里有两个绑定骨骼的英雄、泉水、防御塔、小兵和地图的 Blender 源文件。模型与场景的构建方法见 [ASSETS.md](ASSETS.md)。选人页默认展示原创立绘，按 `X` 切换至与实战相同的实时模型。语言默认中文，设置 `GIZLET_LANG=en` 切换为英语。

首版以桌面和浏览器可玩及生成 R36S 测试包为验收目标。真机验收应覆盖双摇杆、肩键松手触发、A/B 交换、暂停返回 Launcher 和持续对战时的帧率。Gizlet Store 发布待单独选择渠道。
