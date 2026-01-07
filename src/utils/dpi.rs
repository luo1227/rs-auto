/*!
# DPI感知模块

该模块提供了Windows DPI（每英寸点数）感知功能的设置，
确保应用程序在高DPI显示器上能够正确缩放和渲染。

DPI感知告诉Windows系统应用程序能够处理不同DPI设置的显示器，
避免界面元素过小或过大的问题。

## DPI感知级别说明

- **未感知**: 应用程序不知道DPI变化，使用系统默认缩放
- **系统感知**: 应用程序使用系统级DPI设置，在所有显示器上保持一致
- **每监视器感知**: 应用程序可以适应每个显示器的不同DPI设置
- **每监视器感知V2**: 最高级别的DPI感知，支持动态DPI变化

## API兼容性

- 现代API (Windows 10 1703+): 使用 `DPI_AWARENESS_CONTEXT`
- 传统API (Windows Vista+): 使用 `SetProcessDPIAware`
- 扩展API (Windows 8.1+): 使用 `SetProcessDpiAwareness`
*/

use windows::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
    DPI_AWARENESS_CONTEXT_SYSTEM_AWARE, DPI_AWARENESS_CONTEXT_UNAWARE,
    SetProcessDpiAwarenessContext,
};

/// DPI感知级别枚举
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DpiAwarenessLevel {
    /// 不感知DPI变化，使用系统默认行为
    Unaware,
    /// 系统级DPI感知，所有显示器使用相同缩放
    SystemAware,
    /// 每监视器DPI感知，可以适应不同显示器的DPI
    PerMonitorAware,
    /// 每监视器DPI感知V2，最高级别，支持动态DPI变化
    PerMonitorAwareV2,
}

impl DpiAwarenessLevel {
    /// 获取级别对应的Windows API上下文值
    fn to_context(self) -> windows::Win32::UI::HiDpi::DPI_AWARENESS_CONTEXT {
        match self {
            DpiAwarenessLevel::Unaware => DPI_AWARENESS_CONTEXT_UNAWARE,
            DpiAwarenessLevel::SystemAware => DPI_AWARENESS_CONTEXT_SYSTEM_AWARE,
            DpiAwarenessLevel::PerMonitorAware => DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE,
            DpiAwarenessLevel::PerMonitorAwareV2 => DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
        }
    }
}

/// 设置进程DPI感知级别（现代API）
///
/// 使用Windows 10 1703及更高版本支持的DPI_AWARENESS_CONTEXT API
/// 设置指定的DPI感知级别。
///
/// # 参数
/// * `level` - 期望的DPI感知级别
///
/// # 返回值
/// 成功时返回 `Ok(())`，失败时返回错误
fn set_dpi_awareness(level: DpiAwarenessLevel) -> Result<(), Box<dyn std::error::Error>> {
    let context = level.to_context();
    let result = unsafe { SetProcessDpiAwarenessContext(context) };

    match result {
        Ok(_) => Ok(()),
        Err(_) => Err(format!("设置DPI感知失败: {:?}", level).into()),
    }
}

/// 初始化DPI适配
///
/// 根据系统版本和可用API自动选择最佳的DPI感知级别：
/// - Windows 10 1703+: Per-Monitor Aware V2
/// - Windows 8.1+: Per-Monitor Aware
/// - 更早版本: System Aware
///
///
/// # 返回值
/// 成功时返回 `Ok(())`，失败时返回错误
///
/// # 示例
/// ```rust
/// use auto_rs::utils::dpi::init_dpi;
///
/// fn main() -> Result<(), Box<dyn std::error::Error>> {
///     init_dpi()?;
///     Ok(())
/// }
/// ```
pub fn init_dpi() -> Result<(), Box<dyn std::error::Error>> {
    // 首先尝试最高级别
    if set_dpi_awareness(DpiAwarenessLevel::PerMonitorAwareV2).is_ok() {
        return Ok(());
    }

    // 降级到Per-Monitor Aware
    if set_dpi_awareness(DpiAwarenessLevel::PerMonitorAware).is_ok() {
        return Ok(());
    }

    // 最后降级到System Aware
    if set_dpi_awareness(DpiAwarenessLevel::SystemAware).is_ok() {
        return Ok(());
    }

    // 如果都失败，返回Unaware（这通常不会失败）
    set_dpi_awareness(DpiAwarenessLevel::Unaware)
}
