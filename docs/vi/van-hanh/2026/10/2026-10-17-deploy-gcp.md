---
style: ste80
lang: vi
---
<!-- vi: translated from docs/en/van-hanh/2026/10/2026-10-17-deploy-gcp.md sha256:7b7503fb921e. Edit the English file, then run pnpm docs:vi. -->

# Đưa MONSPORT lên Google Cloud

Tài liệu này đưa bản trên `main` lên Google Cloud để chạy thử. Một dịch vụ Cloud Run chạy cả API và trang web. Cloud SQL chạy PostgreSQL 18. Secret Manager giữ chuỗi kết nối, khóa phiên, khóa VAPID của Web Push (mục 7b), khóa Google và khóa eSMS (mục 7c). Lý do chọn cách này nằm ở `docs/vi/adr/2026/10/2026-10-17-0003-google-cloud-run-cloud-sql.md`.

Chạy các lệnh trong PowerShell, tại `D:\MON-Sport`, trên nhánh `main`. Thay `<...>` bằng giá trị của bạn.

## 1. Cài gcloud và đăng nhập

1. Cài Google Cloud CLI: `winget install --id Google.CloudSDK --exact`. Một cách khác là chạy bộ cài `https://dl.google.com/dl/cloudsdk/channels/rapid/GoogleCloudSDKInstaller.exe`.
2. Mở một cửa sổ PowerShell mới.
3. Chạy `gcloud init`. Đăng nhập bằng tài khoản Google của bạn.

## 2. Tạo project và bật billing

```powershell
$Project = "monsport-<chuỗi riêng>"
$Region = "asia-southeast1"
gcloud projects create $Project
gcloud config set project $Project
```

Mở `https://console.cloud.google.com/billing/linkedaccount?project=<project>` và gắn một tài khoản billing. Các bước sau cần billing.

Tạo một ngân sách có cảnh báo tại `Billing > Budgets & alerts`, ví dụ 10 USD mỗi tháng. Cloud SQL tính tiền theo giờ, kể cả khi không ai dùng.

## 3. Bật các API

```powershell
gcloud services enable run.googleapis.com cloudbuild.googleapis.com artifactregistry.googleapis.com sqladmin.googleapis.com secretmanager.googleapis.com
```

## 4. Tạo cơ sở dữ liệu

PostgreSQL 16 trở lên mặc định dùng bản Enterprise Plus, vốn đắt. Ghi rõ `--edition=ENTERPRISE` và hạng máy nhỏ nhất.

```powershell
gcloud sql instances create monsport-db --database-version=POSTGRES_18 --edition=ENTERPRISE --tier=db-f1-micro --region=$Region --storage-size=10 --storage-auto-increase
gcloud sql databases create monsport --instance=monsport-db
$DbPass = -join ((48..57) + (65..90) + (97..122) | Get-Random -Count 32 | ForEach-Object { [char]$_ })
gcloud sql users create monsport --instance=monsport-db --password=$DbPass
$Conn = gcloud sql instances describe monsport-db --format="value(connectionName)"
```

Nếu `db-f1-micro` bị từ chối, thay `--tier=db-f1-micro` bằng `--cpu=1 --memory=3840MB`.

Từ 18/10/2026, instance `monsport-db` có các bảo vệ sau:

- 7 bản sao lưu hằng ngày, bắt đầu lúc 02:00 (giờ `Asia/Ho_Chi_Minh`).
- Khôi phục về một thời điểm (PITR), giữ 7 ngày.
- Chống xóa (deletion protection). Muốn xóa instance, tắt cờ này trước.

Lần migrate đầu tạo extension `btree_gist`. Người dùng do `gcloud sql users create` tạo có quyền làm việc này.

## 5. Lưu hai bí mật

