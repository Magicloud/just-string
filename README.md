# Just String

[![crates](https://img.shields.io/crates/v/just-string)](https://crates.io/crates/just-string)
[![docs](https://img.shields.io/docsrs/just-string/latest)](https://docs.rs/https://img.shields.io/docsrs/just-string/latest)

This is a container to hold various kinds of strings in Rust, for user who does not care about the (performance) differences in his case.

And trying to be transparent, which means user does not have to extract the string out to use them.

Right now it holds `String`, `&String`, `&str`, `Cow<'_, str>`. The implementation does not support creating a new string, or mutating to original strings. And in some cases, it may introduce extra memory allocation underneath, by which I mean `String::clone()`.
