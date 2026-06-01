mod monitor;
mod pipe;

use crate::monitor::{get_primary_monitor, set_display_mode, set_resolution_and_refresh, DisplayMode};
use crate::pipe::{try_close, wait};
use clap::Parser;
use parsec_vdd_rust::{close_device_handle, open_device_handle, vdd_add_and_identify_display, vdd_remove_display, vdd_update, VDD_ADAPTER_GUID};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

struct HandleWrapper(windows::Win32::Foundation::HANDLE);
unsafe impl Send for HandleWrapper {}
unsafe impl Sync for HandleWrapper {}

#[derive(Parser, Debug)]
#[command(name = "vdd-switcher-rs", about = "VDD Switcher")]
struct Args {
    /// 开启调试模式（显示控制台窗口）
    #[arg(short = 'd', long = "debug", default_value_t = false)]
    debug: bool,

    /// 宽度
    #[arg(short = 'x', long = "width")]
    width: u32,

    /// 高度
    #[arg(short = 'y', long = "height")]
    height: u32,

    /// 刷新率
    #[arg(short = 'f', long = "fps")]
    fps: u32,
}

fn hide_console_window() {
    unsafe {
        let hwnd = windows::Win32::System::Console::GetConsoleWindow();
        if !hwnd.is_invalid() {
            let _ = windows::Win32::UI::WindowsAndMessaging::ShowWindow(hwnd, windows::Win32::UI::WindowsAndMessaging::SHOW_WINDOW_CMD(0)); // SW_HIDE = 0
        }
    }
}

fn main() {
    if try_close() {
        std::process::exit(0);
    }

    let args = Args::parse();

    if !args.debug {
        hide_console_window();
    }

    let vdd = match open_device_handle(&VDD_ADAPTER_GUID) {
        Some(handle) => handle,
        None => {
            eprintln!("Failed to get VDD handle, please make sure you have installed VDD: https://github.com/nomi-san/parsec-vdd");
            std::process::exit(1);
        }
    };

    let primary_monitor = match get_primary_monitor() {
        Some(monitor) => monitor,
        None => {
            eprintln!("Failed to get primary monitor");
            std::process::exit(1);
        }
    };

    println!("Creating virtual monitor: Width={}, Height={}, RefreshRate={}, BitsPerPixel=32", args.width, args.height, args.fps);

    let running = Arc::new(Mutex::new(true));
    let running_clone = Arc::clone(&running);

    let vdd_wrapper = Arc::new(HandleWrapper(vdd));
    let vdd_for_thread = Arc::clone(&vdd_wrapper);
    let updater = thread::spawn(move || {
        while *running_clone.lock().unwrap() {
            if let Err(err) = vdd_update(vdd_for_thread.0) {
                eprintln!("Error updating vdd: {err:?}");
            }
            thread::sleep(Duration::from_millis(100));
        }
    });

    match vdd_add_and_identify_display(vdd_wrapper.0) {
        Ok((index, display)) => {
            let virtual_monitor = display.device_name;
            thread::sleep(Duration::from_secs(1));
            // process
            if !set_display_mode(&primary_monitor, &virtual_monitor, DisplayMode::OnlySecond) {
                eprintln!("set_display_mode failed");
            } else {
                thread::sleep(Duration::from_secs(1));
                if !set_resolution_and_refresh(&virtual_monitor, args.width, args.height, args.fps) {
                    eprintln!("Set resolution and refresh rate failed");
                } else {
                    wait();
                }
                set_display_mode(&primary_monitor, &virtual_monitor, DisplayMode::OnlyFirst);
            }
            // end
            thread::sleep(Duration::from_secs(1));
            if let Err(err) = vdd_remove_display(vdd_wrapper.0, index) {
                eprintln!("Error removing display: {err:?}");
            }
            *running.lock().unwrap() = false;
        },
        Err(e) => {
            eprintln!("Add virtual monitor failed: {}", e);
            *running.lock().unwrap() = false;
        }
    }

    if updater.join().is_err() {
        eprintln!("Failed to join updater thread");
    }

    close_device_handle(vdd_wrapper.0);
}