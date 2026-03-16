# 豆包视频下载工具 (doubao-video-rs)

[![Rust](https://img.shields.io/badge/Rust-1.70+-orange.svg)](https://www.rust-lang.org)
[![License](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

一个用 Rust 编写的高效命令行工具，用于下载豆包 (Doubao) 平台的分享视频。

## ✨ 特性

- 🚀 **快速下载** - 基于 Rust 异步运行时，下载速度快
- 📱 **自动保存** - 视频自动保存到桌面，无需手动指定路径
- 🔄 **备用链接** - 主链接失败时自动尝试备用线路
- 🕐 **时间戳命名** - 文件名包含下载时间，便于管理
- 🛡️ **类型安全** - Rust 编译时检查，运行稳定可靠

## 📦 安装

### 前置要求

- [Rust](https://www.rust-lang.org/tools/install) (1.70 或更高版本)

### 从源码构建

```bash
# 克隆仓库
git clone https://github.com/xcrong/doubao_video.git
cd doubao_video

# 构建（发布模式，性能最优）
cargo build --release

# 可执行文件位于 target/release/doubao-video
```

### 使用 Cargo 安装（推荐）

```bash
cargo install --git https://github.com/xcrong/doubao_video.git
```

## 🚀 使用方法

### 基本用法

```bash
# 查看帮助信息
./doubao-video
# 或
cargo run

# 下载视频
./doubao-video "https://www.doubao.com/video-sharing?share_id=xxx&video_id=xxx"
# 或
cargo run -- "https://www.doubao.com/video-sharing?share_id=xxx&video_id=xxx"
```

### 使用示例

```
$ ./doubao-video-rs "https://www.doubao.com/video-sharing?share_id=abc123&video_id=xyz789"

============================================================
豆包视频下载工具 (Rust 版)
============================================================

分享链接：https://www.doubao.com/video-sharing?share_id=abc123&video_id=xyz789

正在解析视频信息...

视频信息:
  分辨率：1080x1920
  清晰度：1080P
  作者：创作者昵称
  提示词：这是一个示例视频提示词...

正在下载视频...
保存路径：C:\Users\Username\Desktop\doubao_video_2024-01-15_14-30-00.mp4

下载完成！文件大小：25.63 MB
```

## 📁 输出说明

- **默认保存位置**：用户桌面
- **文件命名格式**：`doubao_video_YYYY-MM-DD_HH-MM-SS.mp4`
- **支持格式**：MP4 视频

## 🏗️ 技术架构

### 依赖库

| 依赖 | 版本 | 用途 |
|------|------|------|
| [reqwest](https://crates.io/crates/reqwest) | 0.12 | HTTP 客户端 |
| [tokio](https://crates.io/crates/tokio) | 1.x | 异步运行时 |
| [serde](https://crates.io/crates/serde) | 1.x | 序列化框架 |
| [chrono](https://crates.io/crates/chrono) | 0.4 | 日期时间处理 |
| [dirs](https://crates.io/crates/dirs) | 5 | 目录路径获取 |

### 项目结构

```
doubao_video/
├── Cargo.toml          # 项目配置
├── Cargo.lock          # 依赖锁定
├── src/
│   └── main.rs         # 主程序入口
├── README.md           # 项目说明
├── LICENSE             # 开源许可证
└── target/             # 构建输出
```

## ⚙️ API 说明

本工具调用豆包官方分享 API 获取视频信息：

- **端点**: `POST https://www.doubao.com/creativity/share/get_video_share_info`
- **认证**: 无需登录，通过分享链接访问
- **限流**: 请合理使用，避免频繁请求

## 🔧 开发

### 调试构建

```bash
cargo build
```

### 运行测试

```bash
cargo test
```

### 代码格式化

```bash
cargo fmt
```

### 代码检查

```bash
cargo clippy
```

## 📝 注意事项

1. **仅供学习使用** - 请遵守豆包平台的使用条款和版权规定
2. **尊重版权** - 下载的视频请仅用于个人学习，勿用于商业用途
3. **API 稳定性** - 工具依赖豆包 API，API 变更可能导致功能失效
4. **网络要求** - 需要能够访问 `www.doubao.com`

## 🤝 贡献

欢迎提交 Issue 和 Pull Request！

1. Fork 本仓库
2. 创建特性分支 (`git checkout -b feature/AmazingFeature`)
3. 提交更改 (`git commit -m 'Add some AmazingFeature'`)
4. 推送到分支 (`git push origin feature/AmazingFeature`)
5. 开启 Pull Request

## 📄 许可证

本项目采用 MIT 许可证 - 查看 [LICENSE](LICENSE) 文件了解详情。

## 🙏 致谢

- [Rust](https://www.rust-lang.org/) - 强大的系统编程语言
- [豆包](https://www.doubao.com/) - 视频分享平台

## 📮 联系方式

- 问题反馈：[GitHub Issues](https://github.com/xcrong/doubao_video/issues)

---

**⚠️ 免责声明**：本项目仅供学习和研究使用。请使用本工具下载您有权访问的内容，并尊重内容创作者的版权。
