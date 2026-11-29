---
title: "Install"
doctype: "howto"
---

Installing suikou is done by running the install script, which is the default method. This page also covers verifying where the artifacts came from, installing from an archive by hand, and building from source.

## Prerequisites

The supported platforms are Linux (x86_64), macOS (Apple silicon), and Windows (x86_64). The install script needs `curl` and `sh`. Each artifact bundles the Japanese dictionary, so nothing is downloaded after installation.

## Steps

### Install with the script

The following script picks the build that matches the machine it runs on, verifies the checksum, and places the binary in `~/.local/bin`. It installs nothing when the checksum disagrees with `SHA256SUMS`.

```sh
curl -fsSL https://raw.githubusercontent.com/KazuyoshiAkiyama/suikou/main/install.sh | sh
```

Pass arguments to choose a different version or directory.

```sh
curl -fsSL https://raw.githubusercontent.com/KazuyoshiAkiyama/suikou/main/install.sh \
  | sh -s -- --version v0.5.0 --dir ~/bin
```

Piping straight into a shell runs whatever arrives. To read the script before running it, save it first.

```sh
curl -fsSL -o install.sh https://raw.githubusercontent.com/KazuyoshiAkiyama/suikou/main/install.sh
less install.sh
sh install.sh
```

### Verify where the artifacts came from

That an artifact was built by this repository's workflow can be verified through GitHub's build provenance.

```sh
gh attestation verify suikou-v0.5.0-x86_64-unknown-linux-gnu.tar.xz --repo KazuyoshiAkiyama/suikou
```

### Install from an archive by hand

Without the script, take an archive from [GitHub Releases](https://github.com/KazuyoshiAkiyama/suikou/releases) and place the binary yourself.

```sh
tar xf suikou-v<version>-<target>.tar.xz
cd suikou-v<version>-<target>
install -m 755 suikou ~/.local/bin/
```

Two Linux builds are published. Take the glibc build where glibc is present, because musl's allocator costs throughput. Take the musl build where glibc is absent, as on Alpine. The script makes this choice automatically.

On Windows, unpack the zip archive and place `suikou.exe` in a directory on PATH.

### Build from source

To install from source, enable the feature that includes the dictionary.

```sh
cargo install --git https://github.com/KazuyoshiAkiyama/suikou suikou-cli --features lindera-unidic
```

Without the feature the build has no dictionary and handles English only. Checking a Japanese document with such a build makes suikou exit with an error. Returning an empty analysis instead would compute the kango ratio and the renyo count as 0 and report, wrongly, that nothing was found.

## Verify

Run `selftest` after installing.

```sh
suikou selftest
```

The command loads the dictionary and runs an analysis, so a binary built without a dictionary fails at this point. The version string alone cannot tell whether the dictionary is present, which is why the check runs a real analysis.
