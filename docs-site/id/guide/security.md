---
title: Cara kerja kotak pasir
description: >-
  Apa yang Deepsand terapkan, apa yang Anda putuskan, dan apa yang tidak bisa dijangkau oleh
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
- Sistem file root kontainer bersifat hanya-baca, dengan sistem file sementara berukuran untuk `/tmp` dan `/run`.
- Tautan simbolik diselesaikan sebelum jalur diperiksa, sehingga tautan tidak dapat menyamarkan target terlarang.
- Hak istimewa dihilangkan sebelum DeepCode berjalan, dan `no-new-privileges` mencegahnya diperoleh kembali.

## Mode jaringan

| Modus | Apa yang diizinkan |
| --- | --- |
| Tidak ada | Hanya titik akhir model yang melalui proksi Deepsand. |
| Diizinkan | Titik akhir model, proksi, dan host atau alamat di daftar yang diizinkan. |
| Internet | Akses internet, dengan rentang lokal dan pribadi diblokir di dalam wadah. |
| Penuh | Akses internet tanpa blok jaringan lokal. Gunakan hanya ketika kotak pasir benar-benar membutuhkan jaringan lokal Anda. |

Nama host yang diizinkan melewati proksi, yang menyelesaikan nama itu sendiri dan menolak hasilnya di ruang alamat pribadi. Alamat yang diizinkan diizinkan secara langsung berdasarkan aturan penampung, karena klien database atau program non-HTTP lainnya tidak dapat menggunakan proksi. Port yang disebutkan dalam entri juga dipublikasikan pada loopback host, tidak pernah pada setiap antarmuka.

## Pratinjau adalah data, bukan kode

Saat asisten menampilkan pratinjau HTML atau gambar, konten divalidasi di host sebelum jendela melihatnya. HTML sudah dibersihkan, skrip dan tautan dihapus, dan dirender dalam iframe dengan atribut `sandbox` kosong dan kebijakan `default-src 'none'` miliknya sendiri. JavaScript tidak berjalan, dan pratinjau tidak dapat memuat sumber daya jaringan atau membaca file host.

Gambar harus diselesaikan di dalam `/workspace` atau hibah, berupa file PNG, JPEG, GIF, atau WebP yang dikenali, dan diteruskan ke jendela sebagai data, bukan sebagai jalur host. Carousel menerapkan validasi yang sama ke setiap slide dan memiliki batas ukuran total.

Tombol, kolom teks, kolom gambar, kolom file, dan formulir pertanyaan yang menjawab pratinjau adalah kontrol host asli di luar iframe. Asisten tidak dapat memberikan panggilan balik atau URL. Jawaban pratinjau adalah data untuk model, tidak pernah memberikan izin: jawaban tidak dapat menambahkan mount, mengizinkan host, atau mengungkap rahasia. Menutup dan memblokir adalah keputusan antarmuka; pemblokiran mematikan kemampuan tampilan untuk proyek tersebut. **Hentikan proses agen** adalah tindakan operator lokal, bukan jawaban atau hibah: tindakan tersebut menutup permintaan dan mengirimkan interupsi Esc yang sama dengan terminal.

Kontrol peninjauan tugas dimiliki oleh host dengan cara yang sama. Untuk tinjauan tugas gambar, asisten hanya memberikan id tugas; Deepsand memvalidasinya, merender tombol tetap **Tandai tugas selesai** dan **Tandai tugas belum selesai** dengan label dan warna tetap, dan menolak label apa pun, warna, bidang hasil atau tindakan tombol tambahan dari asisten. Klik memperbarui daftar tugas proyek di host: selesai menandai tugas selesai, dan tidak lengkap tetap membukanya dan menolak alat penyelesaian kotak pasir untuk tugas tersebut hingga persetujuan selanjutnya. Kebijakan penyelesaian tugas (per tugas atau default global) adalah aturan alur kerja operator yang diberlakukan oleh host, bukan kemampuan kotak pasir; klik tinjauan tugas tidak pernah memberikan folder, tujuan jaringan, alat atau rahasia.

Unggahan gambar dan bidang file melalui jalur lampiran yang sama dengan terminal drop: file sudah ada di dalam `/workspace` atau hibah diberi nama di tempatnya, file luar memerlukan konfirmasi sebelum disalin, dan hanya jalur sandbox yang mencapai model. Saat pratinjau menahan kotak pasir dijeda, tuan rumah mencairkan wadah hanya untuk salinan itu dan menghentikannya lagi; giliran agen tetap diblokir pada popup yang tidak terjawab. Byte yang ditempel atau dipilih dibatasi hingga 25 MB, dan file besar mengikuti aturan konfirmasi dan penyimpanan persisten yang sama seperti yang dijelaskan di bawah.

