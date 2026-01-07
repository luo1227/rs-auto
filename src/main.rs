mod config;
mod utils;

use chrono::{Local, NaiveDateTime, TimeZone};
use clap::{Parser, Subcommand};
use serde::Deserialize;
use std::fs;
use std::thread;
use std::time::Duration;

/// 定时任务配置结构体
#[derive(Debug, Deserialize)]
struct TimedTaskConfig {
    /// 执行时间字符串，格式：YYYY-MM-DD HH:MM:SS
    #[serde(rename = "datetime")]
    datetime_str: String,
    /// 点击任务序列
    #[serde(rename = "click_items")]
    click_items: Vec<ClickItem>,
}

/// 点击项配置结构体
#[derive(Debug, Clone, Deserialize)]
struct ClickItem {
    /// 点击的X坐标
    x: i32,
    /// 点击的Y坐标
    y: i32,
    /// 点击前等待时间（毫秒）
    before: u64,
    /// 点击后等待时间（毫秒）
    after: u64,
}

#[derive(Parser)]
#[command(name = "auto-rs")]
#[command(about = "自动化工具", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    #[command(name = "move", about = "移动鼠标到指定坐标")]
    Move {
        #[arg(help = "X坐标")]
        x: i32,
        #[arg(help = "Y坐标")]
        y: i32,
        #[arg(help = "移动后点击 (true/false)")]
        click: String,
    },
    #[command(name = "click", about = "点击鼠标到指定坐标")]
    Click {
        #[arg(help = "X坐标")]
        x: i32,
        #[arg(help = "Y坐标")]
        y: i32,
    },
    #[command(name = "key", about = "模拟按键")]
    Key {
        #[arg(help = "按键")]
        key: String,
    },
    #[command(name = "keydown", about = "按下按键（长按）")]
    KeyDown {
        #[arg(help = "按键")]
        key: String,
    },
    #[command(name = "keyup", about = "释放按键")]
    KeyUp {
        #[arg(help = "按键")]
        key: String,
    },
    #[command(name = "findwindow", about = "查找窗口")]
    FindWindow {
        #[arg(help = "关键词")]
        keyword: String,
    },
    #[command(name = "screenshot", about = "截图")]
    Screenshot {
        #[arg(help = "区域 (left,top,right,bottom)")]
        region: Option<String>,
        #[arg(help = "文件名")]
        name: Option<String>,
    },
    #[command(name = "capturewindow", about = "捕获窗口")]
    CaptureWindow {
        #[arg(help = "窗口句柄")]
        hwnd: isize,
        #[arg(help = "文件名")]
        name: Option<String>,
    },
    #[command(name = "clickwindow", about = "后台点击窗口")]
    ClickWindow {
        #[arg(help = "窗口句柄")]
        hwnd: isize,
        #[arg(help = "X坐标")]
        x: i32,
        #[arg(help = "Y坐标")]
        y: i32,
    },
    #[command(name = "keydownwindow", about = "后台按下窗口按键")]
    KeyDownWindow {
        #[arg(help = "窗口句柄")]
        hwnd: isize,
        #[arg(help = "按键")]
        key: String,
    },
    #[command(name = "keyupwindow", about = "后台释放窗口按键")]
    KeyUpWindow {
        #[arg(help = "窗口句柄")]
        hwnd: isize,
        #[arg(help = "按键")]
        key: String,
    },
    #[command(name = "timedtask", about = "执行定时任务")]
    TimedTask {
        #[arg(help = "JSON配置文件路径")]
        config: String,
    },
    #[command(name = "inference", about = "调用ModelScope模型推理")]
    Inference {
        #[arg(help = "模型名称（留空使用配置默认）")]
        model: String,
        #[arg(help = "API密钥（留空使用配置默认）")]
        api_key: String,
        #[arg(help = "提示词")]
        prompt: String,
        #[arg(help = "图片文件路径（可选）")]
        image: Option<String>,
    },
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    if let Err(e) = utils::init_dpi() {
        eprintln!("设置DPI感知失败: {}", e);
    }

    let cli = Cli::parse();

    match cli.command {
        Commands::Move { x, y, click } => {
            utils::move_mouse(x, y)?;
            if click.to_lowercase() == "true" {
                utils::click_mouse()?;
            }
        },
        Commands::Click { x, y } => {
            utils::move_mouse(x, y)?;
            utils::click_mouse()?;
        },
        Commands::Key { key } => {
            utils::press_key(&key)?;
        },
        Commands::KeyDown { key } => {
            utils::key_down(&key)?;
        },
        Commands::KeyUp { key } => {
            utils::key_up(&key)?;
        },
        Commands::FindWindow { keyword } => {
            let windows = utils::find_windows(&keyword)?;
            for window in windows {
                println!("句柄: {} | 标题: {}", window.hwnd, window.title);
            }
        },
        Commands::Screenshot { region, name } => {
            let parsed_region = if let Some(r) = region {
                let parts: Vec<&str> = r.split(',').collect();
                if parts.len() == 4 {
                    let left = parts[0].trim().parse::<i32>()?;
                    let top = parts[1].trim().parse::<i32>()?;
                    let right = parts[2].trim().parse::<i32>()?;
                    let bottom = parts[3].trim().parse::<i32>()?;
                    Some((left, top, right, bottom))
                } else {
                    return Err("区域格式错误，应为: left,top,right,bottom".into());
                }
            } else {
                None
            };
            utils::take_screenshot(parsed_region, utils::CaptureFormat::Png, name)?;
        },
        Commands::CaptureWindow { hwnd, name } => {
            utils::take_window_screenshot(hwnd, utils::CaptureFormat::Png, name)?;
        },
        Commands::ClickWindow { hwnd, x, y } => {
            utils::click_window(hwnd, x, y)?;
        },
        Commands::KeyDownWindow { hwnd, key } => {
            utils::keydown_window(hwnd, &key)?;
        },
        Commands::KeyUpWindow { hwnd, key } => {
            utils::keyup_window(hwnd, &key)?;
        },
        Commands::TimedTask { config } => {
            execute_timed_task(&config)?;
        },
        Commands::Inference {
            model,
            api_key,
            prompt,
            image,
        } => {
            let config = config::AIConfig::load()?;
            let model = if model.is_empty() {
                config
                    .default_model()
                    .ok_or("配置中无默认模型")?
                    .to_string()
            } else {
                model
            };
            let api_key = if api_key.is_empty() {
                config
                    .default_key()
                    .ok_or("配置中无默认API密钥")?
                    .to_string()
            } else {
                api_key
            };
            utils::perform_inference(&model, &api_key, &prompt, image.as_deref()).await?;
        },
    }

    Ok(())
}

