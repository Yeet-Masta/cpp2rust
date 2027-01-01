// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

fn t1() -> Ptr<CFile> {
    Ptr::null()
}

fn t2() -> CFile {
    unimplemented!()
}

fn f1(a0: Ptr<i8>, a1: Ptr<i8>) -> Ptr<CFile> {
    match CFile::open(&a0.to_c_u8_bytes(), &a1.to_c_u8_bytes()) {
        Some(__f) => Ptr::alloc(__f),
        None => Ptr::null(),
    }
}

fn f2(a0: Ptr<CFile>) -> i32 {
    libcc2rs::c_fclose(a0)
}

fn f3(a0: Ptr<CFile>) -> i64 {
    a0.with(|__f| __f.tell())
}

fn f4(a0: Ptr<CFile>, a1: i64, a2: i32) -> i32 {
    match a0.with_mut(|__f| __f.seek(a1, a2)) {
        -1 => -1,
        _ => 0,
    }
}

fn f5(a0: AnyPtr, a1: usize, a2: usize, a3: Ptr<CFile>) -> usize {
    libcc2rs::c_fread(a0, a1, a2, a3)
}

fn f6(a0: AnyPtr, a1: usize, a2: usize, a3: Ptr<CFile>) -> usize {
    libcc2rs::c_fwrite(a0, a1, a2, a3)
}

fn f7(a0: Ptr<CFile>) -> i32 {
    libcc2rs::c_fflush(a0)
}

fn f8() -> Ptr<CFile> {
    libcc2rs::c_stdout()
}

fn f9() -> Ptr<CFile> {
    libcc2rs::c_stderr()
}

fn f10() -> Ptr<CFile> {
    libcc2rs::c_stdin()
}

fn f11(a0: i32, a1: Ptr<CFile>) -> i32 {
    let __c = a0 as u8;
    match a1.write_stream(&[__c]) {
        1 => __c as i32,
        _ => -1,
    }
}

fn f12(a0: Ptr<i8>, a1: Ptr<CFile>) -> i32 {
    match a0.with_c_bytes(|__bytes| a1.write_stream(__bytes) == __bytes.len()) {
        true => 1,
        false => -1,
    }
}

fn f13(a0: Ptr<i8>) -> i32 {
    let mut __bytes = a0.to_c_u8_bytes();
    __bytes.push(b'\n');
    match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
        true => __bytes.len() as i32,
        false => -1,
    }
}

fn f14(a0: Ptr<CFile>) -> i32 {
    a0.with(|__f| __f.fd)
}

fn f15(a0: Ptr<CFile>) -> i32 {
    a0.with(|__f| __f.err) as i32
}

fn f16(a0: Ptr<CFile>) -> i32 {
    a0.with(|__f| __f.eof) as i32
}

fn f17(a0: Ptr<i8>, a1: i32, a2: Ptr<CFile>) -> Ptr<i8> {
    if a1 <= 0 {
        Ptr::null()
    } else {
        let __max = (a1 - 1) as usize;
        let mut __dst = a0.clone();
        let mut __count: usize = 0;
        let __prev_err = a2.with_mut(|__f| ::std::mem::take(&mut __f.err));
        while __count < __max {
            let __c = a2.getc();
            if __c < 0 {
                break;
            }
            __dst.write(__c as i8);
            __dst += 1;
            __count += 1;
            if __c as u8 == b'\n' {
                break;
            }
        }
        let __failed = a2.with_mut(|__f| {
            let __read_err = __f.err;
            __f.err |= __prev_err;
            __read_err
        });
        if __failed || (__max > 0 && __count == 0) {
            Ptr::null()
        } else {
            __dst.write(0);
            a0
        }
    }
}

fn f18(a0: Ptr<i8>, a1: Ptr<i8>, a2: Ptr<CFile>) -> Ptr<CFile> {
    libcc2rs::c_freopen(a0, a1, a2)
}

fn f19(a0: Ptr<CFile>, a1: i64, a2: i32) -> i32 {
    match a0.with_mut(|__f| __f.seek(a1, a2)) {
        -1 => -1,
        _ => 0,
    }
}

