#[derive(Debug, PartialEq, Eq)]
pub enum SetError {
    Busy,
    OutOfBounds,
}

pub fn set_two(
    cell: &std::cell::RefCell<Vec<i32>>,
    a: usize,
    b: usize,
    value: i32,
) -> Result<(), SetError> {
    let mut data = cell.try_borrow_mut().map_err(|_| SetError::Busy)?;

    let len = data.len();
    if a >= len || b >= len {
        return Err(SetError::OutOfBounds);
    }

    data[a] = value;
    if b != a {
        data[b] = value;
    }

    Ok(())
}
