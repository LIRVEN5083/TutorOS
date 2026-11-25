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

// Нам нужна базовая реализация тестов в раст
#[cfg(test)]
pub fn test_runner(tests: &[&dyn Fn()]) {
    println!("Running {} tests", tests.len());
    for test in tests {
        test();
    }
}

// Тривиальная тест функция
#[test_case]
fn trivial_assertion() {
    print!("trivial assertion... ");
    assert_eq!(1, 1);
    println!("[ok]");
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
#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    println!("{}", _info);
    loop {}
}