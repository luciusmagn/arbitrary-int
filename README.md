# arbitrary-int

A simple arbitrary-precision integer library for Rust.

This library provides `BigInt`, a type that can represent integers of any size.

The implementation stores integeres as pairs of a sign and 128-bit unsigned chunks.

## Example

```rust
use arbitrary_int::BigInt;
use std::str::FromStr;

fn main() {
    // from regular integers
    let a = BigInt::from(42);
    let b = BigInt::from(1337);
    
    let sum = a + b;
    println!("{}", sum);  // 1379
    
    // parse from strings for yuuuuge numbers
    let huge = BigInt::from_str("999999999999999999999999999999999999").unwrap();
    let result = huge * 2;
    println!("{}", result);  // 1999999999999999999999999999999999998
    
    let x = BigInt::from(255);
    println!("{:b}", x);  // 11111111 (binary)
    println!("{:x}", x);  // ff (hexadecimal)
}
```

## License

Licensed under the Fair License. See the LICENSE file for details.

Lukáš Hozda, 2025 (C)
