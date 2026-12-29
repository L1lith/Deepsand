---
title: Dapatkan kunci DeepSeek API
description: >-
  Mendaftarlah ke platform DeepSeek API, tambahkan kredit, membuat kunci, dan simpan dengan aman di
  Deepsand.
---

# Dapatkan kunci DeepSeek API

Deepsand memerlukan penyedia model untuk mendukung asisten. Konfigurasi default menggunakan DeepSeek. Halaman ini menjelaskan pembuatan akun, menambahkan kredit, membuat kunci API, dan menyimpannya di Deepsand.

Jika Anda sudah memiliki kunci API dari penyedia lain, lewati ke [Gunakan kunci yang sudah Anda miliki](#use-a-key-you-already-have).

## Sebelum Anda mulai

Anda akan membutuhkan:

- Alamat email atau akun masuk yang didukung.
- Metode pembayaran untuk kredit API.
- Beberapa menit untuk membuat kunci dan menempelkannya ke Deepsand.

DeepSeek API ditagih secara terpisah dari situs web obrolan DeepSeek dan aplikasi seluler. Penambahan pulsa pada platform API inilah yang memungkinkan asisten melakukan permintaan.

## 1. Buat akun DeepSeek

1. Buka [Platform DeepSeek API](https://platform.deepseek.com/).
2. Pilih **Mendaftar** atau **Masuk**.
3. Buat akun dengan alamat email Anda, atau gunakan salah satu opsi masuk yang didukung.
4. Verifikasi alamat email atau nomor telepon Anda jika platform meminta Anda melakukannya.

## 2. Tambahkan kredit

1. Masuk ke platform API.
2. Buka bagian penagihan atau isi ulang di dashboard.
3. Tambahkan jumlah kredit yang ingin Anda gunakan.
4. Selesaikan pembayaran.

API pemakaian dipotong dari saldo ini. Platform ini menunjukkan saldo, penggunaan, dan harga saat ini. Mulailah dengan jumlah kecil saat Anda mencoba Deepsand; Anda dapat menambahkan lebih banyak lagi nanti.

## 3. Buat kunci API

1. Buka bagian **API kunci** pada platform.
2. Pilih **Buat kunci API baru** atau tombol yang setara.
3. Berikan kunci tersebut nama yang Anda kenali, seperti **Deepsand**.
4. Buat kunci dan segera salin.

Kuncinya biasanya hanya ditampilkan sekali. Perlakukan itu seperti kata sandi: siapa pun yang memilikinya dapat membelanjakan kredit di akun Anda.

## 4. Simpan kunci di Deepsand

1. Buka Deepsand.
2. Buka **Pengaturan → Kredensial**.
3. Temukan bidang **API kunci** di bawah kredensial default.
4. Tempelkan kuncinya.
5. Pilih **Simpan kunci**.

Deepsand menyimpan kunci di keystore sistem operasi Anda, bukan di file pengaturannya. Jendela hanya menampilkan empat karakter terakhir setelah disimpan, sehingga Anda dapat mengonfirmasi adanya kunci tanpa memaparkannya lagi.

Kunci seluruh aplikasi digunakan ketika konfigurasi host DeepCode maupun proyek tidak menyediakan kuncinya sendiri. Kunci tingkat proyek masih diutamakan.

## Gunakan kunci yang sudah Anda miliki

Jika Anda sudah memiliki kunci API, Anda tidak perlu membuat akun DeepSeek.

- Untuk menggunakannya untuk setiap proyek, buka **Pengaturan → Kredensial**, masukkan kunci di bidang **API kunci**, dan menyimpannya.
- Untuk menggunakan titik akhir atau model yang berbeda, tetapkan juga URL dasar dan model di **Pengaturan → Kredensial** atau dalam kredensial proyek itu sendiri.
- Untuk menyimpan kunci hanya untuk satu proyek, buka pengaturan proyek tersebut dan masukkan di sana.

Penyedia harus mengekspos API yang dapat dihubungi oleh DeepCode CLI. Jika Anda menggunakan penyedia non-DeepSeek, masukkan URL dasar dan nama modelnya, bukan default DeepSeek.

## Penetapan harga puncak dan di luar puncak

Tarif puncak ("lonjakan") tagihan resmi DeepSeek API selama dua jendela hari kerja: **01:00–04:00 UTC** dan **06:00–10:00 UTC**, Senin sampai Jumat. Jam-jam lainnya, ditambah akhir pekan dan hari libur nasional Tiongkok, berada di luar jam sibuk.

Ketika sebuah proyek memutuskan untuk mencapai titik akhir DeepSeek sendiri, Deepsand menampilkan lencana **Harga lonjakan DeepSeek** atau **DeepSeek di luar jam sibuk** di header. Arahkan kursor ke atasnya untuk melihat jam sibuk setiap hari di zona waktu lokal Anda, atau klik untuk memasang pin pada diagram. Grafik menggunakan waktu AM/PM 12 jam dengan penanda bergerak untuk waktu saat ini. Proyek yang menggunakan URL dasar penyedia lain tidak mendapatkan lencana. Kalender hari libur nasional Tiongkok tidak dilacak, sehingga indikatornya mengikuti jendela hari kerja dan bukan pengecualian hari libur. Lihat [Fitur desktop](./desktop#deepseek-pricing-indicator) untuk perilaku tampilan penuh.

## Jika sesuatu tidak berhasil

- **Kuncinya ditolak:** buat kunci baru di platform dan ganti kunci yang disimpan.
- **Saldonya kosong:** tambahkan kredit ke akun API. Langganan obrolan tidak secara otomatis mendanai penggunaan API.
- **Asisten tidak dapat menghubungi penyedia:** periksa mode jaringan proyek dan daftar yang diizinkan. Titik akhir model harus dapat dijangkau.
- **Anda ingin menghapus kunci:** buka **Pengaturan → Kredensial** dan pilih **Hapus kunci**.

## Halaman terkait

- [Memulai](./getting-started)
- [Apa itu Deepsand?](./what-is-deepsand)
- [Cara kerja kotak pasir](./security)
