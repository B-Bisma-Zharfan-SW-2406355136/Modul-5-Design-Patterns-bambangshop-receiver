# BambangShop Receiver App
Tutorial and Example for Advanced Programming 2024 - Faculty of Computer Science, Universitas Indonesia

---

## About this Project
In this repository, we have provided you a REST (REpresentational State Transfer) API project using Rocket web framework.

This project consists of four modules:
1.  `controller`: this module contains handler functions used to receive request and send responses.
    In Model-View-Controller (MVC) pattern, this is the Controller part.
2.  `model`: this module contains structs that serve as data containers.
    In MVC pattern, this is the Model part.
3.  `service`: this module contains structs with business logic methods.
    In MVC pattern, this is also the Model part.
4.  `repository`: this module contains structs that serve as databases.
    You can use methods of the struct to get list of objects, or operating an object (create, read, update, delete).

This repository provides a Rocket web framework skeleton that you can work with.

As this is an Observer Design Pattern tutorial repository, you need to implement a feature: `Notification`.
This feature will receive notifications of creation, promotion, and deletion of a product, when this receiver instance is subscribed to a certain product type.
The notification will be sent using HTTP POST request, so you need to make the receiver endpoint in this project.

## API Documentations

You can download the Postman Collection JSON here: https://ristek.link/AdvProgWeek7Postman

After you download the Postman Collection, you can try the endpoints inside "BambangShop Receiver" folder.

Postman is an installable client that you can use to test web endpoints using HTTP request.
You can also make automated functional testing scripts for REST API projects using this client.
You can install Postman via this website: https://www.postman.com/downloads/

## How to Run in Development Environment
1.  Set up environment variables first by creating `.env` file.
    Here is the example of `.env` file:
    ```bash
    ROCKET_PORT=8001
    APP_INSTANCE_ROOT_URL=http://localhost:${ROCKET_PORT}
    APP_PUBLISHER_ROOT_URL=http://localhost:8000
    APP_INSTANCE_NAME=Safira Sudrajat
    ```
    Here are the details of each environment variable:
    | variable                | type   | description                                                     |
    |-------------------------|--------|-----------------------------------------------------------------|
    | ROCKET_PORT             | string | Port number that will be listened by this receiver instance.    |
    | APP_INSTANCE_ROOT_URL   | string | URL address where this receiver instance can be accessed.       |
    | APP_PUUBLISHER_ROOT_URL | string | URL address where the publisher instance can be accessed.       |
    | APP_INSTANCE_NAME       | string | Name of this receiver instance, will be shown on notifications. |
2.  Use `cargo run` to run this app.
    (You might want to use `cargo check` if you only need to verify your work without running the app.)
3.  To simulate multiple instances of BambangShop Receiver (as the tutorial mandates you to do so),
    you can open new terminal, then edit `ROCKET_PORT` in `.env` file, then execute another `cargo run`.

    For example, if you want to run 3 (three) instances of BambangShop Receiver at port `8001`, `8002`, and `8003`, you can do these steps:
    -   Edit `ROCKET_PORT` in `.env` to `8001`, then execute `cargo run`.
    -   Open new terminal, edit `ROCKET_PORT` in `.env` to `8002`, then execute `cargo run`.
    -   Open another new terminal, edit `ROCKET_PORT` in `.env` to `8003`, then execute `cargo run`.

## Mandatory Checklists (Subscriber)
-   [x] Clone https://gitlab.com/ichlaffterlalu/bambangshop-receiver to a new repository.
-   **STAGE 1: Implement models and repositories**
    -   [x] Commit: `Create Notification model struct.`
    -   [x] Commit: `Create SubscriberRequest model struct.`
    -   [x] Commit: `Create Notification database and Notification repository struct skeleton.`
    -   [x] Commit: `Implement add function in Notification repository.`
    -   [x] Commit: `Implement list_all_as_string function in Notification repository.`
    -   [x] Write answers of your learning module's "Reflection Subscriber-1" questions in this README.
-   **STAGE 2: Implement services and controllers**
    -   [x] Commit: `Create Notification service struct skeleton.`
    -   [x] Commit: `Implement subscribe function in Notification service.`
    -   [x] Commit: `Implement subscribe function in Notification controller.`
    -   [x] Commit: `Implement unsubscribe function in Notification service.`
    -   [x] Commit: `Implement unsubscribe function in Notification controller.`
    -   [x] Commit: `Implement receive_notification function in Notification service.`
    -   [x] Commit: `Implement receive function in Notification controller.`
    -   [x] Commit: `Implement list_messages function in Notification service.`
    -   [x] Commit: `Implement list function in Notification controller.`
    -   [x] Write answers of your learning module's "Reflection Subscriber-2" questions in this README.

## Your Reflections
This is the place for you to write reflections:

### Mandatory (Subscriber) Reflections

