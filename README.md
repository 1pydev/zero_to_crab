# zero_to_crab
Learn Programming language RUST

## 🦀 Rust o'rganish mundarijasi

> Mavzuni o'rganib bo'lgach `[ ]` ni `[x]` ga o'zgartiring.
> Bosqichlar ketma-ket tuzilgan: har biri oldingisiga tayanadi.

---

### 0-bosqich. Kirish va ish muhiti
- [x] 0.1 Rust nima va nima uchun Rust (xotira xavfsizligi, GC yo'qligi, zero-cost abstraksiyalar)
- [x] 0.2 `rustup`, `rustc`, toolchain'lar (stable / beta / nightly)
- [x] 0.3 Cargo asoslari: `new`, `build`, `run`, `check`, `Cargo.toml`, `Cargo.lock`
- [x] 0.4 Ish asboblari: rust-analyzer, `rustfmt`, `clippy`
- [x] 0.5 Birinchi dastur, `println!` / `format!` bilan formatlash
- [x] 0.6 Kompilyator xabarlarini o'qish (`rustc --explain`)

### 1-bosqich. Til asoslari
- [ ] 1.1 O'zgaruvchilar: `let`, `mut`, shadowing
- [ ] 1.2 `const` va `static`
- [ ] 1.3 Skalyar tiplar: butun sonlar, float, `bool`, `char`
- [ ] 1.4 Integer overflow va `as` bilan tip o'zgartirish
- [ ] 1.5 Murakkab tiplar: tuple va array
- [ ] 1.6 Funksiyalar, parametrlar, qaytariladigan qiymat
- [ ] 1.7 Statement va expression farqi
- [ ] 1.8 Izohlar va hujjat izohlari (`//`, `///`, `//!`)
- [ ] 1.9 `if` — expression sifatida
- [ ] 1.10 Sikllar: `loop`, `while`, `for`, range'lar
- [ ] 1.11 `break` / `continue`, label'lar, `loop` dan qiymat qaytarish
- [ ] 1.12 Klaviaturadan o'qish: `std::io::stdin`, `parse()`
- [ ] 🛠 Mashq: harorat konvertori, Fibonacci, FizzBuzz

### 2-bosqich. Ownership — Rustning yuragi
- [ ] 2.1 Stack va heap
- [ ] 2.2 Ownership'ning 3 qoidasi
- [ ] 2.3 Move semantikasi
- [ ] 2.4 `Copy` va `Clone` farqi
- [ ] 2.5 Scope va `drop`
- [ ] 2.6 Reference va borrowing: `&T`
- [ ] 2.7 O'zgaruvchan reference: `&mut T`
- [ ] 2.8 Borrowing qoidalari (bitta `&mut` YOKI ko'p `&`)
- [ ] 2.9 Dangling reference va NLL (non-lexical lifetimes)
- [ ] 2.10 Slice'lar: `&str`, `&[T]`
- [ ] 2.11 `String` va `&str` farqi
- [ ] 2.12 Funksiyaga qiymat berish: egalik, borrow yoki clone — qachon qaysi biri

### 3-bosqich. Struct, Enum va Pattern Matching
- [ ] 3.1 Struct: oddiy, tuple struct, unit struct
- [ ] 3.2 Field init shorthand va struct update sintaksisi
- [ ] 3.3 `impl` bloklari: metodlar, `self` / `&self` / `&mut self`
- [ ] 3.4 Associated funksiyalar (`new()` konstruktor)
- [ ] 3.5 `#[derive(Debug)]` va `{:?}` / `{:#?}`
- [ ] 3.6 Enum: ma'lumot saqlaydigan variantlar
- [ ] 3.7 `Option<T>` — null o'rniga
- [ ] 3.8 `match`: to'liqlik (exhaustiveness), `_`
- [ ] 3.9 Pattern'lar: destructuring, guard (`if`), `@` binding, `|`, range
- [ ] 3.10 `if let`, `while let`, `let else`
- [ ] 3.11 `matches!` makrosi
- [ ] 🛠 Mashq: enum asosidagi kalkulyator, shakllar yuzasini hisoblash

### 4-bosqich. Modullar va loyiha tuzilmasi
- [ ] 4.1 Package, crate (binary va library), crate root
- [ ] 4.2 `mod`, `pub`, ko'rinish (visibility) qoidalari
- [ ] 4.3 Yo'llar: `crate::`, `super::`, `self::`
- [ ] 4.4 `use`, `as`, `pub use` (re-export)
- [ ] 4.5 Modullarni fayllarga ajratish (`mod.rs` va `nom.rs` usuli)
- [ ] 4.6 `pub(crate)`, `pub(super)`
- [ ] 4.7 Tashqi crate'lar: `cargo add`, crates.io, docs.rs, semver
- [ ] 4.8 Cargo workspace (bitta loyihada bir nechta crate)

### 5-bosqich. Kolleksiyalar
- [ ] 5.1 `Vec<T>`: yaratish, qo'shish, o'qish, aylanib chiqish
- [ ] 5.2 `String` chuqur: UTF-8, `bytes()`, `chars()`, nega indeks yo'q
- [ ] 5.3 `HashMap<K, V>` va `entry` API
- [ ] 5.4 `HashSet<T>`
- [ ] 5.5 `BTreeMap` va `BTreeSet` (tartiblangan)
- [ ] 5.6 `VecDeque` va `BinaryHeap`
- [ ] 5.7 Qaysi kolleksiyani qachon tanlash (murakkablik jadvali)
- [ ] 🛠 Mashq: so'zlar chastotasini sanash, LeetCode easy masalalar

### 6-bosqich. Xatolarni boshqarish — asoslar
- [ ] 6.1 `panic!` va qachon ishlatish kerak
- [ ] 6.2 `Result<T, E>` va `match` bilan ishlash
- [ ] 6.3 `unwrap` / `expect` — xavfi va qachon mumkin
- [ ] 6.4 `?` operatori
- [ ] 6.5 `Option` / `Result` kombinatorlari: `map`, `and_then`, `unwrap_or`, `ok_or`
- [ ] 6.6 `main()` dan `Result` qaytarish

### 7-bosqich. Testlash
- [ ] 7.1 `#[test]`, `#[cfg(test)]`, `mod tests`
- [ ] 7.2 `assert!`, `assert_eq!`, `assert_ne!`, o'z xabaringiz bilan
- [ ] 7.3 `#[should_panic]` va `Result` qaytaradigan testlar
- [ ] 7.4 `cargo test` bayroqlari: filtrlash, `--nocapture`, `#[ignore]`
- [ ] 7.5 Integration testlar (`tests/` papkasi)
- [ ] 7.6 Doc testlar
- [ ] 7.7 TDD uslubida ishlash

### 8-bosqich. Generics va Traitlar
- [ ] 8.1 Generic funksiyalar
- [ ] 8.2 Generic struct va enum'lar
- [ ] 8.3 Monomorfizatsiya (generic'lar nega tez)
- [ ] 8.4 Trait e'lon qilish va implement qilish
- [ ] 8.5 Default metodlar
- [ ] 8.6 Trait bound'lar, `where` bloki
- [ ] 8.7 `impl Trait` — argumentda va qaytariladigan tipda
- [ ] 8.8 Standart traitlar: `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `Hash`, `PartialOrd`, `Ord`, `Default`
- [ ] 8.9 `Display` ni qo'lda yozish
- [ ] 8.10 Konversiya traitlari: `From` / `Into`, `TryFrom` / `TryInto`
- [ ] 8.11 `AsRef` va `Borrow`
- [ ] 8.12 Operator overloading (`Add`, `Index`, ...)
- [ ] 8.13 Associated type'lar va generic parametrlar farqi
- [ ] 8.14 Orphan qoidasi va newtype pattern
- [ ] 8.15 Supertrait va blanket implementatsiyalar
- [ ] 8.16 Trait object'lar: `dyn Trait`, `Box<dyn Trait>`, `&dyn Trait`
- [ ] 8.17 Statik va dinamik dispatch, vtable
- [ ] 8.18 Dyn-moslik (object safety) qoidalari

### 9-bosqich. Lifetimes
- [ ] 9.1 Lifetime nima va borrow checker qanday ishlaydi
- [ ] 9.2 Funksiyalarda lifetime annotatsiyalari
- [ ] 9.3 Lifetime elision qoidalari (3 qoida)
- [ ] 9.4 Struct'larda reference saqlash
- [ ] 9.5 `impl` bloklarida lifetime'lar
- [ ] 9.6 `'static` — ikki xil ma'nosi
- [ ] 9.7 Lifetime bound'lar: `T: 'a`
- [ ] 9.8 Generic + trait bound + lifetime birgalikda

### 10-bosqich. Closures va Iterators
- [ ] 10.1 Closure sintaksisi va tip chiqarish
- [ ] 10.2 Capture: borrow, mut borrow, `move`
- [ ] 10.3 `Fn`, `FnMut`, `FnOnce`
- [ ] 10.4 Closure'ni argument qilib berish va qaytarish
- [ ] 10.5 `Iterator` trait va `next()`
- [ ] 10.6 `iter()`, `iter_mut()`, `into_iter()` farqi
- [ ] 10.7 Adapterlar: `map`, `filter`, `enumerate`, `zip`, `chain`, `take`, `skip`, `rev`
- [ ] 10.8 Ko'proq adapterlar: `flat_map`, `filter_map`, `peekable`, `windows`, `chunks`, `scan`
- [ ] 10.9 Iste'molchilar: `collect`, `sum`, `fold`, `count`, `any`, `all`, `find`, `position`, `min_by_key`
- [ ] 10.10 Lazy (dangasa) hisoblash
- [ ] 10.11 `collect` bilan turli natijalar (`Vec`, `HashMap`, `String`, `Result<Vec<_>, _>`)
- [ ] 10.12 O'z iteratoringizni yozish
- [ ] 10.13 `IntoIterator` va `FromIterator`
- [ ] 10.14 Iterator va oddiy sikl tezligi (zero-cost)

### 11-bosqich. Xatolarni boshqarish — professional daraja
- [ ] 11.1 O'z xato tipingiz: enum + `Display` + `std::error::Error`
- [ ] 11.2 `From` orqali xatolarni `?` bilan avtomatik o'girish
- [ ] 11.3 `Box<dyn Error>` — qachon yetarli
- [ ] 11.4 `thiserror` — kutubxonalar uchun
- [ ] 11.5 `anyhow` — ilovalar uchun, `context()`
- [ ] 11.6 Xatolar zanjiri (`source()`)
- [ ] 11.7 Xato dizayni: kutubxona va ilova farqi

### 12-bosqich. 🏗 Amaliy loyiha 1 — CLI dastur
- [ ] 12.1 Argumentlar: `std::env::args` → `clap` (derive)
- [ ] 12.2 Fayllar: `std::fs`, `std::io`, `BufReader`, `BufWriter`
- [ ] 12.3 `Path` va `PathBuf`
- [ ] 12.4 `serde` + `serde_json` / `toml` bilan saqlash
- [ ] 12.5 Exit kodlari, `stderr` ga yozish
- [ ] 12.6 Loyihani `lib.rs` + `main.rs` ga ajratish
- [ ] 12.7 Loyiha: `minigrep` yoki todo CLI — testlari bilan

### 13-bosqich. Smart pointerlar
- [ ] 13.1 `Box<T>`: heap'ga joylash, rekursiv tiplar
- [ ] 13.2 `Deref` trait va deref coercion
- [ ] 13.3 `Drop` trait
- [ ] 13.4 `Rc<T>` — bir nechta egalik
- [ ] 13.5 Interior mutability: `Cell<T>`, `RefCell<T>`
- [ ] 13.6 `Rc<RefCell<T>>` pattern'i
- [ ] 13.7 `Weak<T>` va reference sikllari (xotira oqishi)
- [ ] 13.8 `Cow<'a, T>` — keraksiz clone'dan qochish
- [ ] 🛠 Mashq: linked list, daraxt (tree), graf

### 14-bosqich. Concurrency (ko'p oqimlilik)
- [ ] 14.1 `std::thread::spawn` va `join`
- [ ] 14.2 `move` closure'lar va oqimlar
- [ ] 14.3 Scoped thread'lar (`thread::scope`)
- [ ] 14.4 Kanallar: `mpsc`
- [ ] 14.5 `Mutex<T>` va `RwLock<T>`
- [ ] 14.6 `Arc<T>` va `Arc<Mutex<T>>`
- [ ] 14.7 `Send` va `Sync` traitlari
- [ ] 14.8 Atomic'lar va `Ordering` asoslari
- [ ] 14.9 Deadlock va undan qochish
- [ ] 14.10 `OnceLock` va `LazyLock` (global holat)
- [ ] 14.11 `rayon` — ma'lumotlar parallelizmi
- [ ] 14.12 `crossbeam` kanallari
- [ ] 🛠 Mashq: parallel fayl qayta ishlash, o'z thread pool'ingiz

### 15-bosqich. Async Rust
- [ ] 15.1 Async nima uchun kerak: thread va async farqi
- [ ] 15.2 `async fn`, `.await`, `Future` trait
- [ ] 15.3 Future'lar dangasa: `poll`, `Poll::Ready` / `Poll::Pending`
- [ ] 15.4 Runtime: `tokio` (`#[tokio::main]`, multi-thread va current-thread)
- [ ] 15.5 `tokio::spawn`, task'lar, `JoinHandle`
- [ ] 15.6 `join!`, `try_join!`, `select!`
- [ ] 15.7 `tokio::sync`: `mpsc`, `oneshot`, `broadcast`, `watch`, `Mutex`, `Semaphore`
- [ ] 15.8 Async I/O: `TcpListener`, `TcpStream`, `AsyncRead` / `AsyncWrite`
- [ ] 15.9 Stream'lar (`futures::Stream`, `tokio-stream`)
- [ ] 15.10 Timeout, bekor qilish (cancellation), graceful shutdown
- [ ] 15.11 `spawn_blocking` — bloklovchi kodni async ichida ishlatish
- [ ] 15.12 `Send + 'static` xatolarini tushunish
- [ ] 15.13 `Pin` va `Unpin`
- [ ] 15.14 Trait'larda `async fn`
- [ ] 15.15 Async ichidan: executor, waker, oddiy runtime yozish
- [ ] 🛠 Mashq: async chat server, parallel HTTP so'rovlar

### 16-bosqich. Ilg'or tiplar, traitlar va pattern'lar
- [ ] 16.1 Type alias'lar
- [ ] 16.2 Never tipi `!`
- [ ] 16.3 `Sized`, `?Sized` va DST (dinamik o'lchamli tiplar)
- [ ] 16.4 Funksiya pointerlari (`fn`) va closure farqi
- [ ] 16.5 `PhantomData` va marker traitlar
- [ ] 16.6 Zero-sized tiplar (ZST)
- [ ] 16.7 Const generics (`[T; N]`)
- [ ] 16.8 GAT (generic associated types)
- [ ] 16.9 HRTB: `for<'a>`
- [ ] 16.10 Variance: covariance, contravariance, invariance
- [ ] 16.11 Typestate pattern
- [ ] 16.12 Sealed trait pattern
- [ ] 16.13 Builder pattern
- [ ] 16.14 Extension trait pattern

### 17-bosqich. Makroslar
- [ ] 17.1 `macro_rules!` asoslari
- [ ] 17.2 Fragment turlari (`expr`, `ident`, `ty`, `tt`, ...)
- [ ] 17.3 Takrorlash: `$(...)*`, `$(...),+`
- [ ] 17.4 Gigiyena (hygiene) va `$crate`
- [ ] 17.5 Ilg'or texnikalar: TT muncher, ichki qoidalar
- [ ] 17.6 `cargo expand` bilan tekshirish
- [ ] 17.7 Procedural makroslar: `proc-macro` crate
- [ ] 17.8 `syn`, `quote`, `proc-macro2`
- [ ] 17.9 Derive makroslar
- [ ] 17.10 Attribute makroslar
- [ ] 17.11 Function-like makroslar
- [ ] 17.12 Makroslarda xato xabarlari (`syn::Error`, span'lar)
- [ ] 17.13 Makroslarni testlash (`trybuild`)

### 18-bosqich. Unsafe Rust va FFI
- [ ] 18.1 `unsafe` nima beradi va nima bermaydi
- [ ] 18.2 Raw pointer'lar: `*const T`, `*mut T`
- [ ] 18.3 `unsafe fn` va `unsafe` bloklar
- [ ] 18.4 Unsafe kod ustida xavfsiz abstraksiya qurish
- [ ] 18.5 `static mut`, `unsafe trait`, `union`
- [ ] 18.6 Undefined behavior turlari
- [ ] 18.7 `miri` bilan tekshirish
- [ ] 18.8 C bilan FFI: `extern "C"`, `#[no_mangle]`, `repr(C)`
- [ ] 18.9 `bindgen` va `cbindgen`
- [ ] 18.10 Python bilan: `PyO3` + `maturin`
- [ ] 18.11 PyO3 chuqur: GIL, xatolar, Python obyektlari bilan ishlash
- [ ] 🛠 Mashq: Python uchun tez Rust moduli

### 19-bosqich. Tezlik va xotira (performance)
- [ ] 19.1 Xotira joylashuvi: `size_of`, `align_of`, `repr(C)`, `repr(transparent)`
- [ ] 19.2 Allocation'larni kamaytirish: `with_capacity`, buferni qayta ishlatish
- [ ] 19.3 Benchmark: `criterion`
- [ ] 19.4 Profiling: `perf`, `cargo flamegraph`
- [ ] 19.5 Release profil: `opt-level`, `lto`, `codegen-units`, `panic = "abort"`
- [ ] 19.6 Inlining va `#[inline]`
- [ ] 19.7 Assembly'ni ko'rish (`cargo asm`, Compiler Explorer)
- [ ] 19.8 SIMD asoslari

### 20-bosqich. Ekotizim — real loyihalar uchun crate'lar
- [ ] 20.1 `serde` chuqur: atributlar, custom serializer
- [ ] 20.2 Logging: `tracing`, `tracing-subscriber`
- [ ] 20.3 Konfiguratsiya: `config`, `dotenvy`
- [ ] 20.4 HTTP client: `reqwest`
- [ ] 20.5 Web server: `axum` (router, extractor, state, middleware)
- [ ] 20.6 Ma'lumotlar bazasi: `sqlx` (PostgreSQL)
- [ ] 20.7 gRPC: `tonic`
- [ ] 20.8 WebSocket: `tokio-tungstenite`
- [ ] 20.9 TUI: `ratatui`, `crossterm`
- [ ] 20.10 Tizim ma'lumotlari: `sysinfo`
- [ ] 20.11 Vaqt: `chrono` / `time`
- [ ] 20.12 MCP server: `rmcp`
- [ ] 🛠 Mashq: REST API (`axum` + `sqlx` + `tracing`)

### 21-bosqich. Production darajasi
- [ ] 21.1 Rust API Guidelines va nomlash qoidalari
- [ ] 21.2 Cargo features va shartli kompilyatsiya (`#[cfg]`)
- [ ] 21.3 Edition'lar (2021, 2024) va MSRV
- [ ] 21.4 Docker: multi-stage build, kichik image
- [ ] 21.5 Cross-compilation (`cross`, musl)
- [ ] 21.6 CI: `cargo fmt --check`, `clippy -D warnings`, testlar
- [ ] 21.7 Xavfsizlik: `cargo audit`, `cargo deny`
- [ ] 21.8 Property-based testlash (`proptest`) va fuzzing (`cargo fuzz`)
- [ ] 21.9 Observability: metrikalar, tracing, structured log
- [ ] 21.10 Crate'ni crates.io'ga chiqarish, semver
- [ ] 21.11 Katta loyiha arxitekturasi: workspace, qatlamlar, traitlar orqali dependency injection

### 22-bosqich. Mutaxassis darajasi
- [ ] 22.1 "The Rustonomicon" ni o'qish
- [ ] 22.2 Standart kutubxona manba kodini o'qish (`Vec`, `HashMap`, `Arc`)
- [ ] 22.3 O'z `Vec<T>` ingizni noldan yozish
- [ ] 22.4 Custom allocator'lar (`GlobalAlloc`, `jemalloc`, `mimalloc`)
- [ ] 22.5 Lock-free ma'lumot tuzilmalari, memory ordering chuqur
- [ ] 22.6 `no_std` va embedded asoslari
- [ ] 22.7 WebAssembly (`wasm-bindgen`)
- [ ] 22.8 Kompilyator ichki tuzilishi: HIR, MIR, borrow checker
- [ ] 22.9 Open source Rust loyihalariga hissa qo'shish

---

### 🏗 Katta amaliy loyihalar
- [ ] L1. Todo yoki minigrep CLI (12-bosqichdan keyin)
- [ ] L2. Ko'p oqimli fayl indeksatori (14-bosqichdan keyin)
- [ ] L3. Async chat server (15-bosqichdan keyin)
- [ ] L4. "CLI manager" — htop/btop uslubidagi server monitoring TUI (`ratatui` + `sysinfo`)
- [ ] L5. REST API + PostgreSQL (`axum` + `sqlx`)
- [ ] L6. Rust'da MCP server (`rmcp`)
- [ ] L7. Python loyiha uchun Rust moduli (`PyO3`) — og'ir qismni tezlashtirish
- [ ] L8. O'z derive makrosingiz bilan kichik kutubxona yozib, crates.io'ga chiqarish

### 📚 Asosiy manbalar
- [ ] The Rust Programming Language ("The Book")
- [ ] Rust by Example
- [ ] Rustlings mashqlari
- [ ] Programming Rust (O'Reilly)
- [ ] Rust for Rustaceans (Jon Gjengset)
- [ ] Tokio tutorial + Async Book
- [ ] Zero To Production In Rust
- [ ] The Rustonomicon
