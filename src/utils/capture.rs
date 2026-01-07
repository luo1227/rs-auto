/*!
# 屏幕捕获模块

该模块提供了Windows平台下的屏幕和窗口捕获功能，
支持全屏截图、区域截图和窗口截图，并可以将结果保存为PNG图像文件。

## 主要功能

- `capture_screen()` - 捕获屏幕截图（支持全屏或指定区域）
- `capture_window()` - 捕获指定窗口的截图
- `save_image()` - 将图像数据保存为文件（支持多种格式）
- `take_screenshot()` - 截取屏幕并保存到文件
- `take_window_screenshot()` - 截取窗口并保存到文件

## 使用示例

```rust
use auto_rs::utils::capture::{capture_screen, save_image, take_screenshot, CaptureFormat};

// 捕获全屏
let (pixels, width, height) = capture_screen(None)?;

// 捕获指定区域 (x: 100, y: 100, width: 800, height: 600)
let region = Some(CaptureRegion { x: 100, y: 100, width: 800, height: 600 });
let (pixels, width, height) = capture_screen(region)?;

// 保存图像数据为PNG格式
save_image(&pixels, width, height, CaptureFormat::Png, None)?;

// 保存为JPEG格式到自定义路径
save_image(&pixels, width, height, CaptureFormat::Jpeg, Some("my_image.jpg".to_string()))?;

// 直接截取并保存（自动生成UUID文件名）
let path = take_screenshot(None, CaptureFormat::Png, None)?;
```
*/

use image::{ImageBuffer, Rgba};
use std::fs;
use std::path::Path;
use uuid::Uuid;

/// 截图区域结构体，用于定义屏幕截图的区域范围
///
/// 该结构体定义了截图区域的左上角坐标和尺寸信息
#[derive(Debug, Clone, Copy)]
pub struct CaptureRegion {
    /// 区域左上角的x坐标（像素）
    pub x: i32,
    /// 区域左上角的y坐标（像素）
    pub y: i32,
    /// 区域宽度（像素）
    pub width: i32,
    /// 区域高度（像素）
    pub height: i32,
}

/// 图像保存格式枚举
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaptureFormat {
    /// PNG格式（默认，无损压缩）
    Png,
    /// JPEG格式（有损压缩，文件较小）
    Jpeg,
    /// BMP格式（无压缩，文件较大）
    Bmp,
    /// TIFF格式（无损压缩，支持多页）
    Tiff,
    /// WebP格式（现代格式，支持有损和无损）
    WebP,
}

impl CaptureFormat {
    /// 获取文件扩展名
    fn extension(&self) -> &'static str {
        match self {
            CaptureFormat::Png => "png",
            CaptureFormat::Jpeg => "jpg",
            CaptureFormat::Bmp => "bmp",
            CaptureFormat::Tiff => "tiff",
            CaptureFormat::WebP => "webp",
        }
    }

    /// 转换为image crate的ImageFormat
    fn to_image_format(&self) -> image::ImageFormat {
        match self {
            CaptureFormat::Png => image::ImageFormat::Png,
            CaptureFormat::Jpeg => image::ImageFormat::Jpeg,
            CaptureFormat::Bmp => image::ImageFormat::Bmp,
            CaptureFormat::Tiff => image::ImageFormat::Tiff,
            CaptureFormat::WebP => image::ImageFormat::WebP,
        }
    }
}

impl Default for CaptureFormat {
    fn default() -> Self {
        CaptureFormat::Png
    }
}
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BitBlt, CreateCompatibleBitmap, CreateCompatibleDC,
    DIB_RGB_COLORS, DeleteDC, DeleteObject, GetDC, GetDIBits, HDC, ReleaseDC, SRCCOPY,
    SelectObject,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetDesktopWindow, GetSystemMetrics, GetWindowRect, SM_CXSCREEN, SM_CYSCREEN,
};

// 声明PrintWindow函数 - Windows API用于捕获窗口内容
#[link(name = "user32")]
unsafe extern "system" {
    /// PrintWindow函数 - 将窗口的可视区域复制到位图中
    ///
    /// # 参数
    /// * `hwnd` - 要捕获的窗口句柄
    /// * `hdcblt` - 目标设备上下文的句柄
    /// * `nflags` - 绘制选项标志
    ///
    /// # 返回值
    /// 如果函数成功，则返回非零值；如果失败，则返回零
    fn PrintWindow(hwnd: HWND, hdcblt: HDC, nflags: u32) -> i32;
}

