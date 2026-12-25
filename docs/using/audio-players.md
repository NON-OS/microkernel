# Sound and media: music, video and pictures

How to play music and video and look at pictures on NONOS.

## Music

Music (`app.audio_player`) is the music player; its window is titled `Resonare`.

- The library is the MP3 and WAV files in `/home/nonos/music`. A fresh image carries two there, `a440.wav` (a 440 Hz tone, 3 s) and `c-major-scale.wav` (8 notes), made by `tools/nonos-sample-media`; add more by downloading them in Music or by copying them there.
- Formats: MP3, decoded by the vendored minimp3 library, and WAV with 8, 16 or 24-bit samples. Every track is converted to 48 kHz for the driver. Any other file is refused with the reason.
- A track may be at most 32 MiB.
- Title, artist and album come from ID3v2.2 to 2.4 and ID3v1 tags. A file without tags shows its file name.
- On the Search page, paste an `https://` address of an MP3 and press `Enter` to download it. The download goes over the network chosen in Settings, through TLS with the certificate chain checked, then lands in `/home/nonos/music`. A download that stopped resumes from where it got to.
- Downloaded files live in the file store in memory, so they are gone at power off. See [Files](files-persistence.md#what-is-kept-after-power-off).

On the Search page, a typed key, `Space` and the letters below included, goes into the search; there `Enter` plays the first result or starts the download, and `Esc` clears the search ([`search_key.rs:86`](../../userland/capsule_audio_player/src/ui/search_key.rs#L86 "PlayFirst")). Elsewhere:

| Key | What it does |
|---|---|
| `Space`, `Enter` | Play or pause. With a control focused, `Enter` acts on it instead. |
| `Left`, `Right` | Seek back or forward 10 seconds. |
| `Up`, `Down` | Master volume up or down by 5. |
| `M` | Mute. |
| `N`, `P` | Next or previous track. |
| `S`, `R` | Shuffle; repeat. |
| `/` | Open Search. |
| `Ctrl+1` to `Ctrl+5` | Home, Library, Search, Now Playing or Downloads, in the order of the sidebar. |
| `Ctrl+6` | Settings. |
| `Tab`, `Shift+Tab` | Focus the next or previous button, row, tab or switch: the sidebar, the top bar, the page, then the controls. |
| `Esc` | Drop the focus. |

## Video

Video (`app.video_player`) plays Motion-JPEG AVI files and nothing else.

- It has no sound. The audio stream of the AVI is not read, and the player shows `Picture only, no sound` where a volume control would be.
- The library lists the `.avi` files in `/`, `/Movies`, `/Series`, `/Downloads` and `/Clips`, up to 256. MP4, MKV and MOV files are not listed, since they would only refuse to play.
- An image built from this tree carries one sample film, `/Movies/test-pattern.avi`: colour bars, a block crossing the screen and a frame counter, 4 s at 12 frames a second, made by `tools/nonos-sample-media`.
- Where you stopped in a video is remembered while the window stays open, and forgotten when it closes.

| Key | What it does |
|---|---|
| `Space` | Play or pause. |
| `Left`, `Right` | Seek back or forward 10 seconds. |
| `0` | Start again. |
| `L` | Back to the library. |
| `I` | The details of the video playing. |
| `Esc` | Close. |

On the library pages `Up`, `Down` and `Enter` pick and open a video, and letters type into the search. The rest have keys that leave letters alone:

| Key | What it does |
|---|---|
| `Ctrl+1`, `Ctrl+2` | The Library and Folders pages. |
| `Ctrl+G` | The grid or the list. |
| `Alt+0` | Every folder. |
| `Alt+1` to `Alt+5` | One folder: the top level, Movies, Series, Downloads or Clips. |
| `Backspace` | On Media Details, back to where it was opened. |

## Pictures

Pictures do not open in this release. Image Viewer, the gallery and picture viewer, is in no image a build profile makes: no profile turns it on. Its name typed in a Terminal, and a picture opened on the desk, end in the notice `Image Viewer is not running; it has one window`, and Files, when its hand-off fails, shows the bytes of the picture in its own preview pane. See [Image Viewer and Clock](apps.md#image-viewer-and-clock).
