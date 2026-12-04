use std::mem::size_of;

pub fn element_offset<T>(slice: &[T], element: &T) -> Option<usize> {
    // 零大小类型下所有元素地址相同，无法按地址区分，必须 panic
    let size = size_of::<T>();
    if size == 0 {
        panic!("element_offset: zero-sized types are not supported");
    }

    // 只做地址比较与整数运算，不引用、不读写任何元素
    let base = slice.as_ptr() as usize;
    let addr = element as *const T as usize;

    if addr < base {
        return None;
    }

    let offset = addr - base;

    // 落在某个元素内部（而非元素起点）时不算命中
    if offset % size != 0 {
        return None;
    }

    let index = offset / size;
    if index < slice.len() {
        Some(index)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::element_offset;

    #[test]
    fn locates_same_element() {
        let v = vec![10, 20, 30];
        assert_eq!(element_offset(&v, &v[0]), Some(0));
        assert_eq!(element_offset(&v, &v[1]), Some(1));
        assert_eq!(element_offset(&v, &v[2]), Some(2));
    }

    #[test]
    fn rejects_equal_but_distinct_value() {
        let v = vec![10, 20, 30];
        let same_value = 20;
        assert_eq!(element_offset(&v, &same_value), None);
    }

    #[test]
    fn rejects_outside_slice() {
        let a = [1, 2, 3, 4];
        let s = &a[1..3];
        assert_eq!(element_offset(s, &a[1]), Some(0));
        assert_eq!(element_offset(s, &a[2]), Some(1));
        assert_eq!(element_offset(s, &a[0]), None);
        assert_eq!(element_offset(s, &a[3]), None);
    }

    #[test]
    fn empty_slice_is_none() {
        let empty: &[i32] = &[];
        let x = 7;
        assert_eq!(element_offset(empty, &x), None);
    }

    #[test]
    fn works_for_multibyte_and_unsized_inner() {
        let v = vec![String::from("a"), String::from("b")];
        assert_eq!(element_offset(&v, &v[1]), Some(1));
    }

    #[test]
    #[should_panic]
    fn panics_on_zero_sized_type() {
        let z = [(), (), ()];
        let _ = element_offset(&z, &z[1]);
    }
}
