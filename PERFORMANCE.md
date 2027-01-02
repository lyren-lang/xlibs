# What makes a port fast

Findings about the pinned Lyren on Apple silicon, from the ports in this repository. Each was measured with `just bench`.

## Bounds

- One guard in the form `n ≤ slice.len xs ∧ at ≤ slice.len xs - n` removes the checks of `xs[at]` to `xs[at + n - 1]`. The checker also proves an index from other guards, such as `old ≤ at`, but the compiler then checks each index at run time. Guard every offset in that form.
- `xs[at..at + 4]` checks its ends three times, even behind a guard. Index the slice itself for a few bytes, and take a part only for `simd.load` and `simd.store`.
- Give the bytes of a word to one function, `four xs[at] xs[at + 1] xs[at + 2] xs[at + 3]`, and shift them together there. This becomes one load.

## Output

- `vec.push` for each byte is slow. Append whole slices, or make the vec longer than needed, write 16 or 64 bytes at a time with `simd.store` and cut it with `vec.truncate`. Writes of single bytes are not joined.
- `vec.fill` with bytes is slow. Append a slice instead.
- `"${part}"` of a part of the input takes one allocation. Collect pieces only where the output differs from the input.
- `stack.array` needs no allocation and is right for blocks and small tables.

## Tables

- Keep large tables in a text and read them with `str.bytes`. A constant array of some kilobytes is copied to the stack each time it is used.

- The check of an index goes away in a fixed array of up to 1024 items of 32 bits. A larger table is faster as several arrays of that size. See [crc](pkgs/crc/crc.lyr).
- A `match` on numbers asks for one after the other. Split many cases into groups first, as [humantime](pkgs/humantime/humantime.lyr) does by the length of a name.

- Up to eight letters fit in a word, and sums and masks work on all of them at once. This needs no table and no branch, and the next vector load does not wait for eight small stores. See [base62](pkgs/base62/base62.lyr).

## Loops

- Search with functions that only read a `bytes`, and go back to the `mut` vec for the writes. Each function that gets the vec loads its address and length again. For [json_strip_comments](pkgs/json_strip_comments/json_strip_comments.lyr) this took 2.0 µs instead of 2.1.
- Do not add a branch that sorts letters by size before the real test. It saves comparisons, but in text the processor cannot guess it. The same port went from 2.3 µs to 2.9 with one.

- A loop with many inputs keeps some of them on the stack. Move an inner loop into a function that takes only what it needs.
- On x86-64 such a loop writes the new values to other places on the stack and copies them back before the next turn. Several turns at once save most of these copies. Four rounds at a time, with a better order, took `sha3_256` of 4,096 bytes in [tiny_keccak](pkgs/tiny_keccak/tiny_keccak.lyr) from 20.0 µs to 10.7.
- Where a branch cannot be foreseen, compute both sides and choose with a mask.
- A search with `simd.eq` and `simd.any` looks at 16 bytes at a time.
- A `simd.splat` in a loop is made again in each turn, with five instructions on x86-64. Make the vectors in front of the loop and hand them on as inputs. See [base16ct](pkgs/base16ct/base16ct.lyr).
- On x86-64 `simd.lt` of `i8` takes one instruction and `simd.lt_u` of `u8` four, and a shift of `u16` takes one where that of `u8` takes eight. `simd.lanes` changes the type for nothing. To find a range, move it so that it starts at -128 and compare once.

- Where the next hit is a few bytes away, look for it byte by byte. The processor guesses the branch and goes on, while a place counted from the bits of `simd.bitmask` makes all that follows wait. See [json_strip_comments](pkgs/json_strip_comments/json_strip_comments.lyr).
- Let a small record be a value and not a `mut` one. Then it stays in registers. See [rand_xoshiro](pkgs/rand_xoshiro/rand_xoshiro.lyr).
- Where two chains of steps do not need each other, let their steps take turns in one loop. The processor overlaps them by itself only if the code of a chain is short. Two blocks at once made [blowfish](pkgs/blowfish/blowfish.lyr) 1.6 times as fast, and the two lines of [ripemd](pkgs/ripemd/ripemd.lyr) 1.7 times.
- Where one kind of byte mostly follows another, test for it at once and do not go through the general search. See `after` in [json_strip_comments](pkgs/json_strip_comments/json_strip_comments.lyr).
- In a chain of sums, add what comes last last. The compiler moves constants behind the other terms, so split an expression with `+` where no bit is in both parts.
- Sums of bytes fit four to a word: mask every second byte and add the words. See [adler2](pkgs/adler2/adler2.lyr).
- Divide by the square of a base first and split the two halves then, so that no quotient waits for all others.

