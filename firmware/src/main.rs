#![no_std]
#![no_main]
#![feature(abi_avr_interrupt)] // Experimental avr_device.

use avr_device::asm::delay_cycles;


// Our panic handler. It hangs forever.
// In a real world use-case, this can be used to put the device into a
// fail-state mode (shutting off motors, power, ...)
#[cfg(not(doc))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    // disable interrupts - firmware has panicked so no ISRs should continue running
    // avr_device::interrupt::disable();

    // get the peripherals so we can access serial and the LED.
    //
    // SAFETY: Because main() already has references to the peripherals this is an unsafe
    // operation - but because no other code can run after the panic handler was called,
    // we know it is okay.
    // Only use if you need IO:
    // let io: avr_device::attiny3217::Peripherals = unsafe { avr_device::attiny3217::Peripherals::steal() };

    loop {
        delay_cycles(1_000_000);    
    }
}


#[avr_device::entry]
fn main() -> ! {
    let io = avr_device::attiny3217::Peripherals::take().unwrap();

    let portc = &io.PORTC;

    portc.dirset().write(|w| w.pc0().bit(true));

    loop {
        portc.outset().write(|w| w.pc0().set_bit());
        delay_cycles(1_000_000);
        portc.outclr().write(|w| w.pc0().set_bit());
        delay_cycles(2_000_000);
    }
}