/// PrintWindow的标志常量 - 请求完全渲染内容
const PW_RENDERFULLCONTENT: u32 = 2;

/// 保存图像数据到文件
///
/// 将捕获的图像数据保存为指定格式的图像文件。
///
/// # 参数
/// * `pixels` - RGBA格式的像素数据向量
/// * `width` - 图像宽度（像素）
/// * `height` - 图像高度（像素）
/// * `format` - 图像保存格式，默认为PNG
/// * `path` - 保存路径，如果为None则使用默认路径"imgs/{uuid}.{ext}"
///
/// # 返回值
/// 成功时返回保存的文件路径，失败时返回错误
///
/// # 错误
/// - 当创建图像缓冲区失败时返回错误
/// - 当创建目录失败时返回错误
/// - 当保存图像失败时返回错误
///
/// # 示例
/// ```rust
/// // 保存图像数据为PNG格式
/// let (pixels, width, height) = capture_screen(None)?;
/// save_image(&pixels, width, height, CaptureFormat::Png, None)?;
///
/// // 保存为自定义路径
/// save_image(&pixels, width, height, CaptureFormat::Jpeg, Some("my_image.jpg".to_string()))?;
/// ```
pub fn save_image(
    pixels: &[u8],
    width: u32,
    height: u32,
    format: CaptureFormat,
    path: Option<String>,
) -> Result<String, Box<dyn std::error::Error>> {
    // 创建图像缓冲区
    let img: ImageBuffer<Rgba<u8>, &[u8]> =
        ImageBuffer::from_raw(width, height, pixels).ok_or("Failed to create image buffer")?;

    // 确定保存路径
    let filepath = if let Some(path) = path {
        Path::new(&path).to_path_buf()
    } else {
        // 创建imgs目录
        fs::create_dir_all("imgs")?;
        // 生成UUID文件名
        let filename = format!("{}.{}", Uuid::new_v4(), format.extension());
        Path::new("imgs").join(filename)
    };

    // 确保父目录存在
    if let Some(parent) = filepath.parent() {
        fs::create_dir_all(parent)?;
    }

    // 保存图像
    img.save_with_format(&filepath, format.to_image_format())?;

    // 返回保存的文件路径
    Ok(filepath.to_string_lossy().to_string())
}