- Where a loop takes several sizes, tell the short ones from the long ones first. Together with cheaper formulas for up to four bytes and no call for the ninth, this took `read_signed` in [leb128](pkgs/leb128/leb128.lyr) from 0.65 to 0.76 times the speed of the crate. The rest, up to 0.97, came from the comparison, which had turned each number into a `u64` with a branch.
- Work out how a loop moves its state and jump over steps that do not count. A candidate for `make_secret` in [wyhash](pkgs/wyhash/wyhash.lyr) is thrown away after one byte instead of eight.

- An index into a table takes two instructions more than in Rust, so look for a way without the table. For `crc` a multiple of the polynomial with few terms turns most of the work into `xor` of 64 bytes at once, which took 0.39 µs instead of 1.09. See `folded` in [crc](pkgs/crc/crc.lyr).
- The range of a `simd.load` is tested again, even behind a guard. One load of 64 bytes costs as many tests as one of 16.

## The two compilers

`lyr build` says how it made a program. `through Coda` is the one for vectors and `through the generator` the one that takes all else, without `simd`. A function value that holds a record of another package sends the whole program to the generator. Give it a slice instead, as [compare/crc.lyr](compare/crc.lyr) does.

## Out of reach

- Lyren has no access to the instructions for SHA-2, AES or carry-less products, so ports of crates that use them stay far behind. This is the case for `sha2`.
- A vector of bytes cannot turn into one of words. `simd.shuffle` of `simd.splat` puts single words into a vector, but each word costs two instructions or more. For `xxh32` with 64 bytes this took 5.2 ns instead of 6.1, and 4.6 with two lanes as numbers and two in a vector, which keeps the units for both kinds of products busy. The crate loads whole vectors and needs 3.0.
- `trailing_zeros` does not become an instruction. The length of a match in `snap` depends on it, and all steps after that wait for the answer. `low_zeros` in [snap](pkgs/snap/snap.lyr) needs seven steps with a product, and the version of the standard library is slower: 6.7 µs instead of 5.9.
- A single call of `rustc_hash` with 8 bytes takes 1.1 ns, and the crate 0.8. The loop that times the port loads the inputs again for each call and tests which operation it has, which is a good part of so short a time. With 100 such keys in a row the port has 0.95 times the speed of the crate.
- `shuffle` of `fastrand` stays between 0.75 and 0.77 times the speed of the crate. Two items at a time, and the rare division outside of the loop, changed nothing, so the simple loop stands. What the processor waits for is not known.
- The crate `half` uses the instructions of the processor for floating point numbers with 16 bits. Lyren does not have them, so there is no port.

## Limits

The checker has one budget for the proofs of a whole program, 400,000 steps. This is why each package has a program of its own in [compare](compare). With `data` and `variant` that of `rprob` is over the limit, and over that of the parser below. `lyr check` with the name of a file, like `lyr build`, goes through such a program module by module, and each has the budget for itself. So `just lint` asks for one file after the other, with [check.sh](tools/check.sh), and no longer for all at once, which still refuses it.

The checker also has room for 32,768 types. A call that passes a `mut` record on makes five of them, and one without such a record none. A `match` on a pair makes about 34 for two arms, and one on a single value 8. If functions turn out to be nested too deep, the checker reads the program again in another order, up to three times, and the types of all readings add up. This is so where some 14 functions or more call each other in a ring, as in `lower.lyr` of `rprob`, and then the order of the imports decides how much each reading needs. So `ralloy` and `rprob` import their passes in the order that they run in.

