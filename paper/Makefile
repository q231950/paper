# Match the platforms in Package.swift. Without them rustc links the iOS cdylib for iOS 10,
# which lacks ___chkstk_darwin that aws-lc-sys (rustls, via async-openai) needs.
APPLE_ENV := IPHONEOS_DEPLOYMENT_TARGET=13.0 MACOSX_DEPLOYMENT_TARGET=10.15

apple:
	$(APPLE_ENV) cargo swift package --name Paper --platforms ios --platforms macos
	rm -rf paper-package/RustFramework.xcframework
	cp -r ./Paper/RustFramework.xcframework ./paper-package/RustFramework.xcframework
	sh fix-xcframework.sh paper-package/RustFramework.xcframework

	rm -rf paper-package/Sources/Paper/Paper.swift
	cp ./Paper/Sources/Paper/Paper.swift ./paper-package/Sources/Paper/Paper.swift

apple-release:
	$(APPLE_ENV) cargo swift package --name Paper --platforms ios --release
	rm -rf paper-package/RustFramework.xcframework
	cp -r ./Paper/RustFramework.xcframework ./paper-package/RustFramework.xcframework
	sh fix-xcframework.sh paper-package/RustFramework.xcframework

	rm -rf paper-package/Sources/Paper/Paper.swift
	cp ./Paper/Sources/Paper/Paper.swift ./paper-package/Sources/Paper/Paper.swift

# Android. Output goes to $(ANDROID_OUT):
#   jniLibs/<abi>/libpaper.so   for arm64-v8a, armeabi-v7a and x86_64
#   kotlin/                     the Kotlin bindings, package dev.neoneon.paper
# and the build machine's libpaper, for JVM tests, to $(HOST_OUT).
ANDROID_OUT ?= $(CURDIR)/generated/android
HOST_OUT ?= $(CURDIR)/generated/host
CARGO_TARGET_DIR ?= $(abspath $(CURDIR)/../target)

ANDROID_ABIS := -t arm64-v8a -t armeabi-v7a -t x86_64
# The default features without openai-recommender. List any other default feature here.
ANDROID_FEATURES :=
ANDROID_CARGO_FEATURES := --no-default-features $(if $(strip $(ANDROID_FEATURES)),--features "$(ANDROID_FEATURES)")

# 16 KB page alignment, which Google Play requires. NDK r28 and later do it by default.
PAGE_SIZE_RUSTFLAGS := -C link-arg=-Wl,-z,max-page-size=16384
ANDROID_ENV := \
	CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS="$(PAGE_SIZE_RUSTFLAGS)" \
	CARGO_TARGET_ARMV7_LINUX_ANDROIDEABI_RUSTFLAGS="$(PAGE_SIZE_RUSTFLAGS)" \
	CARGO_TARGET_X86_64_LINUX_ANDROID_RUSTFLAGS="$(PAGE_SIZE_RUSTFLAGS)"

HOST_LIB := libpaper.$(if $(filter Darwin,$(shell uname -s)),dylib,so)

.PHONY: apple apple-release android android-release host kotlin-bindings

android: kotlin-bindings
	$(ANDROID_ENV) cargo ndk $(ANDROID_ABIS) -o $(ANDROID_OUT)/jniLibs build -p paper $(ANDROID_CARGO_FEATURES)

android-release: kotlin-bindings
	$(ANDROID_ENV) cargo ndk $(ANDROID_ABIS) -o $(ANDROID_OUT)/jniLibs build -p paper --release $(ANDROID_CARGO_FEATURES)

# The build machine's libpaper with the Android features, for JVM tests (put HOST_OUT on jna.library.path)
host:
	cargo build -p paper $(ANDROID_CARGO_FEATURES)
	mkdir -p $(HOST_OUT)
	cp $(CARGO_TARGET_DIR)/debug/$(HOST_LIB) $(HOST_OUT)/$(HOST_LIB)

# The Kotlin bindings are generated from the unstripped host library. It has the same exports as the
# Android libraries, whose symbols are stripped in release builds and which uniffi reads metadata from.
kotlin-bindings: host
	rm -rf $(ANDROID_OUT)/kotlin
	cargo run -p uniffi-bindgen -- generate --library $(HOST_OUT)/$(HOST_LIB) --language kotlin --out-dir $(ANDROID_OUT)/kotlin --no-format
