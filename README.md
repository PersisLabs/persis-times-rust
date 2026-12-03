# persis-times (Rust)

Library hisab **PERSIS TIMES** untuk Rust: waktu salat, arah kiblat, kalender Hijriah (MABIMS / Wujudul Hilal /
Ummul Qura / Turki-KHGT), hisab awal bulan, visibilitas hilal, serta gerhana Bulan dan Matahari. Posisi Matahari
**VSOP87D** dan Bulan **ELPMPP02**.

Port 1:1 dari package Dart [`persis_times`](https://pub.dev/packages/persis_times) (mesin hisab aplikasi PERSIS TIMES,
Dewan Hisab dan Rukyat PP Persatuan Islam), diuji paritas terhadap fixture
[persis-times-fixtures](https://github.com/PersisLabs/persis-times-fixtures).

> **Status: sedang diport** (lihat [issue #1](https://github.com/PersisLabs/persis-times-rust/issues/1)).

Port lain:

- JavaScript/TypeScript [`@persislabs/persis-times`](https://github.com/PersisLabs/falak-libs/tree/main/packages/persis-times)
- PHP [`persislabs/persis-times`](https://github.com/PersisLabs/persis-times-php)
- Java/Kotlin [`io.github.persislabs:persis-times`](https://github.com/PersisLabs/persis-times-java)
- Go [`github.com/PersisLabs/persis-times-go`](https://github.com/PersisLabs/persis-times-go)

## Pengembangan

```bash
./scripts/fetch-fixtures.sh   # unduh fixture paritas (versi + sha256 dipin)
cargo test --release
```

Butuh **Rust 1.85** atau lebih baru. Panduan port: [PORTING.md](PORTING.md).

## Lisensi

MIT
