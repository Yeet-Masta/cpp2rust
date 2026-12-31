// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

fn f1(a0: i32, a1: Ptr<i8>) -> Ptr<i8> {
    libcc2rs::c_setlocale(a0, a1)
}

fn f2(a0: i32) -> Ptr<i8> {
    libcc2rs::c_nl_langinfo(a0)
}

fn t1() -> CLocale {
    unimplemented!()
}

fn f3(a0: i32) -> Ptr<i8> {
    libcc2rs::c_locale_string(a0)
}

fn f5(a0: i32, a1: Ptr<i8>, a2: Ptr<CLocale>) -> Ptr<CLocale> {
    libcc2rs::c_newlocale(a0, a1, a2)
}

fn f6(a0: Ptr<CLocale>) -> Ptr<CLocale> {
    libcc2rs::c_duplocale(a0)
}

fn f7(a0: Ptr<CLocale>) {
    libcc2rs::c_freelocale(a0)
}

fn f8(a0: Ptr<CLocale>) -> Ptr<CLocale> {
    libcc2rs::c_uselocale(a0)
}

fn f9(a0: Ptr<i8>, a1: Ptr<Ptr<i8>>, a2: i32, a3: Ptr<CLocale>) -> i64 {
    libcc2rs::c_strtol(a0, a1, a2)
}

fn f10(a0: Ptr<i8>, a1: Ptr<Ptr<i8>>, a2: i32, a3: Ptr<CLocale>) -> u64 {
    libcc2rs::c_strtoul(a0, a1, a2)
}

fn f11(a0: Ptr<i8>, a1: Ptr<Ptr<i8>>, a2: i32, a3: Ptr<CLocale>) -> i64 {
    libcc2rs::c_strtol(a0, a1, a2)
}

fn f12(a0: Ptr<i8>, a1: Ptr<Ptr<i8>>, a2: i32, a3: Ptr<CLocale>) -> u64 {
    libcc2rs::c_strtoul(a0, a1, a2)
}

fn f13(a0: Ptr<i8>, a1: Ptr<Ptr<i8>>, a2: Ptr<CLocale>) -> f64 {
    libcc2rs::c_strtod(a0, a1)
}

fn f14(a0: Ptr<i8>, a1: Ptr<Ptr<i8>>, a2: Ptr<CLocale>) -> f32 {
    libcc2rs::c_strtof(a0, a1)
}

fn f15(a0: Ptr<i8>, a1: Ptr<Ptr<i8>>, a2: Ptr<CLocale>) -> f64 {
    libcc2rs::c_strtod(a0, a1)
}

fn f16(a0: Ptr<i8>, a1: usize, a2: Ptr<i8>, a3: Ptr<Tm>, a4: Ptr<CLocale>) -> usize {
    let __dt = a3.with(|__tm| __tm.to_civil());
    // jiff formats UTF-8, so the bytes of the format that are not UTF-8 are
    // copied.
    let __text = match __dt {
        Ok(__d) => a2.with_c_bytes(|__fmt| {
            __fmt
                .utf8_chunks()
                .map(|__c| {
                    jiff::fmt::strtime::format(__c.valid(), __d)
                        .map(|__s| [__s.as_bytes(), __c.invalid()].concat())
                })
                .collect::<Result<Vec<_>, _>>()
                .map_or(Vec::new(), |__v| __v.concat())
        }),
        Err(_) => Vec::new(),
    };
    if __text.is_empty() || __text.len() + 1 > a1 {
        0
    } else {
        a0.write_c_bytes(&__text);
        elem!(a0, __text.len()).write(0);
        __text.len()
    }
}

fn f17(a0: Ptr<i8>, a1: usize, a2: Ptr<i8>, va: Box<[VaArg]>) -> isize {
    libcc2rs::c_strfmon(a0, a1, None, a2, &va)
}

fn f18(a0: Ptr<i8>, a1: usize, a2: Ptr<CLocale>, a3: Ptr<i8>, va: Box<[VaArg]>) -> isize {
    libcc2rs::c_strfmon(a0, a1, Some(a2), a3, &va)
}
