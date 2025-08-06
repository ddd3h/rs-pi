
# High-Precision π Calculator in Rust (Chudnovsky Algorithm)

This repository provides a sample program to calculate π (pi) to any desired number of digits, using **Rust** and the [rug](https://crates.io/crates/rug) crate for arbitrary-precision arithmetic.  
It implements the fast-converging **Chudnovsky algorithm**, which is commonly used in world record computations of π.

---

## Features

- Calculates π to any specified number of digits (practically, several thousand to tens of thousands, depending on your machine)
- Simple and educational implementation for learning about high-precision math and Rust's arbitrary-precision capabilities
- Specify the number of digits via command-line arguments

---

## Key Functions & Structure

| Function                | Description                                                                                           |
| ----------------------- | ----------------------------------------------------------------------------------------------------- |
| `main`                  | Parses command-line arguments (digits), calculates the required bit precision, computes π, prints it. |
| `calc_pi_chudnovsky`    | Performs the Chudnovsky series calculation and returns π as a string to the specified digits.         |
| `factorial`             | Computes the factorial of `n` using arbitrary precision.                                              |

---

## About the Chudnovsky Algorithm

$$
\pi = \frac{426880 \times \sqrt{10005}}{
  \sum_{k=0}^{\infty} \frac{(-1)^k (6k)! (545140134k + 13591409)}
  {(3k)! (k!)^3 (640320)^{3k}}
}
$$

This series converges extremely quickly, allowing high-precision results with relatively few terms.

---

## Usage

### 1. Build

```sh
cargo build --release
````

### 2. Run

```sh
./target/release/pi 1000
```

* Example: Calculates π to 1000 digits.
* If no argument is given, the default is 100 digits.

---

## Example Output

```shell-session
$ ./target/release/pi 50
3.14159265358979323846264338327950288419716939937510...
```

---

## Function Descriptions

* **main**

  * Retrieves the desired digit count from the command line, computes the required precision, calls `calc_pi_chudnovsky`, and prints the result.
* **calc\_pi\_chudnovsky**

  * Computes π using the Chudnovsky formula with arbitrary precision, returns it as a decimal string of the requested length.
* **factorial**

  * Calculates factorial (`n!`) using arbitrary-precision arithmetic with `rug::Float`.

---

## Notes

* Calculating more than \~100,000 digits may require significant computation time and memory; your actual limit depends on your machine.
* For laptops and desktops, a few thousand to tens of thousands of digits is typically practical.
* Start with a small value (e.g., 1000 digits) and gradually increase if desired.

---

## References

* [Chudnovsky Algorithm (Wikipedia)](https://en.wikipedia.org/wiki/Chudnovsky_algorithm)
* [rug crate documentation](https://docs.rs/rug/)
* [The Rust Programming Language](https://www.rust-lang.org/)

---

## License

MIT License

---

### Contributions and Pull Requests are welcome!
