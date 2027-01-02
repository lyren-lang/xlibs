use std::cell::Cell;
wit_bindgen::generate!({ path: "../wit", world: "kit" });
use exports::demo::kit::{counters, words};
struct Kit;
struct Counter(Cell<i32>);
impl words::Guest for Kit {
    fn shout(text: String) -> String {
        text.to_uppercase() + "!"
    }
    fn measure(text: String) -> words::Stat {
        words::Stat {
            letters: text.chars().count() as u32,
            words: text.split_whitespace().count() as u32,
        }
    }
    fn find(text: String, part: String) -> words::Spot {
        match text.find(&part) {
            Some(i) => words::Spot::At(i as u32),
            None => words::Spot::Nowhere,
        }
    }
    fn join(parts: Vec<String>, between: String) -> String {
        parts.join(&between)
    }
}
impl counters::Guest for Kit {
    type Counter = Counter;
}
impl counters::GuestCounter for Counter {
    fn new(start: i32) -> Self {
        Counter(Cell::new(start))
    }
    fn add(&self, n: i32) -> i32 {
        self.0.set(self.0.get() + n);
        self.0.get()
    }
    fn label(&self, before: String) -> Result<String, String> {
        if before.is_empty() {
            Err("no label".into())
        } else {
            Ok(format!("{before}{}", self.0.get()))
        }
    }
    fn stats(all: Vec<counters::CounterBorrow<'_>>) -> words::Stat {
        words::Stat {
            letters: all.iter().map(|c| c.get::<Counter>().0.get() as u32).sum(),
            words: all.len() as u32,
        }
    }
}
export!(Kit);