/// 捕获屏幕截图
///
/// 使用Windows GDI API捕获屏幕内容，支持全屏或指定区域截图。
/// 返回的像素数据格式为RGBA，每个像素4字节，按行优先顺序排列。
///
/// # 参数
/// * `region` - 可选的截图区域。如果为None，则捕获整个屏幕；
///             如果提供，则只捕获指定区域
///
/// # 返回值
/// 返回包含像素数据、图像宽度和高度的元组：`(pixels, width, height)`
/// - `pixels`: RGBA格式的像素数据向量
/// - `width`: 图像宽度（像素）
/// - `height`: 图像高度（像素）
///
/// # 错误
/// 当GDI操作失败时返回错误
///
/// # 示例
/// ```rust
/// // 捕获全屏
/// let (pixels, width, height) = capture_screen(None)?;
///
/// // 捕获指定区域
/// let region = CaptureRegion { x: 100, y: 100, width: 800, height: 600 };
/// let (pixels, width, height) = capture_screen(Some(region))?;
/// ```
pub fn capture_screen(
    region: Option<CaptureRegion>,
) -> Result<(Vec<u8>, u32, u32), Box<dyn std::error::Error>> {
    unsafe {
        // 获取屏幕尺寸
        let screen_width = GetSystemMetrics(SM_CXSCREEN);
        let screen_height = GetSystemMetrics(SM_CYSCREEN);

        // 确定捕获区域的坐标和尺寸
        let (x, y, width, height) = if let Some(r) = region {
            (r.x, r.y, r.width, r.height)
        } else {
            (0, 0, screen_width, screen_height)
        };

        // 获取桌面窗口句柄
        let hwnd_desktop = GetDesktopWindow();
        // 获取桌面设备上下文
        let hdc_screen = GetDC(Some(hwnd_desktop));
        // 创建兼容的内存设备上下文
        let hdc_mem = CreateCompatibleDC(Some(hdc_screen));
        // 创建兼容的位图
        let hbitmap = CreateCompatibleBitmap(hdc_screen, width, height);
        // 选择位图到内存DC中
        let old_obj = SelectObject(hdc_mem, hbitmap.into());

        // 执行位块传输，将屏幕内容复制到位图中
        BitBlt(
            hdc_mem,
            0,                // 目标x坐标
            0,                // 目标y坐标
            width,            // 宽度
            height,           // 高度
            Some(hdc_screen), // 源设备上下文
            x,                // 源x坐标
            y,                // 源y坐标
            SRCCOPY,          // 复制操作
        )?;

        // 设置位图信息结构，用于获取位图数据
        let mut bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32, // 结构体大小
                biWidth: width,                                         // 位图宽度
                biHeight: -height,              // 位图高度（负值表示从上到下）
                biPlanes: 1,                    // 颜色平面数
                biBitCount: 32,                 // 每像素位数（RGBA）
                biCompression: BI_RGB.0 as u32, // 压缩类型（无压缩）
                biSizeImage: 0,                 // 图像大小（可为0）
                biXPelsPerMeter: 0,             // 水平分辨率
                biYPelsPerMeter: 0,             // 垂直分辨率
                biClrUsed: 0,                   // 使用的颜色数
                biClrImportant: 0,              // 重要颜色数
            },
            bmiColors: [Default::default(); 1], // 颜色表（RGBA不需要）
        };

        // 创建像素数据缓冲区
        let mut pixels = vec![0u8; (width * height * 4) as usize];

        // 从位图获取像素数据
        GetDIBits(
            hdc_mem,                             // 内存设备上下文
            hbitmap,                             // 位图句柄
            0,                                   // 起始扫描线
            height as u32,                       // 扫描线数量
            Some(pixels.as_mut_ptr() as *mut _), // 像素数据缓冲区
            &mut bmi,                            // 位图信息
            DIB_RGB_COLORS,                      // 颜色格式
        );

        // 清理资源
        SelectObject(hdc_mem, old_obj); // 恢复原来的对象
        let _ = DeleteObject(hbitmap.into()); // 删除位图
        let _ = DeleteDC(hdc_mem); // 删除内存DC
        ReleaseDC(Some(hwnd_desktop), hdc_screen); // 释放桌面DC

        // 转换颜色格式：BGRA -> RGBA（Windows默认是BGRA）
        for i in (0..pixels.len()).step_by(4) {
            pixels.swap(i, i + 2); // 交换B和R通道
        }

        Ok((pixels, width as u32, height as u32))
    }
}

/// 捕获指定窗口的截图
///
/// 使用Windows PrintWindow API捕获指定窗口的内容，包括窗口边框。
/// 该函数会尝试使用PrintWindow API，如果失败则使用备用的BitBlt方法。
///
/// # 参数
/// * `hwnd` - 窗口句柄（isize类型，对应Windows的HWND）
///
/// # 返回值
/// 返回包含像素数据、图像宽度和高度的元组：`(pixels, width, height)`
/// - `pixels`: RGBA格式的像素数据向量
/// - `width`: 图像宽度（像素）
/// - `height`: 图像高度（像素）
///
/// # 错误
/// - 当窗口句柄无效时返回错误
/// - 当窗口尺寸无效时返回错误
/// - 当GDI操作失败时返回错误
///
/// # 示例
/// ```rust
/// // 捕获窗口句柄为123的窗口
/// let (pixels, width, height) = capture_window(123)?;
/// ```
pub fn capture_window(hwnd: isize) -> Result<(Vec<u8>, u32, u32), Box<dyn std::error::Error>> {
    unsafe {
        let hwnd = HWND(hwnd as *mut std::ffi::c_void);

        // 获取窗口矩形（包含边框）
        let mut window_rect: RECT = Default::default();
        GetWindowRect(hwnd, &mut window_rect)?;

        let width = window_rect.right - window_rect.left;
        let height = window_rect.bottom - window_rect.top;

        if width <= 0 || height <= 0 {
            return Err("Invalid window size".into());
        }

        // 使用桌面 DC 创建兼容位图
        let hwnd_desktop = GetDesktopWindow();
        let hdc_screen = GetDC(Some(hwnd_desktop));
        let hdc_mem = CreateCompatibleDC(Some(hdc_screen));
        let hbitmap = CreateCompatibleBitmap(hdc_screen, width, height);
        let old_obj = SelectObject(hdc_mem, hbitmap.into());

        // 尝试使用 PrintWindow，带 PW_RENDERFULLCONTENT 标志
        let result = PrintWindow(hwnd, hdc_mem, PW_RENDERFULLCONTENT);

        // 如果失败，尝试不带标志
        if result == 0 {
            PrintWindow(hwnd, hdc_mem, 0);
        }

        // 添加短暂延迟以确保渲染完成
        std::thread::sleep(std::time::Duration::from_millis(50));

        let mut bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: width,
                biHeight: -height,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0 as u32,
                biSizeImage: 0,
                biXPelsPerMeter: 0,
                biYPelsPerMeter: 0,
                biClrUsed: 0,
                biClrImportant: 0,
            },
            bmiColors: [Default::default(); 1],
        };

        let mut pixels = vec![0u8; (width * height * 4) as usize];
        let lines_copied = GetDIBits(
            hdc_mem,
            hbitmap,
            0,
            height as u32,
            Some(pixels.as_mut_ptr() as *mut _),
            &mut bmi,
            DIB_RGB_COLORS,
        );

        SelectObject(hdc_mem, old_obj);
        let _ = DeleteObject(hbitmap.into());
        let _ = DeleteDC(hdc_mem);
        ReleaseDC(Some(hwnd_desktop), hdc_screen);

        if lines_copied == 0 {
            return Err("Failed to copy bitmap data".into());
        }

        for i in (0..pixels.len()).step_by(4) {
            pixels.swap(i, i + 2);
        }

        Ok((pixels, width as u32, height as u32))
    }
}