fn f20(a0: i32, a1: Ptr<i8>) -> Ptr<CFile> {
    Ptr::alloc(CFile::new(a0))
}

fn f21(a0: Ptr<i8>, a1: usize, a2: Ptr<i8>, va: Box<[VaArg]>) -> i32 {
    let __b = a2.with_c_bytes(|__fmt| libcc2rs::format_c(__fmt, &va));
    if a1 > 0 {
        let __n = ::std::cmp::min(__b.len(), a1 - 1);
        a0.write_c_bytes(&__b[..__n]);
        elem!(a0, __n).write(0);
    }
    __b.len() as i32
}

fn f22(a0: Ptr<i8>, a1: Ptr<i8>) -> i32 {
    match a0.with_c_os_str(|__from| a1.with_c_os_str(|__to| ::std::fs::rename(__from, __to))) {
        Ok(()) => 0,
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e.raw_os_error().unwrap_or(::libc::EIO));
            -1
        }
    }
}

fn f23(a0: Ptr<CFile>) -> i32 {
    a0.getc()
}

fn f24(a0: Ptr<CFile>, a1: Ptr<i8>, a2: i32, a3: usize) -> i32 {
    libcc2rs::c_setvbuf(a0, a2)
}

fn f28(a0: Ptr<CFile>, a1: Ptr<i8>, va: Box<[VaArg]>) -> i32 {
    libcc2rs::fprintf(a0, a1, &va)
}

fn f29(a0: Ptr<i8>, va: Box<[VaArg]>) -> i32 {
    libcc2rs::fprintf(libcc2rs::c_stdout(), a0, &va)
}

fn f30(a0: Ptr<i8>) -> i32 {
    match a0.with_c_os_str(|__path| {
        ::std::fs::remove_file(__path).or_else(|_| ::std::fs::remove_dir(__path))
    }) {
        Ok(()) => 0,
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e.raw_os_error().unwrap_or(::libc::EIO));
            -1
        }
    }
}

fn f31(a0: Ptr<CFile>) -> i32 {
    a0.getc()
}

fn f32() -> i32 {
    libcc2rs::c_stdin().getc()
}

fn f33(a0: i32, a1: Ptr<CFile>) -> i32 {
    a1.with_mut(|__f| __f.ungetc(a0))
}

fn f34(a0: i32, a1: Ptr<CFile>) -> i32 {
    match a1.write_stream(&[a0 as u8]) {
        1 => a0 as u8 as i32,
        _ => -1,
    }
}

fn f35(a0: i32) -> i32 {
    match libcc2rs::c_stdout().write_stream(&[a0 as u8]) {
        1 => a0 as u8 as i32,
        _ => -1,
    }
}

fn f36(a0: Ptr<CFile>) {
    a0.with_mut(|__f| __f.rewind());
}

fn f37(a0: Ptr<CFile>) {
    a0.with_mut(|__f| {
        __f.eof = false;
        __f.err = false;
    });
}

fn f38(a0: Ptr<CFile>, a1: Ptr<i64>) -> i32 {
    a1.write(a0.with(|__f| __f.tell()));
    0
}

fn f39(a0: Ptr<CFile>, a1: Ptr<i64>) -> i32 {
    match a0.with_mut(|__f| __f.seek(a1.read(), 0)) {
        -1 => -1,
        _ => 0,
    }
}

fn f40() -> Ptr<CFile> {
    libcc2rs::c_tmpfile()
}

fn f41(a0: Ptr<CFile>, a1: Ptr<i8>) {
    let __mode = if a1.is_null() {
        ::libc::_IONBF
    } else {
        ::libc::_IOFBF
    };
    libcc2rs::c_setvbuf(a0, __mode);
}

fn f42(a0: Ptr<i8>) {
    libcc2rs::c_perror(a0)
}

fn f43(a0: Ptr<Ptr<i8>>, a1: Ptr<usize>, a2: Ptr<CFile>) -> isize {
    libcc2rs::c_getdelim(a0, a1, 10, a2)
}

