# 异世界系统降临 — 基于 Veloren 的二次开发

本仓库基于 Veloren v0.18.0 的 GitLab 浅克隆，加入了《异世界系统降临》项目的二次开发改动。

## 二次开发改动清单

相对原版 Veloren，改动/新增了以下文件：

| 文件 | 改动说明 |
|------|----------|
| `Cargo.toml` | dev profile 调整（关闭 voxygen 的 PDB 调试信息以解决链接问题） |
| `assets/voxygen/shaders/sprite-vert.glsl` | 新增 `inverse_mat4()`，替换 Dx12/HLSL 不支持的 `inverse()`；另有 `.bak` 备份 |
| `voxygen/build.rs` | 支持 `WINRES_TOOLKIT_PATH`，让 winres 找到 `rc.exe` |
| `voxygen/src/window.rs` | 鼠标位移差分修复（云环境绝对坐标问题）+ IME 中文输入提交 |
| `voxygen/src/game_input.rs` | 新增 `SystemPanel` 按键动作 |
| `voxygen/src/settings/control.rs` | `SystemPanel` 默认绑定 `Tab`；`SwapLoadout` 改到 `F9` |
| `voxygen/src/settings/controller.rs` | 补 `SystemPanel` 的 match 分支 |
| `voxygen/src/hud/mod.rs` | 系统面板 HUD 集成、开关、焦点/IME 处理 |
| `voxygen/src/hud/system.rs` | **新增**：中文系统面板 + 大模型对话（后台 Python 后端） |

设计文档见 `二次开发资料/游戏开发方案.md`（约 550 行）。

## 大模型对话配置

- 后端脚本：`二次开发资料/config/llm_chat.py`（Python urllib，禁用代理直连）
- 配置模板：`二次开发资料/config/llm.toml.example`（**密钥已脱敏，需自行填写**）
- 原始配置路径：`E:\weword-data\system-realm\config\llm.toml`（含真实密钥，**未上传**）
- Rust 调用端：`voxygen/src/hud/system.rs` 中的 `call_llm()`

按 `Tab` 打开系统面板进行对话。

## 构建

见 `二次开发资料/build-veloren.ps1`（Windows/MSVC，产物在 `target/debug/`）。
目标目录曾因磁盘空间问题使用 D 盘中转，恢复时按实际环境调整 `CARGO_TARGET_DIR`。

## 说明

- `target/`、`userdata/`、`*.log`、含密钥的 `llm.toml` 均未上传。
- `assets/` 下的贴图/音效由 git-lfs 管理；克隆后需 `git lfs pull` 获取真实资源。
