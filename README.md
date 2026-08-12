# rlpenc-rs

RLP is the serialization format used by Ethereum for byte strings and
nested lists. This crate keeps the encoder small and std-only so it can be
audited alongside export tooling that turns CSV rows into deterministic
payloads.

Source: https://github.com/exag00/rlpenc-rs

## Behavior

- The command accepts comma-separated hex byte strings.
- The top level is an implicit list, so `0x01,0x02,0x03` becomes `c3010203`.
- Square brackets add nested lists: `0x01,[0x02,0x03],0x04` becomes `c501c2020304`.
- A single byte below `0x80` is encoded as itself inside its list.
- Byte strings of 56 bytes or more use the long-form length prefix.
- In line mode, blank lines and lines starting with `#` are skipped.
- Input is read through a `BufReader`; output is one hex line per expression.

## Usage

```sh
cargo run --quiet -- 0x01,0x02,0x03
# c3010203
```

Read one expression per line from a file:

```sh
printf '0x01,[0x02,0x03],0x04\n0x\n' | cargo run --quiet -- --input -
# c501c2020304
# c180
```

## Edge cases

- `0x` is an empty byte string, not an integer.
- Hex digits must be paired; odd-length input is rejected.
- A missing `0x` prefix is rejected.
- Unclosed or extra brackets are reported as errors.
- The top level is always a list, so an empty expression encodes to `c0`.

## Caveats

The encoder does not parse integers, sign values, or typed transaction
fields. It only handles byte strings and lists, which keeps the output
predictable for fixtures and export checks.

## Tests

```sh
cargo test
```

The tests cover single-byte thresholds, empty strings, long payloads,
nested lists, and parser failures.