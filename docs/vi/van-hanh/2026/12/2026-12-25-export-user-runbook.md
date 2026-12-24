---
style: ste80
lang: en
---
<!-- vi: translated from docs/en/van-hanh/2026/12/2026-12-25-export-user-runbook.md sha256:f0b6fcfe71b7. Edit the English file, then run pnpm docs:vi. -->

# Xuất dữ liệu người dùng bằng export-user

Sổ tay vận hành này xuất dữ liệu cá nhân của một người dùng cho Yêu cầu truy cập của chủ thể dữ liệu (DSAR) hoặc một cuộc kiểm tra pháp lý.

Lệnh con `export-user` in toàn bộ tài liệu JSON ra đầu ra chuẩn và ghi một hàng vào bảng `DataRequest`.

## Quy tắc bảo mật

- Chỉ chạy `export-user` trên máy của người vận hành qua Cloud SQL Auth Proxy.
- Không bao giờ chạy `export-user` như một tác vụ Cloud Run hoặc ghi đầu ra của nó vào Cloud Logging.
- Không bao giờ lưu tệp đầu ra bên trong kho Git (`D:\MON-Sport`).
- Ghi đầu ra trực tiếp vào một thư mục bên ngoài kho, chẳng hạn như `C:\monsport-exports\`.
- Xóa tệp đã xuất sau khi bạn gửi nó qua kênh được phê duyệt.

## Điều kiện tiên quyết

- Google Cloud CLI (`gcloud`) có quyền truy cập vào dự án và Secret Manager.
- Cloud SQL Auth Proxy (`cloud-sql-proxy.exe`) từ `docs/en/van-hanh/2026/10/2026-10-17-deploy-gcp.md`.
- Bộ công cụ Rust (`cargo`) trong `D:\MON-Sport`.

## Các bước thực hiện

1. Mở một cửa sổ PowerShell bên ngoài kho hoặc trong `D:\MON-Sport`.
2. Đăng nhập vào Google Cloud Application Default Credentials nếu phiên của bạn đã hết hạn:

```powershell
gcloud auth application-default login
```

3. Đọc tên kết nối Cloud SQL và mật khẩu cơ sở dữ liệu vào các biến:

```powershell
$Project = "<project-id>"
$Conn = gcloud sql instances describe monsport-db --project=$Project --format="value(connectionName)"
$DbPass = ((gcloud secrets versions access latest --project=$Project --secret=monsport-database-url) -split "[:@]")[2]
```

4. Mở một cửa sổ PowerShell thứ hai và khởi động Cloud SQL Auth Proxy trên cổng 5433:

```powershell
.\cloud-sql-proxy.exe --port 5433 $Conn
```

5. Trong cửa sổ thứ nhất, tạo một thư mục đầu ra bên ngoài kho và chạy `export-user`:

```powershell
$ExportDir = "C:\monsport-exports"
New-Item -ItemType Directory -Force -Path $ExportDir | Out-Null
$UserId = "<user-uuid>"
$Requester = "<operator-name>"
$Basis = "<dsar-or-legal-basis>"
$env:DATABASE_URL = "postgresql://monsport:$DbPass@localhost:5433/monsport"
cargo run --manifest-path apps/api-rs/Cargo.toml --bin monsport-api -- export-user --id $UserId --requester $Requester --basis $Basis | Out-File -FilePath "$ExportDir\$UserId.json" -Encoding utf8
```

6. Xóa chuỗi kết nối và biến mật khẩu khỏi bộ nhớ:

```powershell
Remove-Item Env:DATABASE_URL
Remove-Variable DbPass
```

7. Dừng cửa sổ Cloud SQL Auth Proxy bằng `Ctrl+C`.
8. Kiểm tra xem `$ExportDir\$UserId.json` có phải là JSON hợp lệ và không chứa mật khẩu hoặc mã băm token hay không.
9. Gửi tệp cho người yêu cầu qua kênh được phê duyệt, sau đó xóa `$ExportDir\$UserId.json`.
