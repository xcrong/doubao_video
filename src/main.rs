use chrono::Local;
use reqwest::header::{HeaderMap, HeaderValue, USER_AGENT, ORIGIN, REFERER, CONTENT_TYPE};
use serde::{Deserialize, Serialize};
use std::env;
use std::fs::File;
use std::io::Write;
use std::path::PathBuf;
use url::Url;

/// API 响应结构
#[derive(Debug, Deserialize)]
struct ApiResponse {
    code: i32,
    msg: Option<String>,
    data: Option<VideoData>,
}

#[derive(Debug, Deserialize)]
struct VideoData {
    play_info: PlayInfo,
    user_info: Option<UserInfo>,
    prompt: Option<String>,
}

#[derive(Debug, Deserialize)]
struct PlayInfo {
    main: String,
    backup: Option<String>,
    width: u32,
    height: u32,
    definition: String,
    poster_url: Option<String>,
}

#[derive(Debug, Deserialize)]
struct UserInfo {
    user_id: Option<u64>,
    nickname: Option<String>,
}

/// API 请求体
#[derive(Debug, Serialize)]
struct RequestBody {
    share_id: String,
    vid: String,
    creation_id: String,
}

/// 从分享链接提取参数
fn extract_params(share_url: &str) -> Result<(String, String), String> {
    let parsed = Url::parse(share_url).map_err(|e| format!("URL 解析失败: {}", e))?;
    
    let params: std::collections::HashMap<String, String> = parsed
        .query_pairs()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
    
    let share_id = params
        .get("share_id")
        .ok_or("缺少 share_id 参数")?
        .clone();
    
    let video_id = params
        .get("video_id")
        .ok_or("缺少 video_id 参数")?
        .clone();
    
    Ok((share_id, video_id))
}

/// 获取视频信息
async fn get_video_info(share_url: &str) -> Result<VideoData, String> {
    let (share_id, video_id) = extract_params(share_url)?;
    
    let client = reqwest::Client::new();
    
    // 构建请求头
    let mut headers = HeaderMap::new();
    headers.insert(
        USER_AGENT,
        HeaderValue::from_static(
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/126.0.0.0 Safari/537.36 NetType/WIFI MicroMessenger/7.0.20.1781(0x6700143B) WindowsWechat(0x63090c33) XWEB/14315 Flue"
        ),
    );
    headers.insert(ORIGIN, HeaderValue::from_static("https://www.doubao.com"));
    headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
    
    // API URL 参数
    let api_url = format!(
        "https://www.doubao.com/creativity/share/get_video_share_info\
         ?version_code=20800&language=zh-CN&device_platform=web\
         &aid=497858&real_aid=497858&pkg_type=release_version\
         &device_id=&pc_version=2.51.7&region=&sys_region=\
         &samantha_web=1&use-olympus-account=1&web_tab_id="
    );
    
    let body = RequestBody {
        share_id,
        vid: video_id,
        creation_id: String::new(),
    };
    
    let response = client
        .post(&api_url)
        .headers(headers)
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("请求失败: {}", e))?;
    
    let result: ApiResponse = response
        .json()
        .await
        .map_err(|e| format!("解析响应失败: {}", e))?;
    
    if result.code != 0 {
        return Err(format!("API 错误: code={}, msg={:?}", result.code, result.msg));
    }
    
    result.data.ok_or("响应中缺少视频数据".to_string())
}

/// 下载视频
async fn download_video(url: &str, output_path: &PathBuf) -> Result<(), String> {
    let client = reqwest::Client::new();
    
    let mut headers = HeaderMap::new();
    headers.insert(
        USER_AGENT,
        HeaderValue::from_static("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36"),
    );
    headers.insert(REFERER, HeaderValue::from_static("https://www.doubao.com/"));
    
    let response = client
        .get(url)
        .headers(headers)
        .send()
        .await
        .map_err(|e| format!("下载请求失败: {}", e))?;
    
    if !response.status().is_success() {
        return Err(format!("下载失败: HTTP {}", response.status()));
    }
    
    let bytes = response
        .bytes()
        .await
        .map_err(|e| format!("读取响应失败: {}", e))?;
    
    // 创建父目录
    if let Some(parent) = output_path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("创建目录失败: {}", e))?;
    }
    
    // 写入文件
    let mut file = File::create(output_path)
        .map_err(|e| format!("创建文件失败: {}", e))?;
    
    file.write_all(&bytes)
        .map_err(|e| format!("写入文件失败: {}", e))?;
    
    Ok(())
}

