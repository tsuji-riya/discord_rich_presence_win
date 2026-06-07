use winapi::shared::windef::HWND;
use winapi::um::winuser::{GetClassNameW, GetForegroundWindow, GetWindowTextW, IsWindowVisible};
use crate::ActiveWindowInfo;

pub fn get_active_window() -> Option<ActiveWindowInfo> {
    unsafe {
        let hwnd: HWND = GetForegroundWindow();
        if (hwnd.is_null()) {
            return None
        }

        if IsWindowVisible(hwnd) == 0 {
            return None
        }

        let mut title_buf = vec![0u16; 1024];
        let title_len = GetWindowTextW(hwnd, title_buf.as_mut_ptr(), title_buf.len() as i32);

        let title = if title_len > 0 {
            wide_to_string(&title_buf[..title_len as usize])
        } else {
            "Untitled".to_string()
        };

        let mut class_buf = vec![0u16; 256];
        let class_len = GetClassNameW(hwnd, class_buf.as_mut_ptr(), class_buf.len() as i32);
        let class_name = if class_len > 0 {
            wide_to_string(&class_buf[..class_len as usize])
        } else {
            "NoClassName".to_string()
        };

        Some(ActiveWindowInfo {
            title,
            class_name
        })
    }
}

fn wide_to_string(buf: &[u16]) -> String {
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..end])
}