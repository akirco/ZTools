use std::env;

pub fn whoami() {
    // 1. 优先处理 Windows
    if cfg!(target_os = "windows") {
        println!("操作系统: Windows");
        println!("桌面环境: Windows Shell (Explorer)");
    }
    // 2. 处理 macOS
    else if cfg!(target_os = "macos") {
        println!("操作系统: macOS");
        println!("桌面环境: Aqua / Quartz Compositor");
    }
    // 3. 处理 Linux 及其他类 Unix 系统
    else if cfg!(unix) {
        // Linux 下 DE (Desktop Environment) 和 WM (Window Manager) 通常通过环境变量获取
        let de = env::var("XDG_CURRENT_DESKTOP").unwrap_or_else(|_| "Unknown DE".to_string());
        let wm = env::var("XDG_SESSION_DESKTOP").unwrap_or_else(|_| "Unknown WM".to_string());
        let session_type =
            env::var("XDG_SESSION_TYPE").unwrap_or_else(|_| "Unknown Type".to_string());

        println!("操作系统: Linux/Unix");
        println!("桌面环境 (DE): {}", de);
        println!("会话/窗口管理器 (WM): {}", wm);
        println!("显示协议: {}", session_type);
    } else {
        println!("未知操作系统");
    }
}
