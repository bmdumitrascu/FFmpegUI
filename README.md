# FFmpegUI

A Windows app for converting video files with [FFmpeg](https://ffmpeg.org/).

It comes in two versions with the same features:

| Version | Project | Runs on |
|---|---|---|
| WPF | `FFmpegUI.csproj` | .NET 8 |
| WinUI 3, with the native Windows 11 look | `FFmpegUI.WinUI/FFmpegUI.WinUI.csproj` | .NET 10, Windows 10 2004 or later |

## WPF
![Screenshot description](shots/wpf.png)
## WinUI 3
![Screenshot description](shots/winui.png)

Both versions are functionally identical. The WinUI version has a more modern look and supports dark mode, but is a lot larger and requires Windows 10 2004 or later. 
If you care about size, the WPF version is smaller and runs on older Windows versions.

## Using it

1. Add video files with the browse button, or drop files or folders on the window.
2. Set the video and audio options individually or in bulk.
3. Press **Convert**.

**Delete original** removes the source file permanently once its conversion succeeds. Leave it off until you're happy with your settings.

### FFmpeg

FFmpeg isn't included. The app looks for `ffmpeg.exe` and `ffprobe.exe` in its own folder and on your `PATH`. If it can't find them, it offers to download the "release essentials" build from [gyan.dev](https://www.gyan.dev/ffmpeg/builds/), checks the download's SHA-256 checksum and installs it in `%LOCALAPPDATA%\FFmpegUI\ffmpeg`.

## Building

You need 64-bit Windows and the [.NET 10 SDK](https://dotnet.microsoft.com/download). Running the WPF version also needs the .NET 8 Desktop Runtime.

The published apps need the matching .NET runtime on the target PC. The WinUI version includes the Windows App SDK, so that doesn't have to be installed.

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

### Windows App SDK (WinUI version only)

The WinUI version is built with the [Windows App SDK](https://github.com/microsoft/WindowsAppSDK), Copyright (c) Microsoft Corporation, and its published app includes the SDK's runtime files. They are distributed under the Microsoft Software License Terms that come with the [Microsoft.WindowsAppSDK.WinUI](https://www.nuget.org/packages/Microsoft.WindowsAppSDK.WinUI/2.7.2/License) NuGet package. That package's `NOTICE.txt` lists the third-party components it contains.

### FFmpeg

FFmpegUI runs [FFmpeg](https://ffmpeg.org/) as a separate program and doesn't distribute it. The gyan.dev build that the app can download is licensed under the [GNU General Public License, version 3](https://www.gnu.org/licenses/gpl-3.0.html). FFmpeg is a trademark of [Fabrice Bellard](https://bellard.org/), originator of the FFmpeg project. FFmpegUI isn't affiliated with or endorsed by the FFmpeg project.
