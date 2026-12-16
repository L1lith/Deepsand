---
title: Cara kerja kotak pasir
description: >-
  Apa yang diberlakukan Deepsand, apa yang Anda putuskan, dan apa yang tidak bisa dijangkau oleh
  sandbox.
---

# Cara kerja kotak pasir

Sederhananya: asisten dapat bekerja di proyek yang Anda pilih dan di folder yang Anda setujui, dan tidak di tempat lain di komputer Anda.

Janji Deepsand sempit dan dapat diuji: kotak pasir dapat menjangkau direktori proyek dan direktori yang Anda berikan secara eksplisit, dan tidak lebih.

## Batasnya

Kontainer tidak memiliki tampilan sistem file host selain dari pengikatan yang dipilih Deepsand. Jalur host lain tidak ada di dalam namespace pemasangan kontainer, jadi tidak ada file host yang bisa dijadikan tujuan escape.

Segala sesuatu yang dijelaskan di sini adalah pertahanan mendalam di atas batas tersebut.

## Apa yang diberlakukan

- Hanya ruang kerja dan hibah eksplisit yang dipasang dari host.
- Spool respons dan direktori status dipasang hanya-baca.
- Soket runtime container ditolak berdasarkan namanya.
- Sistem file root kontainer bersifat hanya baca, dengan sistem file sementara berukuran untuk `/tmp` dan `/run`.
- Tautan simbolik diselesaikan sebelum jalur diperiksa, sehingga tautan tidak dapat menyamarkan target terlarang.
- Hak istimewa dihilangkan sebelum DeepCode dijalankan, dan `no-new-privileges` mencegah hak istimewa tersebut diperoleh kembali.

## Mode jaringan

| Modus | Apa yang diizinkan |
| --- | --- |
| Tidak ada | Hanya titik akhir model yang melalui proksi Deepsand. |
| Diizinkan | Titik akhir model, proksi, dan host atau alamat di daftar yang diizinkan. |
| Internet | Akses internet, dengan rentang lokal dan pribadi diblokir di dalam wadah. |
| Penuh | Akses internet tanpa blok jaringan lokal. Gunakan hanya ketika kotak pasir benar-benar membutuhkan jaringan lokal Anda. |

Nama host yang diizinkan melewati proksi, yang menyelesaikan nama itu sendiri dan menolak hasilnya di ruang alamat pribadi. Alamat yang diizinkan diizinkan secara langsung berdasarkan aturan penampung, karena klien database atau program non-HTTP lainnya tidak dapat menggunakan proksi. Port yang disebutkan dalam entri juga dipublikasikan pada loopback host, tidak pernah pada setiap antarmuka.

## Pratinjau adalah data, bukan kode

Saat asisten menampilkan pratinjau HTML atau gambar, konten divalidasi di host sebelum jendela melihatnya. HTML dibersihkan, skrip dan tautan dihapus, dan dirender dalam iframe dengan atribut `sandbox` kosong dan kebijakan `default-src 'none'`-nya sendiri. JavaScript tidak berjalan, dan pratinjau tidak dapat memuat sumber daya jaringan atau membaca file host.

Gambar harus diselesaikan di dalam `/workspace` atau hibah, berupa file PNG, JPEG, GIF, atau WebP yang dikenali, dan diteruskan ke jendela sebagai data, bukan sebagai jalur host. Carousel menerapkan validasi yang sama ke setiap slide dan memiliki batas ukuran total.

Tombol, kolom teks, kolom gambar, kolom file, dan formulir pertanyaan yang menjawab pratinjau adalah kontrol host asli di luar iframe. Asisten tidak dapat memberikan panggilan balik atau URL. Jawaban pratinjau adalah data untuk model, tidak pernah memberikan izin: jawaban tidak dapat menambahkan mount, mengizinkan host, atau mengungkap rahasia. Menutup dan memblokir adalah keputusan antarmuka; pemblokiran mematikan kemampuan tampilan untuk proyek tersebut. **Hentikan proses agen** adalah tindakan operator lokal, bukan jawaban atau hibah: ia menutup permintaan dan mengirimkan interupsi Esc yang sama dengan terminal.

Pengunggahan bidang gambar dan file melalui jalur lampiran yang sama dengan yang dijatuhkan terminal: file sudah ada di dalam `/workspace` atau hibah diberi nama di tempatnya, file luar memerlukan konfirmasi sebelum disalin, dan hanya jalur kotak pasir yang mencapai model. Saat pratinjau menghentikan sandbox, host mencairkan container hanya untuk salinan tersebut dan menjedanya lagi; giliran agen tetap diblokir pada popup yang tidak terjawab. Byte yang ditempel atau dipilih dibatasi hingga 25 MB, dan file besar mengikuti aturan konfirmasi dan penyimpanan persisten yang sama seperti yang dijelaskan di bawah.

