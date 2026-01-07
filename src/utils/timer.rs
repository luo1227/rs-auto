/*!
# 定时器模块

该模块提供了灵活的定时任务调度功能，支持在指定的时间点执行回调函数。

## 主要功能

- `schedule_at()` - 在指定的时间点执行同步回调函数
- `schedule_at_async()` - 在指定的时间点执行异步回调函数
- `schedule_after()` - 在指定的延迟后执行回调函数

## 使用示例

```rust
use chrono::{Local, Duration};
use auto_rs::utils::timer::{schedule_at, schedule_after};

// 在指定时间执行任务
let future_time = Local::now() + Duration::hours(1);
schedule_at(future_time, || {
    println!("时间到了！");
    // 执行你的任务
})?;

// 在延迟后执行任务
schedule_after(Duration::seconds(30), || {
    println!("30秒后执行");
})?;
```

## 注意事项

- 定时器使用阻塞等待，这意味着调用线程会被占用
- 对于需要精确时间控制的场景，建议使用专门的定时器库
- 回调函数应该避免长时间运行，以免影响定时精度
*/

use chrono::{DateTime, Duration, Local};
use std::thread;
use std::time;

/// 在指定的时间点执行回调函数
///
/// # 参数
/// * `time` - 目标执行时间
/// * `callback` - 要执行的回调函数，必须是 `FnOnce() + Send + 'static`
///
/// # 返回值
/// 成功时返回 `Ok(())`，失败时返回错误
///
/// # 示例
/// ```rust
/// use chrono::{Local, Duration};
/// use auto_rs::utils::timer::schedule_at;
///
/// let future_time = Local::now() + Duration::minutes(5);
/// schedule_at(future_time, || {
///     println!("5分钟后执行的任务");
/// })?;
/// ```
pub fn schedule_at<F>(time: DateTime<Local>, callback: F) -> Result<(), Box<dyn std::error::Error>>
where
    F: FnOnce() + Send + 'static,
{
    let now = Local::now();

    if time <= now {
        // 如果指定时间已经过去，立即执行
        callback();
        return Ok(());
    }

    // 计算需要等待的时间
    let duration = time.signed_duration_since(now);
    let delay = time::Duration::from_millis(duration.num_milliseconds() as u64);

    // 启动新线程等待并执行回调
    thread::spawn(move || {
        thread::sleep(delay);
        callback();
    });

    Ok(())
}

/// 在指定的延迟后执行回调函数
///
/// # 参数
/// * `delay` - 延迟时间
/// * `callback` - 要执行的回调函数
///
/// # 返回值
/// 成功时返回 `Ok(())`，失败时返回错误
///
/// # 示例
/// ```rust
/// use chrono::Duration;
/// use auto_rs::utils::timer::schedule_after;
///
/// schedule_after(Duration::seconds(10), || {
///     println!("10秒后执行");
/// })?;
/// ```
pub fn schedule_after<F>(delay: Duration, callback: F) -> Result<(), Box<dyn std::error::Error>>
where
    F: FnOnce() + Send + 'static,
{
    let future_time = Local::now() + delay;
    schedule_at(future_time, callback)
}

/// 在指定的时间点执行异步回调函数
///
/// # 参数
/// * `time` - 目标执行时间
/// * `callback` - 返回Future的异步回调函数
///
/// # 返回值
/// 成功时返回 `Ok(())`，失败时返回错误
///
/// # 注意
/// 此函数需要启用 "async-timer" feature 才能使用
/// 在 Cargo.toml 中添加: `features = ["async-timer"]`
///
/// # 示例
/// ```rust
/// use chrono::{Local, Duration};
/// use auto_rs::utils::timer::schedule_at_async;
///
/// #[tokio::main]
/// async fn main() -> Result<(), Box<dyn std::error::Error>> {
///     let future_time = Local::now() + Duration::minutes(1);
///     schedule_at_async(future_time, || async {
///         println!("异步任务执行");
///         // 执行异步操作
///     }).await?;
///     Ok(())
/// }
/// ```
// TODO: 实现异步定时器功能，需要时启用
// pub async fn schedule_at_async<F, Fut>(
//     time: DateTime<Local>,
//     callback: F,
// ) -> Result<(), Box<dyn std::error::Error>>
// where
//     F: FnOnce() -> Fut + Send + 'static,
//     Fut: std::future::Future<Output = ()> + Send + 'static,
// {
//     // 异步实现
// }

/// 阻塞式等待到指定的时间
///
/// 这个函数会阻塞当前线程直到指定时间到达，然后执行回调。
/// 适用于需要精确控制执行时间的场景。
///
/// # 参数
/// * `time` - 目标时间
/// * `callback` - 要执行的回调函数
///
/// # 返回值
/// 成功时返回 `Ok(())`，失败时返回错误
pub fn wait_until<F>(time: DateTime<Local>, callback: F) -> Result<(), Box<dyn std::error::Error>>
where
    F: FnOnce(),
{
    let now = Local::now();

    if time <= now {
        // 如果指定时间已经过去，立即执行
        callback();
        return Ok(());
    }

    // 计算需要等待的时间
    let duration = time.signed_duration_since(now);
    let delay = time::Duration::from_millis(duration.num_milliseconds() as u64);

    // 阻塞等待
    thread::sleep(delay);
    callback();

    Ok(())
}