```powershell
$Tmp = New-TemporaryFile
Set-Content -Path $Tmp -NoNewline -Value "postgresql://monsport:$DbPass@localhost/monsport?host=/cloudsql/$Conn"
gcloud secrets create monsport-database-url --data-file=$Tmp
$Session = -join ((48..57) + (65..90) + (97..122) | Get-Random -Count 48 | ForEach-Object { [char]$_ })
Set-Content -Path $Tmp -NoNewline -Value $Session
gcloud secrets create monsport-session-secret --data-file=$Tmp
Remove-Item $Tmp
```

Không dán hai giá trị này vào chat, issue, hay commit.

## 6. Cấp quyền cho tài khoản dịch vụ

Cloud Run và Cloud Build dùng tài khoản dịch vụ Compute Engine mặc định.

```powershell
$Sa = "$(gcloud projects describe $Project --format='value(projectNumber)')-compute@developer.gserviceaccount.com"
foreach ($Role in "roles/cloudsql.client", "roles/secretmanager.secretAccessor", "roles/run.builder") {
  gcloud projects add-iam-policy-binding $Project --member="serviceAccount:$Sa" --role=$Role
}
```

## 7. Deploy

```powershell
gcloud run deploy monsport --source . --region=$Region --allow-unauthenticated --add-cloudsql-instances=$Conn --update-secrets="DATABASE_URL=monsport-database-url:latest,SESSION_SECRET=monsport-session-secret:latest" --memory=512Mi --max-instances=2 --concurrency=60
```

`--concurrency=60` giới hạn số request mà một instance giữ cùng lúc. Mặc định là 80. Mỗi instance có pool 6 kết nối database (`prisma.service.ts`), nên request thêm chỉ chờ trong pool.

Mỗi người xem phòng chờ giữ một slot suốt thời gian kết nối stream. API giới hạn 40 stream mỗi instance (biến `LOBBY_STREAM_MAX`), nên còn 20 slot cho request đặt sân. Người xem thứ 41 nhận một stream trả về mã 200, có một sự kiện `ping` kèm `retry: 30000`, rồi kết thúc. Trình duyệt tự kết nối lại sau 30 giây. Trình duyệt giữ giá trị `retry` cuối cùng, nên ping đầu tiên của mỗi người xem được nhận đặt lại `retry: 3000`, để lần Cloud Run cắt stream kế tiếp chỉ mất khoảng 3 giây. Mã 503 không dùng ở đây, vì `EventSource` dừng hẳn sau mã khác 200.

Hai con số 60 và 40 là ước lượng, chưa qua load test. Hãy tăng cả hai cùng lúc, và chỉ sau khi load test cho thấy còn dư tải. Workflow deploy đặt cùng cờ, nên mỗi lần deploy giữ nguyên giá trị.

Cloud Build dựng image từ `Dockerfile`. Image phục vụ app mobile ở `/app/` từ `MOBILE_DIST`. Mỗi lần container khởi động, nó chạy `prisma migrate deploy` trước khi chạy server. Lệnh in ra một URL dạng `https://monsport-....run.app`.

Kiểm tra:

```powershell
curl.exe https://<url>/api/health
```

Kết quả đúng là `{"status":"ok","db":"up"}`. Mở URL trên điện thoại để xem trang web.

## 7b. Bật Web Push (F-014)

Web Push cần một cặp khóa VAPID. Khóa riêng nằm trong Secret Manager, ghim ở version 1. Khóa công khai và chủ đề là biến môi trường thường. Thiếu một trong ba thì Web Push tắt và API vẫn chạy bình thường. Lý do nằm ở `docs/vi/adr/2026/10/2026-10-20-0005-thong-bao-web-push.md`.

Chạy một lần, trong PowerShell. Lệnh tạo khóa ghi thẳng vào tệp tạm. Không in khóa ra màn hình, không dán vào chat, issue hay commit.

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

Không tạo lại cặp khóa sau khi có người dùng đăng ký. Mỗi đăng ký gắn với khóa công khai lúc tạo, nên khóa mới làm mọi đăng ký cũ mất hiệu lực.

