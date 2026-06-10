# tailcut

A simple CLI tool to cut the tail of the latest video in your directory.

## Prerequisites

- `ffmpeg` must be installed and added to your system PATH.

## Installation

```bash
cargo install --path .
```

## Usage

```bash
# Cut the last 15 seconds of the newest video in the default directory
tailcut -t 15

# Specify input, output, offset, and duration
tailcut -i input.mp4 -o output.mp4 -t 30 -d 10
```

### Options:
- `-i, --input`: Input file or directory path.
- `-o, --output`: Output file or directory path.
- `-t, --tail-offset`: Seconds to offset from the end of the video.
- `-d, --duration`: Seconds of video to keep (0 cuts until the end).

## Configuration

`~/.config/tailcut/config.json`

## License
MIT
