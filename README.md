# DyCast Overlay

一个基于抖音直播弹幕采集页扩展出来的桌面悬浮窗工具。

它保留了原始网页控制台能力，同时增加了一个基于 Tauri 的桌面 Overlay 窗口，可置顶显示、可拖拽缩放、可锁定为鼠标穿透，并通过托盘恢复控制。

## 功能概览

- 输入直播间房间号，连接抖音直播间
- 实时接收并展示聊天、礼物、点赞、进场等弹幕事件
- 支持将整理后的弹幕 JSON 转发到 `ws/wss` 地址
- 内置本地转发地址 `ws://127.0.0.1:17890`，供桌面 Overlay 使用
- 提供桌面悬浮窗 Overlay
- Overlay 支持拖拽、缩放、隐藏、锁定
- 锁定后 Overlay 可完全鼠标穿透
- 托盘左键可直接唤回 Overlay
- 提供 Windows 安装包与独立 exe

## 当前结构

- `src/`
  - 原网页主控制台
- `src/views/OverlayView.vue`
  - 桌面悬浮窗前端页面
- `src-tauri/`
  - Tauri 桌面壳、托盘、本地 WebSocket 桥接
- `dist/`
  - 前端构建产物

## 运行方式

### 1. 安装依赖

```bash
npm install
```

### 2. Web 开发模式

```bash
npm run dev
```

默认页面：

- 主控制台：`http://127.0.0.1:5173/`
- Overlay 页面：`http://127.0.0.1:5173/overlay.html`

### 3. Tauri 桌面开发模式

```bash
npm run tauri:dev
```

启动后会同时打开：

- 主控制台窗口
- Overlay 悬浮窗

## 打包

### 1. 只构建前端

```bash
npm run build-only
```

### 2. 构建桌面应用

```bash
npm run tauri:build
```

当前已配置：

- 构建前自动执行前端构建
- 同时打包 `index.html` 和 `overlay.html`
- 使用 `src-tauri/icons/icon.ico` 作为应用图标

## 已生成产物

### 独立可执行文件

```text
C:\Users\a\Desktop\dycast-main\src-tauri\target\release\dycast-overlay.exe
```

### Windows 安装包

NSIS 安装包：

```text
C:\Users\a\Desktop\dycast-main\src-tauri\target\release\bundle\nsis\DyCast Overlay_0.1.0_x64-setup.exe
```

MSI 安装包：

```text
C:\Users\a\Desktop\dycast-main\src-tauri\target\release\bundle\msi\DyCast Overlay_0.1.0_x64_en-US.msi
```

## Overlay 交互说明

Overlay 顶部左侧三个按钮从左到右分别为：

- 红色：退出程序
- 黄色：隐藏 Overlay 到托盘
- 绿色：锁定 Overlay

补充说明：

- 托盘左键单击可显示 Overlay
- 锁定后 Overlay 完全鼠标穿透
- 锁定后请通过托盘恢复控制

## 本地桥接说明

主控制台中的 `WS地址` 默认值为：

```text
ws://127.0.0.1:17890
```

这个地址由 Tauri 本地桥接服务监听，用于把网页端整理好的弹幕消息转发给 Overlay。

数据流如下：

1. 网页主控制台连接抖音直播间
2. 网页解析弹幕并整理为 JSON
3. 网页通过本地 WebSocket 转发消息
4. Tauri Overlay 接收并显示消息

## 技术栈

- Vue 3
- TypeScript
- Vite
- Tauri 2
- Rust
- vue-virtual-scroller
- WebSocket

## 适用场景

- 直播弹幕桌面挂件
- 直播互动辅助显示
- 弹幕转发到本地工具链
- OBS / 多屏辅助查看

## 注意事项

- 本项目依赖当前抖音网页侧协议与页面结构，后续可能因平台变更失效
- 非官方直播弹幕链路存在稳定性与合规风险
- 第三方 API 或逆向协议接入请自行评估法律、平台条款和账号风险
- 本项目仅供学习与技术研究使用

## GitHub 发布建议

建议把以下文件作为 GitHub Release 附件上传：

- `DyCast Overlay_0.1.0_x64-setup.exe`
- `DyCast Overlay_0.1.0_x64_en-US.msi`
- 可选：`dycast-overlay.exe`

## 许可证与免责声明

本项目仅用于学习交流，禁止用于非法用途。

使用本项目产生的任何平台风控、账号限制、内容合规或法律责任，由使用者自行承担。