A file is in danger if it has, with all that it imports, a little less than the 65,520 nodes of the next paragraph, since it is still read as one program. In `rprob` these are `lower.lyr`, `includes.lyr`, `firsts.lyr` and `steps.lyr`. What is above that goes module by module and has no such trouble. What helps is to match on one value and not on a pair, to take a part that is outside of the ring into a module of its own, and not to import what only one function needs.

The parser has a limit too: 65,520 nodes for a program with everything that it uses, except for what it never names of the library. `lyr build` and `lyr check` with a file take a larger program module by module. Then a module counts with what it knows of those that it imports. `ralloy` with its solver comes close to the limit, so [its program](compare/ralloy.lyr) has neither `harness` nor the digits of `encoding.hex`, which alone take a tenth of the room. `rprob` is above it.

- Of a `{pub}` function another module sees the type only, if that is written out with its arrows. If a name stands for the type, as `changes` does for `mut model -> ()` with its effects, or if the effects have a name of their own, the compiler cannot see that it is a function and gives its whole text to each module that imports it. With such names the modules of `rprob` were over the limit one by one. So its `{pub}` functions have their types written out, and only private ones use the short names.
- A module of its own also means that a call is a call. The text of a short function is what lets the compiler put it in the place of the call, so those in `tables.lyr` and `cells.lyr` that read or write one number have a name for their type on purpose. This took 1 to 4 % of the instructions away.
- A program that is split takes longer for its calls between modules. A model with one enum or two takes about 1 µs more in `rprob` than before, and the large ones the same time.

- `vec.push`, `vec.append`, `vec.repeat`, `vec.truncate`, `vec.view` and `vec.len` need no import. `let env.std.vec` takes 1,450 nodes even if nothing else of it is used, and `text.builder` brings it along.
- `u32.parse` and `u64.parse` take 900 together, and a constant array one for each item, where a text of any length takes one in all.
- A function with three inputs takes 22 nodes before its body, and half of that if a name stands for its type. This is not possible where functions call each other in a circle, since the checker then does not see `diverge`.

## To be investigated

The README lists every case below 0.8 with its speed. For the ones that are not under "Out of reach", this is what is known.

