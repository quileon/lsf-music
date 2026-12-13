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

make_flac() {
  local output="$1"
  ffmpeg -v error -y -f lavfi -i "sine=f=440:d=1" -ac 2 -ar 44100 -sample_fmt s16 "$output"
  metaflac --remove-all-tags "$output"
}

# ---------- Pre creation ----------
echo "Setting up..."

# Picture types
FRONT=3
BACK=4

make_cover red 64 front.jpg
make_cover blue 32 back.jpg

# ---------- FLAC ---------
echo "Creating FLAC file..."

# tagged.flac: a music with all tags, lowercase key, and front cover
make_flac tagged.flac
metaflac --import-tags-from=tags.txt --set-tag="comment=lowercase key" tagged.flac
metaflac --import-picture-from="${FRONT}||||front.jpg" tagged.flac

# aliases.flac: a music with alternative spellings, lowercase key
make_flac aliases.flac
metaflac --set-tag="totaltracks=12" --set-tag="TOTALDISCS=2" --set-tag="ORIGINALYEAR=2016" aliases.flac

# plain.flac: no tags, no pictures
make_flac plain.flac

# covers.flac: a back cover stored before the front cover
make_flac covers.flac
metaflac --import-picture-from="${BACK}||||back.jpg" covers.flac
metaflac --import-picture-from="${FRONT}||||front.jpg" covers.flac

# back-only.flac: no front cover
make_flac back-only.flac
metaflac --import-picture-from="${BACK}||||back.jpg" back-only.flac

# ---------- M4A (ALAC) ----------
echo "Creating ALAC file..."

# alac.m4a: ALAC with iTunes-style tags and a cover
ffmpeg -v error -y -f lavfi -i "sine=f=440:d=1" -i front.jpg -map 0:a -map 1:v \
  -ac 2 -ar 44100 -sample_fmt s16p -c:a alac -c:v copy -disposition:v attached_pic \
  -metadata title="Shelter" -metadata artist="Porter Robinson & Madeon" \
  -metadata album_artist="Porter Robinson & Madeon" -metadata album="Shelter" \
  -metadata date="2016-08-12" -metadata track="1/12" -metadata disc="1/2" \
  -metadata copyright="not whitelisted" \
  alac.m4a

# plain.m4a: ALAC with no tags
ffmpeg -v error -y -f lavfi -i "sine=f=440:d=1" -ac 2 -ar 44100 -c:a alac \
  -fflags +bitexact -map_metadata -1 plain.m4a

# ---------- M4A (AAC) ----------
echo "Creating AAC file..."

# aac.m4a: AAC with the same MP4 container
ffmpeg -v error -y -f lavfi -i "sine=f=440:d=1" -ac 2 -c:a aac aac.m4a

# ---------- Post creation ----------
echo "Finishing..."

rm front.jpg back.jpg
