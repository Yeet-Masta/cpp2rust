extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(96)]
pub struct lconv {
    #[offset(0)]
    #[byte_size(8)]
    pub decimal_point: Ptr<i8>,
    #[offset(8)]
    #[byte_size(8)]
    pub thousands_sep: Ptr<i8>,
    #[offset(16)]
    #[byte_size(8)]
    pub grouping: Ptr<i8>,
    #[offset(24)]
    #[byte_size(8)]
    pub int_curr_symbol: Ptr<i8>,
    #[offset(32)]
    #[byte_size(8)]
    pub currency_symbol: Ptr<i8>,
    #[offset(40)]
    #[byte_size(8)]
    pub mon_decimal_point: Ptr<i8>,
    #[offset(48)]
    #[byte_size(8)]
    pub mon_thousands_sep: Ptr<i8>,
    #[offset(56)]
    #[byte_size(8)]
    pub mon_grouping: Ptr<i8>,
    #[offset(64)]
    #[byte_size(8)]
    pub positive_sign: Ptr<i8>,
    #[offset(72)]
    #[byte_size(8)]
    pub negative_sign: Ptr<i8>,
    #[offset(80)]
    pub int_frac_digits: i8,
    #[offset(81)]
    pub frac_digits: i8,
    #[offset(82)]
    pub p_cs_precedes: i8,
    #[offset(83)]
    pub p_sep_by_space: i8,
    #[offset(84)]
    pub n_cs_precedes: i8,
    #[offset(85)]
    pub n_sep_by_space: i8,
    #[offset(86)]
    pub p_sign_posn: i8,
    #[offset(87)]
    pub n_sign_posn: i8,
    #[offset(88)]
    pub int_p_cs_precedes: i8,
    #[offset(89)]
    pub int_p_sep_by_space: i8,
    #[offset(90)]
    pub int_n_cs_precedes: i8,
    #[offset(91)]
    pub int_n_sep_by_space: i8,
    #[offset(92)]
    pub int_p_sign_posn: i8,
    #[offset(93)]
    pub int_n_sign_posn: i8,
}
pub fn localeconv_0() -> Ptr<lconv> {
    let mut strings: [Ptr<Ptr<i8>>; 10] = [
        (field_ptr!(result_1.with(|v| v.as_pointer()), decimal_point)),
        (field_ptr!(result_1.with(|v| v.as_pointer()), thousands_sep)),
        (field_ptr!(result_1.with(|v| v.as_pointer()), grouping)),
        (field_ptr!(result_1.with(|v| v.as_pointer()), int_curr_symbol)),
        (field_ptr!(result_1.with(|v| v.as_pointer()), currency_symbol)),
        (field_ptr!(result_1.with(|v| v.as_pointer()), mon_decimal_point)),
        (field_ptr!(result_1.with(|v| v.as_pointer()), mon_thousands_sep)),
        (field_ptr!(result_1.with(|v| v.as_pointer()), mon_grouping)),
        (field_ptr!(result_1.with(|v| v.as_pointer()), positive_sign)),
        (field_ptr!(result_1.with(|v| v.as_pointer()), negative_sign)),
    ];
    {
        let mut i: i32 = 0;
        'loop_: while (i < 10) {
            'for_body: {
                let __rhs = libcc2rs::c_locale_string((i));
                strings[(i) as usize].write(__rhs);
            }
            i.prefix_inc();
        }
    }
    (*result_1.with(Value::clone).borrow_mut()).int_frac_digits = libcc2rs::c_locale_number((0));
    (*result_1.with(Value::clone).borrow_mut()).frac_digits = libcc2rs::c_locale_number((1));
    (*result_1.with(Value::clone).borrow_mut()).p_cs_precedes = libcc2rs::c_locale_number((2));
    (*result_1.with(Value::clone).borrow_mut()).p_sep_by_space = libcc2rs::c_locale_number((3));
    (*result_1.with(Value::clone).borrow_mut()).n_cs_precedes = libcc2rs::c_locale_number((4));
    (*result_1.with(Value::clone).borrow_mut()).n_sep_by_space = libcc2rs::c_locale_number((5));
    (*result_1.with(Value::clone).borrow_mut()).p_sign_posn = libcc2rs::c_locale_number((6));
    (*result_1.with(Value::clone).borrow_mut()).n_sign_posn = libcc2rs::c_locale_number((7));
    (*result_1.with(Value::clone).borrow_mut()).int_p_cs_precedes = libcc2rs::c_locale_number((8));
    (*result_1.with(Value::clone).borrow_mut()).int_p_sep_by_space = libcc2rs::c_locale_number((9));
    (*result_1.with(Value::clone).borrow_mut()).int_n_cs_precedes = libcc2rs::c_locale_number((10));
    (*result_1.with(Value::clone).borrow_mut()).int_n_sep_by_space =
        libcc2rs::c_locale_number((11));
    (*result_1.with(Value::clone).borrow_mut()).int_p_sign_posn = libcc2rs::c_locale_number((12));
    (*result_1.with(Value::clone).borrow_mut()).int_n_sign_posn = libcc2rs::c_locale_number((13));
    return (result_1.with(|v| v.as_pointer()));
}
libcc2rs::shared_static!(
    static result_1: Value<lconv> = <Value<lconv>>::default();
);
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct if_nameindex {
    #[offset(0)]
    pub if_index: u32,
    #[offset(8)]
    #[byte_size(8)]
    pub if_name: Ptr<i8>,
}
pub fn if_nameindex_2() -> Ptr<if_nameindex> {
    let mut count: i32 = 0;
    'loop_: while (libcc2rs::interface_at((count)) != 0_u32) {
        count.prefix_inc();
    }
    let mut names: Ptr<if_nameindex> =
        libcc2rs::c_calloc(((count + 1) as usize), (16usize)).reinterpret_cast::<if_nameindex>();
    {
        let mut i: i32 = 0;
        'loop_: while (i < count) {
            'for_body: {
                let name: Value<Box<[i8]>> =
                    Rc::new(RefCell::new(vec![0i8; 16].into_boxed_slice()));
                let __rhs = libcc2rs::interface_at((i));
                field!(elem!(names, i), if_index).write(__rhs);
                ({
                    if_indextoname_foreign(elem!(names, i).with(|__s| __s.if_index), name.decay())
                });
                let __rhs = libcc2rs::c_strdup((name.decay()));
                field!(elem!(names, i), if_name).write(__rhs);
            }
            i.prefix_inc();
        }
    }
    return names;
}
pub fn if_freenameindex_3(mut names: Ptr<if_nameindex>) {
    {
        let mut name: Ptr<if_nameindex> = (names).clone();
        'loop_: while !(name.with(|__s| __s.if_name.clone())).is_null() {
            'for_body: {
                libcc2rs::c_free(((name.with(|__s| __s.if_name.clone())).to_any()));
            }
            name.prefix_inc();
        }
    }
    libcc2rs::c_free(((names).to_any()));
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(24)]
pub struct wordexp_t {
    #[offset(0)]
    pub we_wordc: usize,
    #[offset(8)]
    #[byte_size(8)]
    pub we_wordv: Ptr<Ptr<i8>>,
    #[offset(16)]
    pub we_offs: usize,
}
pub fn wordfree_4(mut result: Ptr<wordexp_t>) {
    {
        let mut i: usize = 0_usize;
        'loop_: while ((!(result.with(|__s| __s.we_wordv.clone())).is_null())
            && ({ i } < { result.with(|__s| __s.we_wordc) }))
        {
            'for_body: {
                libcc2rs::c_free(
                    ((elem!(
                        result.with(|__s| __s.we_wordv.clone()),
                        (result.with(|__s| __s.we_offs)).wrapping_add(i)
                    )
                    .read())
                    .to_any()),
                );
            }
            i.prefix_inc();
        }
    }
    libcc2rs::c_free(((result.with(|__s| __s.we_wordv.clone())).to_any()));
    field!(result, we_wordv).write(Ptr::<Ptr<i8>>::null());
    field!(result, we_wordc).write(0_usize);
}
pub fn wordexp_5(mut words: Ptr<i8>, mut result: Ptr<wordexp_t>, mut flags: i32) -> i32 {
    if ((flags & (8_i32)) != 0) {
        ({ wordfree_4((result).clone()) });
    }
    if !((flags & (2_i32)) != 0) {
        field!(result, we_wordc).write(0_usize);
        field!(result, we_wordv).write(Ptr::<Ptr<i8>>::null());
    }
    if !((flags & (1_i32)) != 0) {
        field!(result, we_offs).write(0_usize);
    }
    let mut status: i32 = libcc2rs::c_wordexp(((words).clone()), (flags));
    if (status != 0) {
        return status;
    }
    let mut word: Ptr<i8> = libcc2rs::c_next_word();
    let mut used: usize =
        (result.with(|__s| __s.we_offs)).wrapping_add(result.with(|__s| __s.we_wordc));
    if !(!(result.with(|__s| __s.we_wordv.clone())).is_null()) {
        let __rhs = libcc2rs::c_calloc(((used).wrapping_add(1_usize)), (8usize))
            .reinterpret_cast::<Ptr<i8>>();
        field!(result, we_wordv).write(__rhs);
    }
    'loop_: while !(word).is_null() {
        let __rhs = libcc2rs::c_realloc(
            ((result.with(|__s| __s.we_wordv.clone())).to_any()),
            ((((used).wrapping_add(2_usize)) as u64).wrapping_mul((8usize as u64)) as usize),
        )
        .reinterpret_cast::<Ptr<i8>>();
        field!(result, we_wordv).write(__rhs);
        let __rhs = libcc2rs::c_strdup(((word).clone()));
        elem!(result.with(|__s| __s.we_wordv.clone()), used.postfix_inc()).write(__rhs);
        elem!(result.with(|__s| __s.we_wordv.clone()), used).write(Ptr::<i8>::null());
        field!(result, we_wordc).with_mut(|__v| {
            __v.prefix_inc();
        });
        word = libcc2rs::c_next_word();
    }
    return 0;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    printf!(
        b"%s\n",
        libcc2rs::c_setlocale((6), (Ptr::<i8>::from_string_literal(b"C")))
    );
    let mut conv: Ptr<lconv> = ({ localeconv_0() });
    printf!(
        b"[%s] [%s] [%s] %d\n",
        conv.with(|__s| __s.decimal_point.clone()),
        conv.with(|__s| __s.thousands_sep.clone()),
        conv.with(|__s| __s.currency_symbol.clone()),
        (((conv.with(|__s| __s.frac_digits) as i32) == 127) as i32)
    );
    let mut c: Ptr<CLocale> = libcc2rs::c_newlocale(
        ((((((((((((1 << 0) | (1 << 1)) | (1 << 2)) | (1 << 3)) | (1 << 4)) | (1 << 5))
            | (1 << 7))
            | (1 << 8))
            | (1 << 9))
            | (1 << 10))
            | (1 << 11))
            | (1 << 12)),
        (Ptr::<i8>::from_string_literal(b"C")),
        (Ptr::<CLocale>::null()),
    );
    printf!(b"%d\n", ((!((c).is_null())) as i32));
    let end: Value<Ptr<i8>> = Rc::new(RefCell::new(Ptr::<i8>::null()));
    printf!(
        b"%g %s\n",
        libcc2rs::c_strtod(
            (Ptr::<i8>::from_string_literal(b"2.5x")),
            (end.as_pointer())
        ),
        (*end.borrow()).clone()
    );
    printf!(
        b"%ld %lu\n",
        libcc2rs::c_strtol(
            (Ptr::<i8>::from_string_literal(b"-42")),
            (Ptr::<Ptr<i8>>::null()),
            (10)
        ),
        libcc2rs::c_strtoul(
            (Ptr::<i8>::from_string_literal(b"ff")),
            (Ptr::<Ptr<i8>>::null()),
            (16)
        )
    );
    let t: Value<::libc::time_t> = Rc::new(RefCell::new((86400 as ::libc::time_t)));
    let tm: Value<libcc2rs::Tm> = Rc::new(RefCell::new(Default::default()));
    {
        let mut __tmp_0 = { (tm.as_pointer()) };
        match jiff::Timestamp::from_second((t.as_pointer()).read()) {
            Ok(__ts) => {
                let __dt = __ts.to_zoned(jiff::tz::TimeZone::UTC);
                (__tmp_0).with_mut(|__tm| *__tm = Tm::from_zoned(&__dt));
                ((__tmp_0).clone())
            }
            Err(_) => {
                libcc2rs::cpp2rust_errno().write(::libc::EOVERFLOW);
                Ptr::null()
            }
        }
    };
    let text: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..64).map(|_| 0_i8).collect::<Box<[i8]>>()));
    {
        let mut __tmp_1 = { text.decay() };
        let __dt = (tm.as_pointer()).with(|__tm| __tm.to_civil());
        let __text = match __dt {
            Ok(__d) => (Ptr::<i8>::from_string_literal(b"%A %d %B %Y")).with_c_bytes(|__fmt| {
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
        if __text.is_empty() || __text.len() + 1 > (::std::mem::size_of::<[i8; 64]>()) {
            0
        } else {
            (__tmp_1).write_c_bytes(&__text);
            elem!((__tmp_1), __text.len()).write(0);
            __text.len()
        }
    };
    {
        let mut __bytes = (text.decay()).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => 0,
            false => -1,
        }
    };
    let mut old: Ptr<CLocale> = libcc2rs::c_uselocale(((c).clone()));
    printf!(
        b"%d %d\n",
        ((old == (<Ptr<CLocale>>::from_int((-1_i64) as usize))) as i32),
        (({ libcc2rs::c_uselocale((Ptr::<CLocale>::null())) } == { (c).clone() }) as i32)
    );
    libcc2rs::c_uselocale(((old).clone()));
    let mut copy: Ptr<CLocale> = libcc2rs::c_duplocale(((c).clone()));
    libcc2rs::c_freelocale(((c).clone()));
    libcc2rs::c_freelocale(((copy).clone()));
    printf!(
        b"%zd ",
        libcc2rs::c_strfmon(
            (text.decay()),
            (::std::mem::size_of::<[i8; 64]>()),
            None,
            (Ptr::<i8>::from_string_literal(b"%n")),
            &Box::<[VaArg]>::from([(1234.567_f64).into(),])
        )
    );
    {
        let mut __bytes = (text.decay()).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => 0,
            false => -1,
        }
    };
    printf!(
        b"%zd ",
        libcc2rs::c_strfmon(
            (text.decay()),
            (::std::mem::size_of::<[i8; 64]>()),
            None,
            (Ptr::<i8>::from_string_literal(b"[%8.2i]")),
            &Box::<[VaArg]>::from([(2.5_f64).into(),])
        )
    );
    {
        let mut __bytes = (text.decay()).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => 0,
            false => -1,
        }
    };
    libcc2rs::c_setenv(
        (Ptr::<i8>::from_string_literal(b"NAME")),
        (Ptr::<i8>::from_string_literal(b"two words")),
        (1),
    );
    let words: Value<wordexp_t> = <Value<wordexp_t>>::default();
    printf!(
        b"%d\n",
        ({
            wordexp_5(
                Ptr::<i8>::from_string_literal(b"one $NAME \'a b\' \"$NAME\""),
                (words.as_pointer()),
                0,
            )
        })
    );
    {
        let mut i: usize = 0_usize;
        'loop_: while (i < { (*words.borrow()).we_wordc }) {
            'for_body: {
                printf!(
                    b"<%s>",
                    (elem!({ (*words.borrow()).we_wordv.clone() }, i).read())
                );
            }
            i.prefix_inc();
        }
    }
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => 0,
            false => -1,
        }
    };
    ({ wordfree_4((words.as_pointer())) });
    printf!(
        b"%d\n",
        ((({
            wordexp_5(
                Ptr::<i8>::from_string_literal(b"a | b"),
                (words.as_pointer()),
                0,
            )
        }) == (2_i32)) as i32)
    );
    let mut list: Ptr<if_nameindex> = ({ if_nameindex_2() });
    let mut loop_: i32 = 0;
    {
        let mut i: Ptr<if_nameindex> = (list).clone();
        'loop_: while ((i.with(|__s| __s.if_index) != 0)
            || (!(i.with(|__s| __s.if_name.clone())).is_null()))
        {
            'for_body: {
                loop_ |= (!({
                    let mut __it1 = (i.with(|__s| __s.if_name.clone())).to_c_string_iterator();
                    let mut __it2 = (Ptr::<i8>::from_string_literal(b"lo")).to_c_string_iterator();
                    loop {
                        let __c1 = __it1.next();
                        let __c2 = __it2.next();
                        if __c1 != __c2 {
                            break (__c1.unwrap_or(0) as u8 as i32)
                                - (__c2.unwrap_or(0) as u8 as i32);
                        }
                        if __c1.is_none() {
                            break 0;
                        }
                    }
                } != 0) as i32);
            }
            i.prefix_inc();
        }
    }
    ({ if_freenameindex_3((list).clone()) });
    printf!(b"%d\n", loop_);
    let name: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..16).map(|_| 0_i8).collect::<Box<[i8]>>()));
    printf!(
        b"%s %u\n",
        ({
            if_indextoname_foreign(
                match (Ptr::<i8>::from_string_literal(b"lo"))
                    .with_c_bytes(nix::net::if_::if_nametoindex)
                {
                    Ok(__i) => __i,
                    Err(__e) => {
                        libcc2rs::cpp2rust_errno().write(__e as i32);
                        0
                    }
                },
                name.decay(),
            )
        }),
        match (Ptr::<i8>::from_string_literal(b"nosuch"))
            .with_c_bytes(nix::net::if_::if_nametoindex)
        {
            Ok(__i) => __i,
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                0
            }
        }
    );
    return 0;
}
::libcc2rs::foreign_function!(if_indextoname_foreign = if_indextoname(a0: u32 , a1: Ptr< i8 > , ) -> Ptr< i8 > );
pub fn __cpp2rust_init_globals() {}
