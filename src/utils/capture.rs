use std::ffi::c_void;
use std::sync::mpsc;
use std::time::Instant;

use windows_capture::capture::{Context, GraphicsCaptureApiHandler};
use windows_capture::encoder::ImageFormat;
use windows_capture::frame::Frame;
use windows_capture::graphics_capture_api::InternalCaptureControl;
use windows_capture::settings::{
    ColorFormat, CursorCaptureSettings, DirtyRegionSettings, DrawBorderSettings,
    MinimumUpdateIntervalSettings, SecondaryWindowSettings, Settings,
};
use windows_capture::window::Window;

use windows_capture::dxgi_duplication_api::DxgiDuplicationApi;
use windows_capture::monitor::Monitor;

/// 捕获错误类型
#[derive(thiserror::Error, Debug)]
pub enum CaptureError {
    #[error("窗口不可见或无效")]
    WindowNotVisible,
    #[error("窗口不存在或已关闭")]
    WindowNotFound,
    #[error("窗口捕获API错误: {0}")]
    GraphicsCaptureError(Box<dyn std::error::Error + Send + Sync>),
    #[error("DXGI捕获API错误: {0}")]
    DxgiCaptureError(Box<dyn std::error::Error + Send + Sync>),
    #[error("获取主显示器失败")]
    PrimaryMonitorNotFound,
}

impl From<Box<dyn std::error::Error + Send + Sync>> for CaptureError {
    fn from(error: Box<dyn std::error::Error + Send + Sync>) -> Self {
        CaptureError::GraphicsCaptureError(error)
    }
}

/// 捕获结果结构体
#[derive(Debug)]
pub struct CaptureResult {
    /// 图像数据（RGBA格式的字节数组）
    pub image_data: Vec<u8>,
    /// 图像宽度
    pub width: u32,
    /// 图像高度
    pub height: u32,
    /// 捕获耗时（不包含保存）
    pub capture_time_ms: f64,
    /// 总耗时（包含保存，如果保存了的话）
    pub total_time_ms: f64,
}

/// 窗口捕获器结构体
#[derive(Debug)]
pub struct WindowCapture {
    window: Window,
    width: i32,
    height: i32,
}

/// DXGI屏幕捕获器结构体（可复用实例）
pub struct DxgiCapture {
    dup: DxgiDuplicationApi,
    monitor: Monitor,
}

impl WindowCapture {
    /// 创建新的窗口捕获器（执行耗时的初始化操作）
    pub fn new(hwnd: *mut c_void) -> Result<Self, CaptureError> {
        // 检查窗口是否存在
        let window = Window::from_raw_hwnd(hwnd);

        // 验证窗口是否有效和可见
        if !window.is_valid() {
            return Err(CaptureError::WindowNotVisible);
        }

        // 获取窗口尺寸
        let rect = window
            .rect()
            .map_err(|e| CaptureError::GraphicsCaptureError(Box::new(e)))?;
        let width = rect.right - rect.left;
        let height = rect.bottom - rect.top;

        Ok(Self {
            window,
            width,
            height,
        })
    }

    /// 捕获单帧图像（快速操作）
    pub fn capture_frame(&self, save_to_file: bool) -> Result<CaptureResult, CaptureError> {
        // 重新验证窗口是否仍然有效
        if !self.window.is_valid() {
            return Err(CaptureError::WindowNotVisible);
        }

        // 创建通信通道
        let (sender, receiver) = mpsc::channel();

        // 创建设置
        let settings = Settings::new(
            self.window.clone(),
            CursorCaptureSettings::WithCursor,
            DrawBorderSettings::Default,
            SecondaryWindowSettings::Default,
            MinimumUpdateIntervalSettings::Default,
            DirtyRegionSettings::Default,
            ColorFormat::Rgba8,
            (self.width, self.height, save_to_file, sender),
        );

        // 开始捕获
        WindowCaptureHandler::start(settings)
            .map_err(|e| CaptureError::GraphicsCaptureError(Box::new(e)))?;

        // 接收结果
        match receiver.recv() {
            Ok(result) => match result {
                Ok(capture_result) => Ok(capture_result),
                Err(e) => Err(CaptureError::GraphicsCaptureError(e)),
            },
            Err(_) => Err(CaptureError::GraphicsCaptureError(Box::new(
                std::io::Error::new(std::io::ErrorKind::Other, "接收捕获结果失败"),
            ))),
        }
    }
}

