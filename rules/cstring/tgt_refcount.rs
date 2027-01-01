// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

fn f1(a0: AnyPtr, a1: AnyPtr, a2: usize) -> AnyPtr {
    a0.memcpy(&a1, a2);
    a0
}

fn f2(a0: AnyPtr, a1: u8, a2: usize) -> AnyPtr {
    a0.memset((a1) as u8, a2);
    a0
}

fn f3(a0: AnyPtr, a1: AnyPtr, a2: usize) -> i32 {
    a0.memcmp(&a1, a2)
}

fn f4(a0: AnyPtr, a1: AnyPtr, a2: usize) -> AnyPtr {
    a0.memcpy(&a1, a2);
    a0
}

fn f5(a0: Ptr<i8>, a1: i32) -> Ptr<i8> {
    let __t = a1 as i8;
    match a0.to_c_string_iterator().position(|__c| __c == __t) {
        Some(__i) => a0.offset(__i),
        None => {
            if __t == 0 {
                a0.offset(a0.to_c_string_iterator().count())
            } else {
                Ptr::null()
            }
        }
    }
}

fn f7(a0: Ptr<i8>) -> usize {
    a0.to_c_string_iterator().count()
}

fn f8(a0: Ptr<i8>, a1: Ptr<i8>) -> i32 {
    let mut __it1 = a0.to_c_string_iterator();
    let mut __it2 = a1.to_c_string_iterator();
    loop {
        let __c1 = __it1.next();
        let __c2 = __it2.next();
        if __c1 != __c2 {
            break (__c1.unwrap_or(0) as u8 as i32) - (__c2.unwrap_or(0) as u8 as i32);
        }
        if __c1.is_none() {
            break 0;
        }
    }
}

fn f9(a0: Ptr<i8>, a1: Ptr<i8>, a2: usize) -> i32 {
    let mut __it1 = a0.to_c_string_iterator().take(a2);
    let mut __it2 = a1.to_c_string_iterator().take(a2);
    loop {
        let __c1 = __it1.next();
        let __c2 = __it2.next();
        if __c1 != __c2 {
            break (__c1.unwrap_or(0) as u8 as i32) - (__c2.unwrap_or(0) as u8 as i32);
        }
        if __c1.is_none() {
            break 0;
        }
    }
}

fn f10(a0: AnyPtr, a1: i32, a2: usize) -> AnyPtr {
    let mut __p = a0.reinterpret_cast::<u8>();
    let mut __i: usize = 0;
    loop {
        if __i == a2 {
            break Ptr::<u8>::null().to_any();
        }
        if __p.read() == a1 as u8 {
            break __p.to_any();
        }
        __p += 1;
        __i += 1;
    }
}

fn f11(a0: Ptr<i8>, a1: i32) -> Ptr<i8> {
    let __t = a1 as i8;
    match a0
        .to_c_string_iterator()
        .enumerate()
        .filter(|__e| __e.1 == __t)
        .last()
    {
        Some((__i, _)) => a0.offset(__i),
        None => {
            if __t == 0 {
                a0.offset(a0.to_c_string_iterator().count())
            } else {
                Ptr::null()
            }
        }
    }
}

fn f15(a0: Ptr<i8>) -> Ptr<i8> {
    libcc2rs::c_strdup(a0)
}

fn f16(a0: Ptr<i8>, a1: Ptr<i8>) -> usize {
    a0.to_c_string_iterator()
        .take_while(|__c| !a1.to_c_string_iterator().any(|__r| __r == *__c))
        .count()
}

fn f17(a0: Ptr<i8>, a1: Ptr<i8>) -> usize {
    a0.to_c_string_iterator()
        .take_while(|__c| a1.to_c_string_iterator().any(|__r| __r == *__c))
        .count()
}

fn f18(a0: Ptr<i8>, a1: Ptr<i8>) -> Ptr<i8> {
    let mut __p = a0;
    loop {
        let mut __h = __p.to_c_string_iterator();
        if a1.to_c_string_iterator().all(|__c| __h.next() == Some(__c)) {
            break __p;
        }
        if __p.read() == 0 {
            break Ptr::null();
        }
        __p += 1;
    }
}

fn f21(a0: Ptr<i8>, a1: Ptr<i8>) -> Ptr<i8> {
    match a0
        .to_c_string_iterator()
        .position(|__c| a1.to_c_string_iterator().any(|__r| __r == __c))
    {
        Some(__i) => a0.offset(__i),
        None => Ptr::null(),
    }
}

