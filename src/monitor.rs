use windows::core::PCWSTR;
use windows::Win32::Graphics::Gdi::*;

pub enum DisplayMode {
    OnlyFirst,
    OnlySecond,
}

fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

pub fn get_primary_monitor() -> Option<String> {
    let mut dd = DISPLAY_DEVICEW {
        cb: size_of::<DISPLAY_DEVICEW>() as u32,
        ..Default::default()
    };

    let mut i = 0u32;
    loop {
        if !unsafe { EnumDisplayDevicesW(PCWSTR::null(), i, &mut dd, 0) }.as_bool() {
            break;
        }

        // 跳过未连接的设备
        if dd.StateFlags & DISPLAY_DEVICE_ATTACHED_TO_DESKTOP != DISPLAY_DEVICE_STATE_FLAGS(0) {
            let name = String::from_utf16_lossy(
                &dd.DeviceName[..dd.DeviceName.iter().position(|&c| c == 0).unwrap_or(32)],
            );
            let is_primary = dd.StateFlags & DISPLAY_DEVICE_PRIMARY_DEVICE != DISPLAY_DEVICE_STATE_FLAGS(0);
            let is_active = dd.StateFlags & DISPLAY_DEVICE_ACTIVE != DISPLAY_DEVICE_STATE_FLAGS(0);
            if is_primary && is_active {
                return Some(name);
            }
        }
        i += 1;
    }
    None
}

pub fn set_resolution_and_refresh(
    device_name: &str,
    width: u32,
    height: u32,
    refresh_rate: u32,
) -> bool {
    let wide = to_wide(device_name);
    let mut devmode = DEVMODEW {
        dmSize: size_of::<DEVMODEW>() as u16,
        ..Default::default()
    };

    unsafe {
        let _ = EnumDisplaySettingsW(PCWSTR(wide.as_ptr()), ENUM_CURRENT_SETTINGS, &mut devmode);
    }

    devmode.dmPelsWidth = width;
    devmode.dmPelsHeight = height;
    devmode.dmDisplayFrequency = refresh_rate;
    // 告诉系统哪些字段有效
    devmode.dmFields |= DM_PELSWIDTH | DM_PELSHEIGHT | DM_DISPLAYFREQUENCY;

    let result = unsafe {
        ChangeDisplaySettingsExW(
            PCWSTR(wide.as_ptr()),
            Some(&devmode),
            None,
            CDS_UPDATEREGISTRY, // 不加 NORESET，立即生效并写入注册表
            None,
        )
    };

    match result {
        DISP_CHANGE_SUCCESSFUL => true,
        _ => false,
    }
}

pub fn set_display_mode(monitor1: &str, monitor2: &str, mode: DisplayMode) -> bool {
    match mode {
        DisplayMode::OnlyFirst => {
            // 先启用 monitor1（确保它在 0,0）
            enable_monitor(monitor1, 0, 0);
            // 再禁用 monitor2
            disable_monitor(monitor2);
        }
        DisplayMode::OnlySecond => {
            // 先启用 monitor2（放到 0,0，使其成为唯一显示器）
            enable_monitor(monitor2, 0, 0);
            // 再禁用 monitor1
            disable_monitor(monitor1);
        }
    }

    // 批量提交所有变更
    let result = unsafe {
        ChangeDisplaySettingsExW(PCWSTR::null(), None, None, CDS_TYPE(0), None)
    };
    match result {
        DISP_CHANGE_SUCCESSFUL => true,
        _ => false,
    }
}

fn enable_monitor(device_name: &str, position_x: i32, position_y: i32) {
    let wide = to_wide(device_name);
    let mut devmode = DEVMODEW {
        dmSize: size_of::<DEVMODEW>() as u16,
        ..Default::default()
    };
    unsafe {
        let _ = EnumDisplaySettingsW(PCWSTR(wide.as_ptr()), ENUM_CURRENT_SETTINGS, &mut devmode);
        devmode.Anonymous1.Anonymous2.dmPosition.x = position_x;
        devmode.Anonymous1.Anonymous2.dmPosition.y = position_y;
    }
    devmode.dmFields |= DM_POSITION;

    unsafe {
        ChangeDisplaySettingsExW(
            PCWSTR(wide.as_ptr()),
            Some(&devmode),
            None,
            CDS_UPDATEREGISTRY | CDS_NORESET,
            None,
        );
    }
}

fn disable_monitor(device_name: &str) {
    let wide = to_wide(device_name);

    // 必须先读取当前设置，保留其他字段（尤其是 dmPosition）
    let mut devmode = DEVMODEW {
        dmSize: size_of::<DEVMODEW>() as u16,
        ..Default::default()
    };
    unsafe {
        let _ = EnumDisplaySettingsW(PCWSTR(wide.as_ptr()), ENUM_CURRENT_SETTINGS, &mut devmode);
    }

    // 宽高清零 = 禁用该显示器
    devmode.dmPelsWidth = 0;
    devmode.dmPelsHeight = 0;
    devmode.dmFields |= DM_PELSWIDTH | DM_PELSHEIGHT;

    unsafe {
        ChangeDisplaySettingsExW(
            PCWSTR(wide.as_ptr()),
            Some(&devmode),
            None,
            CDS_UPDATEREGISTRY | CDS_NORESET,
            None,
        );
    }
}