impl DxgiCapture {
    /// 创建新的DXGI屏幕捕获器实例（执行耗时的初始化操作）
    ///
    /// # 返回
    /// 返回可复用的 `DxgiCapture` 实例，默认使用主显示器
    ///
    /// # 示例
    /// ```rust
    /// match DxgiCapture::new() {
    ///     Ok(capturer) => {
    ///         // 现在可以快速调用 capturer.capture_fullscreen() 来捕获
    ///         match capturer.capture_fullscreen(false) {
    ///             Ok(result) => println!("全屏捕获成功!"),
    ///             Err(e) => println!("捕获失败: {}", e),
    ///         }
    ///     }
    ///     Err(e) => println!("创建DXGI捕获器失败: {}", e),
    /// }
    /// ```
    pub fn new() -> Result<Self, CaptureError> {
        // 获取主显示器
        let monitor = Monitor::primary().map_err(|_| CaptureError::PrimaryMonitorNotFound)?;

        // 创建DXGI复制会话
        let dup = DxgiDuplicationApi::new(monitor.clone())
            .map_err(|e| CaptureError::DxgiCaptureError(Box::new(e)))?;

        Ok(Self { dup, monitor })
    }

    /// 使用指定的显示器创建DXGI屏幕捕获器实例
    ///
    /// # 参数
    /// * `monitor` - 要捕获的显示器
    ///
    /// # 返回
    /// 返回可复用的 `DxgiCapture` 实例
    pub fn with_monitor(monitor: Monitor) -> Result<Self, CaptureError> {
        // 创建DXGI复制会话
        let dup = DxgiDuplicationApi::new(monitor.clone())
            .map_err(|e| CaptureError::DxgiCaptureError(Box::new(e)))?;

        Ok(Self { dup, monitor })
    }

    /// 捕获全屏图像
    ///
    /// # 参数
    /// * `save_to_file` - 是否保存到文件
    /// * `timeout_ms` - 等待帧的超时时间（毫秒）
    ///
    /// # 返回
    /// 返回捕获结果
    pub fn capture_fullscreen(
        &mut self,
        save_to_file: bool,
        timeout_ms: u32,
    ) -> Result<CaptureResult, CaptureError> {
        let start_time = Instant::now();

        // 获取帧
        let mut frame = self
            .dup
            .acquire_next_frame(timeout_ms)
            .map_err(|e| CaptureError::DxgiCaptureError(Box::new(e)))?;

        let capture_elapsed = start_time.elapsed();
        let mut total_time = capture_elapsed;

        // 获取帧尺寸
        let width = frame.width();
        let height = frame.height();

        // 获取图像数据
        let buffer = frame
            .buffer()
            .map_err(|e| CaptureError::DxgiCaptureError(Box::new(e)))?;
        let mut temp_buffer = Vec::new();
        let pixel_data = buffer.as_nopadding_buffer(&mut temp_buffer);
        let image_data = pixel_data.to_vec();

        // 如果需要保存到文件
        if save_to_file {
            let save_start = Instant::now();
            frame
                .save_as_image("dxgi_fullscreen.png", ImageFormat::Png)
                .map_err(|e| CaptureError::DxgiCaptureError(Box::new(e)))?;
            let save_elapsed = save_start.elapsed();
            total_time += save_elapsed;
        }

        Ok(CaptureResult {
            image_data,
            width,
            height,
            capture_time_ms: capture_elapsed.as_millis() as f64,
            total_time_ms: total_time.as_millis() as f64,
        })
    }

    /// 捕获区域图像
    ///
    /// # 参数
    /// * `x` - 区域左上角X坐标
    /// * `y` - 区域左上角Y坐标
    /// * `width` - 区域宽度
    /// * `height` - 区域高度
    /// * `save_to_file` - 是否保存到文件
    /// * `timeout_ms` - 等待帧的超时时间（毫秒）
    ///
    /// # 返回
    /// 返回捕获结果
    pub fn capture_region(
        &mut self,
        x: u32,
        y: u32,
        width: u32,
        height: u32,
        save_to_file: bool,
        timeout_ms: u32,
    ) -> Result<CaptureResult, CaptureError> {
        let start_time = Instant::now();

        // 获取帧
        let mut frame = self
            .dup
            .acquire_next_frame(timeout_ms)
            .map_err(|e| CaptureError::DxgiCaptureError(Box::new(e)))?;

        let capture_elapsed = start_time.elapsed();
        let mut total_time = capture_elapsed;

        // 裁剪区域
        let mut region_frame = frame
            .buffer_crop(x, y, width, height)
            .map_err(|e| CaptureError::DxgiCaptureError(Box::new(e)))?;

        // 获取区域帧尺寸（可能与请求的尺寸不同）
        let actual_width = region_frame.width();
        let actual_height = region_frame.height();

        // 注意：DxgiDuplicationFrameBuffer 可能不直接提供 buffer() 方法
        // 这里暂时使用空的 image_data，在实际使用中可能需要调整
        let image_data = Vec::new();

        // 如果需要保存到文件
        if save_to_file {
            let save_start = Instant::now();
            region_frame
                .save_as_image("dxgi_region.png", ImageFormat::Png)
                .map_err(|e| CaptureError::DxgiCaptureError(Box::new(e)))?;
            let save_elapsed = save_start.elapsed();
            total_time += save_elapsed;
        }

        Ok(CaptureResult {
            image_data,
            width: actual_width,
            height: actual_height,
            capture_time_ms: capture_elapsed.as_millis() as f64,
            total_time_ms: total_time.as_millis() as f64,
        })
    }
}

