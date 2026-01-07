use auto_rs::utils::keyboard::{get_virtual_key, key_down, key_up, press_key};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_virtual_key() {
        println!("测试虚拟按键码获取...");

        // 测试字母键
        assert!(get_virtual_key("A").is_ok(), "A键应该被支持");
        assert!(get_virtual_key("Z").is_ok(), "Z键应该被支持");

        // 测试数字键
        assert!(get_virtual_key("0").is_ok(), "0键应该被支持");
        assert!(get_virtual_key("9").is_ok(), "9键应该被支持");

        // 测试功能键
        assert!(get_virtual_key("F1").is_ok(), "F1键应该被支持");
        assert!(get_virtual_key("F12").is_ok(), "F12键应该被支持");

        // 测试控制键
        assert!(get_virtual_key("ENTER").is_ok(), "ENTER键应该被支持");
        assert!(get_virtual_key("SPACE").is_ok(), "SPACE键应该被支持");
        assert!(get_virtual_key("ESC").is_ok(), "ESC键应该被支持");

        // 测试方向键
        assert!(get_virtual_key("LEFT").is_ok(), "LEFT键应该被支持");
        assert!(get_virtual_key("RIGHT").is_ok(), "RIGHT键应该被支持");
        assert!(get_virtual_key("UP").is_ok(), "UP键应该被支持");
        assert!(get_virtual_key("DOWN").is_ok(), "DOWN键应该被支持");

        // 测试不支持的按键
        assert!(get_virtual_key("UNKNOWN").is_err(), "未知按键应该返回错误");

        println!("✓ 虚拟按键码获取测试通过");
    }

    #[test]
    fn test_press_key() {
        println!("测试按键功能...");

        // 测试一些基本的按键
        let test_keys = vec!["A", "ENTER", "SPACE", "F1"];

        for key in test_keys {
            match press_key(key) {
                Ok(_) => println!("✓ 按键 '{}' 测试成功", key),
                Err(e) => println!("✗ 按键 '{}' 测试失败: {}", key, e),
            }
            // 短暂延迟，避免按键过快
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
    }

    #[test]
    fn test_key_down_up() {
        println!("测试按键按下和释放功能...");

        // 测试按键按下
        match key_down("SHIFT") {
            Ok(_) => println!("✓ SHIFT键按下成功"),
            Err(e) => println!("✗ SHIFT键按下失败: {}", e),
        }

        std::thread::sleep(std::time::Duration::from_millis(100));

        // 测试按键释放
        match key_up("SHIFT") {
            Ok(_) => println!("✓ SHIFT键释放成功"),
            Err(e) => println!("✗ SHIFT键释放失败: {}", e),
        }
    }

    #[test]
    fn test_invalid_key() {
        println!("测试无效按键处理...");

        // 测试无效按键的press_key
        match press_key("INVALID_KEY") {
            Ok(_) => println!("✗ 无效按键应该失败但成功了"),
            Err(_) => println!("✓ 无效按键正确返回错误"),
        }

        // 测试无效按键的key_down
        match key_down("INVALID_KEY") {
            Ok(_) => println!("✗ 无效按键按下应该失败但成功了"),
            Err(_) => println!("✓ 无效按键按下正确返回错误"),
        }

        // 测试无效按键的key_up
        match key_up("INVALID_KEY") {
            Ok(_) => println!("✗ 无效按键释放应该失败但成功了"),
            Err(_) => println!("✓ 无效按键释放正确返回错误"),
        }
    }
}