#[cfg(target_os = "linux")]
fn f24(a0: AnyPtr, a1: i32, a2: usize) -> AnyPtr {
    let mut __p = a0.reinterpret_cast::<u8>().offset(a2);
    let mut __i: usize = a2;
    loop {
        if __i == 0 {
            break Ptr::<u8>::null().to_any();
        }
        __p -= 1;
        __i -= 1;
        if __p.read() == a1 as u8 {
            break __p.to_any();
        }
    }
}

fn f27(a0: Ptr<i8>, a1: Ptr<i8>) -> i32 {
    let mut __it1 = a0
        .to_c_string_iterator()
        .map(|__c| (__c as u8).to_ascii_lowercase());
    let mut __it2 = a1
        .to_c_string_iterator()
        .map(|__c| (__c as u8).to_ascii_lowercase());
    loop {
        let __c1 = __it1.next();
        let __c2 = __it2.next();
        if __c1 != __c2 {
            break (__c1.unwrap_or(0) as u8 as i32) - (__c2.unwrap_or(0) as u8 as i32);
        }
        if __c1.is_none() {
            break 0;
        }
    }
}

#[cfg(target_os = "linux")]
fn f28(a0: i32, a1: Ptr<i8>, a2: usize) -> Ptr<i8> {
    let __msg = nix::errno::Errno::from_raw(a0).desc();
    let __len = __msg.len().min(a2.saturating_sub(1));
    let mut __p = a1.clone();
    for __i in 0..__len {
        __p.write(__msg.as_bytes()[__i] as i8);
        __p += 1;
    }
    if a2 > 0 {
        elem!(a1, __len).write(0);
    }
    a1
}

#[cfg(target_os = "macos")]
fn f28(a0: i32, a1: Ptr<i8>, a2: usize) -> i32 {
    let __msg = nix::errno::Errno::from_raw(a0).desc();
    let __len = __msg.len().min(a2.saturating_sub(1));
    let mut __p = a1.clone();
    for __i in 0..__len {
        __p.write(__msg.as_bytes()[__i] as i8);
        __p += 1;
    }
    if a2 > 0 {
        elem!(a1, __len).write(0);
    }
    0
}

fn f6(a0: Ptr<i8>, a1: i32) -> Ptr<i8> {
    let __t = a1 as i8;
    match a0.to_c_string_iterator().position(|__c| __c == __t) {
        Some(__i) => a0.offset(__i),
        None => {
            if __t == 0 {
                a0.offset(a0.to_c_string_iterator().count())
            } else {
                Ptr::null()
            }
        }
    }
}

fn f12(a0: AnyPtr, a1: i32, a2: usize) -> AnyPtr {
    let mut __p = a0.reinterpret_cast::<u8>();
    let mut __i: usize = 0;
    loop {
        if __i == a2 {
            break Ptr::<u8>::null().to_any();
        }
        if __p.read() == a1 as u8 {
            break __p.to_any();
        }
        __p += 1;
        __i += 1;
    }
}

fn f13(a0: Ptr<i8>, a1: i32) -> Ptr<i8> {
    let __t = a1 as i8;
    match a0
        .to_c_string_iterator()
        .enumerate()
        .filter(|__e| __e.1 == __t)
        .last()
    {
        Some((__i, _)) => a0.offset(__i),
        None => {
            if __t == 0 {
                a0.offset(a0.to_c_string_iterator().count())
            } else {
                Ptr::null()
            }
        }
    }
}

fn f14(a0: Ptr<i8>, a1: i32) -> Ptr<i8> {
    let __t = a1 as i8;
    match a0
        .to_c_string_iterator()
        .enumerate()
        .filter(|__e| __e.1 == __t)
        .last()
    {
        Some((__i, _)) => a0.offset(__i),
        None => {
            if __t == 0 {
                a0.offset(a0.to_c_string_iterator().count())
            } else {
                Ptr::null()
            }
        }
    }
}

fn f19(a0: Ptr<i8>, a1: Ptr<i8>) -> Ptr<i8> {
    let mut __p = a0;
    loop {
        let mut __h = __p.to_c_string_iterator();
        if a1.to_c_string_iterator().all(|__c| __h.next() == Some(__c)) {
            break __p;
        }
        if __p.read() == 0 {
            break Ptr::null();
        }
        __p += 1;
    }
}

fn f20(a0: Ptr<i8>, a1: Ptr<i8>) -> Ptr<i8> {
    let mut __p = a0;
    loop {
        let mut __h = __p.to_c_string_iterator();
        if a1.to_c_string_iterator().all(|__c| __h.next() == Some(__c)) {
            break __p;
        }
        if __p.read() == 0 {
            break Ptr::null();
        }
        __p += 1;
    }
}

