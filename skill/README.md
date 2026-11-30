# video-to-skill

Teach an assistant what a video teaches. This directory is the shipped
skill: `SKILL.md`, `references/`, and the MIT license. The extractor
and its tests live in the source repository, outside this directory.

Original work by [brenoepics](https://github.com/brenoepics/video-to-skill).
Licensed under MIT. See [LICENSE](LICENSE).

## Install

```bash
npx skills@1.9.1 add brenoepics/video-to-skill
```

`skills@1.9.1` is the pinned installer (npm integrity
`sha512-apCGOld13FyVhv3282T/PmDKdtaH/UI5idOGvzAfhOEsFu5lR5ih+oaYk8QbruH8Zyxh2DgBJORnnmOpz5s1Rw==`).
Then follow `SKILL.md`. The prebuilt `vts-extract` 0.5.0 archives are
checked against the sha256 pins in that file before they run. ffmpeg,
yt-dlp, and the speech models are pinned inside the extractor;
`vts-extract check --fix` prints each URL and digest and downloads
nothing until you pass `--yes`.

Installing a generated skill prints a plan and writes nothing until
you pass `--yes`.
