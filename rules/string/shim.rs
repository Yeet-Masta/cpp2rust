// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use std::cmp::Ordering;

use crate::{
    AssignableFrom, AssignableFromUnsafe, CChar, Const, Constructor, ConstructorUnsafe,
    IsThreeWayComparable, LvalueRef, LvalueRefUnsafe, Ptr, RvalueRef, RvalueRefUnsafe,
    StrongOrdering, ThreeWayComparable, ThreeWayComparableUnsafe, TrueType,
};

// The operations of std::string, which ends with its terminator. Characters
// are passed without one.
pub trait StringChars<T: CChar> {
    // The characters of the string, without its terminator.
    fn chars(&self) -> &[T];

    fn append_chars(&mut self, chars: &[T]);

    // Inserts characters at pos.
    fn insert_chars(&mut self, pos: usize, chars: &[T]);

    // Replaces up to n characters, from pos.
    fn replace_chars(&mut self, pos: usize, n: usize, chars: &[T]);

    // Moves the string, which is left empty.
    fn take_chars(&mut self) -> Self;

    // The position of the first occurrence of chars that starts at pos or
    // after it, or npos.
    fn find_chars(&self, chars: &[T], pos: usize) -> usize;

    // The position of the last occurrence of chars that starts at pos or
    // before it, or npos.
    fn rfind_chars(&self, chars: &[T], pos: usize) -> usize;

    // Compares characters as unsigned, as std::char_traits<char> does.
    fn compare_chars(&self, chars: &[T]) -> Ordering;
}

impl<T: CChar> StringChars<T> for Vec<T> {
    fn chars(&self) -> &[T] {
        &self[..self.len().saturating_sub(1)]
    }

    fn append_chars(&mut self, chars: &[T]) {
        self.pop();
        self.extend_from_slice(chars);
        self.push(T::default());
    }

    fn insert_chars(&mut self, pos: usize, chars: &[T]) {
        self.replace_chars(pos, 0, chars);
    }

    fn replace_chars(&mut self, pos: usize, n: usize, chars: &[T]) {
        let len = self.len().saturating_sub(1);
        if pos > len {
            panic!("out of bounds access")
        }
        let end = pos.saturating_add(n).min(len);
        self.splice(pos..end, chars.iter().copied());
    }

    fn take_chars(&mut self) -> Self {
        std::mem::replace(self, vec![T::default()])
    }

    fn find_chars(&self, chars: &[T], pos: usize) -> usize {
        let len = StringChars::chars(self).len();
        if chars.len() > len {
            return usize::MAX;
        }
        (pos..=len - chars.len())
            .find(|&i| self[i..].starts_with(chars))
            .unwrap_or(usize::MAX)
    }

    fn rfind_chars(&self, chars: &[T], pos: usize) -> usize {
        let len = StringChars::chars(self).len();
        if chars.len() > len {
            return usize::MAX;
        }
        (0..=pos.min(len - chars.len()))
            .rfind(|&i| self[i..].starts_with(chars))
            .unwrap_or(usize::MAX)
    }

