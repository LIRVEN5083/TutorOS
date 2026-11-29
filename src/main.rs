#![no_std] // Сразу на корню отрезаем библиотеки Раст
#![no_main] // И сразу выкидываем основную функцию main
// Позволяет делать свой запускатор тестов
#![feature(custom_test_frameworks)]
// Указываем что все тесты передавать в функцию test_runner
#![test_runner(tutor_os::test_runner)]
//Главная функция обертка для обработки тестов
#![reexport_test_harness_main = "test_main"]


use core::panic::PanicInfo;
use tutor_os::println;

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    println!("Hello World{}", "!");

    tutor_os::init(); // new

    // invoke a breakpoint exception
    x86_64::instructions::interrupts::int3(); // new

    // as before
    #[cfg(test)]
    test_main();

    println!("It did not crash!");
    loop {}
}

/// This function is called on panic.
#[cfg(not(test))]
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    println!("{}", info);
    loop {}
}

#[cfg(test)]
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    tutor_os::test_panic_handler(info)
}