# README artwork

Both READMEs use `desktop-dual-sample.png` for the side-by-side preview. The individual samples show macOS 0.6.20 and the Windows 0.6.19 menu. Keep the version labels with these images.

The older `cover.png` uses the real deep-blue macOS sample in `docs/backgrounds.webp` and the app icon in `windows/icons/app.ico`. Only the card's outside desktop background was removed. The UI, digits and actual layout were not redrawn. No personal account data, external fonts or trackers are embedded.

Regenerate the older cover and both download buttons from the repository root with the optional developer tools Python 3, Pillow and NumPy (not runtime dependencies):

```sh
python scripts/readme_art.py --font /path/to/Inter-Bold.ttf
```

On Linux with fontconfig, omitting `--font` resolves Inter Bold. Use an actual Inter Bold file to reproduce the original typography. The rendering uses deterministic composition and seeded dither; different fonts or Pillow versions can change output bytes. Review the original public screenshot crop if that source changes.

The script leaves the desktop previews untouched. Keep the direct text links alongside the download buttons so downloads remain accessible if images fail to load. Verify the tag and asset name for each platform separately.

Keep installation requirements, security limitations, privacy details and source notes in both languages. Label sample data and historical screenshots. Publish only verified traffic, performance and feature claims.
