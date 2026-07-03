#![no_std]
#![no_main]

use arduino_hal::prelude::*;
use panic_halt as _;

#[arduino_hal::entry]
fn main() -> ! {
    let dp = arduino_hal::Peripherals::take().unwrap();
    let pins = arduino_hal::pins!(dp);
    
    // Khởi tạo Serial (Baudrate 9600)
    let mut serial = arduino_hal::default_serial!(dp, pins, 9600);
    
    // Khởi tạo PWM trên chân D9 (Tương ứng Timer1, pin PB1)
    let mut timer1 = arduino_hal::simple_pwm::Timer1Pwm::new(
        dp.TC1,
        arduino_hal::simple_pwm::Prescaler::Prescale64,
    );
    let mut servo_pin = pins.d9.into_output().into_pwm(&mut timer1);
    servo_pin.enable();

    // Hàm chuyển đổi góc (0-180) sang giá trị duty cycle PWM
    let angle_to_duty = |angle: u16| -> u16 {
        let min_duty = 400; // Duty tối thiểu (tương đương pulse 1ms)
        let max_duty = 800; // Duty tối đa (tương đương pulse 2ms)
        min_duty + (angle * (max_duty - min_duty) / 180)
    };

    loop {
        // Ghi góc 0 độ
        servo_pin.set_duty(angle_to_duty(0));
        ufmt::uwriteln!(&mut serial, "Góc hiện tại: 0\r").void_unwrap();
        arduino_hal::delay_ms(1000);

        // Ghi góc 90 độ
        servo_pin.set_duty(angle_to_duty(90));
        ufmt::uwriteln!(&mut serial, "Góc hiện tại: 90\r").void_unwrap();
        arduino_hal::delay_ms(1000);

        // Ghi góc 180 độ
        servo_pin.set_duty(angle_to_duty(180));
        ufmt::uwriteln!(&mut serial, "Góc hiện tại: 180\r").void_unwrap();
        arduino_hal::delay_ms(1000);
    }
}
