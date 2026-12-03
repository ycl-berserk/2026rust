pub trait Lender {
    type Item<'a>
    where
        Self: 'a;
    fn next(&mut self) -> Option<Self::Item<'_>>;
}

pub struct Windows<'a, T> {
    data: &'a [T],
    width: usize,
    index: usize,
}

impl<'a, T> Windows<'a, T> {
    pub fn new(data: &'a [T], width: usize) -> Self {
        Self {
            data,
            width,
            index: 0,
        }
    }
}

impl<'a, T> Lender for Windows<'a, T> {
    type Item<'b>
        = &'b [T]
    where
        Self: 'b;

    fn next(&mut self) -> Option<Self::Item<'_>> {
        if self.width == 0 || self.index + self.width > self.data.len() {
            return None;
        }
        let out = &self.data[self.index..self.index + self.width];
        self.index += 1;
        Some(out)
    }
}
