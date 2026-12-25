# Sổ cái chuyển tiền

Dự án học Rust, rồi học [Rattle](https://github.com/anthropics/rattle), qua cùng một bài toán: chuyển tiền giữa các tài khoản mà không làm sai tổng. Rust kiểm tra bằng test, Rattle kiểm tra bằng chứng minh.

**Trạng thái:** phần Rust chạy được, phần Rattle chưa bắt đầu.

## Các phần

- [x] **`core/`**: lõi Rust, không đọc ghi file, có unit test
- [x] **`cli/`**: lệnh `ledger`, lưu dữ liệu vào file
- [ ] **`rattle/README.md`**: cách dựng Rattle trên Linux x86-64
- [ ] **`rattle/`**: hàm chuyển tiền có chứng minh

## Quy tắc của sổ cái

- Tiền là số nguyên `u64`, đơn vị đồng.
- Tên tài khoản không rỗng, không có khoảng trắng và không trùng nhau.
- Nạp tiền bị từ chối khi số tiền bằng 0, tài khoản không tồn tại hoặc tổng toàn sổ vượt `u64`.
- Chuyển tiền bị từ chối khi số tiền bằng 0, chuyển cho chính mình, tài khoản không tồn tại hoặc thiếu tiền.
- Thao tác bị từ chối không làm thay đổi số dư.

## Dùng thử

Cần Rust 1.89 trở lên.

```sh
cargo install --path cli

ledger so-cai.txt open an
ledger so-cai.txt open binh
ledger so-cai.txt deposit an 100000
ledger so-cai.txt transfer an binh 25000
ledger so-cai.txt balances
```

Chạy test: `cargo test --workspace`

File dữ liệu là nhật ký chỉ ghi thêm, mỗi dòng một thao tác. Mở file lên thì chạy lại từng dòng để tính số dư.

## Điều cần chứng minh bằng Rattle

- Sau khi chuyển, tổng hai số dư không đổi.
- Bên gửi giảm đúng bằng số tiền đã chuyển.
- Chỉ từ chối khi thật sự thiếu tiền hoặc bên nhận bị tràn số.
