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
use tutor_os::print;

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    println!("Hello World!\n");
    println!(r#"    /\_____/\
   /  o   o  \
  ( ==  ^  == )
   )         (
  (           )
 ( (  )   (  ) )
(__(__)___(__)__)\n"#);

    tutor_os::init();

    #[cfg(test)]
    test_main();

    println!("It did not crash!\n");
    tutor_os::hlt_loop();
}

/// This function is called on panic.
#[cfg(not(test))]
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    println!("{}", info);
    tutor_os::hlt_loop();
}

#[cfg(test)]
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    tutor_os::test_panic_handler(info)
}