Việc gửi push chạy ngay sau khi API trả lời. Mặc định, Cloud Run giảm CPU của instance khi không có yêu cầu, nên push có thể chậm hơn 30 giây. Cấp CPU luôn bật cho dịch vụ:

```powershell
gcloud run services update monsport --region asia-southeast1 --no-cpu-throttling
```

Cloud Run tính tiền theo thời gian instance sống, không chỉ lúc có yêu cầu. Để quay lại cách tính cũ, chạy lệnh trên với `--cpu-throttling`.

## 7c. Bật đăng nhập Google và OTP (F-004)

Đăng nhập Google và xác minh số qua OTP dùng các secret và biến môi trường sau.

Secret Manager lưu ba secret:
- `monsport-google-client-secret`: ánh xạ vào biến môi trường `GOOGLE_CLIENT_SECRET`.
- `monsport-esms-api-key`: ánh xạ vào biến môi trường `ESMS_API_KEY`.
- `monsport-esms-secret-key`: ánh xạ vào biến môi trường `ESMS_SECRET_KEY`.

Cloud Run cấu hình các biến môi trường:
- `GOOGLE_CLIENT_ID`
- `GOOGLE_REDIRECT_URI`
- `OTP_PROVIDER` (`esms` trên Cloud Run, `dev` khi chạy máy)
- `OTP_DAILY_CAP` (mặc định 200)
- `ESMS_BRANDNAME`

Các biến môi trường khác của API:
- `PUBLIC_ORIGIN`: địa chỉ gốc công khai của dịch vụ, ví dụ `https://monsport-774323404592.asia-southeast1.run.app`. Máy chủ OAuth và MCP dùng nó để tạo địa chỉ metadata. Thiếu biến này thì các đường OAuth trả 404. `deploy.yml` đặt biến này ở mỗi lần deploy.
- `OAUTH_CIMD_HOSTS`: danh sách host được phép làm `client_id` (CIMD) của OAuth, cách nhau bằng dấu phẩy. Mặc định `claude.ai`. Không có đăng ký client động.
- `LOBBY_STREAM_MAX_PER_IP`: số luồng SSE của phòng chờ tối đa cho mỗi IP. Mặc định 4. `LOBBY_STREAM_MAX` giới hạn cả instance (mặc định 40, mục 7).

Lưu ý: mỗi loại cookie dùng một khóa ký riêng. Các cookie phiên cũ không còn hợp lệ: users log in again after this deploy.

## 8. Thêm dữ liệu mẫu (tùy chọn)

App đã có màn hình đăng ký (UC-1) và quản lý đơn vị (UC-10) từ F-003. Để thử app với dữ liệu có sẵn, nạp dữ liệu mẫu: tài khoản, đơn vị, trận và booking mẫu.

Lệnh seed xóa hết dữ liệu trong các bảng. Chỉ chạy nó trước khi có dữ liệu thật.

1. Mở PowerShell tại `D:\MON-Sport`. Lấy lại tên kết nối và mật khẩu, vì một cửa sổ mới không còn các biến của bước 4:

```powershell
$Conn = gcloud sql instances describe monsport-db --format="value(connectionName)"
$DbPass = ((gcloud secrets versions access latest --secret=monsport-database-url) -split "[:@]")[2]
```

2. Tải Cloud SQL Auth Proxy: `https://storage.googleapis.com/cloud-sql-connectors/cloud-sql-proxy/v2.26.2/cloud-sql-proxy.x64.exe`. Đổi tên file thành `cloud-sql-proxy.exe`.
3. Chạy `gcloud auth application-default login`.
4. Trong một cửa sổ khác, chạy `.\cloud-sql-proxy.exe --port 5433 <connection name>`. Lấy `<connection name>` từ biến `$Conn`.
5. Trong cửa sổ có `$DbPass`, đặt một mật khẩu riêng cho các tài khoản mẫu, rồi chạy seed:

