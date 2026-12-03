# Paper

A cli to manage your library account in _Stiftung Hamburger Öffentliche Bücherhallen_.

**To be clear, this repository is neither owned nor endorsed by _Stiftung Hamburger Öffentliche Bücherhallen_.**

## Usage

```
cargo run -- -u A123456789 -p 1234

✔ Pick an item · 👩🏻‍💼👨🏼‍💼 account

┌─────────────────┬───────────────────────────────┐
│ Name            ┆ Jane Doe                      │
├╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┤
│ Address         ┆ 123 Main St                   │
│                 ┆ Anytown, USA                  │
├╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┤
│ Email           ┆ jane.doe@anymail.com          │
├╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┤
│ Membership      ┆ 15/08/2014 - 22/12/2021       │
├╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┤
│ Annual Fee      ┆ € 40,00 (Erwachsene >27 Last) │
├╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┤
│ Account Balance ┆ € 0,00                        │
├╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┤
│ Account Credit  ┆ € 5,00                        │
└─────────────────┴───────────────────────────────┘
? Pick an item ›
❯ 👩🏻‍💼👨🏼‍💼 account
  📚 loans
  ❓ help

✔ Pick an item · 📚 loans

┌───────────────────┬───────────────────────────────────────────────┬────────────┬───────────┬───────────────┐
│ Author            ┆ Title                                         ┆ Due Date   ┆ Renewable ┆ Shelf Mark    │
╞═══════════════════╪═══════════════════════════════════════════════╪════════════╪═══════════╪═══════════════╡
│ Metzger, Wolfgang ┆ Wer arbeitet auf der Baustelle?               ┆ 02/02/2022 ┆       yes ┆ M61 280 691 9 │
├╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┤
│ Henkel, Christine ┆ Tiere im Wald                                 ┆ 02/02/2022 ┆       yes ┆ M61 274 846 9 │
├╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┤
│ Egerkrans, Johan  ┆ Dinosaurier und andere Wesen der Urzeit       ┆ 02/02/2022 ┆       yes ┆ M62 112 017 1 │
├╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┤
│ Jansson, Tove     ┆ Die Mumins - Geschichten aus dem Mumintal     ┆ 19/02/2022 ┆       yes ┆ M61 631 377 9 │
├╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┤
│ Bailey, Ella      ┆ Ein Tag auf unserem blauen Planeten ... in de ┆ 19/02/2022 ┆       yes ┆ M61 631 203 7 │
└───────────────────┴───────────────────────────────────────────────┴────────────┴───────────┴───────────────┘
```

## Make Swift Package

The Swift Package is made of a binary package target which depends on a XCFramework containing the built Rust `paper` library and some Swift headers.

You don't need to do anything except build the XCFramework to get changes in the Rust library reflected in the Swift package:

`$ cd paper; make apple`

For Apple builds the cargo-swift crate is used. **A matching version for the pinned version of uniffi is required**. Please checkout https://github.com/antoniusnaumann/cargo-swift?tab=readme-ov-file#installing-for-a-different-uniffi-version to see what version you need to install using `cargo install cargo-swift@<version> -f`

The current version of cargo-swift compatible with uniffi is **0.9.0**. To install it, run:
`cargo install cargo-swift@^0.9.0`

## Make Kotlin bindings

Android loads paper as a shared library, `libpaper.so`, through the Kotlin bindings that uniffi generates (package `dev.neoneon.paper`, configured in `paper/uniffi.toml`). The Android build differs from the Apple build in two ways:

- TLS is rustls with bundled web PKI roots instead of native-tls, so no OpenSSL is cross-compiled. Apple and Linux builds keep native-tls.
- The `openai-recommender` feature (the OpenAI `Recommender`) is off. It is on by default, so Apple builds and the CLI keep it.

You need rustup, the Android NDK r28 or later (`ANDROID_NDK_HOME` pointing at it) and cargo-ndk. Install the Rust targets and cargo-ndk once:

`$ make prepare-android`

Then build:

`$ cd paper; make android` (debug) or `$ cd paper; make android-release`

This writes to `paper/generated/android` (override with `ANDROID_OUT=<dir>`):

- `jniLibs/arm64-v8a`, `jniLibs/armeabi-v7a`, `jniLibs/x86_64`: `libpaper.so`, linked with 16 KB page alignment, which Google Play requires
- `kotlin/`: the Kotlin bindings

and the build machine's `libpaper` to `paper/generated/host` (override with `HOST_OUT=<dir>`), for JVM tests, where it goes on `jna.library.path`. The Kotlin bindings are generated from this host library, which has the same exports as the Android libraries but keeps its symbols. `make host` and `make kotlin-bindings` build only these two, without the NDK.

The bindings need `net.java.dev.jna:jna` (the AAR on Android, the JAR on the JVM) and `kotlinx-coroutines-core`.

`kotlin-smoke-test/` is a Gradle project that loads the host library through JNA and calls into paper:

`$ cd paper; make kotlin-bindings; cd ../kotlin-smoke-test; gradle test`
