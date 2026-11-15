#![no_std] // Сразу на корню отрезаем библиотеки Раст
#![no_main] // И сразу выкидываем основную функцию main

use core::panic::PanicInfo;

#[unsafe(no_mangle)] // don't mangle the name of this function
pub extern "C" fn _start() -> ! {
    // Эта функция в чистом бинарнике это точка входа, а loop() это обработка основного runtime программы
    // которая в придачу завернута в panic что-бы можно было прекратить выполнение программы
    loop {}
}

/// А и раст как "безопастный ЯП" требует в бинарнике обьявление функцию Panic для прекращения кода
/// в случае ошибки
#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}