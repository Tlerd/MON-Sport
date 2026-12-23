---
style: ste80
lang: vi
---
<!-- vi: translated from docs/en/van-hanh/2026/10/2026-10-17-deploy-gcp.md sha256:6def392baa04. Edit the English file, then run pnpm docs:vi. -->

# Triển khai MONSPORT lên Google Cloud

Tài liệu này triển khai bản build trên `main` lên Google Cloud để kiểm thử. Một dịch vụ Cloud Run chạy cả API và trang web. Cloud SQL chạy PostgreSQL 18. Secret Manager lưu chuỗi kết nối, khóa phiên, các khóa Web Push VAPID (mục 7b), khóa Google và các khóa eSMS (mục 7c). Lý do cho lựa chọn này nằm trong `docs/en/adr/2026/10/2026-10-17-0003-google-cloud-run-cloud-sql.md`.

Chạy các lệnh trong PowerShell, tại `D:\MON-Sport`, trên nhánh `main`. Thay `<...>` bằng giá trị của bạn.

## 1. Cài đặt gcloud và đăng nhập

1. Cài đặt Google Cloud CLI: `winget install --id Google.CloudSDK --exact`. Một cách khác là chạy trình cài đặt `https://dl.google.com/dl/cloudsdk/channels/rapid/GoogleCloudSDKInstaller.exe`.
2. Mở một cửa sổ PowerShell mới.
3. Chạy `gcloud init`. Đăng nhập bằng tài khoản Google của bạn.

## 2. Tạo dự án và bật thanh toán

```powershell
$Project = "monsport-<chuỗi riêng>"
$Region = "asia-southeast1"
gcloud projects create $Project
gcloud config set project $Project
```

Mở `https://console.cloud.google.com/billing/linkedaccount?project=<project>` và liên kết một tài khoản thanh toán. Các bước tiếp theo yêu cầu phải có thanh toán.

Tạo một ngân sách kèm cảnh báo tại `Billing > Budgets & alerts`, ví dụ 10 USD mỗi tháng. Cloud SQL tính phí theo giờ, ngay cả khi không có ai sử dụng.

## 3. Bật các API

```powershell
gcloud services enable run.googleapis.com cloudbuild.googleapis.com artifactregistry.googleapis.com sqladmin.googleapis.com secretmanager.googleapis.com
```

## 4. Tạo cơ sở dữ liệu

PostgreSQL 16 trở lên sử dụng phiên bản Enterprise Plus theo mặc định, phiên bản này rất đắt. Hãy chỉ định `--edition=ENTERPRISE` và bậc máy nhỏ nhất.

```powershell
gcloud sql instances create monsport-db --database-version=POSTGRES_18 --edition=ENTERPRISE --tier=db-f1-micro --region=$Region --storage-size=10 --storage-auto-increase
gcloud sql databases create monsport --instance=monsport-db
$DbPass = -join ((48..57) + (65..90) + (97..122) | Get-Random -Count 32 | ForEach-Object { [char]$_ })
gcloud sql users create monsport --instance=monsport-db --password=$DbPass
$Conn = gcloud sql instances describe monsport-db --format="value(connectionName)"
```

Nếu `db-f1-micro` bị từ chối, hãy thay `--tier=db-f1-micro` bằng `--cpu=1 --memory=3840MB`.

Từ ngày 18/10/2026, instance `monsport-db` có các lớp bảo vệ sau:

- 7 bản sao lưu hằng ngày, bắt đầu lúc 02:00 (giờ `Asia/Ho_Chi_Minh`).
- Khôi phục theo thời điểm (PITR), lưu giữ trong 7 ngày.
- Bảo vệ chống xóa. Để xóa instance, hãy tắt cờ này trước.

Migration đầu tiên tạo extension `btree_gist`. Người dùng được tạo bởi `gcloud sql users create` có quyền thực hiện việc này.

## 5. Lưu hai secret

```powershell
$Tmp = New-TemporaryFile
Set-Content -Path $Tmp -NoNewline -Value "postgresql://monsport:$DbPass@localhost/monsport?host=/cloudsql/$Conn"
gcloud secrets create monsport-database-url --data-file=$Tmp
$Session = -join ((48..57) + (65..90) + (97..122) | Get-Random -Count 48 | ForEach-Object { [char]$_ })
Set-Content -Path $Tmp -NoNewline -Value $Session
gcloud secrets create monsport-session-secret --data-file=$Tmp
Remove-Item $Tmp
```

Không dán hai giá trị này vào chat, issue hoặc commit.

## 6. Cấp quyền cho tài khoản dịch vụ