/// 执行定时任务配置文件
///
/// 从JSON配置文件中读取定时任务配置，并在指定时间执行相应的点击操作序列。
///
/// # 参数
/// * `config_path` - JSON配置文件路径
///
/// # 返回值
/// 成功时返回 `Ok(())`，失败时返回错误
///
/// # 配置文件格式示例
/// ```json
/// [
///   {
///     "datetime": "2024-12-31 23:59:59",
///     "click_items": [
///       {"x": 100, "y": 200, "before": 500, "after": 1000},
///       {"x": 300, "y": 400, "before": 200, "after": 800}
///     ]
///   }
/// ]
/// ```
fn execute_timed_task(config_path: &str) -> Result<(), Box<dyn std::error::Error>> {
    // 读取并解析JSON配置文件
    let json_content = fs::read_to_string(config_path)?;
    let configs: Vec<TimedTaskConfig> = serde_json::from_str(&json_content)?;

    // 为每个配置项调度定时任务
    for config in configs {
        // 解析时间字符串
        let datetime = NaiveDateTime::parse_from_str(&config.datetime_str, "%Y-%m-%d %H:%M:%S")
            .map_err(|_| format!("无法解析日期时间: {}", config.datetime_str))?;
        let target_time = Local.from_local_datetime(&datetime).unwrap();

        // 复制点击项数据以便在闭包中使用
        let click_items = config.click_items.clone();

        // 使用定时器调度任务
        utils::schedule_at(target_time, move || {
            println!("执行定时任务: {}", Local::now().format("%Y-%m-%d %H:%M:%S"));
            if let Err(e) = execute_click_sequence(&click_items) {
                eprintln!("执行点击序列失败: {}", e);
            }
        })?;

        println!("已调度任务，将在 {} 执行", config.datetime_str);
    }

    Ok(())
}

/// 执行点击序列
///
/// 按照配置的顺序执行一系列鼠标点击操作，每个点击之间可以有延迟。
///
/// # 参数
/// * `click_items` - 点击项序列
///
/// # 返回值
/// 成功时返回 `Ok(())`，失败时返回错误
fn execute_click_sequence(click_items: &[ClickItem]) -> Result<(), Box<dyn std::error::Error>> {
    for item in click_items {
        // 点击前等待
        if item.before > 0 {
            thread::sleep(Duration::from_millis(item.before));
        }

        // 执行点击操作
        utils::move_mouse(item.x, item.y)?;
        utils::click_mouse()?;

        // 点击后等待
        if item.after > 0 {
            thread::sleep(Duration::from_millis(item.after));
        }
    }

    Ok(())
}
