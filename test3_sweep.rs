#![no_std]
#![no_main]

use arduino_hal::prelude::*;
use panic_halt as _;

#[arduino_hal::entry]
fn main() -> ! {
    let dp = arduino_hal::Peripherals::take().unwrap();
    let pins = arduino_hal::pins!(dp);
    
    // Khởi tạo PWM cho Servo trên D9
    let mut timer1 = arduino_hal::simple_pwm::Timer1Pwm::new(
        dp.TC1,
        arduino_hal::simple_pwm::Prescaler::Prescale64,
    );
    let mut servo_pin = pins.d9.into_output().into_pwm(&mut timer1);
    servo_pin.enable();

    let set_angle = |pin: &mut _, angle: u16| {
        let min_duty = 400; 
        let max_duty = 800;
        let duty = min_duty + (angle * (max_duty - min_duty) / 180);
        pin.set_duty(duty);
    };

    loop {
        // Quét dần từ 0 đến 180 độ
        for vitri in 0..=180 {
            set_angle(&mut servo_pin, vitri);
            // Một chút delay ở mỗi bước (VD: 15ms) để vòng lặp không chạy quá nhanh
            arduino_hal::delay_ms(15); 
        }
        arduino_hal::delay_ms(5000); // Dừng lại 5 giây

        // Quét ngược về từ 180 đến 0 độ
        for vitri in (0..=180).rev() {
            set_angle(&mut servo_pin, vitri);
            arduino_hal::delay_ms(15);
        }
        arduino_hal::delay_ms(3000); // Dừng lại 3 giây
    }
}
