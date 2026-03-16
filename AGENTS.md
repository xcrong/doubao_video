# AGENTS.md - 豆包视频下载工具 (doubao-video-rs)

## 项目概述

这是一个用 **Rust** 编写的命令行工具，用于下载豆包 (Doubao) 平台的分享视频。

### 主要功能

- 解析豆包分享链接，提取视频信息
- 调用豆包 API 获取视频播放地址
- 支持主/备用下载链接
- 自动下载视频到桌面，使用时间戳命名

### 技术栈

| 组件 | 版本 | 用途 |
|------|------|------|
| Rust Edition | 2021 | 编程语言 |
| reqwest | 0.12 | HTTP 客户端，用于 API 请求和文件下载 |
| tokio | 1.x | 异步运行时 |
| serde | 1.x | 序列化/反序列化 |
| serde_json | 1.x | JSON 处理 |
| url | 2.x | URL 解析 |
| chrono | 0.4 | 时间处理（文件名时间戳） |
| dirs | 5 | 获取桌面路径 |

## 构建与运行

### 环境要求

- Rust 工具链 (rustc, cargo)
- 网络连接（访问 doubao.com API）

### 构建命令

```bash
# 调试构建
cargo build

# 发布构建（优化）
cargo build --release

# 运行
cargo run -- <分享链接>

# 发布模式运行
cargo run --release -- <分享链接>
```

### 使用示例

```bash
# 查看帮助
cargo run

# 下载视频
cargo run -- "https://www.doubao.com/video-sharing?share_id=xxx&video_id=xxx"
```

### 输出位置

视频默认保存到用户桌面，文件名格式：`doubao_video_YYYY-MM-DD_HH-MM-SS.mp4`

## 代码结构

```
doubao-video-rs/
├── Cargo.toml          # 项目配置和依赖
├── Cargo.lock          # 依赖锁定文件
├── src/
│   └── main.rs         # 主程序（所有逻辑）
└── target/             # 构建输出目录
```

### 核心模块 (main.rs)

| 函数/结构 | 说明 |
|-----------|------|
| `ApiResponse` | API 响应结构体 |
| `VideoData` | 视频数据结构体 |
| `PlayInfo` | 播放信息（分辨率、URL 等） |
| `extract_params()` | 从分享链接提取 share_id 和 video_id |
| `get_video_info()` | 调用 API 获取视频信息 |
| `download_video()` | 下载视频文件 |
| `get_desktop_path()` | 获取桌面路径 |
| `generate_filename()` | 生成时间戳文件名 |

## API 端点

```
POST https://www.doubao.com/creativity/share/get_video_share_info
```

### 请求头

- `User-Agent`: 微信 WebKit 浏览器标识
- `Origin`: https://www.doubao.com
- `Content-Type`: application/json

### 请求体

```json
{
  "share_id": "xxx",
  "vid": "xxx",
  "creation_id": ""
}
```

## 开发规范

### 代码风格

- 使用 Rust 2021 Edition 惯例
- 函数使用 `snake_case` 命名
- 结构体使用 `PascalCase` 命名
- 错误处理使用 `Result<T, String>`

### 日志与输出

- 使用 `println!` 输出进度信息
- 使用 `eprintln!` 输出错误信息
- 错误信息使用中文，便于用户理解

### 错误处理

- URL 解析失败返回 descriptive error
- HTTP 请求失败捕获并显示错误原因
- 主链接失败时自动尝试备用链接

## 注意事项

1. **API 依赖**: 工具依赖豆包官方 API，API 变更可能导致工具失效
2. **网络要求**: 需要能访问 `www.doubao.com`
3. **分享链接格式**: 必须包含 `share_id` 和 `video_id` 参数

## 扩展建议

如需扩展功能，可考虑：

- [ ] 添加进度条显示下载进度
- [ ] 支持自定义输出目录
- [ ] 支持批量下载
- [ ] 添加视频元数据保存（JSON 侧车文件）
- [ ] 添加重试机制
