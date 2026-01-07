use auto_rs::utils::dpi::set_dpi_aware;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_set_dpi_aware() {
        // 测试DPI感知设置函数不会panic
        // 注意：在测试环境中调用可能没有实际效果，但至少验证函数可以正常执行
        println!("测试DPI感知设置...");
        set_dpi_aware();
        println!("✓ DPI感知设置测试通过");
    }
}
