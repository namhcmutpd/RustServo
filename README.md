# Servo Test Rust

**Thực hiện:** Trương Hoàng Nam  
**Mentor:** Anh Lê Ngọc Thạch

**Mô tả:** Dự án này chứa các bài kiểm tra (test) cơ bản dùng ngôn ngữ Rust (Embedded Rust) để điều khiển động cơ Servo thông qua vi điều khiển Arduino. 

Thay vì sử dụng ngôn ngữ C++ với thư viện `Servo.h` truyền thống trên Arduino IDE, dự án này áp dụng ngôn ngữ Rust cùng với thư viện phần cứng `arduino-hal`. Các chương trình này cho phép vi điều khiển Arduino sinh ra xung PWM (Pulse Width Modulation) trên các chân để trực tiếp điều khiển vị trí của Servo.

---

## Danh sách các bài Test và Giải thích luồng hoạt động

### 1. Test 1: Điều khiển góc cơ bản (`test1_basic_angles.rs`)
**Mục đích:** Kiểm tra khả năng quay Servo đến các góc cố định (0°, 90°, 180°).  
**Luồng hoạt động:**
- Chương trình cấu hình chân D9 trên Arduino thành một chân xuất tín hiệu PWM.
- Trong vòng lặp vô tận (`loop`), chương trình lần lượt:
  1. Tính toán giá trị *duty cycle* (độ rộng xung) tương ứng với góc 0° và xuất tín hiệu ra chân D9, đồng thời in thông báo ra màn hình Serial.
  2. Dừng lại chờ trong 1 giây (delay 1000ms).
  3. Lặp lại quá trình trên cho các góc 90° và 180°.
- Bài test này đảm bảo rằng phần cứng PWM của Rust có thể giao tiếp đúng với mức xung tiêu chuẩn và Servo di chuyển chính xác tới các góc độ mốc.

### 2. Test 2: Điều khiển Servo bằng Biến trở (`test2_potentiometer.rs`)
**Mục đích:** Điều khiển vị trí góc của Servo theo thời gian thực dựa vào giá trị đọc được từ một biến trở (potentiometer).  
**Luồng hoạt động:**
- Chương trình cấu hình bộ chuyển đổi Analog-to-Digital (ADC) để đọc tín hiệu điện áp từ chân Analog `A0` của biến trở.
- Cấu hình chân D9 xuất xung PWM để gửi lệnh tới Servo.
- Trong vòng lặp chính liên tục thực hiện:
  1. Lấy giá trị điện áp từ chân A0 (trong dải giá trị từ 0 đến 1023).
  2. Ánh xạ (map) giá trị đọc được thành góc quay mong muốn của Servo (từ 0° đến 180°).
  3. Chuyển đổi góc quay vừa tính ra *duty cycle* và cập nhật xung PWM trên chân D9.
  4. In thông tin góc hiện tại ra cổng Serial.

### 3. Test 3: Quét góc liên tục - Sweep (`test3_sweep.rs`)
**Mục đích:** Làm cho Servo quay mượt mà từ trái sang phải rồi từ phải sang trái (từ 0° đến 180° và ngược lại).  
**Luồng hoạt động:**
- Cấu hình xung PWM trên chân D9.
- Vòng lặp chính bao gồm hai chu trình (vòng lặp `for`):
  1. Tăng dần góc từ 0° đến 180°, giữa mỗi bước (1 độ) sẽ có một khoảng delay rất nhỏ (ví dụ 15ms) để động cơ có thời gian xoay tới vị trí mới một cách từ từ.
  2. Sau khi đạt đỉnh 180°, chương trình sẽ dừng lại (delay) 5 giây.
  3. Tiếp tục chu trình giảm dần góc từ 180° về 0°, mỗi bước cũng kết hợp delay nhỏ để tạo hiệu ứng quay ngược mượt mà.
  4. Sau khi về 0°, chương trình dừng lại 3 giây và lại vòng lặp mới tiếp diễn.

### 4. Test 4: Điều khiển bằng Nút bấm (`test4_button_control.rs`)
**Mục đích:** Sử dụng hai nút nhấn riêng biệt để điều khiển tăng hoặc giảm góc quay của Servo theo từng nấc nhỏ (ví dụ 10 độ mỗi lần bấm).  
**Luồng hoạt động:**
- Cấu hình chân D2 và D3 là các chân đầu vào số (Digital Input) đi kèm điện trở kéo lên bên trong (`INPUT_PULLUP`).
- Cấu hình chân D9 là chân điều khiển Servo (PWM), thiết lập góc xoay mặc định ban đầu là 0°.
- Trong vòng lặp liên tục:
  1. Đọc trạng thái tín hiệu của 2 nút bấm. Vì dùng điện trở kéo lên, khi nút được nhấn, tín hiệu đọc được sẽ là mức `Low (0)`, còn khi nhả ra là mức `High (1)`.
  2. **Nếu Nút Đỏ (D2) được nhấn** và Nút Xanh (D3) đang không nhấn: Góc của Servo sẽ cộng thêm 10° (kiểm tra giới hạn để không vượt quá 180°).
  3. **Nếu Nút Xanh (D3) được nhấn** và Nút Đỏ (D2) đang không nhấn: Góc của Servo sẽ trừ đi 10° (kiểm tra giới hạn để không rớt xuống dưới 0°).
  4. Cập nhật vị trí góc mới qua xung PWM và in số liệu ra Serial Monitor.
  5. Đợi (delay) khoảng 200ms để chống dội phím cũng như tạo thời gian cho cơ cấu nút nhấn hồi về trạng thái ban đầu.

---

## Hướng dẫn 
Mã nguồn này được viết dưới dạng no_std để nạp trực tiếp vào dòng vi điều khiển AVR (như Arduino Uno).
- Cần cài đặt hệ sinh thái **Rust, Cargo** và môi trường biên dịch chéo cho **AVR**.
- Khi tạo dự án, sử dụng template `avr-hal-template` để có đầy đủ cấu hình.
- Để nạp một bài test, copy toàn bộ nội dung trong file tương ứng vào `src/main.rs`, sau đó dùng lệnh `cargo run` để biên dịch và flash vào board mạch thông qua `avrdude`.
