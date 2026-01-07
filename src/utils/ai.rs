use base64::{Engine as _, engine::general_purpose};
use futures_util::StreamExt;
use reqwest::Client;
use serde_json;
use std::fs;

/// 执行AI模型推理
///
/// 该函数通过ModelScope API执行AI模型推理，支持文本和图像输入，
/// 使用流式响应实时输出推理结果。
///
/// # 参数
/// * `model` - 模型名称，可以包含"modelscope/"前缀
/// * `api_key` - ModelScope API密钥
/// * `prompt` - 文本提示词
/// * `image_path` - 可选的图像文件路径
///
/// # 返回值
/// 成功时返回Ok(()), 失败时返回错误
///
/// # 示例
/// ```
/// use auto_rs::utils::ai::perform_inference;
///
/// #[tokio::main]
/// async fn main() -> Result<(), Box<dyn std::error::Error>> {
///     perform_inference("modelscope/glm-4-9b", "your_api_key", "你好", None).await?;
///     Ok(())
/// }
/// ```
pub async fn perform_inference(
    model: &str,
    api_key: &str,
    prompt: &str,
    image_path: Option<&str>,
) -> Result<(), Box<dyn std::error::Error>> {
    // 创建HTTP客户端
    let client = Client::new();

    // 处理模型名称，移除modelscope前缀（如果存在）
    let model_id = model.strip_prefix("modelscope/").unwrap_or(model);

    // ModelScope API端点
    let url = "https://api-inference.modelscope.cn/v1/chat/completions".to_string();

    // 构建消息结构
    let mut messages = vec![serde_json::json!({
        "role": "user",
        "content": vec![serde_json::json!({
            "type": "text",
            "text": prompt
        })]
    })];

    // 如果提供了图像路径，将图像添加到消息中
    if let Some(path) = image_path {
        // 读取图像文件
        let image_data = fs::read(path)?;

        // 将图像数据编码为base64
        let base64_image = general_purpose::STANDARD.encode(&image_data);
        let image_url = format!("data:image/jpeg;base64,{}", base64_image);

        // 将图像添加到消息内容中
        messages[0]["content"]
            .as_array_mut()
            .unwrap()
            .push(serde_json::json!({
                "type": "image_url",
                "image_url": {
                    "url": image_url
                }
            }));
    }

    // 构建请求payload
    let payload = serde_json::json!({
        "model": model_id,
        "messages": messages,
        "stream": true  // 启用流式响应
    });

    // 发送请求
    let response = client
        .post(&url)
        .header("Authorization", format!("Bearer {}", api_key))
        .header("Content-Type", "application/json")
        .json(&payload)
        .send()
        .await?;

    // 处理响应
    if response.status().is_success() {
        // 获取响应流
        let mut stream = response.bytes_stream();

        // 处理每个数据块
        while let Some(chunk) = stream.next().await {
            let chunk = chunk?;
            let text = String::from_utf8_lossy(&chunk);

            // 解析SSE格式的数据
            for line in text.lines() {
                if line.starts_with("data: ") {
                    let data = &line[6..];

                    // 检查是否结束
                    if data == "[DONE]" {
                        break;
                    }

                    // 解析JSON数据
                    if let Ok(json) = serde_json::from_str::<serde_json::Value>(data) {
                        // 提取推理内容
                        if let Some(content) = json["choices"][0]["delta"]["content"].as_str() {
                            // 实时输出内容
                            print!("{}", content);
                            std::io::Write::flush(&mut std::io::stdout())?;
                        }
                    }
                }
            }
        }

        // 输出换行符
        println!();
    } else {
        // 请求失败，输出错误信息
        let error_text = response.text().await?;
        println!("请求失败: {}", error_text);
    }

    Ok(())
}
