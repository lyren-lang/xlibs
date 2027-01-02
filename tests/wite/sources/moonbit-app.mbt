///|
pub fn run(name : String) -> String {
  let loud = @words.shout(name)
  let stat = @words.measure(loud)
  let spot = match @words.find(loud, "!") {
    At(i) => "at \{i}"
    Nowhere => "nowhere"
  }
  let c = @counters.Counter::counter(40)
  c.add(2) |> ignore
  let label = match c.label("counter ") {
    Ok(s) => s
    Err(s) => s
  }
  let bad = match c.label("") {
    Ok(s) => s
    Err(s) => s
  }
  let d = @counters.Counter::counter(8)
  let s = @counters.Counter::stats([c, d])
  c.drop()
  d.drop()
  @words.join(
    [loud, "\{stat.letters}/\{stat.words}", spot, label, bad, "\{s.letters}:\{s.words}"],
    ", ",
  )
}
