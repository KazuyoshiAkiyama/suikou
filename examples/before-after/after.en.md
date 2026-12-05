# tsubame: Log Rotation and Interrupted-Run Resumption

## Overview

tsubame is a CLI that rotates the log files of an application. It is a single binary written in Rust and runs on Linux and macOS. It rotates a log file by size or by date, compresses each rotated generation with zstd, and deletes old generations.

This document describes two things: how tsubame rotates a log file, and how an interrupted run resumes without corrupting or losing generations.

## Background and Problem

logrotate assumes root privileges and cron. An application inside a container usually has neither: there is no cron daemon, and the process often runs as an unprivileged user. Log files in such environments grow without bound unless something else rotates them.

tsubame removes both assumptions. It runs as a sidecar next to the application, or as a one-shot job started by an external scheduler (for example a Kubernetes CronJob or a manual invocation). It needs only write access to the log directory and, for the default rotation method, permission to signal the application process.

## Goals and Non-Goals

### Goals

- Rotate by size or by date without root privileges or cron.
- Compress each rotated generation with zstd.
- Delete generations beyond the retention count.
- Resume safely after an interruption at any point in a run.
- Prevent two instances from rotating the same log at once.

### Non-Goals

- Scheduling. tsubame does not schedule itself; the sidecar loop or the external job runner decides when it runs.
- Preventing line loss in copy-and-truncate mode (see Copy and Truncate). This is a known limitation of the method.

## Configuration and Commands

### Configuration

Configuration lives in `tsubame.toml`. The defaults are:

| Setting | Default |
|---|---|
| Rotation size | 100 MiB |
| Generations kept | 14 |
| Compression level (zstd) | 3 |

### Commands

| Command | Purpose |
|---|---|
| `tsubame run` | Rotate the log file. |
| `tsubame check` | Validate the configuration. |
| `tsubame status` | List generations and show the next rotation condition. |
| `tsubame cat <generation>` | Decompress a generation to standard output. |

## Rotation Triggers

The trigger is set in `tsubame.toml`, and `tsubame run` evaluates it. The available triggers are listed here.

- **Size:** rotate when the active log file reaches the configured rotation size (default 100 MiB).
- **Date:** rotate when the configured date boundary has passed since the last rotation.

If the condition is not met, `run` exits without changing anything. `tsubame status` reports the same condition so that an operator can see when the next rotation will occur.

## Rotation Methods

There are two methods. The choice is made in configuration.

### Rename and Signal (default)

1. Rename the active log file to the new generation name.
2. Send SIGHUP to the application so that it reopens the log file at the original path.
3. Compress the renamed file with zstd.
4. Delete generations beyond the retention count.

Because the rename is atomic and the application keeps writing to the same open file descriptor until it handles SIGHUP, no lines are lost. This method requires that the application reopens its log file on SIGHUP.

### Copy and Truncate

For an application that cannot reopen its log file, tsubame follows these steps:

1. Copy the contents of the active log file to the new generation.
2. Truncate the original file.
3. Compress the copy with zstd.
4. Delete generations beyond the retention count.

**Known limitation:** lines written between the copy (step 1) and the truncation (step 2) are lost. tsubame narrows this window by truncating immediately after the copy completes, but it cannot eliminate it. This method should be chosen only when the application cannot reopen its log file.

## Interrupted Runs and Resumption

A run can be interrupted by a crash, a killed container, or an out-of-memory kill. Rotation consists of several steps, so an interruption can leave a partially rotated state. tsubame records progress so that the next run can continue instead of starting over or leaving damage.

### State File

State is recorded in `.tsubame-state.json`. Before each step of a rotation, tsubame records which rotation is in progress and which step has been completed. The file is updated after each step so that it always reflects the last completed step.

### Lock File

A lock file prevents two instances from running at once. A run acquires the lock before reading or writing the state file and releases it on exit. If the lock is already held, the new instance exits without modifying anything. This matters for sidecar deployments, where an overlapping one-shot job or a restarted sidecar could otherwise start a second run while the first is still active.

### Resumption Procedure

At startup, `tsubame run` performs these steps:

1. Acquires the lock file, or exits if another instance holds it.
2. Reads `.tsubame-state.json`.
3. If the state shows an unfinished rotation, resumes from the step after the last completed one, then completes the remaining steps (reopen signal or truncation, compression, deletion).
4. Evaluates the rotation trigger for a new rotation only after any unfinished rotation has been completed.

### Interruption Points

| Interrupted after | State on disk | Resumption |
|---|---|---|
| Rename (rename and signal) | Renamed file, uncompressed; application may still hold the old descriptor | Send SIGHUP, then compress and delete. |
| SIGHUP (rename and signal) | Renamed file, uncompressed | Compress, then delete. |
| Copy (copy and truncate) | Copy exists; original not yet truncated | Truncate, then compress and delete. Lines written after the copy and before the truncation are lost, as in an uninterrupted run. |
| Truncate (copy and truncate) | Uncompressed copy | Compress, then delete. |
| Compression | Partial or complete compressed file | Recompress from the uncompressed source and replace the output; the source is removed only after compression completes. |
| Deletion | Some old generations remain | Delete the remaining generations beyond the retention count. |

Each resumed step is designed to be safe to repeat, so an interruption during resumption is handled by the same procedure.

## Deployment Modes

- **Sidecar:** tsubame runs in a loop next to the application, sharing the log volume. The lock file prevents overlap if an iteration runs long.
- **One-shot job:** tsubame runs once and exits. The state file and lock file live with the logs, so each invocation resumes from whatever the previous one left.

## Operational Notes

- Run `tsubame check` after editing `tsubame.toml` to validate the configuration before the next rotation.
- Use `tsubame status` to inspect generations and the next rotation condition, including after an interruption.
- Use `tsubame cat <generation>` to read a compressed generation without decompressing it on disk.
- Prefer rename and signal. Use copy and truncate only for applications that cannot reopen their log files, and accept the possible loss of lines written during the copy-to-truncate window.