    fn compare_chars(&self, chars: &[T]) -> Ordering {
        let bytes = StringChars::chars(self).iter().map(|c| c.to_byte());
        bytes.cmp(chars.iter().map(|c| c.to_byte()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn string(s: &str) -> Vec<i8> {
        s.bytes().map(|b| b as i8).chain([0]).collect()
    }

    fn chars(s: &str) -> Vec<i8> {
        s.bytes().map(|b| b as i8).collect()
    }

    #[test]
    fn find_and_rfind() {
        let s = string("abcabc");
        assert_eq!(s.find_chars(&chars("bc"), 0), 1);
        assert_eq!(s.find_chars(&chars("bc"), 2), 4);
        assert_eq!(s.find_chars(&chars("bc"), 5), usize::MAX);
        assert_eq!(s.find_chars(&chars("abcabcd"), 0), usize::MAX);
        assert_eq!(s.find_chars(&[], 6), 6);
        assert_eq!(s.find_chars(&[], 7), usize::MAX);
        assert_eq!(s.find_chars(&[], usize::MAX), usize::MAX);
        assert_eq!(s.rfind_chars(&chars("bc"), usize::MAX), 4);
        assert_eq!(s.rfind_chars(&chars("bc"), 3), 1);
        assert_eq!(s.rfind_chars(&chars("bc"), 0), usize::MAX);
        assert_eq!(s.rfind_chars(&[], usize::MAX), 6);
        assert_eq!(string("").find_chars(&chars("a"), 0), usize::MAX);
        assert_eq!(string("").rfind_chars(&chars("a"), 0), usize::MAX);
    }

    #[test]
    fn the_terminator_is_not_a_character() {
        assert_eq!(string("ab").find_chars(&[0], 0), usize::MAX);
        assert_eq!(string("ab").rfind_chars(&[0], usize::MAX), usize::MAX);
    }

    #[test]
    fn replace_clamps_the_count() {
        let mut s = string("abcdef");
        s.replace_chars(2, usize::MAX, &chars("xyz"));
        assert_eq!(s, string("abxyz"));
        s.insert_chars(5, &chars("!"));
        assert_eq!(s, string("abxyz!"));
    }

    #[test]
    fn compares_as_unsigned() {
        assert_eq!(vec![-1_i8, 0].compare_chars(&[1]), Ordering::Greater);
        assert_eq!(string("ab").compare_chars(&chars("abc")), Ordering::Less);
        assert_eq!(string("ab").compare_chars(&chars("ab")), Ordering::Equal);
    }
}

// The construction of a string from a C string, as an element of a pair or of
// another object that is constructed from its parts.
// [string.cmp]
impl<T: CChar> IsThreeWayComparable for Vec<T> {
    type Type = TrueType;
}

crate::operators!(
    <T: CChar> Vec<T>,
    is_equal = |a, b| a.with(|a| b.with(|b| a == b)),
    is_not_equal = |a, b| a.with(|a| b.with(|b| a != b)),
    is_less = |a, b| Self::order(&a, &b).is_lt(),
    is_greater = |a, b| Self::order(&a, &b).is_gt(),
    is_less_equal = |a, b| Self::order(&a, &b).is_le(),
    is_greater_equal = |a, b| Self::order(&a, &b).is_ge(),
);

crate::operators_unsafe!(
    <T: CChar> Vec<T>,
    is_equal = |a, b| unsafe { *a == *b },
    is_not_equal = |a, b| unsafe { *a != *b },
    is_less = |a, b| unsafe { (*a).compare_chars((*b).chars()).is_lt() },
    is_greater = |a, b| unsafe { (*a).compare_chars((*b).chars()).is_gt() },
    is_less_equal = |a, b| unsafe { (*a).compare_chars((*b).chars()).is_le() },
    is_greater_equal = |a, b| unsafe { (*a).compare_chars((*b).chars()).is_ge() },
);

crate::compare_mutable_operands!(less [T: CChar] Vec<T>);
crate::compare_mutable_operands!(equal [T: CChar] Vec<T>);
crate::compare_mutable_operands_unsafe!(less [T: CChar] Vec<T>);
crate::compare_mutable_operands_unsafe!(equal [T: CChar] Vec<T>);

trait StringOrder: Sized {
    fn order(a: &Ptr<Self>, b: &Ptr<Self>) -> Ordering;
}

impl<T: CChar> StringOrder for Vec<T> {
    fn order(a: &Ptr<Self>, b: &Ptr<Self>) -> Ordering {
        a.with(|a| b.with(|b| a.compare_chars(StringChars::chars(b))))
    }
}

impl<T: CChar> ThreeWayComparable for Vec<T> {
    type Category = StrongOrdering;

    fn three_way(a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) -> StrongOrdering {
        let (a, b) = (a.as_pointer(), b.as_pointer());
        a.with(|a| b.with(|b| a.compare_chars(StringChars::chars(b)).into()))
    }
}

impl<T: CChar> ThreeWayComparableUnsafe for Vec<T> {
    type Category = StrongOrdering;

    unsafe fn three_way(
        a: LvalueRefUnsafe<Const<Self>>,
        b: LvalueRefUnsafe<Const<Self>>,
    ) -> StrongOrdering {
        let (a, b) = (a.as_const_ptr(), b.as_const_ptr());
        unsafe { (*a).compare_chars((*b).chars()).into() }
    }
}

macro_rules! construct_from_c_string {
    (safe: $($reference:ty),* $(,)?) => {$(
        impl Constructor<($reference,)> for Vec<i8> {
            fn construct(this: Ptr<Self>, (src,): ($reference,)) {
                let mut chars = src.as_pointer().read().to_c_bytes();
                chars.push(0);
                this.write(chars);
            }
        }

        impl AssignableFrom<$reference> for Vec<i8> {
            fn assign_from(this: LvalueRef<Self>, src: $reference) -> LvalueRef<Self> {
                <Self as Constructor<($reference,)>>::construct(this.as_pointer(), (src,));
                this
            }
        }
    )*};
    (unsafe: $($reference:ty, $as_ptr:ident;)*) => {$(
        impl ConstructorUnsafe<($reference,)> for Vec<libc::c_char> {
            unsafe fn construct(this: *mut Self, (src,): ($reference,)) {
                unsafe {
                    let src: *const libc::c_char = *src.$as_ptr();
                    let len = std::ffi::CStr::from_ptr(src).count_bytes();
                    std::ptr::write(this, std::slice::from_raw_parts(src, len + 1).to_vec());
                }
            }
        }

        impl AssignableFromUnsafe<$reference> for Vec<libc::c_char> {
            unsafe fn assign_from(
                this: LvalueRefUnsafe<Self>,
                src: $reference,
            ) -> LvalueRefUnsafe<Self> {
                unsafe {
                    // The characters may be those of the string.
                    let mut value = Vec::new();
                    <Self as ConstructorUnsafe<($reference,)>>::construct(&raw mut value, (src,));
                    *this.as_ptr() = value;
                }
                this
            }
        }
    )*};
}
construct_from_c_string! {
    safe:
    RvalueRef<Ptr<i8>>,
    RvalueRef<Const<Ptr<i8>>>,
    LvalueRef<Ptr<i8>>,
    LvalueRef<Const<Ptr<i8>>>,
}
construct_from_c_string! {
    unsafe:
    RvalueRefUnsafe<*const libc::c_char>, as_ptr;
    RvalueRefUnsafe<Const<*const libc::c_char>>, as_const_ptr;
    LvalueRefUnsafe<*const libc::c_char>, as_ptr;
    LvalueRefUnsafe<Const<*const libc::c_char>>, as_const_ptr;
    RvalueRefUnsafe<*mut libc::c_char>, as_ptr;
    RvalueRefUnsafe<Const<*mut libc::c_char>>, as_const_ptr;
    LvalueRefUnsafe<*mut libc::c_char>, as_ptr;
    LvalueRefUnsafe<Const<*mut libc::c_char>>, as_const_ptr;
}
