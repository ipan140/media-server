# Media Server

Personal cloud storage & media management backend built with **Rust (Axum)**, **PostgreSQL (SQLx)**, **OpenAPI / Swagger UI**, and **Midtrans** payment integration.

## Fitur Utama

- **Auth & Subscription (`/api/v1/auth`):** Register, Login (JWT + Argon2), serta manajemen plan (`free` 1 GB vs `pro` 100 GB).
- **Cloud Storage (`/api/v1/storage`):**
  - Upload & download semua jenis file (PDF, Excel, XML, Video, Audio, Gambar, Source Code).
  - Share link publik dengan opsional masa berlaku.
  - Pencarian & filter berdasarkan nama file, tipe MIME, atau tag.
  - **Folder & Subfolder** (`GET`, `POST`, `DELETE /api/v1/storage/folders/{id}`) serta pemindahan file.
  - **Trash / Recycle Bin** (*soft delete*, *restore*, dan hapus permanen).
  - **Storage Quota** per pengguna & **Chunked Upload** untuk file besar.
  - **Log Histori** aktivitas (`UPLOAD`, `SHARE`, `TRASH`, `RESTORE`, `DELETE_PERMANENT`, `CREATE_FOLDER`).
- **Galeri Foto (`/api/v1/images`):** Album, tag foto, pembuatan thumbnail otomatis, dan resize gambar.
- **Musik & Audio (`/api/v1/audio`):** Ekstraksi metadata ID3 otomatis (`lofty`) dan streaming audio.
- **Dokumen PDF (`/api/v1/documents`):** Gabung (*merge*) dan pisah (*split*) halaman PDF.
- **Payment Gateway (`/api/v1/payments/midtrans`):** Checkout Snap Midtrans & webhook otomatis untuk upgrade ke plan `pro`.
- **Real-time & Keamanan:** WebSocket (`/api/v1/ws`), Rate Limiter, dan Security Headers.

## Arsitektur & Pola Desain

Proyek ini menggunakan **Modular Monolith Architecture** dengan **Clean Layered Architecture (N-Tier)** di setiap modulnya:

- **Modular Monolith:** Seluruh domain bisnis dikompilasi menjadi satu binary executable mandiri tanpa overhead microservices, namun tetap terisolasi per domain di `src/modules/`.
- **Clean Layered Architecture (per modul):**
  - `router.rs` & `handler.rs` — *Presentation Layer* (routing Axum, validasi request, HTTP response).
  - `service.rs` — *Business Logic Layer* (aturan bisnis, validasi kuota, pemrosesan media).
  - `repository.rs` — *Data Access Layer* (query SQLx ke PostgreSQL).
  - `dto.rs` — *Data Transfer Object* (struct request/response & skema OpenAPI).
  - `mod.rs` — registrasi sub-modul.

```text
src/
├── core/               # Konfigurasi, error handling, state, & seeder
├── shared/             # Komponen lintas modul (JWT middleware, rate limiter, pagination, file I/O)
├── modules/            # Domain bisnis terisolasi (auth, storage, media_image, media_audio, document, payment)
└── main.rs             # Bootstrap aplikasi, router, WebSocket, & Swagger UI
```

## Cara Menjalankan

### 1. Konfigurasi `.env`
Pastikan file `.env` sudah diisi:
```env
PORT=3000
DATABASE_URL=postgres://postgres:Cebes1234@localhost:5432/media_server
STORAGE_PATH=./storage
JWT_SECRET=your-secret-key
MIDTRANS_SERVER_KEY=SB-Mid-server-your-key
MIDTRANS_IS_PRODUCTION=false
```

### 2. Jalankan dengan Cargo
```bash
cargo run
```

### 3. Atau Jalankan dengan Docker Compose
```bash
docker compose up -d --build
```

## Dokumentasi API (Swagger UI)
Setelah server berjalan, buka:
- **Swagger UI:** `http://localhost:3000/swagger-ui`
- **OpenAPI JSON:** `http://localhost:3000/api-docs/openapi.json`

Akun demo (seeder otomatis saat tabel `users` kosong):
- Email: `demo@example.com`
- Password: `password123`

## Lisensi
Proyek ini menggunakan lisensi [MIT](LICENSE).