Cloud Run và Cloud Build sử dụng tài khoản dịch vụ Compute Engine mặc định.

```powershell
$Sa = "$(gcloud projects describe $Project --format='value(projectNumber)')-compute@developer.gserviceaccount.com"
foreach ($Role in "roles/cloudsql.client", "roles/secretmanager.secretAccessor", "roles/run.builder") {
  gcloud projects add-iam-policy-binding $Project --member="serviceAccount:$Sa" --role=$Role
}
```

## 7. Triển khai

```powershell
gcloud run deploy monsport --source . --region=$Region --allow-unauthenticated --add-cloudsql-instances=$Conn --update-secrets="DATABASE_URL=monsport-database-url:latest,SESSION_SECRET=monsport-session-secret:latest" --memory=512Mi --max-instances=2 --concurrency=60
```

`--concurrency=60` giới hạn số yêu cầu mà một instance giữ cùng một lúc. Mặc định là 80. Mỗi instance có một pool gồm 6 kết nối cơ sở dữ liệu (`prisma.service.ts`), vì vậy các yêu cầu dư sẽ chờ trong pool.

Mỗi người xem sảnh chờ giữ một vị trí trong suốt thời gian kết nối luồng. API giới hạn 40 luồng mỗi instance (biến `LOBBY_STREAM_MAX`), vì vậy còn lại 20 vị trí cho các yêu cầu đặt sân. Người xem thứ 41 nhận một luồng trả về trạng thái 200, có một sự kiện `ping` với `retry: 30000`, và sau đó kết thúc. Trình duyệt tự động kết nối lại sau 30 giây. Trình duyệt giữ giá trị `retry` cuối cùng. Do đó, lần ping đầu tiên cho mỗi người xem sẽ đặt lại `retry: 3000`. Bằng cách đó, lần ngắt luồng Cloud Run tiếp theo chỉ mất khoảng 3 giây. Trạng thái 503 không được dùng ở đây, vì `EventSource` dừng hoàn toàn sau bất kỳ trạng thái nào khác 200.

Hai con số 60 và 40 là ước tính và chưa qua kiểm thử tải. Chỉ tăng cả hai cùng lúc, và chỉ sau khi kiểm thử tải cho thấy còn dư năng lực. Quy trình triển khai đặt cùng các cờ này, nên mỗi lần triển khai đều giữ nguyên các giá trị này.

Cloud Build dựng image từ `Dockerfile`. Image không dựng ứng dụng di động: web trước (owner OK 2026-12-22). Máy chủ chỉ phục vụ `/app/` khi `MOBILE_DIST` được đặt. Mỗi lần container khởi động, nó chạy `prisma migrate deploy` trước khi khởi động máy chủ. Lệnh in ra một URL dạng `https://monsport-....run.app`.

Kiểm tra:

```powershell
curl.exe https://<url>/api/health
```

Kết quả mong đợi là `{"status":"ok","db":"up"}`. Mở URL trên điện thoại để xem trang web.

## 7b. Bật Web Push (F-014)

Web Push cần một cặp khóa VAPID. Khóa riêng nằm trong Secret Manager, được ghim ở phiên bản 1. Khóa công khai và subject là các biến môi trường thông thường. Nếu thiếu bất kỳ giá trị nào trong ba giá trị này, Web Push sẽ tắt và API vẫn chạy bình thường. Lý do nằm trong `docs/en/adr/2026/10/2026-10-20-0005-thong-bao-web-push.md`.

Chạy một lần, trong PowerShell. Lệnh tạo khóa ghi trực tiếp vào một tệp tạm. Không in khóa ra màn hình, và không dán nó vào chat, issue hoặc commit.

```powershell
$Keys = New-TemporaryFile
npx --yes web-push@3.6.7 generate-vapid-keys --json > $Keys
$Pair = Get-Content $Keys -Raw | ConvertFrom-Json
$Tmp = New-TemporaryFile
Set-Content -Path $Tmp -NoNewline -Value $Pair.privateKey
gcloud secrets create monsport-vapid-private-key --data-file=$Tmp
Remove-Item $Tmp
$Public = $Pair.publicKey
Remove-Item $Keys
gcloud run services update monsport --region=$Region --update-secrets="VAPID_PRIVATE_KEY=monsport-vapid-private-key:1" --update-env-vars="VAPID_PUBLIC_KEY=$Public,VAPID_SUBJECT=mailto:<email của bạn>"
Remove-Variable Pair, Public
```

Không tạo lại cặp khóa sau khi người dùng đã đăng ký nhận thông báo. Mỗi lượt đăng ký gắn với khóa công khai tại thời điểm tạo, vì vậy một khóa mới sẽ làm mất hiệu lực tất cả các lượt đăng ký cũ.

