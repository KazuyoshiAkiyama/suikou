---
title: "Install"
doctype: "howto"
---

Installing suikou is done with the install script, which is the default method. This page also covers verifying the archive, installing from an archive by hand, and installing from source.

## Prerequisites

The supported platforms are Linux (x86_64), macOS (Apple silicon), and Windows (x86_64). The install script needs `curl` and `sh`. Each archive includes the Japanese dictionary, so the install needs no network access afterwards.

## Steps

### Install with the script

The install script selects the archive for the machine it runs on, verifies the checksum of the archive, and installs the binary in `~/.local/bin`. The script installs nothing when the checksum does not match `SHA256SUMS`.

```sh
curl -fsSL https://raw.githubusercontent.com/KazuyoshiAkiyama/suikou/main/install.sh | sh
```

Pass arguments to the script to install a different version or to install in a different directory.

```sh
curl -fsSL https://raw.githubusercontent.com/KazuyoshiAkiyama/suikou/main/install.sh \
  | sh -s -- --version v0.5.2 --dir ~/bin
```

Piping the script into a shell runs the script as it arrives. To read the script before it runs, save the script first.

```sh
curl -fsSL -o install.sh https://raw.githubusercontent.com/KazuyoshiAkiyama/suikou/main/install.sh
less install.sh
sh install.sh
```

### Verify the archive

GitHub's build provenance verifies that the archive was built by the workflow of this repository.

```sh
gh attestation verify suikou-v0.5.2-x86_64-unknown-linux-gnu.tar.xz --repo KazuyoshiAkiyama/suikou
```

### Install from an archive by hand

To install without the script, download the archive from [GitHub Releases](https://github.com/KazuyoshiAkiyama/suikou/releases) and install the binary by hand.

```sh
tar xf suikou-v<version>-<target>.tar.xz
cd suikou-v<version>-<target>
install -m 755 suikou ~/.local/bin/
```

Linux has two archives, a glibc archive and a musl archive. Install the glibc archive where glibc is present, because the musl allocator is slower. Install the musl archive where glibc is absent, as on Alpine. The install script selects the archive automatically.

On Windows, unpack the zip archive and install `suikou.exe` in a directory on PATH.

### Install from source

To install from source, enable the feature that includes the dictionary.

```sh
cargo install --git https://github.com/KazuyoshiAkiyama/suikou suikou-cli --features lindera-unidic
```

Without the feature, the binary has no dictionary and checks English only. When a binary without the dictionary checks a Japanese document, the binary exits with an error. An empty analysis would instead give a kango ratio of 0 and a renyo count of 0, and the check would wrongly report no findings.

## Verify

Run `selftest` after installing.

```sh
suikou selftest
```

`selftest` loads the dictionary and runs an analysis, so a binary without the dictionary fails at this step. The version alone does not show whether the binary includes the dictionary, which is why `selftest` runs an analysis.
