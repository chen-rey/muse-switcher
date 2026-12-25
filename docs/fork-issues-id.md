# Penilaian Isu Upstream (fork chen-rey)

Dinilai dari isi isu asli lucaisgrowing/muse-switcher terhadap kode v1.9.6; fork kini berbasis upstream v1.9.7.

| Isu | Status di fork ini |
|---|---|
| #19 Saran kecil (peringatan proxy duplikat, folder unduhan, hover kuota, hasil tes terakhir, ekspor diagnostik teredaksi) | Sudah ada di upstream v1.9.6: konfirmasi proxy duplikat saat simpan akun, pengaturan folder unduhan, tooltip hover kuota, badge hasil tes proxy dengan status basi, ekspor diagnostik teredaksi. Tidak perlu patch. |
| #12 Tombol kartu akun salah klik saat sidebar dilipat | **Difix di fork**: aksi kartu akun (`.acc-ops`) disembunyikan sampai hover/fokus, kartu aktif tetap menampilkan; seluruh kartu jadi target pindah akun yang stabil. Di perangkat sentuh aksi tetap tampil. |
| #8 Impor backup macOS di Windows error `invalid type: sequence, expected a map` | **Difix di fork**: payload backup dinormalisasi sebelum parse — dictionary Swift Codable yang tiba sebagai array bergantian `[key, value, ...]` (accountCookies, plugin config, webhook headers) dan memberRoles bentuk map/array bergantian diubah ke bentuk yang diharapkan model Windows. Ada unit test `normalizes_macos_swift_dictionary_shapes`. Tanpa file backup asli pelapor, verifikasi akhir tetap perlu file contohnya. |
| #22 Commander dispatch tidak sampai ke akun latar (Windows) | Sudah diperbaiki upstream: `apply_layout_locked` menjaga WebView anggota grup yang bekerja tetap `show()` di luar layar ukuran penuh, tidak di-hide. |
| #23 Chatroom dispatch khusus + polling balasan | **Diperbaiki upstream v1.9.7** (pengerasan isolasi preamble/tool-call polling) dan kini masuk fork lewat penggabungan v1.9.7. Selector persetujuan Mandarin tradisional juga ditambah upstream (#28). |
| #25/#20/#21/#16/#14/#3 (Android, HarmonyOS, fitur besar, auto-approve semua izin, pool proxy) | Di luar cakupan fork Windows ini. #14 (auto-approve semua izin) sengaja **tidak** diterapkan demi keamanan. |

Default keamanan fork: auto-approve mati, proxy Muse Code mati (Direct Mode), relay/vault mati, plugin komunitas tidak diaktifkan, tanpa telemetri baru.
