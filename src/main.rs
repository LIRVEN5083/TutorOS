#![no_std] // Сразу на корню отрезаем библиотеки Раст
#![no_main] // И сразу выкидываем основную функцию main
// Позволяет делать свой запускатор тестов
#![feature(custom_test_frameworks)]
// Указываем что все тесты передавать в функцию test_runner
#![test_runner(crate::test_runner)]
//Главная функция обертка для обработки тестов
#![reexport_test_harness_main = "test_main"]

use core::panic::PanicInfo;
mod vga_buffer;
mod serial;

pub trait Testable {
    fn run(&self) -> ();
}

// Реализация трейта что-бы в функциях для тестов не писать по сто раз одно и тоже
impl<T> Testable for T
where
    T: Fn(),
{
    fn run(&self) {
        serial_print!("{}...\t", core::any::type_name::<T>());
        self();
        serial_println!("[ok]");
    }
}

// Простейший enum в котором записанна обработка ошибок
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum QemuExitCode {
    Success = 0x10,
    Failed = 0x11,
}

// Просто когда делаем тесты для Kernel мы возвращаем в порт по адрессу данные о выполнении тестов
// Ну типо если гамно в тестах произошло, значит плохо а если тесты ок значит и ОС можно запускать
// Порт если что стоит четко на 0xf4
pub fn exit_qemu(exit_code: QemuExitCode) {
    use x86_64::instructions::port::Port;

    unsafe {
        let mut port = Port::new(0xf4);
        port.write(exit_code as u32);
    }
}

// Нам нужна базовая реализация тестов в раст
#[cfg(test)]
pub fn test_runner(tests: &[&dyn Testable]) { // new
    serial_println!("Running {} tests", tests.len());
    for test in tests {
        test.run(); // new
    }
    exit_qemu(QemuExitCode::Success);
}

// Тривиальная тест функция
#[test_case]
fn trivial_assertion() {
    // Если два числа не равно, то будет panic!
    assert_eq!(1, 1);
}

// Короче по базе Раст и другие ЯП хеширует название функции в бинарнике по типу 434BV_start89
// для поддержки перегрузки функций и других фишек ЯП, но нам для чистого бинарника нужно чистое название функции
#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    println!("Hello World{}", "!");

    #[cfg(test)]
    test_main();

    loop {}
}

/// А и раст как "безопастный ЯП" требует в бинарнике обьявление функцию Panic для прекращения кода
/// в случае ошибки
#[cfg(not(test))] // Если запускаем ядро то у нас этот вариант panic! c выводом в VGA
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    println!("{}", info);
    loop {}
}

#[cfg(test)]
#[panic_handler] // Если запускаем тесты то у нас этот вариант panic! с выводом через UART
fn panic(info: &PanicInfo) -> ! {
    serial_println!("[failed]\n");
    serial_println!("Error: {}\n", info);
    exit_qemu(QemuExitCode::Failed);
    loop {}
}