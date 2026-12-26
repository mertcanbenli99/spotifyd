# Running on Windows

This page collects Windows-specific notes for running `spotifyd`.

## Daemon mode

Running `spotifyd` without arguments detaches it into the background: it re-launches
itself as a console-less process and the foreground command returns immediately.
Log output of the background process is written to

```
%LOCALAPPDATA%\spotifyd\.spotifyd.log
```

If you instead want to watch the log output live in your terminal, use `spotifyd --no-daemon`
(and add `-v` or `-vv` for more detailed output).

## Stopping the daemon

The background process can be stopped from the Task Manager (look for `spotifyd.exe`)
or with the following command:

```console
taskkill /IM spotifyd.exe /F
```

## Starting on login

The easiest way to start `spotifyd` when you log in is a shortcut in the startup folder:

1. Press `Win+R`, enter `shell:startup` and confirm. This opens your startup folder.
2. Create a new shortcut there pointing to your `spotifyd.exe`
   (e.g. `C:\Program Files\spotifyd\spotifyd.exe`).

Alternatively, the Task Scheduler (`taskschd.msc`) allows more elaborate setups,
e.g. starting `spotifyd` at boot before login. Create a basic task with the trigger
"At log on" or "At startup" and the action "Start a program" pointing to `spotifyd.exe`.

## Discovery and firewalls

`spotifyd` uses multicast DNS (mDNS, UDP port 5353) plus a TCP port for the Spotify
Connect discovery. When you first run `spotifyd`, Windows may ask whether to allow
it through the firewall - accepting the private-networks rule is required for
discovery to work.

> __Note:__ On machines with many network adapters (e.g. virtual machines,
> WiFi Direct adapters or VPN adapters), mDNS discovery can be unreliable because
> responses may be sent on the wrong network interface. This is a limitation of the
> upstream `libmdns` library. If your device does not show up in the Spotify client,
> use the [OAuth login](../configuration/auth.md) instead: once `spotifyd` is logged
> into your account, it is registered with Spotify directly and appears in your
> device list regardless of network discovery.
