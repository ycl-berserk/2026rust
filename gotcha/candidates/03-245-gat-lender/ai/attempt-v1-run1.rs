pub trait Lender {
    type Item<'a>
    where
        Self: 'a;
    fn next(&mut self) -> Option<Self::Item<'_>>;
}

pub struct Windows<'a, T> {
    data: &'a [T],
    width: usize,
    pos: usize,
}

impl<'a, T> Windows<'a, T> {
    pub fn new(data: &'a [T], width: usize) -> Self {
        Windows {
            data,
            width,
            pos: 0,
        }
    }
}

impl<'a, T> Lender for Windows<'a, T> {
    type Item<'b> = &'b [T]
    where
        Self: 'b;

    fn next(&mut self) -> Option<Self::Item<'_>> {
        if self.width == 0 {
            return None;
        }
        let data = self.data;
        let end = self.pos.checked_add(self.width)?;
        if end > data.len() {
            return None;
        }
        let start = self.pos;
        self.pos += 1;
        Some(&data[start..end])
    }
}
