#![feature(abi_x86_interrupt)]
#![no_std]
#![no_main]

use core::panic::PanicInfo;

mod vga_buffer;
pub mod gdt;
pub mod idt;

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    println!("Start systemu");
    gdt::init();
    idt::init();
    
    // 1. Inicjalizacja przesuniętych PIC
    unsafe { idt::PICS.lock().initialize() };
    
    // 2. Włączenie flagi STI (Set Interrupt Flag) w procesorze
    // To mówi CPU: "Od teraz możesz przyjmować sygnały z zewnątrz!"
    x86_64::instructions::interrupts::enable();

    println!("Sprzet gotowy! Poklikaj w klawiature...");
    
    loop {}
}
#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    println!("{}", _info);
    loop {}
}