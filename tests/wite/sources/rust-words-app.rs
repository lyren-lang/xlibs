wit_bindgen::generate!({ path: "../wit", world: "words-app" });
use demo::kit::words;
struct App;
impl Guest for App {
    fn run(name: String) -> String {
        let loud = words::shout(&name);
        let stat = words::measure(&loud);
        let spot = match words::find(&loud, "!") {
            words::Spot::At(i) => format!("at {i}"),
            words::Spot::Nowhere => "nowhere".into(),
        };
        words::join(
            &[loud, format!("{}/{}", stat.letters, stat.words), spot],
            ", ",
        )
    }
}
export!(App);
