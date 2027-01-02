# FFmpegUI

A Windows app for converting video files with [FFmpeg](https://ffmpeg.org/).

It comes in two versions with the same features:

| Version | Project | Runs on |
|---|---|---|
| WPF | `FFmpegUI.csproj` | .NET 8 |
| Rust on plain Win32 | `FFmpegUI.Rust/` | Windows 10 1607 or later |

![Screenshot description](shots/wpf.png)

Both versions are functionally identical. The Rust version is a lot leaner.

## Using it

1. Add video files with the browse button, or drop files or folders on the window.
2. Set the video and audio options individually or in bulk.
3. Press **Convert**.

### FFmpeg

FFmpeg isn't included. The app looks for `ffmpeg.exe` and `ffprobe.exe` in its own folder and on your `PATH`. If it can't find them, it offers to download the "release essentials" build from [gyan.dev](https://www.gyan.dev/ffmpeg/builds/), checks the download's SHA-256 checksum and installs it in `%LOCALAPPDATA%\FFmpegUI\ffmpeg`.

## Building

You need 64-bit Windows.

For the WPF version, install the [.NET 8 SDK](https://dotnet.microsoft.com/download) or later. The published app needs the .NET 8 Desktop Runtime on the target PC.

For the Rust version, install [Rust](https://rustup.rs/) with the Visual Studio C++ build tools and a Windows SDK, then run `cargo build --release` in `FFmpegUI.Rust`. The app and `MediaInfo.dll` are in `FFmpegUI.Rust/target/release`.

## Third-party notices

FFmpegUI uses the third-party software below. Each component remains under its own licence.

### MediaInfo

This product uses [MediaInfo](https://mediaarea.net/MediaInfo) library, Copyright (c) 2002-2025 MediaArea.net SARL.

The repository and the built apps include `MediaInfo.dll` 25.10, unmodified, under the BSD 2-Clause License:

```text
BSD 2-Clause License

Copyright (c) 2002-2025, MediaArea.net SARL
All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are met:

* Redistributions of source code must retain the above copyright notice, this
  list of conditions and the following disclaimer.

* Redistributions in binary form must reproduce the above copyright notice,
  this list of conditions and the following disclaimer in the documentation
  and/or other materials provided with the distribution.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS"
AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE
IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE LIABLE
FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL
DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR
SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER
CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY,
OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
```

`MediaInfo.dll` itself contains [ZenLib](https://github.com/MediaArea/ZenLib) (Copyright (c) MediaArea.net SARL), [zlib](https://zlib.net/) (Copyright (C) 1995-2024 Jean-loup Gailly and Mark Adler) and [TinyXML-2](https://github.com/leethomason/tinyxml2) (by Lee Thomason), all under the zlib License. MediaArea lists the libraries MediaInfo can use in its [licence page](https://mediaarea.net/en/MediaInfo/License).

### FFmpeg

FFmpegUI runs [FFmpeg](https://ffmpeg.org/) as a separate program and doesn't distribute it. The gyan.dev build that the app can download is licensed under the [GNU General Public License, version 3](https://www.gnu.org/licenses/gpl-3.0.html). FFmpeg is a trademark of [Fabrice Bellard](https://bellard.org/), originator of the FFmpeg project. FFmpegUI isn't affiliated with or endorsed by the FFmpeg project.
