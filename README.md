# Riftwatch · 裂隙守望

为运行 Gizlet OS 的 R36S 做的原创 3D 掌机 MOBA。快速开局后选 Kite 或 Anvil，和一名 AI 队友对战两名 AI 敌手。护送无人机过桥，拆掉敌方防御塔，再击破核心。对局上限 7 分钟，超时按核心血量、塔血量和击杀结算。全程离线。

Kite 是能边退边施放直线技能的远程游击手。Anvil 是能向指定方向冲刺的近战先锋。两个英雄都能锁定单个敌方单位并减速。站在己方核心旁可恢复生命。

## 按键

| 操作 | R36S | Gizlet 默认键盘 |
| --- | --- | --- |
| 移动 / 选英雄 | 左摇杆、方向键 | WASD 或方向键 |
| 技能瞄准 | 右摇杆 | `R` / `F` 向上 / 下，可同时按 `A` / `D` 斜向瞄准；水平靠朝向 |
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

`art/` 含两名英雄及防御塔的 Blender 源文件。使用 Blender 4.5 运行 `blender -b --python scripts/models.py -- /path/to/output` 可重新生成模型。运行时使用 `assets/` 中已经生成的 GLB 文件。

首版以桌面和浏览器可玩及生成 R36S 测试包为验收目标。真机验收应覆盖双摇杆、肩键松手触发、A/B 交换、暂停返回 Launcher 和持续对战时的帧率。Gizlet Store 发布待单独选择渠道。