/// 截取屏幕截图并保存为图像文件
///
/// 捕获屏幕内容并保存为指定格式的图像文件。会自动创建imgs目录。
///
/// # 参数
/// * `region` - 可选的截图区域，格式为(left, top, right, bottom)
///             如果为None，则截取整个屏幕
/// * `format` - 图像保存格式，默认为PNG
/// * `path` - 可选的保存路径，如果为None则使用默认路径"imgs/{uuid}.{ext}"
///
/// # 返回值
/// 成功时返回保存的文件路径，失败时返回错误
///
/// # 错误
/// - 当截图失败时返回错误
/// - 当保存图像失败时返回错误
///
/// # 示例
/// ```rust
/// // 截取全屏并保存为默认PNG格式
/// let path = take_screenshot(None, CaptureFormat::Png, None)?;
///
/// // 截取指定区域并保存为JPEG格式
/// let path = take_screenshot(Some((100, 100, 500, 400)), CaptureFormat::Jpeg, Some("my_capture.jpg".to_string()))?;
/// ```
pub fn take_screenshot(
    region: Option<(i32, i32, i32, i32)>,
    format: CaptureFormat,
    path: Option<String>,
) -> Result<String, Box<dyn std::error::Error>> {
    let capture_region = region.map(|(left, top, right, bottom)| CaptureRegion {
        x: left,
        y: top,
        width: right - left,
        height: bottom - top,
    });

    let (pixels, width, height) = capture_screen(capture_region)?;
    save_image(&pixels, width, height, format, path)
}

/// 截取指定窗口的截图并保存为图像文件
///
/// 捕获指定窗口的内容并保存为指定格式的图像文件。会自动创建imgs目录。
///
/// # 参数
/// * `hwnd` - 窗口句柄（isize类型，对应Windows的HWND）
/// * `format` - 图像保存格式，默认为PNG
/// * `path` - 可选的保存路径，如果为None则使用默认路径"imgs/{uuid}.{ext}"
///
/// # 返回值
/// 成功时返回保存的文件路径，失败时返回错误
///
/// # 错误
/// - 当窗口句柄无效时返回错误
/// - 当窗口捕获失败时返回错误
/// - 当保存图像失败时返回错误
///
/// # 示例
/// ```rust
/// // 截取窗口并保存为默认PNG格式
/// let path = take_window_screenshot(123, CaptureFormat::Png, None)?;
///
/// // 截取窗口并保存为自定义路径的JPEG格式
/// let path = take_window_screenshot(123, CaptureFormat::Jpeg, Some("my_window.jpg".to_string()))?;
/// ```
pub fn take_window_screenshot(
    hwnd: isize,
    format: CaptureFormat,
    path: Option<String>,
) -> Result<String, Box<dyn std::error::Error>> {
    let (pixels, width, height) = capture_window(hwnd)?;
    save_image(&pixels, width, height, format, path)
}