```powershell
$env:DATABASE_URL = "postgresql://monsport:$DbPass@localhost:5433/monsport"
$env:SEED_PASSWORD = "<mật khẩu riêng, không dùng monsport123>"
pnpm --filter @monsport/api db:seed
Remove-Item Env:DATABASE_URL, Env:SEED_PASSWORD
```

Các số điện thoại mẫu nằm trong `apps/api/prisma/seed.ts`. Ai có URL và mật khẩu mẫu thì đăng nhập được. Vì vậy, đừng dùng `monsport123` trên bản cloud.

## 9. Tự deploy từ main

Mỗi lần một pull request merge vào `main` và `ci` của commit đó đạt, job `.github/workflows/deploy.yml` deploy bản mới lên Cloud Run. Sau đó job gọi `/api/health`. GitHub không giữ key nào. Google Cloud tin nhánh `main` của repo qua Workload Identity Federation.

Workflow có ba luật:

- Chỉ commit mới nhất của `main` được deploy. Hai merge sát nhau thì commit cũ bị bỏ qua.
- Deploy bị bỏ qua khi từ commit của revision đang chạy tới nay chỉ có file ngoài image đổi (`scripts/ci-changes.mjs` quyết định). Chạy tay luôn deploy.
- Nếu `/api/health` lỗi sau deploy, workflow đưa traffic về revision trước.

CI chạy trên `ubuntu-latest` từ 19/11/2026, vì repo public. Một pull request chỉ chạy `check` và `image` khi `scripts/ci-changes.mjs` báo file đổi có thể đổi kết quả của chúng. Mỗi lần push lên `main` chạy mọi job.

Phần cài đặt đã làm ngày 17/10/2026:

- Tài khoản dịch vụ `monsport-deployer` có 3 role: `roles/run.sourceDeveloper`, `roles/serviceusage.serviceUsageConsumer`, `roles/logging.viewer`. Nó có `roles/iam.serviceAccountUser` trên tài khoản Compute mặc định.
- Pool `github`, provider `monsport-repo`. Provider chỉ nhận token của `Tlerd/MON-Sport` trên `refs/heads/main`.
- Hai biến của repo: `GCP_WIF_PROVIDER` và `GCP_DEPLOY_SA`.

Để deploy lại bằng tay, mở tab Actions, chọn `deploy`, rồi bấm `Run workflow`.

## 10. Xem log, dừng

- Xem log: `gcloud run services logs read monsport --region=$Region --limit=50`.
- Cloud Run không tính tiền khi không có request. Cloud SQL tính tiền theo giờ. Để ngừng trả tiền khi không dùng, chạy `gcloud sql instances patch monsport-db --activation-policy=NEVER`. Chạy lại với `ALWAYS` để bật lại. Dung lượng lưu trữ và bản sao lưu vẫn tính tiền khi instance dừng.

Lệnh `gcloud sql instances delete monsport-db` xóa cơ sở dữ liệu vĩnh viễn, kể cả bản sao lưu. Chỉ chạy lệnh này khi bạn bỏ hẳn bản cloud.

## Nguồn

- Cloud SQL, các phiên bản PostgreSQL: https://docs.cloud.google.com/sql/docs/postgres/db-versions
- Cloud SQL, tạo instance: https://docs.cloud.google.com/sql/docs/postgres/create-instance
- Cloud Run nối với Cloud SQL: https://docs.cloud.google.com/sql/docs/postgres/connect-run
- Cloud Run, bí mật: https://docs.cloud.google.com/run/docs/configuring/services/secrets
- Cloud Run, deploy từ mã nguồn: https://docs.cloud.google.com/run/docs/deploying-source-code
- Cloud SQL Auth Proxy: https://docs.cloud.google.com/sql/docs/postgres/connect-auth-proxy
- Bảng giá: https://cloud.google.com/sql/pricing và https://cloud.google.com/run/pricing
