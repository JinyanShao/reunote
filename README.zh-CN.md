# reunote

[![CI](https://img.shields.io/github/actions/workflow/status/JinyanShao/reunote/ci.yml?branch=main&label=CI)](https://github.com/JinyanShao/reunote/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/JinyanShao/reunote)](https://github.com/JinyanShao/reunote/releases)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Tauri](https://img.shields.io/badge/Tauri-2.x-24C8D8?logo=tauri&logoColor=white)](https://v2.tauri.app/)
[![Rust](https://img.shields.io/badge/Rust-1.82%2B-orange?logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![macOS](https://img.shields.io/badge/macOS-13%2B-000000?logo=apple&logoColor=white)](https://github.com/JinyanShao/reunote/releases)

> English: [README.md](README.md) · [架构文档](docs/architecture.md) · [AI 配置指南](docs/ai-setup.md) · [更新日志](CHANGELOG.md) · [参与贡献](CONTRIBUTING.md)

本地优先的 macOS 自由画布笔记本。**无需注册、无需登录、不联网同步**，所有笔记、附件和设置只保存在你自己的 Mac 上。

参考了 OneNote 的自由画布、Notion 的块式富文本、Obsidian 的双向链接、GoodNotes 的手绘墨迹，把它们合成一个不需要账号的本地应用。

![reunote 自由画布工作区](docs/images/canvas-preview.png)

---

## 安装

1. 从 [GitHub Releases](https://github.com/JinyanShao/reunote/releases) 下载最新版本（或本地构建到 `output/`）
2. 把「reunote」拖到「应用程序」
3. **首次打开**：在「应用程序」里 **右键点击 → 打开**，然后在弹窗里再点一次「打开」

> 第 3 步是必要的：这个 App 使用 ad-hoc 签名（没有花钱买 Apple 开发者证书），
> macOS 的 Gatekeeper 会拦截首次直接双击。右键打开一次之后，以后就能正常双击了。
>
> 如果提示「已损坏，无法打开」，在终端执行一次：
> ```bash
> xattr -cr "/Applications/reunote.app"
> ```

支持 Apple Silicon 与 Intel（通用二进制），系统要求 macOS 13 及以上。

---

## 功能

### 自由画布
- 无限画布，任意位置放置内容；滚轮平移、`⌘`+滚轮（或触控板捏合）缩放
- 元素类型：富文本块、便签、图片、图形、LaTeX 公式、代码块、文件附件、音频、PDF 页
- 框选多选、拖动吸附与对齐参考线、层级前后、锁定、旋转
- 撤销 / 重做 120 步
- 页面背景可选方格 / 点阵 / 横线 / 窄横线 / 空白

### 富文本
- 标题、粗斜体下划线删除线、文字颜色、六色高亮、上下标
- 无序 / 有序 / **待办清单**、引用、分割线、代码块（语法高亮）、表格、链接、图片
- 输入 `/` 唤起块命令菜单；选中文字弹出浮动工具条
- 支持 Markdown 快捷输入（`# `、`- `、`> `、` ``` ` 等）

### 手绘
- 压感画笔（支持数位板 / Apple Pencil 转发；鼠标与触控板走模拟压感）
- 荧光笔（正片叠底 / 滤色，浅色深色主题都正常）
- 橡皮（整笔擦除）、套索选择墨迹
- 墨迹以**矢量**存储，任意缩放都清晰
- 深色模式下自动提亮接近黑色的墨迹（只影响显示，原始颜色不变）
- 图形工具：矩形、椭圆、菱形、箭头、直线，可填充、虚线、加文字标签

### 组织与检索
- 笔记本 → 分区 → 页面 三级结构，支持子页面
- `#标签` 自动收集；`[[页面标题]]` 自动生成反向链接面板
- `⌘K` 全库搜索，对中文友好（不依赖分词器，任意子串都能命中）
- 收藏、最近打开、回收站（软删除，可恢复 / 彻底删除）
- 每页最多保留 50 个版本快照，可随时回滚

### 导入导出
- 导出：Markdown、PNG 图片、PDF
- 导入：Markdown / 文本文件、图片、任意文件附件
- **PDF 批注**：导入 PDF 会逐页渲染成画布上的图片，直接用画笔在上面批注
- 拖拽文件到窗口、`⌘V` 粘贴图片都可直接插入
- 整库备份 `.jinyanbak`（含附件），一键恢复；恢复时兼容历史备份

### AI（可选，自带 Key）
在「设置 → AI 服务」里填入 **接口地址 / API Key / 模型名**，即可使用。

- 兼容 **OpenAI 协议**的任何服务：OpenAI、DeepSeek、通义千问、Kimi、智谱 GLM、
  硅基流动、OpenRouter、Ollama（本地）、LM Studio（本地）…… 内置一键预设
- 也支持 **Anthropic Messages** 协议
- 可配置多组服务随时切换；支持拉取模型列表、连通性测试、温度 / 最大 tokens / 超时

**文字操作**（选中文字后一键执行，结果可**直接替换原文**）

| 分组 | 能力 |
| --- | --- |
| 改写 | 润色、纠错、精简、扩写、更正式、更口语、学术化、改成要点、要点转段落、续写 |
| 翻译 | 英 / 简中 / 繁中 / 日 / 韩 / 法 / 德 / 西 / 俄 / 葡 / 阿 / 泰，共 12 种语言 |
| 分析 | 总结、解释、提关键词、提取待办、找问题、出题自测 |
| 生成 | 生成大纲、整理成表格、拆成步骤、起标题 |

在文本块里选中文字时，浮动工具条右侧也有 ✨ 按钮，可直接就地改写或翻译。

**画布级 AI**（结果直接落到画布上，可撤销）

- **一键整理** —— 纯本地，把散落的元素重排成整齐的列
- **AI 智能布局** —— 让模型按主题给元素分组，自动排成带小标题的分栏
- **生成思维导图** —— 根据本页内容生成节点树，画成带连线的图形
- **拆成便签墙** —— 把内容拆成若干张彩色便签铺开
- **整理成文章** —— 把零散笔记整理成完整成稿，写入新页面
- **整页翻译** —— 整页译成目标语言并生成新页面

**其他**

- 侧边栏对话（流式输出，支持显示思维链），上下文范围可选 **本页 / 本分区 / 本笔记本**
- **手写 / 图片文字识别**：用套索选中笔迹、或选中图片 / PDF 页，点「识别文字」，
  用你配置的多模态模型转成可编辑文本（需在设置里勾选「该模型支持读图」）
- 新页面可根据内容自动生成标题（可在设置里关闭）

> **关于隐私**：API Key 只写入本机的 SQLite 数据库。请求由 App 的 Rust 层直接发往
> 你填写的那个地址，不经过任何第三方中转。不配置 AI 时，App 完全不联网。

---

## 快捷键

| 操作 | 快捷键 |
| --- | --- |
| 选择 / 抓手 / 文本 / 便签 | `V` / `H` / `T` / `N` |
| 画笔 / 荧光笔 / 橡皮 / 套索 | `P` / `M` / `E` / `L` |
| 矩形 / 椭圆 / 箭头 | `R` / `O` / `A` |
| 平移画布 | 按住 `空格` 拖动，或双指滑动 |
| 缩放 | `⌘` + 滚轮 / 捏合，`⌘=` `⌘-` `⌘0` `⌘9` |
| 撤销 / 重做 | `⌘Z` / `⇧⌘Z` |
| 全选 / 复制元素 / 删除 | `⌘A` / `⌘D` / `⌫` |
| 微调位置 | 方向键（按 `⇧` 为 10px） |
| 全局搜索 / AI 助手 / 边栏 | `⌘K` / `⌘J` / `⌘\` |
| 新建页面 / 新建分区 | `⌘N` / `⇧⌘N` |
| 保存 / 导出 Markdown | `⌘S` / `⇧⌘E` |

App 内「帮助 → 键盘快捷键」有完整列表。

---

## 数据存放位置

```
~/Library/Application Support/com.jinyanshao.reunote/
├── reunote.db               笔记、结构、标签、版本、设置（SQLite）
└── attachments/       图片、PDF 渲染页、文件附件
```

「设置 → 数据与备份」里可以看到统计并一键备份；菜单「帮助 → 打开数据文件夹」可直接跳转。

---

## 自己重新构建

双击 **`Build reunote.command`**。脚本会：

1. 检查 Xcode 命令行工具和 Node 20+
2. 把 Rust 工具链装在项目内的 `.build-tools/`（不污染系统）
3. 安装前端依赖、生成图标
4. 构建 `aarch64` + `x86_64` 通用二进制并打包 DMG 到 `output/`

也可以手动：

```bash
npm install
npx tauri build --target universal-apple-darwin
```

## 技术栈

- **前端**：React 18 + TypeScript + Vite + Tailwind CSS + TipTap（ProseMirror）
- **墨迹**：perfect-freehand 变宽笔迹 → SVG 路径
- **公式**：KaTeX　**PDF**：pdf.js　**Markdown**：marked / turndown
- **外壳**：Tauri 2（Rust）+ WKWebView
- **存储**：SQLite（rusqlite，bundled）
- **AI 转发**：reqwest + SSE 流式，通过 Tauri Channel 回传前端

## 许可

MIT