fn f44(a0: Ptr<Ptr<i8>>, a1: Ptr<usize>, a2: i32, a3: Ptr<CFile>) -> isize {
    libcc2rs::c_getdelim(a0, a1, a2, a3)
}

fn f45(a0: Ptr<CFile>) -> i64 {
    a0.with(|__f| __f.tell())
}

fn f46(a0: Ptr<i8>, a1: Ptr<i8>) -> Ptr<CFile> {
    libcc2rs::c_popen(a0, a1)
}

fn f47(a0: Ptr<CFile>) -> i32 {
    libcc2rs::c_pclose(a0)
}

fn f48(a0: Ptr<i8>, a1: Ptr<CFile>) -> i32 {
    match a0.with_c_bytes(|__bytes| a1.write_stream(__bytes) == __bytes.len()) {
        true => 1,
        false => -1,
    }
}

fn f49(a0: i32, a1: Ptr<i8>, va: Box<[VaArg]>) -> i32 {
    libcc2rs::c_dprintf(a0, a1, &va)
}

fn f50(a0: Ptr<i8>, va: Box<[VaArg]>) -> i32 {
    libcc2rs::c_fscanf(libcc2rs::c_stdin(), a0, &va)
}

fn f51(a0: Ptr<CFile>, a1: Ptr<i8>, va: Box<[VaArg]>) -> i32 {
    libcc2rs::c_fscanf(a0, a1, &va)
}

fn f52(a0: Ptr<i8>, a1: Ptr<i8>, va: Box<[VaArg]>) -> i32 {
    libcc2rs::c_sscanf(a0, a1, &va)
}

fn f53(a0: Ptr<i8>, a1: Ptr<VaArg>) -> i32 {
    libcc2rs::c_vfprintf(libcc2rs::c_stdout(), a0, a1)
}

fn f54(a0: Ptr<CFile>, a1: Ptr<i8>, a2: Ptr<VaArg>) -> i32 {
    libcc2rs::c_vfprintf(a0, a1, a2)
}

fn f55(a0: Ptr<i8>, a1: Ptr<i8>, a2: Ptr<VaArg>) -> i32 {
    libcc2rs::c_vsnprintf(a0, usize::MAX, a1, a2)
}

fn f56(a0: Ptr<i8>, a1: usize, a2: Ptr<i8>, a3: Ptr<VaArg>) -> i32 {
    libcc2rs::c_vsnprintf(a0, a1, a2, a3)
}

fn f57(a0: i32, a1: Ptr<i8>, a2: Ptr<VaArg>) -> i32 {
    libcc2rs::c_vdprintf(a0, a1, a2)
}

fn f58(a0: Ptr<Ptr<i8>>, a1: Ptr<i8>, a2: Ptr<VaArg>) -> i32 {
    let __text = a1.with_c_bytes(|__fmt| libcc2rs::format_va(__fmt, a2));
    a0.write(libcc2rs::c_string(&__text));
    __text.len() as i32
}

fn f59(a0: Ptr<Ptr<i8>>, a1: Ptr<i8>, va: Box<[VaArg]>) -> i32 {
    let __text = a1.with_c_bytes(|__fmt| libcc2rs::format_c(__fmt, &va));
    a0.write(libcc2rs::c_string(&__text));
    __text.len() as i32
}

fn f60(a0: Ptr<i8>, a1: Ptr<VaArg>) -> i32 {
    libcc2rs::c_vfscanf(libcc2rs::c_stdin(), a0, a1)
}

fn f61(a0: Ptr<CFile>, a1: Ptr<i8>, a2: Ptr<VaArg>) -> i32 {
    libcc2rs::c_vfscanf(a0, a1, a2)
}

fn f62(a0: Ptr<i8>, a1: Ptr<i8>, a2: Ptr<VaArg>) -> i32 {
    libcc2rs::c_vsscanf(a0, a1, a2)
}

fn t3() -> i64 {
    0
}

fn t4() -> CFile {
    unimplemented!()
}

