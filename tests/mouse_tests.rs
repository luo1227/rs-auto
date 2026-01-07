use auto_rs::utils::mouse::{click_mouse, move_mouse};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_move_mouse() {
        println!("测试鼠标移动功能...");
        // 测试移动到坐标(100, 100)
        match move_mouse(100, 100) {
            Ok(_) => println!("✓ 鼠标移动到(100, 100)成功"),
            Err(e) => println!("✗ 鼠标移动失败: {}", e),
        }

        // 测试移动到坐标(0, 0)
        match move_mouse(0, 0) {
            Ok(_) => println!("✓ 鼠标移动到(0, 0)成功"),
            Err(e) => println!("✗ 鼠标移动失败: {}", e),
        }
    }

    #[test]
    fn test_click_mouse() {
        println!("测试鼠标点击功能...");
        match click_mouse() {
            Ok(_) => println!("✓ 鼠标点击成功"),
            Err(e) => println!("✗ 鼠标点击失败: {}", e),
        }
    }

    #[test]
    fn test_mouse_operations_combined() {
        println!("测试鼠标组合操作...");
        // 移动鼠标然后点击
        if let Ok(_) = move_mouse(200, 200) {
            println!("✓ 移动鼠标到(200, 200)");
            std::thread::sleep(std::time::Duration::from_millis(100)); // 短暂延迟
            match click_mouse() {
                Ok(_) => println!("✓ 在新位置点击鼠标成功"),
                Err(e) => println!("✗ 点击鼠标失败: {}", e),
            }
        } else {
            println!("✗ 移动鼠标失败，无法进行点击测试");
        }
    }
}
