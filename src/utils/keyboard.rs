/*!
# 键盘控制模块

该模块提供了Windows平台下的键盘模拟功能，
支持按键按下、释放和完整按键操作，使用Windows SendInput API实现。

## 主要功能

- `press_key()` - 模拟完整的按键操作（按下后释放）
- `key_down()` - 模拟按键按下（长按）
- `key_up()` - 模拟按键释放
- `get_virtual_key()` - 将按键字符串转换为虚拟按键码

## 支持的按键

- 字母键：A-Z
- 数字键：0-9
- 功能键：F1-F12
- 控制键：ENTER, SPACE, ESC, TAB, BACKSPACE
- 方向键：LEFT, RIGHT, UP, DOWN
- 修饰键：SHIFT, CONTROL, MENU(Alt)

## 使用示例

```rust
use auto_rs::utils::keyboard::{press_key, key_down, key_up};

// 模拟按键"A"
press_key("A")?;

// 模拟组合键：按住Ctrl+A
key_down("CONTROL")?;
press_key("A")?;
key_up("CONTROL")?;
```
*/

use windows::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, INPUT_0, INPUT_KEYBOARD, KEYBD_EVENT_FLAGS, KEYEVENTF_KEYUP, SendInput, VK_0, VK_1,
    VK_2, VK_3, VK_4, VK_5, VK_6, VK_7, VK_8, VK_9, VK_A, VK_B, VK_BACK, VK_C, VK_CONTROL, VK_D,
    VK_DOWN, VK_E, VK_ESCAPE, VK_F, VK_F1, VK_F2, VK_F3, VK_F4, VK_F5, VK_F6, VK_F7, VK_F8, VK_F9,
    VK_F10, VK_F11, VK_F12, VK_G, VK_H, VK_I, VK_J, VK_K, VK_L, VK_LEFT, VK_M, VK_MENU, VK_N, VK_O,
    VK_P, VK_Q, VK_R, VK_RETURN, VK_RIGHT, VK_S, VK_SHIFT, VK_SPACE, VK_T, VK_TAB, VK_U, VK_UP,
    VK_V, VK_W, VK_X, VK_Y, VK_Z,
};

/// 根据按键字符串获取对应的虚拟按键码
///
/// # 参数
/// * `key` - 按键字符串，如"A", "ENTER", "F1"等
///
/// # 返回
/// 返回Result类型，包含虚拟按键码或错误信息
pub fn get_virtual_key(
    key: &str,
) -> Result<windows::Win32::UI::Input::KeyboardAndMouse::VIRTUAL_KEY, String> {
    match key.to_uppercase().as_str() {
        "A" => Ok(VK_A),
        "B" => Ok(VK_B),
        "C" => Ok(VK_C),
        "D" => Ok(VK_D),
        "E" => Ok(VK_E),
        "F" => Ok(VK_F),
        "G" => Ok(VK_G),
        "H" => Ok(VK_H),
        "I" => Ok(VK_I),
        "J" => Ok(VK_J),
        "K" => Ok(VK_K),
        "L" => Ok(VK_L),
        "M" => Ok(VK_M),
        "N" => Ok(VK_N),
        "O" => Ok(VK_O),
        "P" => Ok(VK_P),
        "Q" => Ok(VK_Q),
        "R" => Ok(VK_R),
        "S" => Ok(VK_S),
        "T" => Ok(VK_T),
        "U" => Ok(VK_U),
        "V" => Ok(VK_V),
        "W" => Ok(VK_W),
        "X" => Ok(VK_X),
        "Y" => Ok(VK_Y),
        "Z" => Ok(VK_Z),
        "0" => Ok(VK_0),
        "1" => Ok(VK_1),
        "2" => Ok(VK_2),
        "3" => Ok(VK_3),
        "4" => Ok(VK_4),
        "5" => Ok(VK_5),
        "6" => Ok(VK_6),
        "7" => Ok(VK_7),
        "8" => Ok(VK_8),
        "9" => Ok(VK_9),
        "SPACE" => Ok(VK_SPACE),
        "ENTER" => Ok(VK_RETURN),
        "ESC" | "ESCAPE" => Ok(VK_ESCAPE),
        "TAB" => Ok(VK_TAB),
        "BACKSPACE" => Ok(VK_BACK),
        "SHIFT" => Ok(VK_SHIFT),
        "CTRL" | "CONTROL" => Ok(VK_CONTROL),
        "ALT" => Ok(VK_MENU),
        "LEFT" => Ok(VK_LEFT),
        "RIGHT" => Ok(VK_RIGHT),
        "UP" => Ok(VK_UP),
        "DOWN" => Ok(VK_DOWN),
        "F1" => Ok(VK_F1),
        "F2" => Ok(VK_F2),
        "F3" => Ok(VK_F3),
        "F4" => Ok(VK_F4),
        "F5" => Ok(VK_F5),
        "F6" => Ok(VK_F6),
        "F7" => Ok(VK_F7),
        "F8" => Ok(VK_F8),
        "F9" => Ok(VK_F9),
        "F10" => Ok(VK_F10),
        "F11" => Ok(VK_F11),
        "F12" => Ok(VK_F12),
        _ => Err(format!("不支持的按键: {}", key)),
    }
}

/// 按下并释放指定的按键（完整的按键操作）
///
/// # 参数
/// * `key` - 要按下的按键字符串
///
/// # 返回
/// 返回Result类型，成功时返回Ok(()), 失败时返回错误
pub fn press_key(key: &str) -> Result<(), Box<dyn std::error::Error>> {
    let vk = get_virtual_key(key)?;

    unsafe {
        let key_down = INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: windows::Win32::UI::Input::KeyboardAndMouse::KEYBDINPUT {
                    wVk: vk,
                    wScan: 0,
                    dwFlags: KEYBD_EVENT_FLAGS(0),
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        };

        let key_up = INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: windows::Win32::UI::Input::KeyboardAndMouse::KEYBDINPUT {
                    wVk: vk,
                    wScan: 0,
                    dwFlags: KEYEVENTF_KEYUP,
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        };

        SendInput(&[key_down, key_up], std::mem::size_of::<INPUT>() as i32);
    }

    Ok(())
}

/// 按下指定的按键（不释放）
///
/// # 参数
/// * `key` - 要按下的按键字符串
///
/// # 返回
/// 返回Result类型，成功时返回Ok(()), 失败时返回错误
pub fn key_down(key: &str) -> Result<(), Box<dyn std::error::Error>> {
    let vk = get_virtual_key(key)?;

    unsafe {
        let input = INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: windows::Win32::UI::Input::KeyboardAndMouse::KEYBDINPUT {
                    wVk: vk,
                    wScan: 0,
                    dwFlags: KEYBD_EVENT_FLAGS(0),
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        };

        SendInput(&[input], std::mem::size_of::<INPUT>() as i32);
    }

    Ok(())
}

/// 释放指定的按键
///
/// # 参数
/// * `key` - 要释放的按键字符串
///
/// # 返回
/// 返回Result类型，成功时返回Ok(()), 失败时返回错误
pub fn key_up(key: &str) -> Result<(), Box<dyn std::error::Error>> {
    let vk = get_virtual_key(key)?;

    unsafe {
        let input = INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: windows::Win32::UI::Input::KeyboardAndMouse::KEYBDINPUT {
                    wVk: vk,
                    wScan: 0,
                    dwFlags: KEYEVENTF_KEYUP,
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        };

        SendInput(&[input], std::mem::size_of::<INPUT>() as i32);
    }

    Ok(())
}
