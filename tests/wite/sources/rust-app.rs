wit_bindgen::generate!({ path: "../wit", world: "app" });
use demo::kit::{counters::Counter, words};
struct App;
impl Guest for App {
    fn run(name: String) -> String {
        let loud = words::shout(&name);
        let stat = words::measure(&loud);
        let spot = match words::find(&loud, "!") {
            words::Spot::At(i) => format!("at {i}"),
            words::Spot::Nowhere => "nowhere".into(),
        };
        let c = Counter::new(40);
        c.add(2);
        let label = c.label("counter ").unwrap();
        let bad = c.label("").unwrap_err();
        let d = Counter::new(8);
        let s = Counter::stats(&[&c, &d]);
        words::join(
            &[
                loud,
                format!("{}/{}", stat.letters, stat.words),
                spot,
                label,
                bad,
                format!("{}:{}", s.letters, s.words),
            ],
            ", ",
        )
    }
}
export!(App);
