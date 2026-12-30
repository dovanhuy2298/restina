<p align="center"><img src="assets/icon.svg" width="112" alt=""></p>

# Restina

[English](README.md)

App khay hệ thống siêu nhẹ cho Windows, nhắc bạn nghỉ mắt mỗi giờ.

Tên app ghép từ *rest* (nghỉ) và *retina* (võng mạc).

- **Nhỏ:** một file exe khoảng 30 KB, không cần cài đặt hay runtime.
- **Nhẹ:** ngủ hẳn giữa hai lần nhắc.
- **Riêng tư:** không dùng mạng, không thu thập dữ liệu.
- **Không cần quyền admin:** khởi động cùng Windows qua tài khoản của bạn.

## Cài đặt

1. Tải `restina.exe` ở [Releases](../../releases).
2. Đặt vào một thư mục cố định, ví dụ `C:\Tools`.
3. Chạy một lần. Từ đó app tự chạy khi bạn đăng nhập.

File exe không có chữ ký số nên SmartScreen có thể cảnh báo. Bạn có thể đối
chiếu mã SHA-256 đi kèm, hoặc [tự build](#build).

## Sử dụng

Chuột phải vào icon mắt nhắm ở khay hệ thống:

| Mục | Tác dụng |
| --- | --- |
| **Nhắc thử** | Hiện thông báo ngay |
| **Thoát** | Tắt app tới lần đăng nhập sau |

Giờ được tính từ lúc app chạy, thường là khi đăng nhập, và vẫn đếm khi khóa
màn hình.

**Không thấy thông báo?** Tắt Do Not Disturb (Focus Assist trên Windows 10).

**Đã chuyển file sang chỗ khác?** Chạy lại một lần ở chỗ mới.

## Tùy chỉnh

Sửa thời gian và câu nhắc trong [`src/config.rs`](src/config.rs) rồi build lại.
Chữ trong menu nằm ở [`src/tray.rs`](src/tray.rs).

## Build

Bằng Docker, trên mọi hệ điều hành:

```sh
docker build --output=dist .
```

Hoặc dùng Rust 1.78+ và MinGW-w64:

```sh
rustup target add x86_64-pc-windows-gnu
cargo build --release --target x86_64-pc-windows-gnu
```

Không hỗ trợ target MSVC.

## Gỡ bỏ

Thoát app, xóa file, rồi xóa mục khởi động:

```bat
reg delete HKCU\Software\Microsoft\Windows\CurrentVersion\Run /v Restina /f
```

## Đóng góp

Xem [CONTRIBUTING.md](CONTRIBUTING.md). Giấy phép [MIT](LICENSE).
