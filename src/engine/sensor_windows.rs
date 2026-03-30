use windows::Win32::Foundation::*;
use windows::Win32::System::Diagnostics::Debug::*;
use windows::Win32::System::Memory::*;
use windows::Win32::System::Threading::*;

pub fn start_sensor(event_sender: std::sync::mpsc::Sender<NormalizedEvent>) {}

pub fn scan_rwx_windows(pid: u32) -> Vec<usize> {
    let mut rwx_addresses = Vec::new();

    unsafe {
        let process_handle = OpenProcess(PROCESS_QUERY_INFORMATION | PROCESS_VM_READ, false, pid)
            .unwrap_or(HANDLE::default());

        if process_handle.is_invalid() {
            return rwx_addresses;
        }

        let mut address: usize = 0;
        let mut mem_info = MEMORY_BASIC_INFORMATION::default();

        while VirtualQueryEx(
            process_handle,
            Some(address as *const _),
            &mut mem_info,
            std::mem::size_of::<MEMORY_BASIC_INFORMATION>(),
        ) != 0
        {
            if mem_info.Protect == PAGE_EXECUTE_READWRITE && mem_info.State == MEM_COMMIT {
                rwx_addresses.push(mem_info.BaseAddress as usize);
            }

            address = mem_info.BaseAddress as usize + mem_info.RegionSize;
        }

        CloseHandle(process_handle);
    }
    rwx_addresses
}
