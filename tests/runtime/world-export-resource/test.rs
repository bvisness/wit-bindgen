include!(env!("BINDINGS"));

use std::cell::Cell;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

static DROPPED: AtomicU32 = AtomicU32::new(0);

struct Component;

export!(Component);

struct MyCounter(Cell<u32>);

impl Drop for MyCounter {
    fn drop(&mut self) {
        DROPPED.fetch_add(1, Relaxed);
    }
}

impl Guest for Component {
    type Counter = MyCounter;

    fn double(c: Counter) -> Counter {
        let counter = c.get::<MyCounter>();
        counter.0.set(counter.0.get() * 2);
        c
    }

    fn sum(cs: Vec<CounterBorrow<'_>>) -> u32 {
        cs.iter().map(|c| c.get::<MyCounter>().0.get()).sum()
    }

    fn num_dropped() -> u32 {
        DROPPED.load(Relaxed)
    }
}

impl GuestCounter for MyCounter {
    fn new(start: u32) -> Self {
        MyCounter(Cell::new(start))
    }

    fn get(&self) -> u32 {
        self.0.get()
    }

    fn add(&self, other: CounterBorrow<'_>) {
        self.0
            .set(self.0.get() + other.get::<MyCounter>().0.get());
    }

    fn merge(a: Counter, b: Counter) -> Counter {
        let a = a.into_inner::<MyCounter>();
        let b = b.into_inner::<MyCounter>();
        Counter::new(MyCounter(Cell::new(a.0.get() + b.0.get())))
    }
}
