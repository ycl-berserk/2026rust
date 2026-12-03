pub struct Dispatcher<'a> {
    handlers: Vec<Box<dyn Fn(&str) -> String + 'a>>,
}

impl<'a> Dispatcher<'a> {
    pub fn new() -> Self {
        Self {
            handlers: Vec::new(),
        }
    }

    pub fn add(&mut self, handler: impl Fn(&str) -> String + 'a) {
        self.handlers.push(Box::new(handler));
    }

    pub fn dispatch(&self, input: &str) -> Vec<String> {
        self.handlers.iter().map(|handler| handler(input)).collect()
    }
}
