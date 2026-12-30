// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

pub mod ctype {
    macro_rules! classification {
        ($($name:ident)*) => {$(
            pub fn $name(c: i32) -> i32 {
                if (-1..=255).contains(&c) {
                    unsafe { libc::$name(c) }
                } else {
                    panic!("ub: {}({c})", stringify!($name))
                }
            }
        )*};
    }

    classification! {
        isalnum isalpha isblank iscntrl isdigit isgraph islower isprint ispunct isspace isupper
        isxdigit tolower toupper
    }

    macro_rules! wide_classification {
        ($($name:ident)*) => {
            mod wide {
                unsafe extern "C" {
                    $(pub safe fn $name(c: u32) -> i32;)*
                }
            }
            $(
                pub fn $name(c: u32) -> i32 {
                    wide::$name(c)
                }
            )*
        };
    }

    wide_classification! {
        iswalnum iswalpha iswblank iswcntrl iswdigit iswgraph iswlower iswprint iswpunct iswspace
        iswupper iswxdigit
    }

    pub fn towlower(c: u32) -> u32 {
        unsafe extern "C" {
            safe fn towlower(c: u32) -> u32;
        }
        towlower(c)
    }

    pub fn towupper(c: u32) -> u32 {
        unsafe extern "C" {
            safe fn towupper(c: u32) -> u32;
        }
        towupper(c)
    }
}
