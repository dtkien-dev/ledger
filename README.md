# Sổ cái chuyển tiền

Dự án học Rust, rồi học [Rattle](https://github.com/anthropics/rattle), qua cùng một bài toán: chuyển tiền giữa các tài khoản mà không làm sai tổng. Rust kiểm tra bằng test, Rattle kiểm tra bằng chứng minh.

**Trạng thái:** phần Rust chạy được, phần Rattle mới có hướng dẫn dựng, chưa chạy thử.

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

### Khi file bị ghi dở

Mất điện hoặc đầy đĩa giữa lúc ghi có thể làm dòng cuối bị cụt. Khi đó mọi lệnh đều báo `dòng N của file bị ghi dở`. Thao tác ở dòng đó chưa từng được báo thành công, nên hãy xóa cả dòng rồi chạy lại thao tác:

```sh
cp so-cai.txt so-cai.bak
sed '$d' so-cai.bak > so-cai.txt
```

Đừng chỉ thêm dấu xuống dòng: `deposit an 100` có thể là phần đầu của `deposit an 1000`.

## Điều cần chứng minh bằng Rattle

- Sau khi chuyển, tổng hai số dư không đổi.
- Bên gửi giảm đúng bằng số tiền đã chuyển.
- Chỉ từ chối khi thật sự thiếu tiền hoặc bên nhận bị tràn số.

## Làm tiếp ở máy khác

Phần Rattle dừng ở đây vì máy đang dùng là Mac ARM 16 GiB, còn build trình biên dịch cần Linux x86-64 với 32 GiB RAM. Chưa có dòng mã Rattle nào được viết.

Việc còn lại, theo thứ tự:

1. Làm theo [`rattle/README.md`](rattle/README.md) tới khi ví dụ `cat` in ra `hello`. Sửa chỗ sai trong hướng dẫn rồi bỏ dòng "Chưa chạy thử".
2. Viết hàm chuyển tiền nhỏ nhất trong `rattle/`: nhận hai số dư và số tiền `u64`, trả về hai số dư mới hoặc từ chối. Chưa cần tên tài khoản hay file.
3. Chứng minh ba điều ở mục trên. Hàm này chỉ thấy hai số dư nên phải tự từ chối khi bên nhận tràn số. Bản Rust không cần, vì `deposit` đã giữ tổng cả sổ trong `u64`.
4. Build có kiểm tra chứng minh (không dùng `--unproved` hay `proved = False`), rồi đánh dấu xong ở mục "Các phần".

Nên đọc trước trong kho Rattle: `rattle/docs/GUIDE.md`, `skills/rattle/SKILL.md`, ví dụ `rattle/tests/programs/separate/a` (hợp đồng kèm chứng minh) và `rattle/tests/outside` (dùng Rattle từ dự án ngoài).

Prompt để bắt đầu:

```text
Đọc README.md và rattle/README.md, rồi làm mục "Làm tiếp ở máy khác" từ bước 1.
Kiểm tra máy có đủ cấu hình trước khi build. Chỉ báo xong khi build có chứng minh đã qua.
```
