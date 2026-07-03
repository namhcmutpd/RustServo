#![no_std]
#![no_main]

use arduino_hal::prelude::*;
use panic_halt as _;

#[arduino_hal::entry]
fn main() -> ! {
    let dp = arduino_hal::Peripherals::take().unwrap();
    let pins = arduino_hal::pins!(dp);
    let mut serial = arduino_hal::default_serial!(dp, pins, 9600);

    // Khởi tạo bộ đọc tín hiệu Analog (ADC) và Biến trở (Chân A0)
    let mut adc = arduino_hal::Adc::new(dp.ADC, Default::default());
    let mut bientro_pin = pins.a0.into_analog_input(&mut adc);

    // Cài đặt chân D9 để phát PWM
    let mut timer1 = arduino_hal::simple_pwm::Timer1Pwm::new(
        dp.TC1,
        arduino_hal::simple_pwm::Prescaler::Prescale64,
    );
    let mut servo_pin = pins.d9.into_output().into_pwm(&mut timer1);
    servo_pin.enable();

    loop {
        // Đọc giá trị Analog từ biến trở (0 - 1023)
        let giatribientro = bientro_pin.analog_read(&mut adc);
        
        // Map giá trị biến trở (0-1023) sang góc Servo (0-180 độ)
        let vitriservo = (giatribientro as u32 * 180 / 1023) as u16;
        
        // Ánh xạ góc vào giá trị PWM Duty cycle (chu kỳ làm việc)
        let min_duty = 400; 
        let max_duty = 800;
        let duty = min_duty + (vitriservo * (max_duty - min_duty) / 180);
        
        servo_pin.set_duty(duty);
        
        ufmt::uwriteln!(&mut serial, "Góc Servo: {}\r", vitriservo).void_unwrap();
        // arduino_hal::delay_ms(50);
    }
}
