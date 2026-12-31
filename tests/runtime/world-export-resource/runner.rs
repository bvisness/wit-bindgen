include!(env!("BINDINGS"));

struct Component;

export!(Component);

impl Guest for Component {
    fn run() {
        let a = Counter::new(1);
        let b = Counter::new(10);
        assert_eq!(a.get(), 1);
        a.add(&b);
        assert_eq!(a.get(), 11);
        assert_eq!(b.get(), 10);

        let a = double(a);
        assert_eq!(a.get(), 22);
        assert_eq!(sum(&[&a, &b, &a]), 54);
        assert_eq!(num_dropped(), 0);

        drop(Counter::new(5));
        assert_eq!(num_dropped(), 1);

        let merged = Counter::merge(a, b);
        assert_eq!(merged.get(), 32);
        let before = num_dropped();
        drop(merged);
        assert_eq!(num_dropped(), before + 1);
    }
}
