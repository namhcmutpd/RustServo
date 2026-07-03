#![no_std]
#![no_main]

use arduino_hal::prelude::*;
use panic_halt as _;

#[arduino_hal::entry]
fn main() -> ! {
    let dp = arduino_hal::Peripherals::take().unwrap();
    let pins = arduino_hal::pins!(dp);
    let mut serial = arduino_hal::default_serial!(dp, pins, 9600);
    
    // Cấu hình Nút nhấn (Chân 2 & 3) là Input với điện trở kéo Pull-up
    let nutnhando = pins.d2.into_pull_up_input();
    let nutnhanxanh = pins.d3.into_pull_up_input();

    // Khởi tạo Servo trên Pin 9
    let mut timer1 = arduino_hal::simple_pwm::Timer1Pwm::new(
        dp.TC1,
        arduino_hal::simple_pwm::Prescaler::Prescale64,
    );
    let mut servo_pin = pins.d9.into_output().into_pwm(&mut timer1);
    servo_pin.enable();

    let mut vitri: i16 = 0;

    let set_angle = |pin: &mut _, angle: i16| {
        let min_duty = 400; 
        let max_duty = 800;
        let duty = min_duty + (angle as u16 * (max_duty - min_duty) / 180);
        pin.set_duty(duty);
    };

    // Khởi tạo vị trí bằng 0 độ
    set_angle(&mut servo_pin, vitri);

    loop {
        // Trong Rust, nút bấm Pullup trả về "Low" khi được nhấn (bằng 0)
        let trangthaido = if nutnhando.is_low() { 0 } else { 1 };
        let trangthaixanh = if nutnhanxanh.is_low() { 0 } else { 1 };
        
        ufmt::uwriteln!(
            &mut serial, 
            "Trạng thái đỏ: {}    Trạng thái xanh: {}    Góc Servo: {}\r", 
            trangthaido, trangthaixanh, vitri
        ).void_unwrap();
            
        arduino_hal::delay_ms(200);

        // Đỏ nhấn (0) và Xanh không nhấn (1) -> Tăng góc quay
        if trangthaido == 0 && trangthaixanh == 1 {
            vitri += 10;
            if vitri > 180 {
                vitri = 180;
            }
            set_angle(&mut servo_pin, vitri);
        } 
        // Xanh nhấn (0) và Đỏ không nhấn (1) -> Giảm góc quay
        else if trangthaixanh == 0 && trangthaido == 1 {
            vitri -= 10;
            if vitri < 0 {
                vitri = 0;
            }
            set_angle(&mut servo_pin, vitri);
        }
    }
}