- `base16ct` takes 4.1 µs to encode 4,096 bytes on Linux x86-64 and the crate 0.89. Turning the letters into a `string`, which copies and tests them, is only 0.3 of that. Nearly all the rest are the two `simd.shuffle` that put the letters of both halves of a byte in turns: Lyren takes the bytes one by one through the memory there, where the processor has one instruction. With a trial of Lyren that uses it the same port takes 0.79 µs. Decoding needs one such shuffle and is faster than the crate without the trial, 2.4 µs instead of 3.2 for 8,192 letters. Nobody has timed the port on Apple silicon since, where encoding had 0.42 to 0.63.
- `jumphash` turns a float into an integer in each step. The operations for that test the range twice, see [lyren#10051](https://github.com/lyren-lang/lyren/issues/10051), so the port takes the bits apart itself, which still costs more than the one instruction of the crate.
- `permutation` sorts by insertion in runs of 8 and then merges, and calls the comparison as a function value for each pair. The crate uses the stable sort of the Rust library. `apply` and `composed` are below the goal too, for reasons not known yet.
- `color_quant` misses the goal only with 16 colours. The cause is not known.
- `unit_prefix` is far behind in `decimal` and `binary`, which take 1 to 2 ns in the crate, and a little behind in `parse`. The cause is not known. A first step is to look at the machine code of `divided` and at how the answer, a sum of a number and a pair, is returned.
- `integer_encoding` reads up to eight bytes as one number and has a branch for each size. The crate goes byte by byte, and the processor guesses its loop well for the numbers of the benchmark. Writing meets the goal.
- `rc4` swaps two bytes of a table and reads a third for each byte of data. The indices need no test in either program. The cause is not known.
- `tiny_keccak` did one round per turn and was at 0.40 to 0.45 times the speed of the crate on Linux x86-64. Now it does four, mixes each row as soon as its five words are known, and puts the last block straight into the state. This made it 0.79 to 0.84. Nobody has timed it on Apple silicon since, where it had 0.62 to 0.74. A round as a function of its own stays a call that hands 25 words over in memory, and took half as long again as the rounds written out. What is left is not known.
- `qoi` misses the goal in `encode`. Most of its time goes to branches that the processor cannot guess. In the benchmark it learns the 4,096 pixels by heart, and the place of the code decides how well: the same instructions 8 bytes further on took twice as long. With 262,144 pixels the place made no difference, so time a change with such a picture too. Now there is one branch between changes that fit in two bytes and larger ones, where there were three, and a loop for each size of a pixel. On x86-64 this took about a tenth off a picture like a photo, and nothing off random pixels. With no branch but the one for runs, random pixels took a tenth less, but a picture like a screen half as long again, so that is not in the port. Reading four bytes as one number, with the step for a pixel in a function of its own, took half as long again too.
- `fast_glob` hands ten arguments from step to step where the crate changes a record in place. Nobody has measured yet what this costs. Letters that stand for themselves have a loop of their own and meet the goal. Patterns with `**` and braces do not.
- `isbn2` misses the goal only in `hyphenate`, which writes its text byte by byte. The cause is not known.
- `content_inspector` looks for a zero byte. `simd.any` takes nine instructions for every 16 bytes, see [lyren#10100](https://github.com/lyren-lang/lyren/issues/10100), so the port joins 128 bytes before it asks once. The loads test their ranges again, and the crate has `memchr`.
- `sat` needs fewer conflicts than batsat for most formulas without a solution, but more time for each, 4.5 µs instead of 2.5 for pigeonholes. On 37 formulas it was about 2.3 times as fast in the mean, but most of that comes from two kinds with a solution: about 300 for loose random clauses over 5000 variables and 8 for tight ones over 150. Without a solution, pigeonholes and clauses over 150 variables had 1.2, clauses over 200 variables and primes 0.9 to 1.0 and colourings of graphs 0.8. Three things did not help: to remember where the last search in a clause ended, to search a slice of the clause so that one test of the range goes, and to sort learnt clauses by level.
- The solver of `sat` forgot clauses only at the start of the search, so it went back there each time. The fewer clauses it kept, the more often it lost its place, and with a limit as low as that of batsat it needed almost five times the conflicts for pigeonholes. Now it forgets them where it is, and keeps those that are the reason of a value and those with literals from at most three levels. This made pigeonholes 1.7 times as fast, and late schedules in `smt` 1.4 times.
- Before the first conflict `sat` took the variables in the order of their numbers and made all of them false, as batsat does. Now `solve` starts with those that occur most and with the value that makes more clauses hold. On 24 random formulas with 1000 variables and 3500 clauses this was 24 times as fast in the mean, which chance alone could have made anything from 7 to 82. On 80 formulas at the edge, with 852 clauses for 200 variables, it changed nothing that could be told from chance. It does not help `smt`, which goes without.
- The time that `sat` takes for a conflict goes mostly to branches that the processor cannot guess: whether the first literal of a watch holds, and whether a clause has a literal that is not false. Neither a look at the first literal before the loop nor to leave the watch in place, if the literal that was found holds, made it faster.
- `smt` meets the goal. It computes with 64 bits where the crate has integers of any size, keeps one divisor for a whole row, and gets its guesses from `sat`. On 49 larger formulas of 13 kinds it was 7.8 times as fast in the mean: 2.3 for diamonds, 3.4 for long chains, 3.9 for pigeonholes, 4.1 for schedules that are too late and 5.8 for those that fit, 14 for queens and 74 for systems of random sums. Most of the time goes to reading if a formula needs no guesses, so words are hashed while a table tells where they end, and records of four numbers are appended at once.
- To let the graph of `smt` tell the SAT solver what follows from its edges took at most 25 % of the conflicts away, mostly less than 10 %. Schedules, pigeonholes, queens and diamonds took 1.4 to 2.4 times as long with it, so it is not in the port. For diamonds it cannot help: each of the 2^n ways through them has to be refuted, since no atom of the formula says how far one diamond goes.
- `ralloy` meets the goal. Its conditions for the symmetry of atoms cost more gates than easy commands are worth, so a search starts without them and gets them after 2,000 conflicts.
- `rprob` meets the goal in its benchmark. Of the 258 models of Idealis that both take two are near it, `permissions` and `permissions-open` with 0.85 in the middle of nine pairs of runs, and 0.70 in a single one. When it took 174 of them, seven were between 0.53 and 0.78, and three changes helped. The crate looks at a guard that reads no `var` once for each configuration and then drops the step, where the port asked again in each state. Equal parts of all properties are now computed once for each state, which the crate does not do. And a closure of 3 × 3 bits takes three products and does not go row after row. With these `permissions-open` went from 0.65 to 0.85 and `paths` from 0.57 to 1.3. The notes on about 110 keywords are now a text that each model reads, and no longer made from the words: a model with one enum takes 4 µs and not 8.
- With sequences three models of `rprob` were at about 0.5, and four changes took a half to four fifths of their instructions away. The bits of all values of a sort are listed once, and the next first value is read from there and no longer put together from its places. Places that are copied or compared, and stand as far from each other as their neighbours, are taken in one go. Constants of the first states are put into the words once and not for each of them, which alone was 71 % of the work of one model. And `x = a or x = b` in a guard leaves two values to try where there were 341.
- `retry`, a model of `rprob` with many ifs in each other and a `data` that comes from one of them, had 0.34 times the speed of the crate. The ifs looked like the cause, but to take the steps apart by their tests alone changed nothing. Counted by caller, half of the instructions went to what several steps share, which was computed in each state even if none of these steps could be taken, and to one condition over all steps, whether a new value is read from nothing. Now each step has its own such condition, and with the steps taken apart most of what they shared is gone. This made it 1.0. Then the conditions of the new steps were asked as a tree and not one by one, and it became 1.2, with 0.3 times the instructions of the start. What the note on `counter` says took two fifths of what was left away, and it is at 2.1.
- A step of `rprob` may not be taken apart by a test of the state after it, as a transition has them. Thousands of random models did not show this, but one of 6,400 real ones with a small change did.
- `counter` was the worst case for this, with 0.68. It has only 877 states, and to read it and prepare its steps is three fifths of the work now, two fifths of that for taking them apart. Three changes took 28 % of the instructions away, and a fourth saved memory. What several steps share is computed only when one of them is taken, since in four of five states none of them can be. A condition on a shared value is one test of a word as soon as that value has its word, which is known only at the end. The function for the sets that are not stored has a second caller, so the compiler no longer puts it into the one that reads a field, which then saves no registers. This made it about 0.85.
- The last step for `counter`, from 0.85 to 0.94, changed no count of instructions. A program gives free blocks back to the system when they are more than 1 MiB together, and each run asked for 450 pages again. `strace` shows the calls of `madvise`, and `getrusage` the page faults. A table with three numbers for each place of the nodes now has one, since a node takes three places or more.
- Without taking the steps apart `counter` needs 1.6 times the instructions and `retry` 2.7 times. To go only two deep and not three took 1 to 4 % away from three of 13 models, but `counter` needs 1.1 times as many then and `retry` 1.3 times. Four or six deep never took any away.
- Single timings of `rprob` went from 0.43 to 1.44 for the same two programs. Instructions, counted with `valgrind --tool=callgrind`, tell whether a change did anything.
- To read two fields of a state in one condition took an eighth of the instructions of `permissions` away, but no time that could be measured, so it is not in `rprob`.
- A model of `rprob` with closures before and after each step showed 0.61 only after it was in the benchmark, when all models of Idealis met the goal. Choose cases by the kind of work, and not only from models that exist.
- Where each behavior of `rprob` adds or takes one pair, the port tested the condition of each step and had 0.36 times the speed of the crate. Now such steps are one, and the bits that are left say which can be taken, as in the crate. This made it 0.96.
