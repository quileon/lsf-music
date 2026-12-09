#!/usr/bin/env bash

set -euo pipefail

cd "$(dirname "$0")"

if [[ ! -f tags.txt ]]; then
  echo "error: tags.txt not found" >&2
  exit 1
fi

for tool in ffmpeg metaflac; do
  if ! command -v "$tool" > /dev/null; then
    echo "error: $tool is not installed" >&2
    exit 1
  fi
done

make_cover() {
  local color="$1" size="$2" output="$3"
  ffmpeg -v error -y -f lavfi -i "color=${color}:s=${size}x${size}" -frames:v 1 "$output"
}

make_tone() {
  local output="$1"
  ffmpeg -v error -y -f lavfi -i "sine=f=440:d=1" -ac 2 -ar 44100 -sample_fmt s16 "$output"
  metaflac --remove-all-tags "$output"
}

# Picture types
FRONT=3
BACK=4

make_cover red 64 front.jpg
make_cover blue 32 back.jpg

# tagged.flac: a music with all tags, lowercase key, and front cover
make_tone tagged.flac
metaflac --import-tags-from=tags.txt --set-tag="comment=lowercase key" tagged.flac
metaflac --import-picture-from="${FRONT}||||front.jpg" tagged.flac

# aliases.flac: a music with alternative spellings, lowercase key
make_tone aliases.flac
metaflac --set-tag="totaltracks=12" --set-tag="TOTALDISCS=2" --set-tag="ORIGINALYEAR=2016" aliases.flac

# plain.flac: no tags, no pictures
make_tone plain.flac

# covers.flac: a back cover stored before the front cover
make_tone covers.flac
metaflac --import-picture-from="${BACK}||||back.jpg" covers.flac
metaflac --import-picture-from="${FRONT}||||front.jpg" covers.flac

# back-only.flac: no front cover
make_tone back-only.flac
metaflac --import-picture-from="${BACK}||||back.jpg" back-only.flac

rm front.jpg back.jpg
