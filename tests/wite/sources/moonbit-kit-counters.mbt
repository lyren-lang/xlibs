///|
let values : Array[Int] = []

///|
pub fn Counter::dtor(_self : Counter) -> Unit {

}

///|
pub fn Counter::counter(start : Int) -> Counter {
  values.push(start)
  Counter::new(values.length() - 1)
}

///|
pub fn Counter::add(self : Counter, n : Int) -> Int {
  let Counter(i) = self
  values[i] += n
  values[i]
}

///|
pub fn Counter::label(self : Counter, before : String) -> Result[String, String] {
  let Counter(i) = self
  if before == "" {
    Err("no label")
  } else {
    Ok("\{before}\{values[i]}")
  }
}

///|
pub fn Counter::stats(all : Array[Counter]) -> @words.Stat {
  let mut sum = 0
  for c in all {
    let Counter(i) = c
    sum += values[i]
  }
  { letters: sum.reinterpret_as_uint(), words: all.length().reinterpret_as_uint() }
}
