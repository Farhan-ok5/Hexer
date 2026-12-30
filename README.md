# Hexer

A simple non-exhaustive Rust tool for converting binary files into human readable hex format (`.myHex`) and byte-by-byte comparisons between two files (`.bin` or `.myHex`)

## Features

- **Hex Export (`.bin` → `.myHex`):** Formats arbitrary binary files into a clean 16-byte grid (8 bytes | 3 spaces | 8 bytes) using uppercase hexadecimal digits.

- **Byte Comparison (Diff):** Compares two files byte by byte and prints the indices along with their absolute differences (`abs_diff`) in sorted order.

- **Diff File Generation:** Creates both a raw binary diff file (`diff.bin`) and a human-readable hex view (`diff_view.myHex`).

- **Supported Formats:** Works with both raw binary files and previously generated `.myHex` files (both input files must use the same format).

- **Memory-Efficient:** Uses `BufReader` and `BufWriter` to handle large binary files smoothly.

## Usage

Place your input files in the project directory or update the constants in `src/main.rs`:

```rust
// for converting binary-file to myHex-file
const INPUT: &str = "input.bin";
const OUTPUT: &str = "output.myHex";

// input for file comparison
const INPUT1: &str = "input1.myHex";
const INPUT2: &str = "input2.myHex";
```

## Example

### Hex-export:

```text
12345678901234567890123456789012
```
to

```text
31 32 33 34 35 36 37 38   39 30 31 32 33 34 35 36
37 38 39 30 31 32 33 34   35 36 37 38 39 30 31 32
```

### Comparison:

```text
40 3F 3F 3F 3F 3F 3F 3F   3E 3F 3F 3F 3F 3F 3F 3F
3F 40 3F 3F 3F 3F 3F 3F   3F 3E 3F 3F 3F 3F 3F 3F
```

and

```text
3F 3F 3F 3F 3F 3F 3F 3F   3F 3F 3F 3F 3F 3F 3F 3F
3F 3F 3F 3F 3F 3F 3F 3F   3F 3F 3F 3F 3F 3F 3F 3F
```

to

```text
01 00 00 00 00 00 00 00   01 00 00 00 00 00 00 00
00 01 00 00 00 00 00 00   00 01 00 00 00 00 00 00
```