#### Reflection Subscriber-1
<ol>
    <li>
    Dalam aplikasi web yang berjalan secara multi-threading, ada kemungkinan beberapa thread (proses) mencoba mengakses data statis NOTIFICATIONS secara bersamaan. Jika tidak disinkronisasi, hal ini akan memicu Data Race (tabrakan data) yang bisa membuat program crash. Oleh karena itu, kita membutuhkan "kunci" (lock).
    <br>
    <br>
    Kita lebih memilih RwLock (Read-Write Lock) dibandingkan Mutex (Mutual Exclusion) karena karakteristik akses datanya:
    <br>
    <br>
    <ul>
        <li>Mutex sangat kaku: Ia hanya mengizinkan satu thread yang boleh mengakses data pada satu waktu, tidak peduli apakah thread itu cuma mau membaca atau mau menulis data. Jika ada 100 orang mau melihat notifikasi bersamaan, mereka harus mengantre satu per satu.</li>
        <li>RwLock lebih cerdas dan fleksibel: Ia mengizinkan banyak thread pembaca (Reader) secara bersamaan, asalkan tidak ada yang sedang menulis. Namun, jika ada satu thread yang mau menulis/mengubah data (Writer), barulah ia akan mengunci akses untuk semua pihak sampai proses tulis selesai.</li>
    </ul>
    Karena dalam sistem Notifikasi frekuensi orang membaca daftar notifikasi jauh lebih banyak daripada membuat notifikasi baru, RwLock memberikan performa yang jauh lebih cepat dan tidak memblokir antrean pembaca (readers).
    </li>
    <br>
    <li>
    Hal ini dikarenakan prinsip utama bahasa Rust: Fearless Concurrency & Memory Safety.
    Di Java, memodifikasi variabel static dari berbagai fungsi atau thread sangat mudah dilakukan, tetapi Java membebankan tanggung jawab keamanan pada programmer. Jika programmer lupa memasang sinkronisasi, akan terjadi bug yang sangat sulit dilacak.
    <br>
    Sebaliknya, Rust secara default melarang adanya Global Mutable State (Data global yang bisa diubah-ubah) tanpa pengamanan mutlak. Jika sebuah variabel static bisa diubah oleh banyak thread tanpa pelindung, compiler Rust akan langsung menolaknya (error saat kompilasi) untuk mencegah Data Race.
    <br>
    Selain itu, kita menggunakan macro lazy_static! karena variabel static di Rust wajib diinisialisasi pada saat compile-time dengan nilai yang konstan secara ukuran. Struktur data yang dinamis dan menyimpan datanya di Heap memory (seperti Vec atau DashMap) tidak bisa dikalkulasi ukurannya saat compile-time. lazy_static! memecahkan masalah ini dengan menunda proses pembuatan (initialization) variabel tersebut ke saat run-time, tepat ketika variabel tersebut dipanggil untuk pertama kalinya.
    </li>
</ol>

#### Reflection Subscriber-2

<ol>
    <li>
    Untuk bagian lain seperti lib.rs, main.rs, sebelumnya saya belum mengeksplorasi lebih dalam karena saya fokus pada bagian yang wajib diimplementasikan. Namun, setelah saya menyelesaikan implementasi wajib, saya melihat-lihat bagian lain dan menemukan bahwa lib.rs berisi deklarasi modul dan main.rs berisi setup aplikasi Rocket. Saya merasa bahwa struktur ini cukup standar untuk aplikasi web di Rust, jadi saya tidak terlalu kesulitan untuk memahaminya.
    <br>
    lib.rs berfungsi sebagai titik masuk untuk mendeklarasikan modul-modul yang ada di dalam proyek, sehingga memudahkan kita untuk mengorganisasi kode. Sedangkan main.rs berfungsi untuk menjalankan aplikasi, di mana kita bisa melihat bagaimana Rocket diinisialisasi dan endpoint-endpoint apa saja yang didaftarkan.
    </li>
    <br>
    <li>
    Menambah banyak Receiver sangat mudah. Hanya tinggal menjalankan aplikasinya, lakukan subscribe, dan Publisher akan otomatis menambahkannya ke daftarnya tanpa perlu mengubah kode Publisher sama sekali.
    <br>
    Tapi, menambah banyak aplikasi Main (Publisher) saat ini SULIT. Karena data subscriber kita simpan di memori komputer masing-masing (in-memory lewat lazy_static). Kalau ada 2 aplikasi Main, Main A tidak tahu daftar subscriber yang ada di Main B. Kita butuh database beneran (seperti PostgreSQL) atau Message Broker (seperti RabbitMQ) untuk menyambungkan mereka berdua.
    </li>
    <br>
    <li>
    Saya sendiri belum pernah membuat test sendiri di postman, jadi saya belum bisa memberikan jawaban yang pasti. Namun, saya rasa membuat test di postman cukup mudah karena kita bisa langsung menulis skrip JavaScript untuk memeriksa respons dari API setelah melakukan request. Kita bisa menggunakan fitur "Tests" di Postman untuk menulis skrip yang akan dijalankan setelah menerima respons, sehingga kita bisa memverifikasi apakah API bekerja sesuai dengan yang diharapkan.
    </li>
</ol>
