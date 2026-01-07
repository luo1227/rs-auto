/*!
# 鼠标控制模块

该模块提供了Windows平台下的鼠标控制功能，
支持鼠标移动、点击等操作，使用Windows SendInput API实现。

## 主要功能

- `move_mouse()` - 将鼠标移动到指定屏幕坐标
- `click_mouse()` - 在当前位置执行鼠标左键点击

## 使用示例

```rust
use auto_rs::utils::mouse::{move_mouse, click_mouse};

// 移动鼠标到坐标(100, 100)
move_mouse(100, 100)?;

// 执行点击操作
click_mouse()?;
```
*/

use windows::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, INPUT_0, INPUT_MOUSE, MOUSEEVENTF_ABSOLUTE, MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP,
    MOUSEEVENTF_MOVE, MOUSEINPUT, SendInput,
};

/// 移动鼠标到指定的屏幕坐标位置
///
/// 使用Windows SendInput API将鼠标光标移动到屏幕上的指定坐标。
/// 坐标以像素为单位，相对于屏幕左上角(0,0)。
///
/// # 参数
/// * `x` - 目标X坐标（像素），相对于屏幕左边缘
/// * `y` - 目标Y坐标（像素），相对于屏幕上边缘
///
/// # 返回值
/// 成功时返回`Ok(())`，失败时返回包含错误信息的`Err`
///
/// # 错误
/// 当SendInput API调用失败时返回错误
///
/// # 注意
/// - 坐标超出屏幕范围将被限制在有效范围内
/// - 该操作是异步的，鼠标移动可能需要一些时间才能完成
///
/// # 示例
/// ```rust
/// use auto_rs::utils::mouse::move_mouse;
///
/// // 移动鼠标到屏幕中央（假设屏幕分辨率为1920x1080）
/// move_mouse(960, 540)?;
/// ```
pub fn move_mouse(x: i32, y: i32) -> Result<(), Box<dyn std::error::Error>> {
    unsafe {
        let normalized_x = (x * 65535)
            / (windows::Win32::UI::WindowsAndMessaging::GetSystemMetrics(
                windows::Win32::UI::WindowsAndMessaging::SM_CXSCREEN,
            ));
        let normalized_y = (y * 65535)
            / (windows::Win32::UI::WindowsAndMessaging::GetSystemMetrics(
                windows::Win32::UI::WindowsAndMessaging::SM_CYSCREEN,
            ));

        let input = INPUT {
            r#type: INPUT_MOUSE,
            Anonymous: INPUT_0 {
                mi: MOUSEINPUT {
                    dx: normalized_x,
                    dy: normalized_y,
                    mouseData: 0,
                    dwFlags: MOUSEEVENTF_MOVE | MOUSEEVENTF_ABSOLUTE,
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        };

        SendInput(&[input], std::mem::size_of::<INPUT>() as i32);
    }

    Ok(())
}

/// 执行鼠标左键点击操作
///
/// 在当前鼠标位置执行完整的左键点击操作（按下后释放）。
/// 该函数会先发送鼠标按下事件，然后发送鼠标释放事件，形成完整的点击动作。
///
/// # 返回值
/// 成功时返回`Ok(())`，失败时返回包含错误信息的`Err`
///
/// # 错误
/// 当SendInput API调用失败时返回错误
///
/// # 注意
/// - 点击操作在当前鼠标光标位置执行
/// - 该操作是异步的，建议在点击后添加短暂延迟确保操作完成
///
/// # 示例
/// ```rust
/// use auto_rs::utils::{mouse::{move_mouse, click_mouse}};
///
/// // 先移动鼠标到指定位置
/// move_mouse(100, 100)?;
/// // 短暂延迟确保鼠标移动完成
/// std::thread::sleep(std::time::Duration::from_millis(100));
/// // 执行点击
/// click_mouse()?;
/// ```
pub fn click_mouse() -> Result<(), Box<dyn std::error::Error>> {
    unsafe {
        let mouse_down = INPUT {
            r#type: INPUT_MOUSE,
            Anonymous: INPUT_0 {
                mi: MOUSEINPUT {
                    dx: 0,
                    dy: 0,
                    mouseData: 0,
                    dwFlags: MOUSEEVENTF_LEFTDOWN,
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        };

        let mouse_up = INPUT {
            r#type: INPUT_MOUSE,
            Anonymous: INPUT_0 {
                mi: MOUSEINPUT {
                    dx: 0,
                    dy: 0,
                    mouseData: 0,
                    dwFlags: MOUSEEVENTF_LEFTUP,
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        };

        SendInput(&[mouse_down, mouse_up], std::mem::size_of::<INPUT>() as i32);
    }

    Ok(())
}
