# Feiq-termgram

用 Rust、Grammers 和 Ratatui 构建的终端 Telegram 客户端，基于
[iebb/termgram](https://github.com/iebb/termgram) 的个人分支。保留原版的键盘操作、
本地缓存与 Lua 配置，并加入简体中文界面、聊天分类、广播频道、频道评论、独立设置页、
全屏输入和更完整的鼠标交互。

> 这是非官方客户端。本分支不发布预编译安装包；上游的 Homebrew、Scoop 和安装脚本
> 安装的是上游版本，不包含这里的改动。请按下面的源码步骤构建本分支。

**[构建](#构建) · [功能](#本分支功能) · [文档](#文档) · [开发](#开发)**

## 本分支功能

- **中文界面**：聊天列表、状态栏、设置、帮助、命令面板、右键菜单和错误提示均为中文。
- **聊天分类**：顶部显示“全部、未读、私聊、群组、频道”，并保留 Telegram 自定义文件夹；
  可鼠标点击，也可用左右键或 `[` / `]` 切换，`g 1` 到 `g 5` 直达内置分类。
- **广播频道**：频道会出现在聊天列表和文件夹中；无发言权限时显示只读提示，管理员可发送。
  频道帖子可通过右键菜单或 `g c` 打开评论区。
- **消息显示**：连续消息分组、可选的首字头像、日期分隔线、图片/视频/音频/文件卡片、
  视频封面、链接卡片和彩色聊天标识。
- **主题与布局**：Telegram 蓝、暗色、浅色、单色四套颜色 token；自动、三栏、双栏、单栏
  四种布局，三栏模式在右侧显示会话概览；可切换紧凑、标准、宽松三档消息密度。
- **拖入文件**：把文件拖进终端会识别为附件而不是路径文字；图片按图片发送，压缩包、
  文档等按文件发送，路径无法解析时自动回退为普通文本。
- **已读状态**：私聊中显示送达与已读标记，并同步其他客户端产生的已读回执。
- **鼠标与右键**：点击聊天、消息、附件、状态栏和分类标签；右键消息或聊天打开上下文菜单，
  可回复、复制、转发、置顶、删除、打开评论区和清理附件。
- **独立设置页**：更新检查、发行通道、主题、布局、消息密度、头像、状态栏、下载行为、
  消息编号、图片显示、通知、在线状态、侧栏宽度、账号、代理、连接状态、帮助和缓存清理。
  设置项可用方向键、鼠标或单键快捷方式操作，页面会跟随选择滚动。
- **全屏输入**：按 `Alt-Enter` 或点击“⤢ 全屏”，在同一页面编辑正文、管理附件并预览图片；
  `Esc` 收起。输入框为空时按 `Delete`，或按 `Alt-Backspace` / `Alt-Delete` 移除最后一个附件。
- **命令面板**：在聊天列表或会话中按 `Ctrl-P`（`:` 也可）打开，支持补全、历史和说明。
- **文本附件**：文本文件可直接在终端内打开阅读，无需外部程序。
- **稳定性**：媒体预览、下载路径、失败重试和延迟打开队列都有上限；外部打开程序会在后台回收。

## 构建

需要 Rust 1.98、Git 和平台原生构建工具。Lua 与 SQLite 随程序编译，无需单独安装。

1. 在 [my.telegram.org/apps](https://my.telegram.org/apps) 创建应用，取得 API ID 和 API Hash。
2. 克隆并配置凭据：

```sh
git clone https://github.com/FeiQ825/Feiq-termgram.git
cd Feiq-termgram
cp .env.example .env
# 编辑 .env，填入 TELEGRAM_API_ID 和 TELEGRAM_API_HASH
```

3. 构建并运行：

```sh
cargo +1.98.0 build --release --locked --bin tg
./target/release/tg
```

macOS 需要 Xcode Command Line Tools（`xcode-select --install`）；Debian/Ubuntu 需要
`build-essential` 和 `git`。Windows 使用对应的 MSVC 构建工具，产物为
`target\release\tg.exe`。

`.env` 在运行时从当前目录读取；也可以直接设置同名环境变量。不要把 `.env` 或会话数据库
提交到仓库。

## 安装到固定位置

构建完成后可以把二进制复制到自己的目录：

```sh
install -m 755 target/release/tg "$HOME/.local/bin/tg"
```

之后在包含 `.env` 的目录运行，或用环境变量提供 `TELEGRAM_API_ID` 和
`TELEGRAM_API_HASH`。本机若已有启动脚本，直接把新二进制覆盖到脚本使用的位置即可。

## 更新

```sh
git pull --ff-only
cargo +1.98.0 build --release --locked --bin tg
```

版本号由第一父提交数量生成，可用 `tg --version` 查看当前构建号和提交。

## 文档

- [简体中文指南](docs/wiki/zh-CN/Home.md)
- [English guide](docs/wiki/en/Home.md)
- [开发与架构](docs/wiki/en/Development.md)
- [Wiki 源文件维护](docs/wiki/README.md)

文档跟随源码版本。界面里的 `?` 帮助会显示当前 Lua 配置实际生效的快捷键。

## 开发

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --all-targets --all-features
```

上游来源与第三方代码说明见 [vendor/README.md](vendor/README.md)。

## 上游与许可

本项目基于 [iebb/termgram](https://github.com/iebb/termgram)，沿用其 MIT 许可。
Telegram 是 Telegram FZ-LLC 的商标；本项目与 Telegram 官方无关。
