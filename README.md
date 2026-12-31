# 📊 Tính Chiết Khấu Bậc Thang
**Mua càng nhiều giảm càng sâu — nhưng khách mua số lượng lẻ thì tính sao? Nhập bảng bậc, tool tự chọn.**

_Tính chiết khấu bán sỉ theo bậc số lượng cho shop nhỏ._

![Rust](https://img.shields.io/badge/Rust-WebAssembly-1d4e3e?style=for-the-badge&logo=rust)
![Privacy](https://img.shields.io/badge/Privacy-100%25%20Client--Side-1d4e3e?style=for-the-badge)
![License](https://img.shields.io/badge/License-MIT-22c55e?style=for-the-badge)

## 💡 Tại sao lại làm tool này?

Bán sỉ thường có **bảng giá bậc thang**, khách hỏi số lượng lẻ là phải dò lại từ đầu, dễ tính nhầm bậc.

Nhập một lần bảng bậc, sau đó chỉ cần nhập số lượng là ra đơn giá và tổng tiền.

## ✨ Tính năng nổi bật

* 🪜 **Bảng bậc tùy chỉnh**: Ba bậc mặc định, sửa số lượng và % giảm tùy ý.
* 🎯 **Tự chọn đúng bậc**: Nhập số lượng, tool chọn bậc cao nhất khách đạt được.
* 💵 **Tính đơn giá & tổng tiền**: Hiện % giảm, đơn giá sau giảm, tổng tiền và số tiền tiết kiệm.
* 📋 **Copy báo giá**: Copy nhanh báo giá để gửi khách.
* 🔒 **Riêng tư 100%**: Mọi thứ xử lý ngay trên máy bạn. Không có server, không lưu dữ liệu của bạn đi đâu cả.

## 🚀 Chạy nhanh trên máy

Cài Rust stable bằng rustup. Chạy hai lệnh sau một lần để cài đích WebAssembly và Trunk.

```shell
rustup target add wasm32-unknown-unknown
cargo install trunk --locked
```

```shell
git clone https://github.com/shirmtry/tinh-chiet-khau-bac-thang.git
cd tinh-chiet-khau-bac-thang
cargo test --locked
trunk serve
```

Mở http://localhost:5173. Trunk biên dịch Rust thành WebAssembly và tạo mã nạp mô-đun cho trình duyệt.

```shell
trunk build --release
```

Đưa nguyên thư mục `dist/` lên máy chủ tĩnh. Máy chủ cần trả về `application/wasm` cho tệp `.wasm`. Đường dẫn tài nguyên tương đối cho phép đặt ứng dụng trong thư mục con. Có thể dùng các lệnh npm cũ sau khi cài Trunk.

Dữ liệu cũ trong localStorage được đọc lại khi bạn dùng cùng trình duyệt, giao thức, tên miền và cổng.

## 🎮 Cách dùng

1. Nhập đơn giá lẻ của sản phẩm.
2. Chỉnh bảng bậc: từ bao nhiêu cái thì giảm bao nhiêu %.
3. Nhập số lượng khách muốn mua.
4. Xem đơn giá sau giảm, tổng tiền và bấm Copy báo giá nếu cần.

## ☕ Donate / Ủng hộ tác giả

Nếu thấy tool giúp bạn tiết kiệm thời gian, mời tác giả ly cà phê nha **hẹ hẹ**!

| Ngân hàng | Số tài khoản |
| --- | --- |
| **MB Bank** | `0374756847` |

Made with ❤️ & Rust · **Tính Chiết Khấu Bậc Thang**