/// 获取桌面路径
fn get_desktop_path() -> Result<PathBuf, String> {
    dirs::desktop_dir()
        .ok_or("无法获取桌面路径".to_string())
}

/// 生成人类可读的文件名
fn generate_filename() -> String {
    let now = Local::now();
    format!("doubao_video_{}.mp4", now.format("%Y-%m-%d_%H-%M-%S"))
}

#[tokio::main]
async fn main() {
    let args: Vec<String> = env::args().collect();
    
    if args.len() < 2 {
        println!("豆包视频下载工具");
        println!();
        println!("用法: {} <分享链接>", args[0]);
        println!();
        println!("示例:");
        println!(r#"  {} "https://www.doubao.com/video-sharing?share_id=xxx&video_id=xxx""#, args[0]);
        println!();
        println!("视频将下载到桌面，文件名使用时间格式: doubao_video_YYYY-MM-DD_HH-MM-SS.mp4");
        std::process::exit(1);
    }
    
    let share_url = &args[1];
    
    println!("============================================================");
    println!("豆包视频下载工具 (Rust 版)");
    println!("============================================================");
    println!();
    println!("分享链接: {}", share_url);
    
    // 获取视频信息
    println!();
    println!("正在解析视频信息...");
    
    let video_data = match get_video_info(share_url).await {
        Ok(data) => data,
        Err(e) => {
            eprintln!("错误: {}", e);
            std::process::exit(1);
        }
    };
    
    let play_info = &video_data.play_info;
    
    println!();
    println!("视频信息:");
    println!("  分辨率: {}x{}", play_info.width, play_info.height);
    println!("  清晰度: {}", play_info.definition);
    
    if let Some(user_info) = &video_data.user_info {
        if let Some(nickname) = &user_info.nickname {
            if !nickname.is_empty() {
                println!("  作者: {}", nickname);
            }
        }
    }
    
    if let Some(prompt) = &video_data.prompt {
        let preview = if prompt.chars().count() > 50 {
            format!("{}...", prompt.chars().take(50).collect::<String>())
        } else {
            prompt.clone()
        };
        println!("  提示词: {}", preview);
    }
    
    // 生成输出路径
    let desktop = match get_desktop_path() {
        Ok(path) => path,
        Err(e) => {
            eprintln!("警告: {}, 使用当前目录", e);
            PathBuf::from(".")
        }
    };
    
    let filename = generate_filename();
    let output_path = desktop.join(&filename);
    
    println!();
    println!("正在下载视频...");
    println!("保存路径: {}", output_path.display());
    
    // 下载视频
    let result = download_video(&play_info.main, &output_path).await;
    
    match result {
        Ok(_) => {
            let size = std::fs::metadata(&output_path)
                .map(|m| m.len() as f64 / (1024.0 * 1024.0))
                .unwrap_or(0.0);
            println!();
            println!("下载完成! 文件大小: {:.2} MB", size);
        }
        Err(e) => {
            // 尝试备用链接
            if let Some(backup_url) = &play_info.backup {
                println!("主链接下载失败，尝试备用链接...");
                match download_video(backup_url, &output_path).await {
                    Ok(_) => {
                        let size = std::fs::metadata(&output_path)
                            .map(|m| m.len() as f64 / (1024.0 * 1024.0))
                            .unwrap_or(0.0);
                        println!();
                        println!("下载完成! 文件大小: {:.2} MB", size);
                    }
                    Err(e2) => {
                        eprintln!("下载失败: {}", e2);
                        std::process::exit(1);
                    }
                }
            } else {
                eprintln!("下载失败: {}", e);
                std::process::exit(1);
            }
        }
    }
}