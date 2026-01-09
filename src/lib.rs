//! # luo-utils
//!
//! 一个Rust工具库，提供系统自动化操作功能，包括：
//! - 鼠标和键盘模拟
//! - 窗口操作
//! - 屏幕截图
//! - AI模型推理
//! - 定时任务调度
//!
//! ## 使用示例
//!
//! ```rust,no_run
//! use luo_utils::utils::{move_mouse, click_mouse, take_screenshot};
//!
//! // 移动鼠标并点击
//! move_mouse(100, 200).unwrap();
//! click_mouse().unwrap();
//!
//! // 截图
//! take_screenshot(None, luo_utils::utils::CaptureFormat::Png, Some("screenshot.png".to_string())).unwrap();
//! ```

pub mod utils;
