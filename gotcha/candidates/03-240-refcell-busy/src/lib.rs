use std::cell::RefCell;

#[derive(Debug, PartialEq, Eq)]
pub enum SetError {
    Busy,
    OutOfBounds,
}

pub fn set_two(
    cell: &RefCell<Vec<i32>>,
    a: usize,
    b: usize,
    value: i32,
) -> Result<(), SetError> {
    let mut values = cell.try_borrow_mut().map_err(|_| SetError::Busy)?;
    if a >= values.len() || b >= values.len() {
        return Err(SetError::OutOfBounds);
    }
    values[a] = value;
    if a != b {
        values[b] = value;
    }
    Ok(())
}
