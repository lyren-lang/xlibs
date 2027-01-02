///|
pub fn shout(text : String) -> String {
  text.to_upper().to_string() + "!"
}

///|
pub fn measure(text : String) -> Stat {
  let mut words = 0
  let mut inside = false
  let mut letters = 0
  for c in text {
    letters += 1
    if c == ' ' {
      inside = false
    } else if !inside {
      inside = true
      words += 1
    }
  }
  { letters: letters.reinterpret_as_uint(), words: words.reinterpret_as_uint() }
}

///|
pub fn find(text : String, part : String) -> Spot {
  match text.find(part) {
    Some(i) => At(i.reinterpret_as_uint())
    None => Nowhere
  }
}

///|
pub fn join(parts : Array[String], between : String) -> String {
  parts.join(between)
}
