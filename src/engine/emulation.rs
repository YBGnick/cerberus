use unicorn_engine::{Arch, Mode, Unicorn};

pub fn emulate_and_unpack(malware: &[u8]) -> Result<()> {
    let mut unicorn = match Unicorn::new(Arch::X86, Mode::MODE_32) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("failed to emulate file: {}", e);
            return Error(e);
        }
    };

    let base_address = 0x1000000;
    unicorn
        .mem_map(base_address, 2 * 1024 * 1024, Permission::ALL)
        .expect("failed to create memory map");
    unicorn
        .mem_write(base_address, malware)
        .expect("failed to write malware bytes");

    unicorn
        .add_code_hook(
            base_address,
            base_address + malware.len() as u64,
            |uc, address, size| uc.emu_stop().unwrap(),
        )
        .unwrap();

    let result = unicorn.emu_start(
        base_address,
        base_address + malware_bytes.len() as u64,
        0,
        0,
    );

    match result {
        Ok(_) => println!("Emulation finished cleanly."),
        Err(e) => println!("Emulation stopped/crashed: {:?}", e),
    }

    let unpacked_memory = match unicorn.mem_read_as_vec(base_address, malware.length()) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("failed to emulate file: {}", e);
            return Error(e);
        }
    };

    todo!("Change unwrap to expect or match statements");
    Ok(())
}
