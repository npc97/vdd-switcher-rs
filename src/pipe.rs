use windows::Win32::Foundation::*;
use windows::Win32::Storage::FileSystem::*;
use windows::Win32::System::Pipes::*;

const PIPE_NAME: &str = r"\\.\pipe\vdd_switcher_rs";

pub fn try_close() -> bool {
    let pipe_name: Vec<u16> = PIPE_NAME.encode_utf16().chain(Some(0)).collect();

    unsafe {
        let handle = CreateFileW(
            windows::core::PCWSTR(pipe_name.as_ptr()),
            FILE_GENERIC_WRITE.0,
            FILE_SHARE_NONE,
            None,
            OPEN_EXISTING,
            FILE_ATTRIBUTE_NORMAL,
            None,
        );

        match handle {
            Ok(h) => {
                // send signal
                let buf = [1u8];
                let mut written = 0u32;
                let _ = WriteFile(h, Some(&buf), Some(&mut written), None);
                let _ = CloseHandle(h);
                true
            }
            Err(_) => false,
        }
    }
}

pub fn wait() {
    let pipe_name: Vec<u16> = PIPE_NAME.encode_utf16().chain(Some(0)).collect();
    unsafe {
        let handle = CreateNamedPipeW(
            windows::core::PCWSTR(pipe_name.as_ptr()),
            PIPE_ACCESS_INBOUND, // readonly
            PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT,
            1, // singleton
            0, 0,
            0,
            None,
        );

        // block until signal received
        ConnectNamedPipe(handle, None).ok();

        // received
        let mut buf = [0u8; 1];
        let mut read = 0u32;
        ReadFile(handle, Some(&mut buf), Some(&mut read), None).ok();

        let _ = CloseHandle(handle);
    }
}