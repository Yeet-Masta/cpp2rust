// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::AnyPtr;

pub type Compare = unsafe extern "C" fn(*const libc::c_void, *const libc::c_void) -> i32;

unsafe extern "C" {
    pub fn lfind(
        key: *const libc::c_void,
        base: *const libc::c_void,
        len: *mut usize,
        size: usize,
        compare: Option<Compare>,
    ) -> *mut libc::c_void;
    pub fn lsearch(
        key: *const libc::c_void,
        base: *mut libc::c_void,
        len: *mut usize,
        size: usize,
        compare: Option<Compare>,
    ) -> *mut libc::c_void;
}

/// Sorts the elements of size bytes, like the merge sort of glibc, which keeps
/// the order of equal ones.
pub fn c_sort(base: AnyPtr, len: usize, size: usize, compare: impl Fn(AnyPtr, AnyPtr) -> i32) {
    let bytes = base.reinterpret_cast::<u8>();
    let element = |i: usize| bytes.offset(i * size).to_any();
    let mut order: Vec<usize> = (0..len).collect();
    let mut width = 1;
    while width < len {
        let mut merged = Vec::with_capacity(len);
        for run in order.chunks(2 * width) {
            let (mut left, mut right) = run.split_at(width.min(run.len()));
            while let (Some(&l), Some(&r)) = (left.first(), right.first()) {
                if compare(element(l), element(r)) <= 0 {
                    merged.push(l);
                    left = &left[1..];
                } else {
                    merged.push(r);
                    right = &right[1..];
                }
            }
            merged.extend_from_slice(left);
            merged.extend_from_slice(right);
        }
        order = merged;
        width *= 2;
    }
    // Swaps each element with that at its place, which moves the pointers in
    // them as well.
    let mut place: Vec<usize> = (0..len).collect();
    let mut at = place.clone();
    for (i, &wanted) in order.iter().enumerate() {
        let from = at[wanted];
        if from != i {
            for b in 0..size {
                let x = bytes.offset(i * size + b);
                let y = bytes.offset(from * size + b);
                let byte = x.read();
                x.write(y.read());
                y.write(byte);
            }
            let moved = place[i];
            place.swap(i, from);
            at[moved] = from;
            at[wanted] = i;
        }
    }
}

pub fn c_lfind(
    key: AnyPtr,
    base: AnyPtr,
    len: usize,
    size: usize,
    compare: impl Fn(AnyPtr, AnyPtr) -> i32,
) -> AnyPtr {
    let bytes = base.reinterpret_cast::<u8>();
    (0..len)
        .map(|i| bytes.offset(i * size).to_any())
        .find(|element| compare(key.clone(), element.clone()) == 0)
        .unwrap_or_default()
}

pub fn c_lsearch(
    key: AnyPtr,
    base: AnyPtr,
    len: crate::Ptr<usize>,
    size: usize,
    compare: impl Fn(AnyPtr, AnyPtr) -> i32,
) -> AnyPtr {
    let count = len.read();
    let found = c_lfind(key.clone(), base.clone(), count, size, compare);
    if !found.is_null() {
        return found;
    }
    let from = key.reinterpret_cast::<u8>();
    let to = base.reinterpret_cast::<u8>().offset(count * size);
    for b in 0..size {
        to.offset(b).write(from.offset(b).read());
    }
    len.write(count + 1);
    to.to_any()
}
