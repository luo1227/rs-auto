use auto_rs::utils::window::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_find_windows() {
        println!("测试窗口查找功能...");

        // 查找包含"explorer"的窗口（通常有资源管理器窗口）
        match find_windows("explorer") {
            Ok(windows) => {
                println!("✓ 找到 {} 个包含'explorer'的窗口", windows.len());
                for window in windows.iter().take(3) {
                    // 只显示前3个
                    println!("  - 窗口句柄: {}, 标题: '{}'", window.hwnd, window.title);
                }
            },
            Err(e) => println!("✗ 查找窗口失败: {}", e),
        }

        // 查找一个可能不存在的窗口
        match find_windows("nonexistent_window_xyz123") {
            Ok(windows) => {
                if windows.is_empty() {
                    println!("✓ 正确返回空列表用于不存在的窗口");
                } else {
                    println!("⚠ 意外找到 {} 个窗口", windows.len());
                }
            },
            Err(e) => println!("✗ 查找不存在窗口失败: {}", e),
        }
    }

    #[test]
    fn test_make_long() {
        println!("测试make_long函数...");

        // 测试基本组合
        let result = make_long(100, 200);
        let expected = ((200u32) << 16 | (100u32)) as isize;
        assert_eq!(result, expected, "make_long函数结果不正确");
        println!("✓ make_long(100, 200) = {}", result);

        // 测试边界值
        let result_zero = make_long(0, 0);
        assert_eq!(result_zero, 0, "全零值测试失败");
        println!("✓ make_long(0, 0) = {}", result_zero);
    }

    #[test]
    fn test_window_operations_with_invalid_hwnd() {
        println!("测试无效窗口句柄操作...");

        // 使用一个明显无效的窗口句柄
        let invalid_hwnd = -1isize;

        // 测试点击
        match click_window(invalid_hwnd, 10, 10) {
            Ok(_) => println!("✓ 点击无效窗口成功（可能由于PostMessage异步性质）"),
            Err(e) => println!("✗ 点击无效窗口失败: {}", e),
        }

        // 测试按键按下
        match keydown_window(invalid_hwnd, "A") {
            Ok(_) => println!("✓ 在无效窗口按键按下成功"),
            Err(e) => println!("✗ 在无效窗口按键按下失败: {}", e),
        }

        // 测试按键释放
        match keyup_window(invalid_hwnd, "A") {
            Ok(_) => println!("✓ 在无效窗口按键释放成功"),
            Err(e) => println!("✗ 在无效窗口按键释放失败: {}", e),
        }
    }

    #[test]
    fn test_window_key_invalid_key() {
        println!("测试窗口按键操作中的无效按键...");

        // 使用当前进程的窗口句柄（通常有效）
        let current_hwnd = 0isize; // 桌面窗口

        // 测试无效按键的按下
        match keydown_window(current_hwnd, "INVALID_KEY") {
            Ok(_) => println!("✗ 无效按键按下应该失败但成功了"),
            Err(_) => println!("✓ 无效按键按下正确返回错误"),
        }

        // 测试无效按键的释放
        match keyup_window(current_hwnd, "INVALID_KEY") {
            Ok(_) => println!("✗ 无效按键释放应该失败但成功了"),
            Err(_) => println!("✓ 无效按键释放正确返回错误"),
        }
    }
}