Popup yang dipulihkan adalah file permintaan yang sama dan melewati jalur validasi dan jawaban yang sama. Penanda `deferred` ditulis oleh host di direktori status, yang dilihat oleh kotak pasir sebagai hanya-baca; file permintaan tidak dapat mengklaimnya. Memutar ulang jawaban akan memberitahu model yang dilanjutkan untuk mengumpulkannya dengan `deepsand_check_request`; ia tidak memberikan apa pun dengan sendirinya. Pemutaran ulang dikirimkan setelah CLI menganggur, dan input diketik sementara itu menunggu hingga selesai.

## Folder yang Anda lampirkan

Menghapus folder adalah keputusan operator yang eksplisit, bukan sesuatu yang dapat dipicu sendiri oleh model. Dialog ini menawarkan izin baca, izin baca/tulis, salinan ke folder masuk sementara kotak pasir, atau pembatalan.

Hibah melewati proses kanonikalisasi, pemeriksaan jalur yang diblokir, dan kebijakan pemasangan yang sama seperti direktori bersama lainnya, dan mungkin memulai ulang sandbox sehingga pemasangan baru dapat ditambahkan. Salinannya masuk ke `/tmp/deepsand-incoming`, yang berada di luar setiap pemasangan dan menghilang saat wadah dibuat ulang. Symlink dan file khusus dilewati, salinan dibatasi, dan model menerima jalur sandbox, bukan jalur host. Membatalkan tidak akan melampirkan apa pun dan membiarkan prompt atau popup seperti semula.

Satu file yang dijatuhkan di atas 64 MiB disalin ke `/home/deepcode/.deepcode/attachments` dalam volume status yang didukung disk kotak pasir, bukan `/tmp` yang didukung RAM, sehingga unggahan yang sangat besar tidak dapat menghabiskan memori penampung. File berukuran atau di atas 128 MiB juga memerlukan konfirmasi ukuran sebelum byte apa pun disalin, dan file berukuran besar dan dari luar proyek dikonfirmasi satu kali dalam dialog yang sama. Tidak ada tujuan yang berada di dalam mount atau hibah proyek, dan tidak ada yang memperlihatkan jalur host ke model.

## Redaksi rahasia

Sebelum permintaan model meninggalkan kotak pasir, Deepsand mengganti nilai rahasia proyek yang diketahui dan kunci model API di isi permintaan dengan `[SECRET REDACTED]`. Ini juga menyunting nilai-nilai tersebut dari file teks yang disalin oleh host ke dalam kotak pasir, sehingga `.env`, JSON, atau log yang dihapus tidak membawa kredensial ke dalam percakapan secara tidak sengaja. File yang sudah ada di proyek tidak pernah ditulis ulang.

Ini adalah pengurangan kecelakaan, bukan batas kerahasiaan. Ini cocok dengan nilai persisnya dan JSON atau penyandian URL umumnya; ia dapat melewatkan nilai yang dipecah, diubah, atau dikodekan dengan cara lain, nilai yang lebih pendek dari delapan karakter, file biner atau terkompresi, dan lalu lintas yang dikirimkan agen melalui klien berbeda. Itu tidak mengubah header Otorisasi yang mengautentikasi panggilan model.

## Apa yang Anda putuskan

Deepsand tidak pernah memberikan akses secara otomatis. Permintaan sampai kepada Anda dengan jalur, host, alat, atau sumber daya yang diminta, dan kotak pasir tetap dijeda hingga Anda memutuskan.

Permintaan untuk sesuatu yang sudah dimiliki kotak pasir ditolak dengan penjelasan, karena izin otomatis berarti persetujuan yang tidak pernah Anda berikan. Segala sesuatu yang ambigu sampai kepada Anda.

## Apa yang tidak dilindunginya

- Penyedia model dapat melihat konten yang Anda kirim ke sana.
- File yang Anda tempatkan di ruang kerja terlihat di kotak pasir dan dapat diubah atau dihapus.
- Alat atau instruksi model yang salah formatnya masih dapat meminta akses. Keputusan tetap di tangan Anda.
- Docker sendiri berada di luar batas. Selalu perbarui Docker Desktop dan sistem operasi host.

## Baca selengkapnya

Model keamanan penuh, termasuk pengujian yang menegaskan setiap properti, ada di [dokumen/SECURITY.md](https://github.com/L1lith/Deepsand/blob/master/docs/SECURITY.md).

Arsitekturnya dijelaskan di [dokumen/ARSITEKTUR.md](https://github.com/L1lith/Deepsand/blob/master/docs/ARCHITECTURE.md).
