# Installing netctl

Release tarballs, source and static builds.

[Back to the README](https://github.com/zyvorai/netctl#readme)

The GitHub release carries Linux `amd64` and `arm64` tarballs, each with a `.sha256` file. They follow release tags, not `main`.

## From a release

Download the tarball for your architecture from [GitHub Releases](https://github.com/zyvorai/netctl/releases), check it, and copy the binary into place. Replace `VERSION` with the release you downloaded.

```bash
sha256sum -c netctl-VERSION-linux-amd64.tar.gz.sha256
tar xzf netctl-VERSION-linux-amd64.tar.gz
sudo cp netctl-VERSION-linux-amd64/netctl /usr/local/bin/
```

## From source

Needs Linux and a current stable Rust toolchain (`Cargo.lock` cannot be read by Cargo releases older than 1.78).

```bash
git clone https://github.com/zyvorai/netctl.git
cd netctl
cargo build --release
sudo cp target/release/netctl /usr/local/bin/
```

## Static musl build

```bash
cargo install cross
cross build --release --target x86_64-unknown-linux-musl
```

## Docker

The `Dockerfile` in the repository pins `rust:1.75-alpine`, which cannot read the current `Cargo.lock`, so `docker build` does not work as written.

## Development

```bash
cargo test --workspace
cargo fmt --all -- --check
cargo clippy --workspace -- -D warnings
```