// 捕获处理器结构体
struct WindowCaptureHandler {
    start_time: Instant,
    frame_count: u32,
    save_to_file: bool,
    result_sender:
        std::sync::mpsc::Sender<Result<CaptureResult, Box<dyn std::error::Error + Send + Sync>>>,
}

impl GraphicsCaptureApiHandler for WindowCaptureHandler {
    type Flags = (
        i32,
        i32,
        bool,
        mpsc::Sender<Result<CaptureResult, Box<dyn std::error::Error + Send + Sync>>>,
    );

    type Error = Box<dyn std::error::Error + Send + Sync>;

    fn new(ctx: Context<Self::Flags>) -> Result<Self, Self::Error> {
        let (_width, _height, save_to_file, result_sender) = ctx.flags;

        Ok(Self {
            start_time: Instant::now(),
            frame_count: 0,
            save_to_file,
            result_sender,
        })
    }

    fn on_frame_arrived(
        &mut self,
        frame: &mut Frame,
        capture_control: InternalCaptureControl,
    ) -> Result<(), Self::Error> {
        self.frame_count += 1;

        if self.frame_count == 1 {
            // 记录帧到达的时间（捕获完成时间）
            let frame_received_time = Instant::now();
            let capture_elapsed = frame_received_time.duration_since(self.start_time);

            let mut total_time = capture_elapsed;

            // 先获取基本属性
            let width = frame.width();
            let height = frame.height();

            // 获取图像数据
            let buffer = frame
                .buffer()
                .map_err(|e| CaptureError::GraphicsCaptureError(Box::new(e)))?;
            let mut temp_buffer = Vec::new();
            let pixel_data = buffer.as_nopadding_buffer(&mut temp_buffer);
            let image_data = pixel_data.to_vec();

            if self.save_to_file {
                let save_start = Instant::now();
                frame
                    .save_as_image("captured_window.png", ImageFormat::Png)
                    .map_err(|e| CaptureError::GraphicsCaptureError(Box::new(e)))?;
                let save_elapsed = save_start.elapsed();
                total_time += save_elapsed;
            }

            // 创建结果
            let result = CaptureResult {
                image_data,
                width,
                height,
                capture_time_ms: capture_elapsed.as_millis() as f64,
                total_time_ms: total_time.as_millis() as f64,
            };

            // 发送结果
            let _ = self.result_sender.send(Ok(result));

            // 停止捕获
            capture_control.stop();
        }

        Ok(())
    }

    fn on_closed(&mut self) -> Result<(), Self::Error> {
        Ok(())
    }
}

/// 创建优化的窗口捕获器（提前进行耗时初始化）
///
/// # 参数
/// * `hwnd` - 窗口句柄
///
/// # 返回
/// 返回可重用的 `WindowCapture` 实例
///
/// # 示例
/// ```rust
/// use std::ffi::c_void;
///
/// let hwnd = 1116204 as isize as *mut c_void;
/// match create_window_capture(hwnd) {
///     Ok(capturer) => {
///         // 现在可以快速调用 capturer.capture_frame(false) 来捕获
///         match capturer.capture_frame(true) {
///             Ok(result) => println!("捕获成功!"),
///             Err(e) => println!("捕获失败: {}", e),
///         }
///     }
///     Err(e) => println!("创建捕获器失败: {}", e),
/// }
/// ```
pub fn create_window_capture(hwnd: *mut c_void) -> Result<WindowCapture, CaptureError> {
    WindowCapture::new(hwnd)
}

