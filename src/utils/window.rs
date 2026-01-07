/*!
# 窗口操作模块

该模块提供了Windows平台下的窗口查找和操作功能，
支持查找窗口、向窗口发送鼠标点击和键盘消息等操作。

## 主要功能

- `find_windows()` - 根据关键词查找可见窗口
- `click_window()` - 向指定窗口发送鼠标点击消息
- `keydown_window()` - 向指定窗口发送按键按下消息
- `keyup_window()` - 向指定窗口发送按键释放消息

## 使用示例

```rust
use auto_rs::utils::window::{find_windows, click_window, keydown_window, keyup_window};

// 查找包含"notepad"的窗口
let windows = find_windows("notepad")?;
for window in windows {
    println!("找到窗口: {} (句柄: {})", window.title, window.hwnd);
}

// 向窗口发送点击消息
click_window(12345, 100, 100)?;

// 向窗口发送键盘消息
keydown_window(12345, "A")?;
keyup_window(12345, "A")?;
```
*/

use windows::Win32::Foundation::{HWND, LPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::{MAPVK_VK_TO_VSC, MapVirtualKeyW};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetWindowTextW, IsWindowVisible, PostMessageW, SendMessageW, WM_CHAR, WM_KEYDOWN,
    WM_KEYUP, WM_LBUTTONDOWN, WM_LBUTTONUP,
};
use windows_core::BOOL;

use super::types::WindowInfo;

/// 枚举窗口时使用的数据结构
struct EnumWindowsData {
    keyword: String,
    windows: Vec<WindowInfo>,
}

/// 枚举窗口的回调函数
unsafe extern "system" fn enum_windows_callback(hwnd: HWND, lparam: LPARAM) -> BOOL {
    unsafe {
        let data = &mut *(lparam.0 as *mut EnumWindowsData);

        if IsWindowVisible(hwnd).as_bool() {
            let mut buffer = [0u16; 512];
            let len = GetWindowTextW(hwnd, &mut buffer);

            if len > 0 {
                let title = String::from_utf16_lossy(&buffer[..len as usize]);

                if title.to_lowercase().contains(&data.keyword.to_lowercase()) {
                    data.windows.push(WindowInfo {
                        hwnd: hwnd.0 as isize,
                        title,
                    });
                }
            }
        }

        BOOL::from(true)
    }
}

/// 根据关键词查找窗口
///
/// # 参数
/// * `keyword` - 用于匹配窗口标题的关键词
///
/// # 返回
/// 返回包含匹配窗口信息的向量
pub fn find_windows(keyword: &str) -> Result<Vec<WindowInfo>, Box<dyn std::error::Error>> {
    unsafe {
        let mut data = EnumWindowsData {
            keyword: keyword.to_string(),
            windows: Vec::new(),
        };

        let lparam = LPARAM(&mut data as *mut _ as isize);
        EnumWindows(Some(enum_windows_callback), lparam)?;

        Ok(data.windows)
    }
}

/// 创建长整型值（用于窗口消息参数）
///
/// # 参数
/// * `low` - 低16位值
/// * `high` - 高16位值
///
/// # 返回
/// 返回组合后的长整型值
pub fn make_long(low: u16, high: u16) -> isize {
    ((high as u32) << 16 | (low as u32)) as isize
}

/// 在指定窗口中执行鼠标点击操作
///
/// # 参数
/// * `hwnd` - 窗口句柄
/// * `x` - 点击的X坐标（相对于窗口客户区）
/// * `y` - 点击的Y坐标（相对于窗口客户区）
///
/// # 返回
/// 返回Result类型，成功时返回Ok(()), 失败时返回错误
pub fn click_window(hwnd: isize, x: i32, y: i32) -> Result<(), Box<dyn std::error::Error>> {
    unsafe {
        let hwnd = HWND(hwnd as *mut std::ffi::c_void);
        let lparam = LPARAM(make_long(x as u16, y as u16));
        let wparam_down = windows::Win32::Foundation::WPARAM(1); // MK_LBUTTON
        let wparam_up = windows::Win32::Foundation::WPARAM(0);

        PostMessageW(Some(hwnd), WM_LBUTTONDOWN, wparam_down, lparam)?;
        PostMessageW(Some(hwnd), WM_LBUTTONUP, wparam_up, lparam)?;
    }

    Ok(())
}

/// 在指定窗口中按下按键
///
/// # 参数
/// * `hwnd` - 窗口句柄
/// * `key` - 要按下的按键字符串
///
/// # 返回
/// 返回Result类型，成功时返回Ok(()), 失败时返回错误
pub fn keydown_window(hwnd: isize, key: &str) -> Result<(), Box<dyn std::error::Error>> {
    let vk = super::keyboard::get_virtual_key(key)?;

    unsafe {
        let hwnd = HWND(hwnd as *mut std::ffi::c_void);
        let key_code = vk.0 as u16;
        let scan_code = MapVirtualKeyW(key_code as u32, MAPVK_VK_TO_VSC);

        let lparam_down = ((scan_code << 16) | 0x00000001) as isize;

        SendMessageW(
            hwnd,
            WM_KEYDOWN,
            Some(windows::Win32::Foundation::WPARAM(key_code as usize)),
            Some(LPARAM(lparam_down)),
        );
        SendMessageW(
            hwnd,
            WM_CHAR,
            Some(windows::Win32::Foundation::WPARAM(key_code as usize)),
            Some(LPARAM(0)),
        );
    }

    Ok(())
}

/// 在指定窗口中释放按键
///
/// # 参数
/// * `hwnd` - 窗口句柄
/// * `key` - 要释放的按键字符串
///
/// # 返回
/// 返回Result类型，成功时返回Ok(()), 失败时返回错误
pub fn keyup_window(hwnd: isize, key: &str) -> Result<(), Box<dyn std::error::Error>> {
    let vk = super::keyboard::get_virtual_key(key)?;

    unsafe {
        let hwnd = HWND(hwnd as *mut std::ffi::c_void);
        let key_code = vk.0 as u16;
        let scan_code = MapVirtualKeyW(key_code as u32, MAPVK_VK_TO_VSC);

        let lparam_up = ((scan_code << 16) | 0x00000001 | 0xC0000000) as isize;

        SendMessageW(
            hwnd,
            WM_KEYUP,
            Some(windows::Win32::Foundation::WPARAM(key_code as usize)),
            Some(LPARAM(lparam_up)),
        );
    }

    Ok(())
}
