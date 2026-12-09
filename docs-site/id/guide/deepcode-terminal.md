---
title: Menggunakan terminal DeepCode
description: >-
  Cara menggunakan DeepCode CLI di dalam Deepsand, perintah garis miring utamanya dan pintasan
  keyboard.
---

# Menggunakan terminal DeepCode

Deepsand menjalankan [DeepCode CLI](https://github.com/lessweb/deepcode-cli) di dalam kotak pasir. Tab **Terminal** adalah sesi DeepCode langsung: ketik permintaan dalam bahasa normal, atau gunakan salah satu perintah garis miring DeepCode untuk mengontrol sesi.

Anda tidak menginstal DeepCode di mesin Anda sendiri. Deepsand memulai CLI di wadah proyek, di mana ia dapat melihat `/workspace` dan direktori yang telah Anda bagikan.

Pelajari lebih lanjut di [Halaman beranda proyek DeepCode](https://deepcode.vegamo.cn/) atau di [Repositori DeepCode](https://github.com/lessweb/deepcode-cli).

## Mulai sesi

1. Pilih proyek di sidebar.
2. Tekan **Berlari**.
3. Tunggu hingga kotak pasir dimulai. Jika gambar tidak ada, Deepsand akan membuatnya terlebih dahulu dan menampilkan output build di **Aktivitas**.
4. Terminal DeepCode muncul ketika CLI siap.

Menghentikan kotak pasir akan mengakhiri wadah. Memulai proyek lagi akan melanjutkan percakapan DeepCode sebelumnya jika ada.

## Mode Agen dan Shell

Terminal memiliki dua mode, dipilih di atas terminal:

- **Agen** adalah sesi DeepCode yang dijelaskan di halaman ini.
- **Kerang** membuka `bash -l` sebagai pengguna sandbox di dalam container yang sedang berjalan. Ia melihat `/workspace` dan hibah proyek, dan berguna untuk memeriksa file atau menjalankan perintah tanpa menanyakan modelnya.

Peralihan antar mode membuat proses dan percakapan agen berjalan sendirian. Deepsand mengecat ulang terminal pada saklar daripada meninggalkan panel kosong. Mode **Kerang** masih berjalan di dalam root read-only dan batas izin sandbox; ia tidak dapat menginstal paket atau menjangkau apa pun yang belum dimiliki oleh container.

## Minta DeepCode untuk melakukan sesuatu

Ketik permintaan normal dan tekan **Memasuki**. Misalnya:

```text
Find the failing test in this project and explain what is wrong.
```

DeepCode dapat membaca dan mengedit file di ruang kerja, menjalankan perintah, dan menggunakan alat yang dipilih untuk proyek tersebut. Anda tetap memegang kendali: ketika memerlukan sesuatu di luar ruang kerja, Deepsand menjeda kotak pasir dan menanyakannya terlebih dahulu.

## Perintah garis miring utama

Perintah garis miring dimulai dengan `/`. Mengetik `/` sendiri akan membuka menu perintah.

| Perintah | Apa fungsinya |
| --- | --- |
| `/new` | Mulai percakapan baru |
| `/resume` | Pilih percakapan sebelumnya untuk melanjutkan |
| `/fork` | Cabangkan percakapan saat ini |
| `/continue` | Lanjutkan percakapan aktif, atau pilih salah satu untuk dilanjutkan |
| `/model` | Ganti model, cara berpikir dan upaya penalaran |
| `/raw` | Alihkan mode tampilan: Scrollback Normal, Ringan, atau Mentah |
| `/init` | Buat file `AGENTS.md` dengan instruksi proyek |
| `/skills` | Buat daftar keterampilan yang tersedia untuk DeepCode |
| `/mcp` | Tampilkan status server MCP dan alat yang tersedia |
| `/undo` | Kembalikan kode, percakapan atau keduanya ke poin sebelumnya |
| `/exit` | Keluar dari DeepCode |

Sebuah proyek mungkin sudah memiliki `AGENTS.md`; periksa sebelum menggunakan `/init` agar tidak mengganti petunjuk yang sudah ada.

## Pintasan keyboard

| Kunci | Aksi |
| --- | --- |
| `Enter` | Kirim perintah |
| `Shift+Enter` | Sisipkan baris baru alih-alih mengirimkan |
| `Ctrl+J` | Sisipkan baris baru |
| `Ctrl+C` atau `Ctrl+Shift+C` | Salin pilihan terminal |
| `Ctrl+T` | Interupsi putaran atau proses model yang sedang berjalan |
| `Esc` | Interupsi giliran model saat ini |
| `Ctrl+V`, `Ctrl+Shift+V` atau `Shift+Insert` | Tempel teks, gambar, atau file |
| `Ctrl+D` dua kali | Keluar dari DeepCode |

`Enter` mengirimkan. `Shift+Enter` dan `Ctrl+J` menyisipkan jeda baris, dan teks multi-baris yang ditempelkan dinormalisasi ke umpan baris sehingga teks tersebut mempertahankan barisnya alih-alih mengirimkan satu kali per baris. Ini penting karena terminal tidak dapat memasukkan Shift ke dalam byte yang dikirim Enter; Deepsand menerjemahkan pintasan ke jalur baris baru yang sama dengan yang sudah dipahami CLI.

`Ctrl+C` menyalin pilihan, dan tanpa pilihan, ia tidak melakukan apa pun: ia bukan lagi interupsi. Gunakan `Ctrl+T` untuk menghentikan giliran atau perintah yang sedang berjalan; `Esc` juga masih mengganggu pergantian model saat ini. Setelah menyela, Anda dapat mengetikkan permintaan lain; kotak pasir tidak dimulai ulang.

## Menempelkan file dan tangkapan layar

`Ctrl+V` (atau `Ctrl+Shift+V`, `Shift+Insert`, atau **Pasta** menu konteks) menangani teks, gambar, dan file:

- Teks dimasukkan ke dalam prompt, tanpa mengirimkannya. Teks multi-baris mempertahankan jeda barisnya.
- Gambar atau file dari clipboard disalin ke kotak pasir dan jalurnya dimasukkan ke dalam prompt.
- Tinjau teks atau jalur yang disisipkan dan tekan `Enter` saat Anda siap mengirimkannya.

## Menjatuhkan file dan folder ke terminal

Seret satu atau lebih file ke terminal dan jalurnya dimasukkan ke dalam prompt sebagai teks; tidak ada yang dikirim sampai Anda menekan `Enter`.

- File di dalam folder proyek, atau di dalam direktori yang Anda bagikan dengan proyek, dirujuk ke tempat kotak pasir sudah melihatnya (`/workspace/...` atau `/grants/...`). Tidak ada yang disalin.
- File dari mana pun disalin ke `/tmp/deepsand-incoming` di dalam kotak pasir, dan Deepsand bertanya terlebih dahulu. Folder tersebut bukan bagian dari repositori mana pun, sehingga file yang dijatuhkan tidak dapat dimasukkan ke dalam commit, dan file tersebut akan hilang saat kotak pasir dibuat ulang. Dialog memiliki saklar **Jangan peringatkan aku lagi**, yang pengaturannya sama dengan **Pengaturan → Perilaku → Peringatkan sebelum membuang file dari luar proyek**.
- Folder yang dijatuhkan akan membuka keputusan: **Berikan akses baca**, **Berikan akses baca/tulis**, **Salin itu**, atau **Membatalkan**. Hibah menambahkan folder tersebut ke izin proyek dan dapat memulai ulang kotak pasir sehingga dapat dipasang; salinannya segera dikirim ke `/tmp/deepsand-incoming`. Symlink dan file khusus dilewati, dan folder besar dibatasi.
- **Membatalkan** kembali ke terminal atau popup yang sama tanpa melampirkan apa pun, dan membiarkan teks apa pun sudah diketik di tempatnya.
- Jika satu file tidak dapat dilampirkan, file lainnya tetap dimasukkan dan alasannya dilaporkan; setetes yang buruk tidak membuang yang baik.
- Saat Deepsand menyalin file teks, rahasia proyek yang diketahui dan kunci model diganti dengan `[SECRET REDACTED]`. File yang sudah ada dalam proyek tidak pernah ditulis ulang; permintaan model disunting secara terpisah sebagai penghalang.

## Pratinjau dari asisten

Terminal bukan satu-satunya tempat DeepCode dapat berkomunikasi. Jika mode antarmuka agen proyek diaktifkan — tampilan gambar diaktifkan secara default, sementara pratinjau HTML diikutsertakan — asisten dapat menampilkan pratinjau HTML statis, tangkapan layar, atau carousel gambar dalam overlay di terminal. Itu dapat menambahkan tombol, bidang teks, bidang gambar, bidang file atau formulir pertanyaan singkat di bawah pratinjau, dan labelnya adalah kata-katanya sendiri.

Pratinjau bukanlah dialog izin. Itu tidak dapat menjalankan JavaScript, memuat konten jarak jauh, membaca file host atau memberikan akses. **×** merah menutupnya, tombol empat sudut menjadikannya layar penuh, dan menu **…** dapat menghentikan proses agen saat ini atau memblokir kemampuan tampilan untuk proyek tersebut. **Hentikan proses agen** menutup popup dan mengirimkan Esc ke agen; proyek tetap berjalan. Menutup biasanya memungkinkan model melanjutkan hasilnya. Layar penuh diingat secara terpisah untuk HTML dan gambar.

Jika pratinjau atau permintaan izin yang belum terjawab terbuka saat sesi berhenti, aplikasi ditutup, atau Docker Desktop tertidur, Deepsand menyimpannya dalam cache dan membukanya kembali pada Proses berikutnya. Munculan mengatakan itu telah dipulihkan; menjawabnya akan memasukkan keputusan itu kembali ke percakapan yang dilanjutkan, dan Deepsand mengirimkan jawaban antrean tersebut setelah CLI tidak digunakan. Input yang diketik pada saat penyerahan menunggu sampai selesai. Lihat [Fitur desktop](./desktop) untuk perilaku popup yang dipulihkan dan waktu idle.

## Tetap up to date

DeepCode CLI dipasang di dalam gambar kotak pasir, dan kotak pasir tidak dapat memperbarui dirinya sendiri. Sebelum setiap memulai, Deepsand menanyakan npm apa rilis terbaru dan, jika gambar memiliki versi yang lebih lama, buat ulang bagian gambar tersebut terlebih dahulu — sehingga terminal tidak pernah terbuka pada versi yang sudah meminta Anda untuk memperbarui. Jawabannya diingat selama seperempat jam, jadi ini adalah satu permintaan, bukan satu permintaan per proses, dan jika npm tidak dapat dijangkau, kotak pasir akan dimulai pada versi yang sudah dimilikinya.

## Sesi, model, dan pembatalan

- `/new` dimulai dengan percakapan yang bersih. File proyek tidak dihapus.
- `/resume` dan `/continue` membawa kembali percakapan sebelumnya.
- `/model` mengubah model, cara berpikir, dan upaya penalaran untuk sesi tersebut. Header proyek juga memiliki pemilih model dan penggeser pemikiran; **Seimbang** adalah titik tengah dan pengaturan yang direkomendasikan untuk sebagian besar pekerjaan.
- `/undo` memulihkan kode, percakapan atau keduanya ke titik sebelumnya. Ini adalah cara tercepat untuk mundur dari perubahan yang tidak Anda inginkan.

Riwayat percakapan berada di volume status Deepsand proyek, bukan di repositori Anda.

## Izin dan kotak pasir

Terminal berada di dalam wadah, sehingga ia melihat proyek di `/workspace` dan direktori yang Anda bagikan secara eksplisit, dan tidak ada yang lain di komputer Anda.

Ketika DeepCode meminta direktori lain, tujuan jaringan, alat atau sumber daya lain, Deepsand membekukan kotak pasir dan menampilkan dialog izin.

- **Berikan akses** menerapkan permintaan dan melanjutkan sesi.
- **Tidak sekarang** menolaknya kali ini; DeepCode mungkin bertanya lagi nanti.
- **Jangan bertanya lagi** menolaknya, dan Deepsand kemudian menolak jalur tersebut (dan semua yang ada di bawahnya) atau host itu (dan subdomainnya) itu sendiri, tidak hanya dengan kata-kata. Setiap blok tercantum dalam Izin, di mana Anda dapat mengangkatnya kembali.
- Menyetujui direktori akan membuat ulang kontainer dengan mount baru.

Baca [Cara kerja kotak pasir](./security) sebelum membagikan direktori yang berisi file sensitif.

## Jika terminal tidak mulai

- **Gambarnya hilang:** Deepsand membuatnya terlebih dahulu. Tonton **Aktivitas** untuk kemajuan pembangunan.
- **Docker Desktop tidak berjalan atau macet:** hidupkan dan tunggu hingga mesin selesai dihidupkan. Jika Docker Desktop berjalan tetapi mesinnya tidak menjawab, restart Docker Desktop. Gunakan kontrol **Mulai ulang Docker Desktop…** dalam aplikasi saat Deepsand menampilkannya. Jika tidak, pada Windows klik kanan paus Docker di area notifikasi dan pilih **Mulai ulang**; pada macOS gunakan ikon bilah menu Docker; pada Linux buka menu Docker Desktop **Memecahkan masalah**. Memulai ulang Docker Desktop mengakhiri setiap kontainer di mesin. Lihat [Pertanyaan Umum Docker](./faq#what-if-docker-desktop-is-not-running-or-has-stopped-responding).
- **Kunci API hilang atau ditolak:** buka **Pengaturan** dan simpan kunci yang valid.
- **DeepCode keluar:** tekan **Berlari** lagi. Sesi sebelumnya dapat dilanjutkan dengan `/resume`.

## Halaman terkait

- [Memulai](./getting-started)
- [Dapatkan kunci DeepSeek API](./deepseek-api)
- [Cara kerja kotak pasir](./security)
- [Halaman beranda proyek DeepCode](https://deepcode.vegamo.cn/)
