# How to setup a day

```
$ cargo new day_01
$ cd day_01
```

Which creates this folder structure
```
src
 - main.rs
Cargo.toml
```

Then modify to this instead:
1. add subfolder /bin under src
2. copy main.rs to this folder, and rename to part1.rs
3. add raw example and raw input as text files under the day_01 folder
```
src/bin
 - part1.rs
Cargo.toml
example.txt
input.txt
```

It simplifies the setup as each day's part is a single executable binary. Then just run
```
$ cargo test
```
until the example completes, and then
```
$ cargo run
```
until part 1 is complete. This only work as long as there is only one binary. Next, copy part1.rs to part2.rs, and use it as a starting point. Now since there are two binaries, we must specify
```
$ cargo run --bin part2
```