fn f63(a0: Ptr<i8>, a1: Ptr<i8>, va: Box<[VaArg]>) -> i32 {
    let __b = a1.with_c_bytes(|__fmt| libcc2rs::format_c(__fmt, &va));
    a0.write_c_bytes(&__b);
    elem!(a0, __b.len()).write(0);
    __b.len() as i32
}

fn f64(a0: AnyPtr, a1: usize, a2: Ptr<i8>) -> Ptr<CFile> {
    libcc2rs::c_fmemopen(a0, a1, a2)
}

fn f65(a0: Ptr<Ptr<i8>>, a1: Ptr<usize>) -> Ptr<CFile> {
    libcc2rs::c_open_memstream(a0, a1)
}

fn f66(a0: Ptr<CFile>) -> i32 {
    a0.getc()
}

fn f67(a0: Ptr<CFile>) -> i32 {
    a0.getc()
}

fn f68() -> i32 {
    libcc2rs::c_stdin().getc()
}

fn f69(a0: i32, a1: Ptr<CFile>) -> i32 {
    libcc2rs::c_fputc(a0, a1)
}

fn f70(a0: i32, a1: Ptr<CFile>) -> i32 {
    libcc2rs::c_fputc(a0, a1)
}

fn f71(a0: i32) -> i32 {
    libcc2rs::c_fputc(a0, libcc2rs::c_stdout())
}

fn f72(a0: AnyPtr, a1: usize, a2: usize, a3: Ptr<CFile>) -> usize {
    libcc2rs::c_fread(a0, a1, a2, a3)
}

fn f73(a0: AnyPtr, a1: usize, a2: usize, a3: Ptr<CFile>) -> usize {
    libcc2rs::c_fwrite(a0, a1, a2, a3)
}

fn f74(a0: Ptr<CFile>) {
    libcc2rs::c_use_file(a0)
}

fn f75(a0: Ptr<CFile>) {
    libcc2rs::c_use_file(a0)
}

fn f76(a0: Ptr<CFile>) -> i32 {
    libcc2rs::c_use_file(a0);
    0
}

fn f77(a0: Ptr<CFile>, a1: Ptr<i8>, a2: usize) {
    let __mode = if a1.is_null() {
        ::libc::_IONBF
    } else {
        ::libc::_IOFBF
    };
    libcc2rs::c_setvbuf(a0, __mode);
}

fn f78(a0: Ptr<CFile>) {
    libcc2rs::c_setvbuf(a0, ::libc::_IOLBF);
}

fn f79(a0: Ptr<CFile>) -> i32 {
    libcc2rs::c_getw(a0)
}

fn f80(a0: i32, a1: Ptr<CFile>) -> i32 {
    libcc2rs::c_putw(a0, a1)
}

#[cfg(target_os = "linux")]
fn t5() -> i64 {
    0
}

#[cfg(target_os = "linux")]
fn f81(a0: Ptr<CFile>, a1: Ptr<i64>) -> i32 {
    a1.write(a0.with(|__f| __f.tell()));
    0
}

#[cfg(target_os = "linux")]
fn f82(a0: Ptr<CFile>, a1: Ptr<i64>) -> i32 {
    match a0.with_mut(|__f| __f.seek(a1.read(), 0)) {
        -1 => -1,
        _ => 0,
    }
}

#[cfg(target_os = "linux")]
fn f83(
    a0: AnyPtr,
    a1: Ptr<i8>,
    a2: FnPtr<fn(AnyPtr, Ptr<i8>, usize) -> isize>,
    a3: FnPtr<fn(AnyPtr, Ptr<i8>, usize) -> isize>,
    a4: FnPtr<fn(AnyPtr, Ptr<i64>, i32) -> i32>,
    a5: FnPtr<fn(AnyPtr) -> i32>,
) -> Ptr<CFile> {
    libcc2rs::c_fopencookie(
        a1,
        libcc2rs::Cookie {
            cookie: a0,
            read: a2,
            write: a3,
            seek: a4,
            close: a5,
            output: Default::default(),
        },
    )
}
