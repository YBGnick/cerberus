#[cfg(target_os = "linux")]
use kvm_ioctls::{Kvm, VcpuExit};
use std::ptr::null_mut;

pub fn run_malware_in_kvm(malware_code: &[u8]) {
    let kvm = Kvm::new().expect("failed to open /dev/kvm. is virtualization enabled?");
    let vm = kvm.create_vm().expect("failed to create virtual machine");

    let mem_size = 0x100000;
    let load_addr: *mut u8 = unsafe {
        libc::mmap(
            null_mut(),
            mem_size,
            libc::PROT_READ | libc::PROT_WRITE,
            libc::MAP_ANONYMOUS | libc::MAP_SHARED | libc::MAP_NORESERVE,
            -1,
            0,
        ) as *mut u8
    };

    unsafe {
        std::ptr::copy_nonoverlapping(malware_code.as_ptr(), load_addr, malware_code.len());
    }

    let mem_region = kvm_bindings::kvm_userspace_memory_region {
        slot: 0,
        guest_phys_addr: 0x1000,
        memory_size: mem_size as u64,
        userspace_addr: load_addr as u64,
        flags: 0,
    };
    unsafe { vm.set_user_memory_region(mem_region).unwrap() }

    let mut vcpu = vm.create_vcpu(0).expect("failed to create vCPU");

    loop {
        match vcpu.run().expect("vCPU failed to run") {
            VcpuExit::Hlt => {
                println!("executable halted execution");
                break;
            }
            VcpuExit::IoOut(addr, data) => {
                println!("executable attempted I/O out on port {:#x}", addr);
                break;
            }
            VcpuExit::MmioWrite(addr, _data) => {
                println!("executable attempted memory mapped I/O at {:#x}", addr);
                break;
            }
            r => {
                println!("unhanled vm-exit: {:?}", r);
                break;
            }
        }
    }
}

