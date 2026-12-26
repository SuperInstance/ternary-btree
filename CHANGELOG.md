## 0.1.2

- Licence: MIT, everywhere and only MIT.
- Visitor-facing README: install, latest release, version history.

# Changelog

## 0.1.1

- `delete` no longer panics or corrupts the tree. Splitting an internal node left one half with no key, and a later delete could reach an empty leaf. Nodes now split after overflowing, so every node keeps a key. Upgrade if you use 0.1.0 and delete anything.
- README: this is a 2-3 tree with height at most log2(n), not log3(n).
