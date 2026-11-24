# SPDX-FileCopyrightText: (C) 2026 Institute of Software, Chinese Academy of Sciences (ISCAS)
# SPDX-FileCopyrightText: (C) 2026 openRuyi Project Contributors
#
# SPDX-License-Identifier: MulanPSL-2.0


Name:           cloud-hypervisor
Version:        52.0.0
Release:        %autorelease
Summary:        Open source Virtual Machine Monitor (VMM) that runs on top of KVM & MSHV
License:        Apache-2.0 AND BSD-3-Clause
URL:            https://github.com/cloud-hypervisor/cloud-hypervisor
#!RemoteAsset:  sha256:a2ccccea3efe6b57939f36aa6f1a2acf09cb093427335f657d38d48688fd30b3
Source:         https://github.com/cloud-hypervisor/cloud-hypervisor/archive/829676e6403ff3fa711c9e901f90f05737c08b88.tar.gz
BuildSystem:    rust

BuildRequires:  rust-rpm-macros
BuildRequires:  rust >= 1.89.0
BuildRequires:  cargo >= 1.89.0
# FIXME: dependency "micro_http" comes from git; vendor it and add the required BuildRequires.
BuildRequires:  crate(acpi-tables-0.2) >= 0.2.0
BuildRequires:  crate(addr2line-0.25) >= 0.25.1
BuildRequires:  crate(adler2-2) >= 2.0.1
BuildRequires:  crate(aho-corasick-1) >= 1.1.4
BuildRequires:  crate(anstream-1) >= 1.0.0
BuildRequires:  crate(anstyle-1) >= 1.0.14
BuildRequires:  crate(anstyle-parse-1) >= 1.0.0
BuildRequires:  crate(anstyle-query-1) >= 1.1.5
BuildRequires:  crate(anstyle-wincon-3) >= 3.0.11
BuildRequires:  crate(anyhow-1) >= 1.0.102
BuildRequires:  crate(arc-swap-1) >= 1.9.1
BuildRequires:  crate(async-broadcast-0.7) >= 0.7.2
BuildRequires:  crate(async-channel-2) >= 2.5.0
BuildRequires:  crate(async-executor-1) >= 1.14.0
BuildRequires:  crate(async-io-2) >= 2.6.0
BuildRequires:  crate(async-lock-3) >= 3.4.2
BuildRequires:  crate(async-process-2) >= 2.5.0
BuildRequires:  crate(async-recursion-1) >= 1.1.1
BuildRequires:  crate(async-signal-0.2) >= 0.2.14
BuildRequires:  crate(async-task-4) >= 4.7.1
BuildRequires:  crate(async-trait-0.1) >= 0.1.89
BuildRequires:  crate(atomic-waker-1) >= 1.1.2
BuildRequires:  crate(autocfg-1) >= 1.5.1
BuildRequires:  crate(backtrace-0.3) >= 0.3.76
BuildRequires:  crate(bit-set-0.8) >= 0.8.0
BuildRequires:  crate(bit-vec-0.8) >= 0.8.0
BuildRequires:  crate(bitfield-struct-0.10) >= 0.10.1
BuildRequires:  crate(bitfield-struct-0.13) >= 0.13.0
BuildRequires:  crate(bitflags-1) >= 1.3.2
BuildRequires:  crate(bitflags-2) >= 2.11.1
BuildRequires:  crate(block-buffer-0.12) >= 0.12.0
BuildRequires:  crate(blocking-1) >= 1.6.2
BuildRequires:  crate(bumpalo-3) >= 3.20.3
BuildRequires:  crate(byteorder-1) >= 1.5.0
BuildRequires:  crate(cc-1) >= 1.2.63
BuildRequires:  crate(cfg-if-1) >= 1.0.4
BuildRequires:  crate(chacha20-0.10) >= 0.10.0
BuildRequires:  crate(clap-4) >= 4.6.1
BuildRequires:  crate(clap-builder-4) >= 4.6.0
BuildRequires:  crate(clap-lex-1) >= 1.1.0
BuildRequires:  crate(colorchoice-1) >= 1.0.5
BuildRequires:  crate(concat-idents-1) >= 1.1.5
BuildRequires:  crate(concurrent-queue-2) >= 2.5.0
BuildRequires:  crate(const-oid-0.10) >= 0.10.2
BuildRequires:  crate(cpufeatures-0.3) >= 0.3.0
BuildRequires:  crate(crc-any-2) >= 2.5.0
BuildRequires:  crate(crc32fast-1) >= 1.5.0
BuildRequires:  crate(crossbeam-utils-0.8) >= 0.8.21
BuildRequires:  crate(crypto-common-0.2) >= 0.2.2
BuildRequires:  crate(darling-0.23) >= 0.23.0
BuildRequires:  crate(darling-core-0.23) >= 0.23.0
BuildRequires:  crate(darling-macro-0.23) >= 0.23.0
BuildRequires:  crate(debug-helper-0.3) >= 0.3.13
BuildRequires:  crate(dhat-0.3) >= 0.3.3
BuildRequires:  crate(digest-0.11) >= 0.11.3
BuildRequires:  crate(dirs-6) >= 6.0.0
BuildRequires:  crate(dirs-sys-0.5) >= 0.5.0
BuildRequires:  crate(either-1) >= 1.16.0
BuildRequires:  crate(endi-1) >= 1.1.1
BuildRequires:  crate(enumflags2-0.7) >= 0.7.12
BuildRequires:  crate(enumflags2-derive-0.7) >= 0.7.12
BuildRequires:  crate(env-filter-1) >= 1.0.1
BuildRequires:  crate(env-logger-0.11) >= 0.11.10
BuildRequires:  crate(epoll-4) >= 4.4.0
BuildRequires:  crate(equivalent-1) >= 1.0.2
BuildRequires:  crate(errno-0.3) >= 0.3.14
BuildRequires:  crate(event-listener-5) >= 5.4.1
BuildRequires:  crate(event-listener-strategy-0.5) >= 0.5.4
BuildRequires:  crate(fastrand-2) >= 2.4.1
BuildRequires:  crate(fdt-0.1) >= 0.1.5
BuildRequires:  crate(find-msvc-tools-0.1) >= 0.1.9
BuildRequires:  crate(flate2-1) >= 1.1.9
BuildRequires:  crate(flume-0.12) >= 0.12.0
BuildRequires:  crate(fnv-1) >= 1.0.7
BuildRequires:  crate(foldhash-0.1) >= 0.1.5
BuildRequires:  crate(futures-0.3) >= 0.3.32
BuildRequires:  crate(futures-channel-0.3) >= 0.3.32
BuildRequires:  crate(futures-core-0.3) >= 0.3.32
BuildRequires:  crate(futures-executor-0.3) >= 0.3.32
BuildRequires:  crate(futures-io-0.3) >= 0.3.32
BuildRequires:  crate(futures-lite-2) >= 2.6.1
BuildRequires:  crate(futures-macro-0.3) >= 0.3.32
BuildRequires:  crate(futures-sink-0.3) >= 0.3.32
BuildRequires:  crate(futures-task-0.3) >= 0.3.32
BuildRequires:  crate(futures-util-0.3) >= 0.3.32
BuildRequires:  crate(gdbstub-0.7) >= 0.7.10
BuildRequires:  crate(gdbstub-arch-0.3) >= 0.3.3
BuildRequires:  crate(getrandom-0.2) >= 0.2.17
BuildRequires:  crate(getrandom-0.3) >= 0.3.4
BuildRequires:  crate(getrandom-0.4) >= 0.4.2
BuildRequires:  crate(gimli-0.32) >= 0.32.3
BuildRequires:  crate(glob-0.3) >= 0.3.3
BuildRequires:  crate(hashbrown-0.15) >= 0.15.5
BuildRequires:  crate(hashbrown-0.17) >= 0.17.0
BuildRequires:  crate(heck-0.5) >= 0.5.0
BuildRequires:  crate(hermit-abi-0.5) >= 0.5.2
BuildRequires:  crate(hex-0.4) >= 0.4.3
BuildRequires:  crate(hybrid-array-0.4) >= 0.4.12
BuildRequires:  crate(iced-x86-1) >= 1.21.0
BuildRequires:  crate(id-arena-2) >= 2.3.0
BuildRequires:  crate(ident-case-1) >= 1.0.1
BuildRequires:  crate(igvm-0.4) >= 0.4.0
BuildRequires:  crate(igvm-defs-0.4) >= 0.4.0
BuildRequires:  crate(indexmap-2) >= 2.14.0
BuildRequires:  crate(io-uring-0.7) >= 0.7.12
BuildRequires:  crate(iommufd-bindings-0.1) >= 0.1.0
BuildRequires:  crate(iommufd-ioctls-0.1) >= 0.1.0
BuildRequires:  crate(ipnetwork-0.20) >= 0.20.0
BuildRequires:  crate(is-terminal-polyfill-1) >= 1.70.2
BuildRequires:  crate(itertools-0.14) >= 0.14.0
BuildRequires:  crate(itoa-1) >= 1.0.18
BuildRequires:  crate(jiff-0.2) >= 0.2.28
BuildRequires:  crate(jiff-static-0.2) >= 0.2.28
BuildRequires:  crate(jobserver-0.1) >= 0.1.34
BuildRequires:  crate(js-sys-0.3) >= 0.3.99
BuildRequires:  crate(kvm-bindings-0.14) >= 0.14.0
BuildRequires:  crate(kvm-ioctls-0.24) >= 0.24.0
BuildRequires:  crate(landlock-0.4) >= 0.4.5
BuildRequires:  crate(lazy-static-1) >= 1.5.0
BuildRequires:  crate(leb128fmt-0.1) >= 0.1.0
BuildRequires:  crate(libc-0.2) >= 0.2.186
BuildRequires:  crate(libredox-0.1) >= 0.1.17
BuildRequires:  crate(libssh2-sys-0.3) >= 0.3.1
BuildRequires:  crate(libz-sys-1) >= 1.1.29
BuildRequires:  crate(linux-loader-0.13) >= 0.13.2
BuildRequires:  crate(linux-raw-sys-0.12) >= 0.12.1
BuildRequires:  crate(lock-api-0.4) >= 0.4.14
BuildRequires:  crate(log-0.4) >= 0.4.30
BuildRequires:  crate(managed-0.8) >= 0.8.0
BuildRequires:  crate(memchr-2) >= 2.8.1
BuildRequires:  crate(memoffset-0.9) >= 0.9.1
BuildRequires:  crate(miniz-oxide-0.8) >= 0.8.9
BuildRequires:  crate(mintex-0.1) >= 0.1.4
BuildRequires:  crate(mshv-bindings-0.6) >= 0.6.9
BuildRequires:  crate(mshv-ioctls-0.6) >= 0.6.9
BuildRequires:  crate(no-std-net-0.6) >= 0.6.0
BuildRequires:  crate(num-traits-0.2) >= 0.2.19
BuildRequires:  crate(num-enum-0.7) >= 0.7.6
BuildRequires:  crate(num-enum-derive-0.7) >= 0.7.6
BuildRequires:  crate(object-0.37) >= 0.37.3
BuildRequires:  crate(once-cell-1) >= 1.21.4
BuildRequires:  crate(once-cell-polyfill-1) >= 1.70.2
BuildRequires:  crate(open-enum-0.5) >= 0.5.2
BuildRequires:  crate(open-enum-derive-0.5) >= 0.5.2
BuildRequires:  crate(openssl-src-300) >= 300.6.0+3.6.2
BuildRequires:  crate(openssl-sys-0.9) >= 0.9.116
BuildRequires:  crate(option-ext-0.2) >= 0.2.0
BuildRequires:  crate(ordered-stream-0.2) >= 0.2.0
BuildRequires:  crate(parking-2) >= 2.2.1
BuildRequires:  crate(parking-lot-0.12) >= 0.12.5
BuildRequires:  crate(parking-lot-core-0.9) >= 0.9.12
BuildRequires:  crate(pastey-0.2) >= 0.2.3
BuildRequires:  crate(pin-project-lite-0.2) >= 0.2.17
BuildRequires:  crate(piper-0.2) >= 0.2.5
BuildRequires:  crate(pkg-config-0.3) >= 0.3.33
BuildRequires:  crate(pnet-0.35) >= 0.35.0
BuildRequires:  crate(pnet-base-0.35) >= 0.35.0
BuildRequires:  crate(pnet-datalink-0.35) >= 0.35.0
BuildRequires:  crate(pnet-macros-0.35) >= 0.35.0
BuildRequires:  crate(pnet-macros-support-0.35) >= 0.35.0
BuildRequires:  crate(pnet-packet-0.35) >= 0.35.0
BuildRequires:  crate(pnet-sys-0.35) >= 0.35.0
BuildRequires:  crate(pnet-transport-0.35) >= 0.35.0
BuildRequires:  crate(polling-3) >= 3.11.0
BuildRequires:  crate(portable-atomic-1) >= 1.13.1
BuildRequires:  crate(portable-atomic-util-0.2) >= 0.2.7
BuildRequires:  crate(ppv-lite86-0.2) >= 0.2.21
BuildRequires:  crate(prettyplease-0.2) >= 0.2.37
BuildRequires:  crate(proc-macro-crate-3) >= 3.5.0
BuildRequires:  crate(proc-macro2-1) >= 1.0.106
BuildRequires:  crate(proptest-1) >= 1.11.0
BuildRequires:  crate(quick-error-1) >= 1.2.3
BuildRequires:  crate(quote-1) >= 1.0.45
BuildRequires:  crate(r-efi-5) >= 5.3.0
BuildRequires:  crate(r-efi-6) >= 6.0.0
BuildRequires:  crate(rand-0.9) >= 0.9.4
BuildRequires:  crate(rand-0.10) >= 0.10.1
BuildRequires:  crate(rand-chacha-0.9) >= 0.9.0
BuildRequires:  crate(rand-core-0.9) >= 0.9.5
BuildRequires:  crate(rand-core-0.10) >= 0.10.1
BuildRequires:  crate(rand-xorshift-0.4) >= 0.4.0
BuildRequires:  crate(range-map-vec-0.2) >= 0.2.0
BuildRequires:  crate(redox-syscall-0.5) >= 0.5.18
BuildRequires:  crate(redox-users-0.5) >= 0.5.2
BuildRequires:  crate(regex-1) >= 1.12.3
BuildRequires:  crate(regex-automata-0.4) >= 0.4.14
BuildRequires:  crate(regex-syntax-0.8) >= 0.8.10
BuildRequires:  crate(remain-0.2) >= 0.2.15
BuildRequires:  crate(rustc-demangle-0.1) >= 0.1.27
BuildRequires:  crate(rustc-hash-1) >= 1.1.0
BuildRequires:  crate(rustix-1) >= 1.1.4
BuildRequires:  crate(rustversion-1) >= 1.0.22
BuildRequires:  crate(rusty-fork-0.3) >= 0.3.1
BuildRequires:  crate(scopeguard-1) >= 1.2.0
BuildRequires:  crate(seccompiler-0.5) >= 0.5.0
BuildRequires:  crate(semver-1) >= 1.0.28
BuildRequires:  crate(serde-1) >= 1.0.228
BuildRequires:  crate(serde-core-1) >= 1.0.228
BuildRequires:  crate(serde-derive-1) >= 1.0.228
BuildRequires:  crate(serde-json-1) >= 1.0.150
BuildRequires:  crate(serde-repr-0.1) >= 0.1.20
BuildRequires:  crate(serde-with-3) >= 3.20.0
BuildRequires:  crate(serde-with-macros-3) >= 3.20.0
BuildRequires:  crate(sha2-0.11) >= 0.11.0
BuildRequires:  crate(shlex-2) >= 2.0.1
BuildRequires:  crate(signal-hook-0.4) >= 0.4.4
BuildRequires:  crate(signal-hook-registry-1) >= 1.4.8
BuildRequires:  crate(simd-adler32-0.3) >= 0.3.9
BuildRequires:  crate(slab-0.4) >= 0.4.12
BuildRequires:  crate(smallvec-1) >= 1.15.1
BuildRequires:  crate(spin-0.9) >= 0.9.8
BuildRequires:  crate(ssh2-0.9) >= 0.9.5
BuildRequires:  crate(static-assertions-1) >= 1.1.0
BuildRequires:  crate(strsim-0.11) >= 0.11.1
BuildRequires:  crate(syn-2) >= 2.0.117
BuildRequires:  crate(tempfile-3) >= 3.27.0
BuildRequires:  crate(terminal-size-0.4) >= 0.4.4
BuildRequires:  crate(thiserror-2) >= 2.0.18
BuildRequires:  crate(thiserror-impl-2) >= 2.0.18
BuildRequires:  crate(thousands-0.2) >= 0.2.0
BuildRequires:  crate(toml-datetime-1) >= 1.1.1+spec-1.1.0
BuildRequires:  crate(toml-edit-0.25) >= 0.25.12+spec-1.1.0
BuildRequires:  crate(toml-parser-1) >= 1.1.2+spec-1.1.0
BuildRequires:  crate(tracing-0.1) >= 0.1.44
BuildRequires:  crate(tracing-attributes-0.1) >= 0.1.31
BuildRequires:  crate(tracing-core-0.1) >= 0.1.36
BuildRequires:  crate(typenum-1) >= 1.20.1
BuildRequires:  crate(uds-windows-1) >= 1.2.1
BuildRequires:  crate(unarray-0.1) >= 0.1.4
BuildRequires:  crate(unicode-ident-1) >= 1.0.24
BuildRequires:  crate(unicode-xid-0.2) >= 0.2.6
BuildRequires:  crate(utf8parse-0.2) >= 0.2.2
BuildRequires:  crate(uuid-1) >= 1.23.2
BuildRequires:  crate(vcpkg-0.2) >= 0.2.15
BuildRequires:  crate(vfio-bindings-0.6) >= 0.6.2
BuildRequires:  crate(vfio-ioctls-0.6) >= 0.6.0
BuildRequires:  crate(vfio-user-0.1) >= 0.1.3
BuildRequires:  crate(vhost-0.16) >= 0.16.0
BuildRequires:  crate(vhost-user-backend-0.22) >= 0.22.0
BuildRequires:  crate(virtio-bindings-0.2) >= 0.2.7
BuildRequires:  crate(virtio-queue-0.17) >= 0.17.0
BuildRequires:  crate(vm-fdt-0.3) >= 0.3.0
BuildRequires:  crate(vm-memory-0.17) >= 0.17.1
BuildRequires:  crate(vmm-sys-util-0.15) >= 0.15.0
BuildRequires:  crate(wait-timeout-0.2) >= 0.2.1
BuildRequires:  crate(wasi-0.11) >= 0.11.1+wasi-snapshot-preview1
BuildRequires:  crate(wasip2-1) >= 1.0.3+wasi-0.2.9
BuildRequires:  crate(wasip3-0.4) >= 0.4.0+wasi-0.3.0-rc-2026-01-06
BuildRequires:  crate(wasm-bindgen-0.2) >= 0.2.122
BuildRequires:  crate(wasm-bindgen-macro-0.2) >= 0.2.122
BuildRequires:  crate(wasm-bindgen-macro-support-0.2) >= 0.2.122
BuildRequires:  crate(wasm-bindgen-shared-0.2) >= 0.2.122
BuildRequires:  crate(wasm-encoder-0.244) >= 0.244.0
BuildRequires:  crate(wasm-metadata-0.244) >= 0.244.0
BuildRequires:  crate(wasmparser-0.244) >= 0.244.0
BuildRequires:  crate(winapi-0.3) >= 0.3.9
BuildRequires:  crate(winapi-i686-pc-windows-gnu-0.4) >= 0.4.0
BuildRequires:  crate(winapi-x86-64-pc-windows-gnu-0.4) >= 0.4.0
BuildRequires:  crate(windows-link-0.2) >= 0.2.1
BuildRequires:  crate(windows-sys-0.61) >= 0.61.2
BuildRequires:  crate(winnow-1) >= 1.0.3
BuildRequires:  crate(wit-bindgen-0.51) >= 0.51.0
BuildRequires:  crate(wit-bindgen-0.57) >= 0.57.1
BuildRequires:  crate(wit-bindgen-core-0.51) >= 0.51.0
BuildRequires:  crate(wit-bindgen-rust-0.51) >= 0.51.0
BuildRequires:  crate(wit-bindgen-rust-macro-0.51) >= 0.51.0
BuildRequires:  crate(wit-component-0.244) >= 0.244.0
BuildRequires:  crate(wit-parser-0.244) >= 0.244.0
BuildRequires:  crate(zbus-5) >= 5.15.0
BuildRequires:  crate(zbus-macros-5) >= 5.15.0
BuildRequires:  crate(zbus-names-4) >= 4.3.2
BuildRequires:  crate(zerocopy-0.8) >= 0.8.50
BuildRequires:  crate(zerocopy-derive-0.8) >= 0.8.50
BuildRequires:  crate(zmij-1) >= 1.0.21
BuildRequires:  crate(zstd-0.13) >= 0.13.3
BuildRequires:  crate(zstd-safe-7) >= 7.2.4
BuildRequires:  crate(zstd-sys-2) >= 2.0.16+zstd.1.5.7
BuildRequires:  crate(zvariant-5) >= 5.11.0
BuildRequires:  crate(zvariant-derive-5) >= 5.11.0
BuildRequires:  crate(zvariant-utils-3) >= 3.3.1

%description
Open source Virtual Machine Monitor (VMM) that runs on top of KVM & MSHV

%build -p

%install
install -Dm0755 target/release/ch-remote %{buildroot}%{_bindir}/ch-remote
install -Dm0755 target/release/cloud-hypervisor %{buildroot}%{_bindir}/cloud-hypervisor
install -Dm0755 target/release/performance-metrics %{buildroot}%{_bindir}/performance-metrics
install -Dm0755 target/release/vhost_user_block %{buildroot}%{_bindir}/vhost_user_block
install -Dm0755 target/release/vhost_user_net %{buildroot}%{_bindir}/vhost_user_net

%files
%{_bindir}/ch-remote
%{_bindir}/cloud-hypervisor
%{_bindir}/performance-metrics
%{_bindir}/vhost_user_block
%{_bindir}/vhost_user_net

%changelog
%autochangelog