Việc gửi thông báo đẩy chạy ngay sau khi API phản hồi. Theo mặc định, Cloud Run điều tiết CPU của một instance khi không có yêu cầu nào, nên việc gửi thông báo đẩy có thể mất hơn 30 giây. Cấp CPU luôn bật cho dịch vụ:

```powershell
gcloud run services update monsport --region asia-southeast1 --no-cpu-throttling
```

Cloud Run tính phí theo thời gian một instance duy trì hoạt động, không chỉ trong lúc xử lý yêu cầu. Để quay lại chế độ tính phí trước đó, chạy lệnh trên với `--cpu-throttling`.

## 7c. Bật đăng nhập Google và OTP (F-004)

Đăng nhập Google và xác minh số điện thoại qua OTP sử dụng các secret và biến môi trường sau.

Secret Manager lưu ba secret:
- `monsport-google-client-secret`: ánh xạ tới biến môi trường `GOOGLE_CLIENT_SECRET`.
- `monsport-esms-api-key`: ánh xạ tới biến môi trường `ESMS_API_KEY`.
- `monsport-esms-secret-key`: ánh xạ tới biến môi trường `ESMS_SECRET_KEY`.

Cloud Run cấu hình các biến môi trường sau:
- `GOOGLE_CLIENT_ID`
- `GOOGLE_REDIRECT_URI`
- `OTP_PROVIDER` (`esms` trên Cloud Run, `dev` khi chạy cục bộ)
- `OTP_DAILY_CAP` (mặc định 200)
- `ESMS_BRANDNAME`

Các biến môi trường API khác:
- `PUBLIC_ORIGIN`: origin công khai của dịch vụ, ví dụ `https://monsport-774323404592.asia-southeast1.run.app`. Các máy chủ OAuth và MCP dùng nó để tạo các URL metadata. Nếu thiếu biến này, các route OAuth trả về 404. `deploy.yml` đặt biến này ở mỗi lần triển khai.
- `OAUTH_CIMD_HOSTS`: danh sách các host phân tách bằng dấu phẩy được phép làm OAuth `client_id` (CIMD). Mặc định là `claude.ai`. Không có đăng ký client động.
- `LOBBY_STREAM_MAX_PER_IP`: số lượng tối đa luồng SSE sảnh chờ trên mỗi IP. Mặc định là 4. `LOBBY_STREAM_MAX` giới hạn toàn bộ instance (mặc định 40, mục 7).

Lưu ý: mỗi loại cookie sử dụng khóa ký riêng. Các cookie phiên cũ không còn hợp lệ nữa: người dùng đăng nhập lại sau lần triển khai này.

## 8. Thêm dữ liệu mẫu (tùy chọn)

Ứng dụng đã có màn hình đăng ký (UC-1) và quản lý sân (UC-10) từ F-003. Để kiểm thử ứng dụng với dữ liệu có sẵn, hãy nạp dữ liệu mẫu: tài khoản mẫu, sân, trận đấu và lượt đặt sân.

Lệnh seed xóa toàn bộ dữ liệu trong các bảng. Chỉ chạy nó trước khi có dữ liệu thật.

1. Mở PowerShell tại `D:\MON-Sport`. Lấy lại tên kết nối và mật khẩu, vì một cửa sổ mới không có các biến từ bước 4:

```powershell
$Conn = gcloud sql instances describe monsport-db --format="value(connectionName)"
$DbPass = ((gcloud secrets versions access latest --secret=monsport-database-url) -split "[:@]")[2]
```

2. Tải Cloud SQL Auth Proxy: `https://storage.googleapis.com/cloud-sql-connectors/cloud-sql-proxy/v2.26.2/cloud-sql-proxy.x64.exe`. Đổi tên tệp thành `cloud-sql-proxy.exe`.
3. Chạy `gcloud auth application-default login`.
4. Trong một cửa sổ khác, chạy `.\cloud-sql-proxy.exe --port 5433 <connection name>`. Lấy `<connection name>` từ biến `$Conn`.
5. Trong cửa sổ có `$DbPass`, đặt một mật khẩu riêng cho các tài khoản mẫu, sau đó chạy seed:

```powershell
$env:DATABASE_URL = "postgresql://monsport:$DbPass@localhost:5433/monsport"
$env:SEED_PASSWORD = "<mật khẩu riêng, không dùng monsport123>"
pnpm --filter @monsport/api db:seed
Remove-Item Env:DATABASE_URL, Env:SEED_PASSWORD
```