fn f22(a0: Ptr<i8>, a1: Ptr<i8>) -> Ptr<i8> {
    match a0
        .to_c_string_iterator()
        .position(|__c| a1.to_c_string_iterator().any(|__r| __r == __c))
    {
        Some(__i) => a0.offset(__i),
        None => Ptr::null(),
    }
}

fn f23(a0: Ptr<i8>, a1: Ptr<i8>) -> Ptr<i8> {
    match a0
        .to_c_string_iterator()
        .position(|__c| a1.to_c_string_iterator().any(|__r| __r == __c))
    {
        Some(__i) => a0.offset(__i),
        None => Ptr::null(),
    }
}

#[cfg(target_os = "linux")]
fn f25(a0: AnyPtr, a1: i32, a2: usize) -> AnyPtr {
    let mut __p = a0.reinterpret_cast::<u8>().offset(a2);
    let mut __i: usize = a2;
    loop {
        if __i == 0 {
            break Ptr::<u8>::null().to_any();
        }
        __p -= 1;
        __i -= 1;
        if __p.read() == a1 as u8 {
            break __p.to_any();
        }
    }
}

#[cfg(target_os = "linux")]
fn f26(a0: AnyPtr, a1: i32, a2: usize) -> AnyPtr {
    let mut __p = a0.reinterpret_cast::<u8>().offset(a2);
    let mut __i: usize = a2;
    loop {
        if __i == 0 {
            break Ptr::<u8>::null().to_any();
        }
        __p -= 1;
        __i -= 1;
        if __p.read() == a1 as u8 {
            break __p.to_any();
        }
    }
}

fn f29(a0: Ptr<i8>, a1: Ptr<i8>) -> Ptr<i8> {
    let mut __s = a1.to_c_u8_bytes();
    __s.push(0);
    a0.write_c_bytes(&__s);
    a0
}

fn f30(a0: Ptr<i8>, a1: Ptr<i8>, a2: usize) -> Ptr<i8> {
    // Only the first a2 characters are read, which need not be terminated.
    let mut __s = a1
        .to_c_string_iterator()
        .take(a2)
        .map(|__c| __c as u8)
        .collect::<Vec<_>>();
    __s.resize(a2, 0);
    a0.write_c_bytes(&__s);
    a0
}

fn f31(a0: Ptr<i8>, a1: Ptr<i8>) -> Ptr<i8> {
    let mut __s = a1.to_c_u8_bytes();
    __s.push(0);
    a0.offset(a0.c_str_len()).write_c_bytes(&__s);
    a0
}

fn f32(a0: Ptr<i8>, a1: Ptr<i8>, a2: usize) -> Ptr<i8> {
    // Only the first a2 characters are read, which need not be terminated.
    let mut __s = a1
        .to_c_string_iterator()
        .take(a2)
        .map(|__c| __c as u8)
        .collect::<Vec<_>>();
    __s.push(0);
    a0.offset(a0.c_str_len()).write_c_bytes(&__s);
    a0
}

fn f33(a0: Ptr<i8>, a1: Ptr<i8>) -> i32 {
    libcc2rs::c_strcoll(a0, a1)
}

fn f34(a0: Ptr<i8>, a1: Ptr<i8>, a2: usize) -> usize {
    libcc2rs::c_strxfrm(a0, a1, a2)
}

fn f35(a0: Ptr<i8>, a1: usize) -> usize {
    libcc2rs::c_strnlen(a0, a1)
}

fn f36(a0: Ptr<i8>, a1: Ptr<i8>, a2: usize) -> i32 {
    libcc2rs::c_strncasecmp(a0, a1, a2)
}

fn f37(a0: Ptr<i8>, a1: Ptr<i8>) -> Ptr<i8> {
    libcc2rs::c_strtok(a0, a1)
}

fn f38(a0: Ptr<i8>, a1: Ptr<i8>, a2: Ptr<Ptr<i8>>) -> Ptr<i8> {
    libcc2rs::c_strtok_r(a0, a1, a2)
}

fn f39(a0: Ptr<Ptr<i8>>, a1: Ptr<i8>) -> Ptr<i8> {
    libcc2rs::c_strsep(a0, a1)
}

fn f40(a0: i32) -> Ptr<i8> {
    libcc2rs::c_strerror(a0)
}

fn f41(a0: i32) -> Ptr<i8> {
    libcc2rs::c_strsignal(a0)
}

fn f42(a0: Ptr<i8>, a1: usize) -> Ptr<i8> {
    libcc2rs::c_strndup(a0, a1)
}

