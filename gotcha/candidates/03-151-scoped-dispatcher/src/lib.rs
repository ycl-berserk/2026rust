use std::cell::Cell;

thread_local! {
    static OVERRIDE: Cell<Option<u32>> = const { Cell::new(None) };
}

pub fn current(fallback: u32) -> u32 {
    OVERRIDE.with(|slot| slot.get().unwrap_or(fallback))
}

pub fn with_dispatcher<T>(id: u32, run: impl FnOnce() -> T) -> T {
    struct Restore(Option<u32>);

    impl Drop for Restore {
        fn drop(&mut self) {
            OVERRIDE.with(|slot| slot.set(self.0));
        }
    }

    let previous = OVERRIDE.with(|slot| slot.replace(Some(id)));
    let _restore = Restore(previous);
    run()
}