Popup yang dipulihkan adalah file permintaan yang sama dan melewati jalur validasi dan jawaban yang sama. Penanda `deferred` ditulis oleh host di direktori status, yang dilihat oleh kotak pasir sebagai hanya-baca; file permintaan tidak dapat mengklaimnya. Memutar ulang jawaban akan memberitahu model yang dilanjutkan untuk mengumpulkannya dengan `deepsand_check_request`; ia tidak memberikan apa pun dengan sendirinya. Pemutaran ulang dikirimkan setelah CLI menganggur, dan input diketik sementara itu menunggu hingga selesai.

## Folder yang Anda lampirkan

Menghapus folder adalah keputusan operator yang eksplisit, bukan sesuatu yang dapat dipicu sendiri oleh model. Dialog ini menawarkan izin baca, izin baca/tulis, salinan ke folder masuk sementara kotak pasir, atau pembatalan.

Hibah melewati kanonikalisasi yang sama, pemeriksaan jalur yang diblokir dan kebijakan pemasangan seperti direktori bersama lainnya, dan dapat memulai ulang sandbox sehingga mount baru dapat ditambahkan. Salinannya dikirim ke `/tmp/deepsand-incoming`, yang berada di luar setiap mount dan menghilang ketika container dibuat ulang. Symlink dan file khusus dilewati, salinan dibatasi, dan model menerima jalur sandbox, bukan jalur host. Membatalkan tidak akan melampirkan apa pun dan membiarkan prompt atau popup seperti semula.

Satu file yang dijatuhkan di atas 64 MiB disalin ke `/home/deepcode/.deepcode/attachments` dalam volume status yang didukung disk kotak pasir, bukan `/tmp` yang didukung RAM, jadi unggahan yang sangat besar tidak dapat menghabiskan memori penampung. File pada atau di atas 128 MiB juga memerlukan konfirmasi ukuran sebelum byte apa pun disalin, dan file berukuran besar dan dari luar proyek dikonfirmasi satu kali dalam dialog yang sama. Tidak ada tujuan yang berada di dalam mount atau hibah proyek, dan tidak ada yang memperlihatkan jalur host ke model.

## Redaksi rahasia

Sebelum permintaan model keluar dari kotak pasir, Deepsand menggantikan nilai rahasia proyek yang diketahui dan kunci model API di isi permintaan dengan `[SECRET REDACTED]`. Itu juga menyunting nilai-nilai tersebut dari file teks yang disalin oleh host ke dalam kotak pasir, jadi `.env` terjatuh, JSON atau log tidak membawa kredensial ke dalam percakapan secara tidak sengaja. File yang sudah ada di proyek tidak pernah ditulis ulang.

Ini adalah pengurangan kecelakaan, bukan batas kerahasiaan. Ini cocok dengan nilai persisnya dan JSON atau penyandian URL yang umum; itu bisa melewatkan nilai yang dibagi, diubah atau dikodekan dengan cara lain, nilai yang lebih pendek dari delapan karakter, file biner atau terkompresi, dan lalu lintas yang dikirim agen melalui klien yang berbeda. Itu tidak mengubah header Otorisasi yang mengautentikasi panggilan model.

## Apa yang Anda putuskan

Deepsand tidak pernah memberikan akses secara otomatis. Permintaan sampai kepada Anda dengan jalur, host, alat, atau sumber daya yang diminta, dan kotak pasir tetap dijeda hingga Anda memutuskan.

Permintaan untuk sesuatu yang sudah dimiliki kotak pasir ditolak dengan penjelasan, karena izin otomatis berarti persetujuan yang tidak pernah Anda berikan. Segala sesuatu yang ambigu sampai kepada Anda.

## Apa yang tidak dilindunginya

- Penyedia model dapat melihat konten yang Anda kirim ke sana.
- File yang Anda tempatkan di ruang kerja terlihat di kotak pasir dan dapat diubah atau dihapus.
- Alat atau instruksi model yang formatnya salah masih dapat meminta akses. Keputusan tetap di tangan Anda.
- Docker sendiri berada di luar batas. Selalu perbarui Docker Desktop dan sistem operasi host.

## Baca selengkapnya

Model keamanan lengkap, termasuk pengujian yang menegaskan setiap properti, ada di [dokumen/SECURITY.md](https://github.com/L1lith/Deepsand/blob/master/docs/SECURITY.md).

Arsitekturnya dijelaskan di [dokumen/ARSITEKTUR.md](https://github.com/L1lith/Deepsand/blob/master/docs/ARCHITECTURE.md).
