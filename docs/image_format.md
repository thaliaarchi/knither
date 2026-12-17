# Image file format

This is the image file format for interchange between Python and Rust. It is
similar [PGM](https://en.wikipedia.org/wiki/Netpbm), but with a palette.
Briefly, its grammar is:

```
("#" <hex6> SP <name (arbitrary)> LF)*
LF
<width> SP <height> LF
(<integer> (SP <integer>)* LF)*
```