fn f43(a0: Ptr<i8>, a1: Ptr<i8>) -> Ptr<i8> {
    libcc2rs::c_stpcpy(a0, a1)
}

fn f44(a0: Ptr<i8>, a1: Ptr<i8>, a2: usize) -> Ptr<i8> {
    libcc2rs::c_stpncpy(a0, a1, a2)
}

fn f45(a0: AnyPtr, a1: AnyPtr, a2: usize) -> i32 {
    a0.memcmp(&a1, a2)
}

fn f46(a0: AnyPtr, a1: usize) {
    a0.memset(0, a1);
}

fn f47(a0: AnyPtr, a1: AnyPtr, a2: usize) -> AnyPtr {
    a0.memcpy(&a1, a2);
    a0.reinterpret_cast::<u8>().offset(a2).to_any()
}

fn f48(a0: AnyPtr, a1: AnyPtr, a2: i32, a3: usize) -> AnyPtr {
    libcc2rs::c_memccpy(a0, a1, a2, a3)
}

fn f49(a0: AnyPtr, a1: usize, a2: AnyPtr, a3: usize) -> AnyPtr {
    libcc2rs::c_memmem(a0, a1, a2, a3)
}

fn f50(a0: Ptr<i8>, a1: Ptr<i8>) -> Ptr<i8> {
    libcc2rs::c_strcasestr(a0, a1)
}

fn f51(a0: Ptr<i8>, a1: i32) -> Ptr<i8> {
    libcc2rs::c_strchrnul(a0, a1)
}

fn f52(a0: Ptr<i8>, a1: Ptr<i8>) -> Ptr<i8> {
    libcc2rs::c_strcasestr(a0, a1)
}

fn f53(a0: Ptr<i8>, a1: Ptr<i8>) -> Ptr<i8> {
    libcc2rs::c_strcasestr(a0, a1)
}

fn f54(a0: Ptr<i8>, a1: i32) -> Ptr<i8> {
    libcc2rs::c_strchrnul(a0, a1)
}

fn f55(a0: Ptr<i8>, a1: i32) -> Ptr<i8> {
    libcc2rs::c_strchrnul(a0, a1)
}

fn f56(a0: Ptr<i8>, a1: Ptr<i8>, a2: usize) -> usize {
    libcc2rs::c_strlcpy(a0, a1, a2)
}

fn f57(a0: Ptr<i8>, a1: Ptr<i8>, a2: usize) -> usize {
    libcc2rs::c_strlcat(a0, a1, a2)
}

#[cfg(target_os = "linux")]
fn f58(a0: AnyPtr, a1: i32) -> AnyPtr {
    let mut __byte = a0.reinterpret_cast::<u8>();
    while __byte.read() != a1 as u8 {
        __byte = __byte.offset(1);
    }
    __byte.to_any()
}

#[cfg(target_os = "linux")]
fn f59(a0: AnyPtr, a1: usize) -> AnyPtr {
    let __bytes = a0.reinterpret_cast::<u8>();
    for __i in 0..a1 {
        let __byte = __bytes.offset(__i);
        __byte.write(__byte.read() ^ 42);
    }
    a0
}

fn f60(a0: Ptr<i8>, a1: i32) -> Ptr<i8> {
    libcc2rs::c_strchr(a0, a1)
}

fn f61(a0: AnyPtr, a1: i32, a2: usize) -> AnyPtr {
    libcc2rs::c_memchr(a0, a1, a2)
}

fn f66(a0: Ptr<i8>, a1: i32) -> Ptr<i8> {
    libcc2rs::c_strchr(a0, a1)
}

fn f67(a0: Ptr<i8>, a1: i32) -> Ptr<i8> {
    libcc2rs::c_strrchr(a0, a1)
}

#[cfg(target_os = "linux")]
fn f62(a0: AnyPtr, a1: i32) -> AnyPtr {
    libcc2rs::c_memchr(a0, a1, usize::MAX)
}

#[cfg(target_os = "linux")]
fn f63(a0: AnyPtr, a1: i32) -> AnyPtr {
    libcc2rs::c_memchr(a0, a1, usize::MAX)
}

#[cfg(target_os = "linux")]
fn f64(a0: Ptr<i8>) -> Ptr<i8> {
    libcc2rs::c_gnu_basename(a0)
}

#[cfg(target_os = "linux")]
fn f65(a0: Ptr<i8>) -> Ptr<i8> {
    libcc2rs::c_gnu_basename(a0)
}

#[cfg(target_os = "linux")]
fn f68(a0: Ptr<i8>) -> Ptr<i8> {
    libcc2rs::c_gnu_basename(a0)
}
