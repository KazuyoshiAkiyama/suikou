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
  | sh -s -- --version v0.7.1 --dir ~/bin
```

Piping the script into a shell runs the script as it arrives. To read the script before it runs, save the script first.

```sh
curl -fsSL -o install.sh https://raw.githubusercontent.com/KazuyoshiAkiyama/suikou/main/install.sh
less install.sh
sh install.sh
```

### Install as a Claude Code plugin

With Claude Code, install suikou as a plugin. The command below adds the `suikou` command, the skills, the `suikou-writer` agent, the hook and the MCP server. The `suikou-writer` agent runs on the Sonnet model unless the definition of the agent is changed. Inside a Claude Code session, run `/plugin install` with the same arguments.

```sh
claude plugin install suikou --marketplace KazuyoshiAkiyama/suikou
```

The `suikou` command of the plugin runs `install.sh` on its first run and places the binary in `~/.local/bin`. For that reason, a plugin user does not need to run the script separately. This mechanism works on Linux and macOS.

### Place the skills and the hook without the plugin

Without the plugin, `suikou setup` places the skills and the hook. The command places the Claude Code skills in `~/.claude/skills/` and the `suikou-writer` agent in `~/.claude/agents/`, and registers the hook in `~/.claude/settings.json`. The settings already in `settings.json` are kept, and a hook that is already registered is not registered twice. When `settings.json` cannot be read as JSON, the command exits without changing anything. Used together with the plugin, the hook runs twice, so use only one of the two.

```sh
suikou setup             # place them in ~/.claude
suikou setup --project   # place them in .claude of the working directory
```

For an agent other than Claude Code, `npx skills add KazuyoshiAkiyama/suikou` adds the skills.

### Verify the archive

GitHub's build provenance verifies that the archive was built by the workflow of this repository.

```sh
gh attestation verify suikou-v0.7.1-x86_64-unknown-linux-gnu.tar.xz --repo KazuyoshiAkiyama/suikou
```

### Install from an archive by hand

To install without the script, download the archive from [GitHub Releases](https://github.com/KazuyoshiAkiyama/suikou/releases) and install the binary by hand.

```sh
tar xf suikou-v<version>-<target>.tar.xz
cd suikou-v<version>-<target>
install -m 755 suikou ~/.local/bin/
```

Linux has two archives, a glibc archive and a musl archive. Select the archive as follows.

- Where glibc is present, install the glibc archive, because the musl allocator is slower.
- Where glibc is absent, as on Alpine, install the musl archive.

The install script selects the archive automatically.

On Windows, unpack the zip archive and install `suikou.exe` in a directory on PATH.

### Install from source

To install from source, enable the feature that includes the dictionary.

```sh
cargo install --git https://github.com/KazuyoshiAkiyama/suikou suikou-cli --features lindera-unidic
```

Without the feature, the binary has no dictionary and checks English only. When a binary without the dictionary checks a Japanese document, the binary exits with an error. An empty analysis would instead give a kango ratio of 0 and a renyo count of 0, and the check would wrongly report no findings.

### Update

To update an installed `suikou`, run `suikou update`. The command replaces the running `suikou` binary with the latest release when the release has a higher version number than the installed binary. The destination is the directory where the running `suikou` is located, for example `~/.local/bin`. When the installed binary is already the latest release, the command prints a message of the form `suikou: 最新である（導入済み 0.7.0、リリース v0.6.0）`, in which the version numbers vary, and changes nothing.

```sh
suikou update                    # update to the latest release
suikou update --version v0.6.0   # install the given release
```

With `--version` and a tag, the command installs that release whether its version number is higher or lower than that of the installed binary. Use this argument to return to an older release.

`suikou update` runs the same `install.sh` that the first installation uses, and the script is bundled in the binary. Therefore the archive is verified against the `SHA256SUMS` of the release, and `selftest` runs after the replacement. When the verification fails, nothing is replaced. The requirements are also the same as for the script installation: `sh`, `curl` or `wget`, `tar`, and a network connection.

`install.sh` has an option `--only-newer-than <version>`, which installs only when the release has a higher version number than `<version>`, and `suikou update` uses it. Users normally do not need this option.

When the skills were installed into `.claude` under the home directory with `suikou setup`, `suikou update` runs `suikou setup` with the installed binary after the binary is replaced. As a result, the skills, the `suikou-writer` agent and the hook follow the binary. Skills installed into a project with `suikou setup --project` are not updated. In that case, run `suikou setup --project` in that project after the update. With the Claude Code plugin, the skills are delivered by the plugin itself. The `suikou` command that the plugin installed on its first run is updated with `suikou update`.

On Windows, `suikou update` is not available and exits with an error. To update on Windows, extract the zip archive from GitHub Releases and replace `suikou.exe`.

## Verify

Run `selftest` after installing.

```sh
suikou selftest
```

`selftest` loads the dictionary and runs an analysis, so a binary without the dictionary fails at this step. The version alone does not show whether the binary includes the dictionary, which is why `selftest` runs an analysis.

## Message language

`suikou` prints its messages in Japanese or English according to the locale. The command reads the environment variables `SUIKOU_LANG`, `LC_ALL`, `LC_MESSAGES` and `LANG` in this order and uses the first value that is not empty. When the language code of that value is `ja`, for example `ja` or `ja_JP.UTF-8`, the messages are Japanese. For any other value, and when none of the variables is set, the messages are English.

`SUIKOU_LANG` selects the message language without changing the system locale.

```sh
SUIKOU_LANG=ja suikou check README.md
SUIKOU_LANG=en suikou check README.md
```

The error messages and the result messages follow the locale, as do `--help`, `--version` and the messages of `install.sh`. In the `check` report, the headings, the rule descriptions and the guidance of the document metrics follow the locale. The JSON output (`--format json`) contains the same messages, in the same language as the Markdown output.

The message language is independent of the language of the checked document. For example, a Japanese document checked under an English locale produces an English report, as below. This allows a person who does not read Japanese fluently to produce Japanese documents with `suikou`.

```
## Places to fix

### A word depends on the time of writing. The document goes out of date — maint/time-dependent (1)

- L48:29 直近｜…Me 上のカラムナストアで、直近 7 日分を保持する()。
```

The text printed by `brief`, `plot`, `doctype` and the hook does not follow the locale. That text matches the language of the document being written and is selected with `--lang`. In the report, the notes attached to a position, for example `3文`, and the guidance for a missing section remain Japanese. Guidance that a project overrides in `.suikou/profile.toml` is printed as written.
