# README artwork

The cover uses the real deep-blue macOS sample in `docs/backgrounds.webp` and the app icon in `windows/icons/app.ico`. Only the card's outside desktop background was removed. The UI, digits and actual layout were not redrawn. No personal account data, external fonts or trackers are embedded.

Regenerate the PNG with the optional developer tools Python 3, Pillow and NumPy (not runtime dependencies):

```sh
python scripts/readme_art.py --font /path/to/Inter-Bold.ttf
```

On Linux with fontconfig, omitting `--font` resolves Inter Bold. Use an actual Inter Bold file to reproduce the original typography. The rendering uses deterministic composition and seeded dither; different fonts or Pillow versions can change output bytes. Review the original public screenshot crop if that source changes.

The ordinary PNG is deliberately the first image to work without SVG animation or third-party servers. The existing animated WebP shows real interaction later in the page. The two platform-download buttons are small, generated local PNGs inside HTML anchors with descriptive alternative text; the installation section also contains matching text links. Downloads are independent of badge services and still accessible if an image fails to load. Releases are platform-specific: use verified asset names and tags rather than assuming the latest GitHub release always has both installers.

Both README languages keep the installation/security limitations, actual screenshot captions, privacy and source notes. Neither displays a fabricated traffic counter, benchmark or unreleased feature. Keep the first paragraph and direct download links plain text; the image is presentation, not the only source of product information.