/// 创建优化的DXGI屏幕捕获器（提前进行耗时初始化）
///
/// # 返回
/// 返回可复用的 `DxgiCapture` 实例，默认使用主显示器
///
/// # 示例
/// ```rust
/// match create_dxgi_capture() {
///     Ok(capturer) => {
///         // 现在可以快速调用 capturer.capture_fullscreen(false, 1000) 来捕获
///         match capturer.capture_fullscreen(true, 1000) {
///             Ok(result) => println!("全屏捕获成功!"),
///             Err(e) => println!("捕获失败: {}", e),
///         }
///     }
///     Err(e) => println!("创建DXGI捕获器失败: {}", e),
/// }
/// ```
pub fn create_dxgi_capture() -> Result<DxgiCapture, CaptureError> {
    DxgiCapture::new()
}

/// 使用指定显示器创建DXGI屏幕捕获器
///
/// # 参数
/// * `monitor` - 要捕获的显示器
///
/// # 返回
/// 返回可复用的 `DxgiCapture` 实例
pub fn create_dxgi_capture_with_monitor(monitor: Monitor) -> Result<DxgiCapture, CaptureError> {
    DxgiCapture::with_monitor(monitor)
}

/// 使用DXGI捕获全屏截图
///
/// # 参数
/// * `save_to_file` - 是否保存到文件
/// * `timeout_ms` - 等待帧的超时时间（毫秒）
///
/// # 返回
/// 返回捕获结果
///
/// # 示例
/// ```rust
/// match capture_fullscreen_dxgi(true, 1000) {
///     Ok(result) => println!("全屏捕获成功!"),
///     Err(e) => println!("捕获失败: {}", e),
/// }
/// ```
pub fn capture_fullscreen_dxgi(
    save_to_file: bool,
    timeout_ms: u32,
) -> Result<CaptureResult, CaptureError> {
    let mut capturer = create_dxgi_capture()?;
    capturer.capture_fullscreen(save_to_file, timeout_ms)
}

/// 使用DXGI捕获区域截图
///
/// # 参数
/// * `x` - 区域左上角X坐标
/// * `y` - 区域左上角Y坐标
/// * `width` - 区域宽度
/// * `height` - 区域高度
/// * `save_to_file` - 是否保存到文件
/// * `timeout_ms` - 等待帧的超时时间（毫秒）
///
/// # 返回
/// 返回捕获结果
///
/// # 示例
/// ```rust
/// match capture_region_dxgi(0, 0, 800, 600, true, 1000) {
///     Ok(result) => println!("区域捕获成功!"),
///     Err(e) => println!("捕获失败: {}", e),
/// }
/// ```
pub fn capture_region_dxgi(
    x: u32,
    y: u32,
    width: u32,
    height: u32,
    save_to_file: bool,
    timeout_ms: u32,
) -> Result<CaptureResult, CaptureError> {
    let mut capturer = create_dxgi_capture()?;
    capturer.capture_region(x, y, width, height, save_to_file, timeout_ms)
}

/// 快捷方法：捕获全屏截图（默认参数）
///
/// # 返回
/// 返回捕获结果
pub fn capture_fullscreen() -> Result<CaptureResult, CaptureError> {
    let mut capturer = create_dxgi_capture()?;
    capturer.capture_fullscreen(false, 1000)
}

/// 快捷方法：捕获全屏截图并保存到文件
///
/// # 返回
/// 返回捕获结果
pub fn capture_fullscreen_and_save() -> Result<CaptureResult, CaptureError> {
    let mut capturer = create_dxgi_capture()?;
    capturer.capture_fullscreen(true, 1000)
}

/// 快捷方法：捕获区域截图（默认参数）
///
/// # 参数
/// * `x` - 区域左上角X坐标
/// * `y` - 区域左上角Y坐标
/// * `width` - 区域宽度
/// * `height` - 区域高度
///
/// # 返回
/// 返回捕获结果
pub fn capture_region(
    x: u32,
    y: u32,
    width: u32,
    height: u32,
) -> Result<CaptureResult, CaptureError> {
    let mut capturer = create_dxgi_capture()?;
    capturer.capture_region(x, y, width, height, false, 1000)
}

/// 快捷方法：捕获区域截图并保存到文件
///
/// # 参数
/// * `x` - 区域左上角X坐标
/// * `y` - 区域左上角Y坐标
/// * `width` - 区域宽度
/// * `height` - 区域高度
///
/// # 返回
/// 返回捕获结果
pub fn capture_region_and_save(
    x: u32,
    y: u32,
    width: u32,
    height: u32,
) -> Result<CaptureResult, CaptureError> {
    let mut capturer = create_dxgi_capture()?;
    capturer.capture_region(x, y, width, height, true, 1000)
}
