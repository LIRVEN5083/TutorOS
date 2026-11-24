#![no_std] // Сразу на корню отрезаем библиотеки Раст
#![no_main] // И сразу выкидываем основную функцию main

use core::panic::PanicInfo;
mod vga_buffer;

// Короче по базе Раст и другие ЯП хеширует название функции в бинарнике по типу 434BV_start89
// для поддержки перегрузки функций и других фишек ЯП, но нам для чистого бинарника нужно чистое название функции
#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    println!("Testing output text:   {};   {};", 123, 90.234);
    panic!("Some panic message");
    loop {}
}

/// А и раст как "безопастный ЯП" требует в бинарнике обьявление функцию Panic для прекращения кода
/// в случае ошибки
#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    println!("{}", _info);
    loop {}
}