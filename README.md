# Spotifyd <!-- omit in toc -->

[![Matrix][matrix-badge]](https://matrix.to/#/#spotifyd:matrix.org)
[![GitHub Workflow Status][cd-badge]][github-actions]
[![Github Actions - CI][ci-badge]][github-actions]

> An open source Spotify client running as a UNIX daemon.

[Project Website](https://spotifyd.rs)

Spotifyd streams music just like the official client, but is more lightweight and supports more platforms. Spotifyd also supports the Spotify Connect protocol, which makes it show up as a device that can be controlled from the official clients.

> __Note:__ Spotifyd requires a Spotify Premium account.

__To read about how to install and configure Spotifyd, take a look at our [wiki][wiki]!__

## Windows support (this fork)

This fork ports spotifyd to Windows on the `windows-port` branch:

* builds with `--no-default-features --features rodio_backend`; the rodio backend outputs through WASAPI and needs no external audio libraries
* daemonizes by respawning itself detached, with stdio fully detached so shells and scripts never hang waiting on the daemon
* reads its config from `%APPDATA%\spotifyd\config\spotifyd.conf`
* idle memory usage is around 3 MB private bytes in a release build
* CI builds and tests on `windows-latest` and releases a Windows zip archive

Quick start on Windows (requires a [Rust toolchain](https://rustup.rs) with the MSVC build tools):

```
cargo build --release --no-default-features --features rodio_backend
target\release\spotifyd.exe --no-daemon
```

See [the Windows documentation](docs/src/advanced/windows.md) for daemon autostart and management.

> __Important caveat — works only on eligible accounts:__ Spotify is phasing out the audio key delivery that all librespot-based clients rely on. Accounts that have not played on an eSDK device (smart TV, console, speaker with Spotify built in) within the last year are refused every audio key, so login and Connect registration succeed but no track can be decrypted. This is a Spotify-side restriction, not a bug in this port — it affects librespot equally on Linux and macOS. See [librespot#1649](https://github.com/librespot-org/librespot/issues/1649). This fork pins librespot to the commit that paces and retries audio key requests, which fixes playback for accounts whose keys are only rate-limited in bursts.

## Contributing

We always appreciate help during the development of `spotifyd`! If you are new to programming, open source or Rust in general, take a look at issues tagged with [`good first issue`][good-first-issues]. These normally are easy to resolve and don't take much time to implement.

## Credits

This project would not have been possible without the amazing reverse engineering work done in [librespot](https://github.com/librespot-org/librespot), mostly by [plietar](https://github.com/plietar).

<!-- This section contains all links used within the document. This prevents cluttering and makes reading the raw markdown a lot easier -->
[github-actions]: https://github.com/Spotifyd/spotifyd/actions
[good-first-issues]: https://github.com/Spotifyd/spotifyd/issues?q=is%3Aissue+is%3Aopen+label%3A%22good+first+issue%22
[matrix-badge]: https://img.shields.io/matrix/spotifyd:matrix.org?logo=matrix&server_fqdn=matrix.org
[cd-badge]: https://img.shields.io/github/actions/workflow/status/Spotifyd/spotifyd/cd.yml?label=continuous%20deployment&logo=github
[ci-badge]: https://img.shields.io/github/actions/workflow/status/Spotifyd/spotifyd/ci.yml?label=continuous%20integration&logo=github
[wiki]: https://spotifyd.github.io/spotifyd/
