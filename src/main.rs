use actix_web::{get, App, HttpResponse, HttpServer, Responder};
use actix_files as fs;
use tera::Tera;
use tera::Context;

// Inisialisasi sistem templat
fn init_templates() -> Tera {
    Tera::new("templates/**/*.html").expect("Gagal memuat berkas templat")
}

#[get("/")]
async fn beranda(tera: actix_web::web::Data<Tera>) -> impl Responder {
    let mut konteks = Context::new();
    konteks.insert("judul_halaman", "Beranda | Portofolio Saya");
    konteks.insert("halaman_aktif", "beranda");
    
    let konten = tera.render("index.html", &konteks)
        .expect("Gagal merender halaman beranda");
    
    HttpResponse::Ok().content_type("text/html").body(konten)
}

#[get("/tentang")]
async fn tentang(tera: actix_web::web::Data<Tera>) -> impl Responder {
    let mut konteks = Context::new();
    konteks.insert("judul_halaman", "Tentang Saya | Portofolio Saya");
    konteks.insert("halaman_aktif", "tentang");
    
    let konten = tera.render("tentang.html", &konteks)
        .expect("Gagal merender halaman tentang");
    
    HttpResponse::Ok().content_type("text/html").body(konten)
}

#[get("/proyek")]
async fn proyek(tera: actix_web::web::Data<Tera>) -> impl Responder {
    let mut konteks = Context::new();
    konteks.insert("judul_halaman", "Proyek Saya | Portofolio Saya");
    konteks.insert("halaman_aktif", "proyek");
    
    // Contoh data proyek
    let daftar_proyek = vec![
        ("Aplikasi Manajemen Keuangan", "Aplikasi untuk mencatat dan mengelola pemasukan serta pengeluaran keuangan pribadi.", "Rust, Actix Web, SQLite"),
        ("Sistem Informasi Sekolah", "Sistem untuk mengelola data siswa, guru, dan nilai akademik.", "Python, Django, PostgreSQL"),
        ("Website Toko Online", "Toko daring dengan fitur keranjang belanja dan pembayaran daring.", "JavaScript, React, Node.js"),
    ];
    konteks.insert("daftar_proyek", &daftar_proyek);
    
    let konten = tera.render("proyek.html", &konteks)
        .expect("Gagal merender halaman proyek");
    
    HttpResponse::Ok().content_type("text/html").body(konten)
}

#[get("/kontak")]
async fn kontak(tera: actix_web::web::Data<Tera>) -> impl Responder {
    let mut konteks = Context::new();
    konteks.insert("judul_halaman", "Kontak Saya | Portofolio Saya");
    konteks.insert("halaman_aktif", "kontak");
    
    let konten = tera.render("kontak.html", &konteks)
        .expect("Gagal merender halaman kontak");
    
    HttpResponse::Ok().content_type("text/html").body(konten)
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // Muat templat sekali saat aplikasi berjalan
    let templat = actix_web::web::Data::new(init_templates());

    println!("Server berjalan di http://localhost:8080");

    HttpServer::new(move || {
        App::new()
            .app_data(templat.clone())
            .service(beranda)
            .service(tentang)
            .service(proyek)
            .service(kontak)
            // Melayani berkas statis jika dibutuhkan (misal: gambar, CSS terpisah)
            .service(fs::Files::new("/statis", "./statis").show_files_listing())
    })
    .bind(("0.0.0.0", 8080))?
    .run()
    .await
}
