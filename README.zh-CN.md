# CQU 网络自动认证

基于 **Tauri 2 + Vue 3 + Rust** 的重庆大学校园网 eportal 协议自动登录与守护工具。常驻系统托盘，心跳检测、自动重连、开机自启动一应俱全。

## 功能

- 一键登录 / 登出
- 后台心跳监控（间隔 5~300s 可调）+ 断线自动重连（独立开关）
- 外网连通性探测（msftconnecttest 端点，每 3 次心跳一次，托盘 tooltip 体现）
- 系统托盘（动态图标 / tooltip / 菜单显示监控状态）
- 自定义无边框窗口：可拖动 / 缩放 / 分隔条无级调节 / 收起日志板
- 密码框眼睛切换可见；IP / 用户名脱敏开关
- 开机自启动（写 HKCU\Run，无需 UAC）
- 配置持久化（账号 / 密码 / 间隔 / 各开关），窗口大小与左侧宽度记忆
- 多语言安装包（NSIS，简中 + 英文）

## 技术栈

| 层 | 选型 |
|---|---|
| 桌面框架 | Tauri 2 |
| 前端 | Vue 3 + Vite + Tailwind CSS + TypeScript |
| 后端 | Rust（reqwest / tokio / encoding_rs / regex / urlencoding） |
| 打包 | NSIS（默认）/ Portable EXE |

## 开发环境要求

- Windows 10/11
- Node.js ≥ 18
- Rust（stable，target `x86_64-pc-windows-msvc`）
- Visual Studio Build Tools 2022（含 MSVC + Windows SDK），用于 `link.exe`
- WebView2 Runtime ≥ 109（Windows 11 自带，Windows 10 通常已有）

> **注意 1**：`src-tauri/.cargo/config.toml` 里写死了一台机器上的 MSVC `link.exe` 路径。如果你的 VS BuildTools 装在不同位置，请改成你机器上 `link.exe` 的真实路径；或者直接删除 `linker = ...` 那行，让 cargo 从系统 PATH 找（前提是你在 *Developer Command Prompt for VS* 里跑命令）。
>
> **注意 2**：`scripts/build.js` 顶部也硬编码了 RUSTUP_HOME / cargo / MSVC 的路径（同样为某台机器定制）。在其他机器上请删除或改成本机路径，或者改用下面的 `npm` 脚本。

## 常用命令

```powershell
# 安装依赖
npm install

# 开发模式（启动 vite + cargo run，热重载）
npm run tauri:dev

# 调试构建（unoptimized exe，含 debug info）
npm run tauri:build:debug

# 发布构建：NSIS 安装包
npm run tauri:build
# 产物：src-tauri/target/release/bundle/nsis/*.exe

# 便携 exe（单文件，不打安装包）
# 内部走 `tauri build --no-bundle`：先 vite build 把 dist/ 嵌入 binary，
# 同时启用 tauri 的 custom-protocol，webview 从 tauri:// 加载本地资源
# （不能直接用 `cargo build --release` —— 它跳过这一步，结果 exe 会去连 localhost:1420）
npm run tauri:build:portable
# 产物：src-tauri/target/x86_64-pc-windows-msvc/release/campus-autoauth.exe
```

## 项目结构

```
Campus-AutoAuth/
├── src/                    Vue 前端
│   ├── views/Home.vue      主界面布局 + 标题栏 + 分隔条
│   ├── components/
│   │   ├── StatusPanel.vue  状态指示灯 / IP / 用户 / 脱敏
│   │   ├── LoginForm.vue    账号密码 + 登录 / 监控
│   │   ├── LogPanel.vue     运行日志（实时滚动，常驻挂载）
│   │   ├── SettingDialog.vue 设置弹窗
│   │   └── AboutDialog.vue   关于弹窗
│   └── styles/globals.css
├── src-tauri/              Rust 后端
│   ├── src/
│   │   ├── lib.rs              Tauri builder + 关闭事件
│   │   ├── auth/               协议实现：登录 / 登出 / 状态查询 / 外网探测
│   │   ├── monitor/heartbeat.rs 心跳监控循环 + 自动重连
│   │   ├── commands/           Tauri 命令绑定
│   │   ├── store/config.rs     配置 / 设置持久化
│   │   ├── tray/handler.rs     托盘菜单 + 图标 + tooltip
│   │   └── autostart.rs        HKCU\Run 注册表读写
│   ├── capabilities/default.json  Tauri 权限清单
│   ├── tauri.conf.json
│   └── Cargo.toml
├── scripts/
│   ├── tauri-runner.cjs    包装 npm run tauri，注入 wix314 / cargo bin PATH，可选 HTTP 代理
│   └── build.js            旧版构建脚本（含硬编码路径，仅本机用）
└── package.json
```

## 配置存储位置

- 应用配置：`%APPDATA%\com.campus.autoauth\config.json`
  - 含账号、密码（明文，请配合磁盘加密使用）、运营商、监控间隔、各开关
- 窗口尺寸 / 左侧宽度：浏览器 `localStorage`（WebView2 用户目录下）
- 开机自启动注册表：`HKCU\Software\Microsoft\Windows\CurrentVersion\Run\CampusAutoAuth`

## 协议接口

| 用途 | URL |
|---|---|
| 登录 | `http://login.cqu.edu.cn:801/eportal/portal/login` |
| 状态查询 | `http://login.cqu.edu.cn/drcom/chkstatus` |
| 登出（MAC 解绑） | `http://login.cqu.edu.cn:801/eportal/portal/mac/unbind` |
| 外网探测 | `http://www.msftconnecttest.com/connecttest.txt` |

## 关于 WiX 自动下载

Tauri 默认 `bundle.targets = "all"` 会同时打 NSIS 和 MSI，**打 MSI 必须用 WiX Toolset**，Tauri 检测到 wix.exe 不存在时会自动下载 ~30 MB 的 `wix314.zip` 到 `target/wix314/`。

CI / Codex 沙箱每次新建环境，`target/` 都是空的，所以每次都重新下载。

本项目已经在 `src-tauri/tauri.conf.json` 把 `targets` 改成 `["nsis"]`，**不会再下载 WiX**。如果你日后需要 MSI 安装包，改回 `["nsis", "msi"]` 即可。

## 已知限制

- 仅支持重大校园网 eportal 协议；其他学校 eportal 通常只要改 `auth/protocol.rs` 里的 URL 和 isp 字段映射即可。
- 密码以明文存储于 `config.json`，未走 Windows 凭据管理器（`keyring` crate 已声明但未实际使用）。生产部署建议结合 BitLocker 等磁盘加密。
- 托盘启动时偶现 2~3 个图标，鼠标 hover 后消失 —— **这是 Windows 通知区域缓存问题**（explorer.exe 的 ListView 没主动刷新），所有 GUI 框架都有，dev 模式频繁重启时明显，release 版本几乎不可见。

## 致谢

- 协议实现参考自 [@haowang02/cqu-net-auth](https://github.com/haowang02/cqu-net-auth) —— 重庆大学校园网 eportal 协议研究项目，本项目的登录 / 状态查询 / 登出接口与编码处理均基于其逆向成果。

## 作者

[@LuckyEnough-Z](https://github.com/LuckyEnough-Z)

## License

MIT