Các số điện thoại mẫu nằm trong `apps/api/prisma/seed.ts`. Bất kỳ ai có URL và mật khẩu mẫu đều có thể đăng nhập. Do đó, không dùng `monsport123` trên bản build đám mây.

## 9. Tự động triển khai từ main

Mỗi khi một pull request được gộp vào `main` và `ci` cho commit đó đạt, job `.github/workflows/deploy.yml` triển khai bản build mới lên Cloud Run. Sau đó job gọi `/api/health`. GitHub không giữ khóa nào. Google Cloud tin cậy nhánh `main` của repo thông qua Workload Identity Federation.

Quy trình làm việc có ba quy tắc:

- Chỉ commit mới nhất trên `main` được triển khai. Khi hai lần gộp xảy ra sát nhau, commit cũ hơn sẽ bị bỏ qua.
- Triển khai bị bỏ qua khi chỉ các tệp bên ngoài image thay đổi kể từ commit của bản sửa đổi đang chạy (`scripts/ci-changes.mjs` quyết định). Các lần chạy thủ công luôn triển khai.
- Nếu `/api/health` thất bại sau khi triển khai, quy trình làm việc định tuyến lưu lượng truy cập quay lại bản sửa đổi trước đó.

CI chạy trên `ubuntu-latest` từ ngày 19/11/2026, vì repo là công khai. Một pull request chỉ chạy `check` và `image` khi `scripts/ci-changes.mjs` báo cáo rằng các tệp đã thay đổi có thể làm thay đổi kết quả của chúng. Mọi lần đẩy lên `main` đều chạy tất cả các job.

Thiết lập hoàn tất vào ngày 17/10/2026:

- Tài khoản dịch vụ `monsport-deployer` có 3 vai trò: `roles/run.sourceDeveloper`, `roles/serviceusage.serviceUsageConsumer`, `roles/logging.viewer`. Nó có `roles/iam.serviceAccountUser` trên tài khoản Compute mặc định.
- Pool `github`, provider `monsport-repo`. Provider chỉ chấp nhận token từ `Tlerd/MON-Sport` trên `refs/heads/main`.
- Hai biến repo: `GCP_WIF_PROVIDER` và `GCP_DEPLOY_SA`.

Để triển khai lại thủ công, mở tab Actions, chọn `deploy`, và nhấn `Run workflow`.

### Các route do Rust phục vụ

Workflow deploy đặt biến `RUST_ROUTES`. Biến này liệt kê các tiền tố đường dẫn mà NestJS chuyển tiếp sang máy chủ Rust trong cùng container. Mọi route NestJS dưới một tiền tố đã liệt kê phải có trong `apps/api-rs`.

Để đưa toàn bộ lưu lượng về NestJS, đặt `RUST_ROUTES=off` trong `.github/workflows/deploy.yml`. Mỗi lần deploy chỉ gộp thêm biến, nên chỉ xóa dòng này thì giá trị cũ vẫn còn.

Khi nhận `SIGTERM`, NestJS đóng server rồi đợi tiến trình Rust thoát. Sau 8 giây, NestJS dừng tiến trình Rust.

## 10. Xem nhật ký, dừng

- Xem nhật ký: `gcloud run services logs read monsport --region=$Region --limit=50`.
- Cloud Run không tính phí khi không có yêu cầu nào. Cloud SQL tính phí theo giờ. Để ngừng trả phí khi không sử dụng, chạy `gcloud sql instances patch monsport-db --activation-policy=NEVER`. Chạy lại với `ALWAYS` để bật lại. Lưu trữ và sao lưu vẫn tính phí khi instance đang dừng.

Lệnh `gcloud sql instances delete monsport-db` xóa cơ sở dữ liệu vĩnh viễn, bao gồm cả các bản sao lưu. Chỉ chạy lệnh này khi bạn loại bỏ hoàn toàn bản build đám mây.

## Nguồn tham khảo

- Cloud SQL, phiên bản PostgreSQL: https://docs.cloud.google.com/sql/docs/postgres/db-versions
- Cloud SQL, tạo một instance: https://docs.cloud.google.com/sql/docs/postgres/create-instance
- Cloud Run kết nối tới Cloud SQL: https://docs.cloud.google.com/sql/docs/postgres/connect-run
- Cloud Run, các secret: https://docs.cloud.google.com/run/docs/configuring/services/secrets
- Cloud Run, triển khai từ mã nguồn: https://docs.cloud.google.com/run/docs/deploying-source-code
- Cloud SQL Auth Proxy: https://docs.cloud.google.com/sql/docs/postgres/connect-auth-proxy
- Bảng giá: https://cloud.google.com/sql/pricing và https://cloud.google.com/run/pricing
