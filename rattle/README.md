# Dựng Rattle trên Linux x86-64

> **Chưa chạy thử.** Các bước lấy từ [tài liệu của Rattle](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md) ở commit `3237c14`.

Rattle chưa có bản phát hành sẵn nên phải tự build trình biên dịch một lần.

## Máy cần có

| | Build trình biên dịch | Dùng sau khi đã build |
|---|---|---|
| Hệ điều hành | Linux x86-64 | Linux x86-64, CPU có AVX2 |
| RAM | 32 GiB | 16 GiB |
| Thời gian | 4 đến 6 giờ trên 12 nhân | khoảng 5 phút cho lần build đầu trên 12 nhân |

Cần khoảng 10 GB đĩa trống. Mac 16 GiB không đủ, nên dùng máy thuê hoặc máy Linux khác.

## Các bước

Ví dụ cho Ubuntu. Chạy trong `tmux` để mất kết nối không làm dừng build.

```sh
sudo apt-get update && sudo apt-get install -y gcc git curl tmux
grep -c avx2 /proc/cpuinfo   # phải lớn hơn 0
tmux
```

Trong `tmux`:

```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
. "$HOME/.cargo/env"

sudo curl -fL -o /usr/local/bin/bazel \
    https://github.com/bazelbuild/bazelisk/releases/latest/download/bazelisk-linux-amd64
sudo chmod +x /usr/local/bin/bazel

git clone https://github.com/anthropics/rattle ~/rattle
cd ~/rattle && git checkout 3237c1496bb7566637d2bacf51c67d8c984d4e56
(cd antt && rustup target add x86_64-unknown-linux-musl)
cd rattle && ./bootstrap.sh
```

`bootstrap.sh` có thể im lặng cả giờ, đó là bình thường. Kết quả nằm ở `build/rattle`. Nên sao lưu file này để không phải build lại từ đầu.

## Kiểm tra

Từ `~/rattle/rattle`, lệnh sau chứng minh rồi chạy một chương trình chép đầu vào ra đầu ra. Thấy `hello` là được.

```sh
echo hello | bazel run //tests/programs/cat
```
